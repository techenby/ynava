import { Dropdown, Heading, Text } from '@fluxui-dev/react';
import {
    ArrowLeftIcon,
    ArrowTopRightOnSquareIcon,
    ChevronDownIcon,
    ChevronRightIcon,
    PlusIcon,
} from '@fluxui-dev/react/icons';
import { Deferred, Head, Link, router, useForm, usePoll } from '@inertiajs/react';
import { type CSSProperties, Fragment, type ReactNode, useEffect, useRef, useState } from 'react';

import { DraftPullRequestIcon, PullRequestIcon, repositoryName } from '../../components/pull-requests';
import AppLayout from '../../layouts/AppLayout';
import { type ThemedToken, highlight, languageOf } from '../../lib/highlight';
import { type Loaded, errorOf, readyOr } from '../../lib/loaded';
import { timeAgo, useNow } from '../../lib/time';

interface PullRequest {
    repository: string;
    number: number;
    title: string;
    url: string;
    author: string | null;
    isDraft: boolean;
    isPersonal: boolean;
    head: string;
    headBranch: string;
    baseBranch: string;
    additions: number;
    deletions: number;
}

interface DiffLine {
    kind: 'context' | 'added' | 'removed';
    old: number | null;
    new: number | null;
    text: string;
}

interface Hunk {
    header: string;
    lines: DiffLine[];
}

interface ChangedFile {
    path: string;
    previousPath: string | null;
    sha: string | null;
    status: string;
    additions: number;
    deletions: number;
    hunks: Hunk[];
}

interface Diff {
    pullRequest: PullRequest;
    files: ChangedFile[];
}

type Side = 'left' | 'right';
type Kind = 'comment' | 'suggestion' | 'question';

interface Thread {
    id: number;
    path: string;
    line: number;
    side: Side;
    start_line: number | null;
    commit: string;
    kind: Kind;
    body: string;
    status: 'draft' | 'sent' | 'answered';
    repository: string;
    resolved_at: string | null;
    replies: Reply[];
    /** Set on the page once the outdated check comes back: its file has changed since it was written. */
    isOutdated?: boolean;
    sent_to: string | null;
    sent_at: string | null;
}

interface Props {
    repository: string;
    number: number;
    diff: Loaded<Diff>;
    threads: Thread[];
    reviewer?: Loaded<Reviewer>;
    outdated?: number[];
    viewedFiles: ViewedFile[];
}

interface ViewedFile {
    id: number;
    path: string;
    sha: string;
}

interface Reply {
    id: number;
    author: 'agent' | 'me';
    body: string;
    sent_at: string | null;
    commit: string | null;
    created_at: string;
}

/** Who the drafts would go to: the agent already on the pull request, or a new one started in its Solo project. */
interface Reviewer {
    project: string | null;
    agent: string | null;
    agentIsRunning: boolean;
    agentTools: { id: number; name: string }[];
}

/** Where a thread sits: a file, a side of the diff, and a line number on that side. */
interface Anchor {
    path: string;
    side: Side;
    line: number;
    /** The first line when it covers several; `line` is then the last. */
    startLine?: number;
}

const kinds: { value: Kind; label: string }[] = [
    { value: 'comment', label: 'Comment' },
    { value: 'suggestion', label: 'Suggestion' },
    { value: 'question', label: 'Question' },
];

const kindStyles: Record<Kind, string> = {
    comment: 'bg-stone-100 text-stone-600',
    suggestion: 'bg-emerald-50 text-emerald-700',
    question: 'bg-violet-50 text-violet-700',
};

export default function Show({
    repository,
    number,
    diff,
    threads: stored,
    reviewer,
    outdated = [],
    viewedFiles,
}: Props) {
    const threads = stored.map((thread) => ({ ...thread, isOutdated: outdated.includes(thread.id) }));
    const waiting = threads.some((thread) => thread.status === 'sent');

    // Agents post their answers while the page is open, so check for them until every sent thread has one...
    const poll = usePoll(5000, { only: ['threads'] }, { autoStart: false });
    useEffect(() => {
        if (waiting) {
            poll.start();
        } else {
            poll.stop();
        }
    }, [waiting]);

    const error = errorOf(diff);
    const loaded = readyOr<Diff | null>(diff, null);
    const [composing, setComposing] = useState<Anchor | null>(null);
    const { pageHeaderRef, compactBarRef, stuck, compactBarHeight } = useStickyPageHeader();
    const sendBarProps = {
        url: `/pull-requests/${repository}/${number}/sent-threads`,
        drafts: threads.filter((thread) => thread.status === 'draft').length,
        followUps: threads.filter(hasUnsentFollowUp).length,
        reviewer,
    };
    const sendBar = loaded && <SendBar {...sendBarProps} />;
    const compactSendBar = loaded && <SendBar {...sendBarProps} compact />;
    const viewed = loaded ? viewedCount(loaded.files, viewedFiles) : 0;

    const anchored = new Set(
        loaded?.files.flatMap((file) =>
            file.hunks.flatMap((hunk) => hunk.lines.flatMap((line) => anchorsOf(file.path, line).map(key))),
        ) ?? [],
    );
    const elsewhere = threads.filter((thread) => !anchored.has(key(thread)));

    return (
        <>
            <Head title={loaded ? `${loaded.pullRequest.title} #${number}` : `#${number}`} />

            <Link
                href="/pull-requests"
                className="inline-flex items-center gap-1 text-xs text-stone-500 hover:text-stone-900"
            >
                <ArrowLeftIcon className="size-3.5" />
                Pull requests
            </Link>

            <div ref={pageHeaderRef}>
                {loaded ? (
                    <Header pull={loaded.pullRequest} />
                ) : (
                    <Heading level={1} className="mt-2 text-[22px] font-bold text-stone-900">
                        {repositoryName(repository)} #{number}
                    </Heading>
                )}

                {error !== null && (
                    <p className="mt-6 rounded-[10px] border border-stone-200 bg-white px-3 py-2.5 text-sm text-[#f53003]">
                        {error}
                    </p>
                )}

                {loaded && <div className="mt-4">{sendBar}</div>}
            </div>

            {loaded && (
                // Takes no room in the page, so sliding in once the header above has scrolled away moves nothing...
                <div className="sticky top-0 z-30 -mx-5 h-0">
                    <div
                        ref={compactBarRef}
                        aria-hidden={!stuck}
                        className={`absolute inset-x-0 top-0 flex h-10 items-center gap-4 border-b border-stone-200 bg-stone-50 px-5 transition ${
                            stuck ? 'translate-y-0 opacity-100' : 'pointer-events-none -translate-y-2 opacity-0'
                        }`}
                    >
                        <div className="flex min-w-0 flex-1 items-baseline gap-2.5">
                            <p className="min-w-0 truncate text-sm font-semibold text-stone-900">
                                {loaded.pullRequest.title}{' '}
                                <span className="font-normal text-stone-500">#{loaded.pullRequest.number}</span>
                            </p>
                            <span className="flex-none text-xs whitespace-nowrap text-stone-500 tabular-nums">
                                <span className="font-semibold text-stone-900">{viewed}</span> of {loaded.files.length}{' '}
                                viewed
                            </span>
                        </div>
                        {stuck && compactSendBar}
                        <ReviewProgress viewed={viewed} total={loaded.files.length} />
                    </div>
                </div>
            )}

            {elsewhere.length > 0 && (
                <section className="mt-6">
                    <h2 className="mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                        Not on a changed line
                    </h2>
                    <div className="flex flex-col gap-2">
                        {elsewhere.map((thread) => (
                            <div key={thread.id} className="rounded-[10px] border border-stone-200 bg-white">
                                <p className="border-b border-stone-200 px-3 py-1.5 font-mono text-xs text-stone-500">
                                    {thread.path}:{thread.line}
                                </p>
                                <ThreadCard thread={thread} />
                            </div>
                        ))}
                    </div>
                </section>
            )}

            {loaded && (
                <div
                    className="mt-6 flex flex-col gap-4"
                    style={{ '--page-header': `${stuck ? compactBarHeight : 0}px` } as CSSProperties}
                >
                    <p className="-mb-1.5 text-xs text-stone-500">
                        {viewedCount(loaded.files, viewedFiles)} of {loaded.files.length}{' '}
                        {loaded.files.length === 1 ? 'file' : 'files'} viewed
                    </p>
                    {loaded.files.map((file) => (
                        <FileDiff
                            key={`${file.path}:${file.sha}`}
                            file={file}
                            viewed={viewedFiles.find((viewed) => viewed.path === file.path) ?? null}
                            viewedUrl={`/pull-requests/${repository}/${number}/viewed-files`}
                            threads={threads.filter((thread) => thread.path === file.path)}
                            composing={composing}
                            onCompose={setComposing}
                            storeUrl={`/pull-requests/${repository}/${number}/threads`}
                            head={loaded.pullRequest.head}
                        />
                    ))}
                </div>
            )}
        </>
    );
}

Show.layout = (page: ReactNode) => <AppLayout wide>{page}</AppLayout>;

function Header({ pull }: { pull: PullRequest }) {
    return (
        <header className="mt-2">
            <div className="flex items-start gap-3">
                <Heading level={1} className="min-w-0 flex-1 text-[22px] font-bold text-stone-900">
                    {pull.title} <span className="font-normal text-stone-500">#{pull.number}</span>
                </Heading>
                <a
                    href={pull.url}
                    target="_blank"
                    rel="noreferrer"
                    className="mt-1 inline-flex h-[26px] flex-none items-center gap-1 rounded-md border border-stone-200 bg-white px-2.5 text-xs whitespace-nowrap text-stone-500 hover:text-stone-900"
                >
                    On GitHub
                    <ArrowTopRightOnSquareIcon className="size-3.5" />
                </a>
            </div>
            <Text size="sm" className="mt-1 flex flex-wrap items-center gap-1 text-xs text-stone-500">
                {pull.isDraft ? <DraftPullRequestIcon /> : <PullRequestIcon />}
                {repositoryName(pull.repository)} · {pull.isPersonal ? 'Personal' : 'Work'}
                {pull.author && ` · ${pull.author}`} ·{' '}
                <code className="font-mono">
                    {pull.headBranch} → {pull.baseBranch}
                </code>{' '}
                · <span className="text-emerald-700">+{pull.additions}</span>{' '}
                <span className="text-[#f53003]">−{pull.deletions}</span>
            </Text>
        </header>
    );
}

function FileDiff({
    file,
    viewed,
    viewedUrl,
    threads,
    composing,
    onCompose,
    storeUrl,
    head,
}: {
    file: ChangedFile;
    viewed: ViewedFile | null;
    viewedUrl: string;
    threads: Thread[];
    composing: Anchor | null;
    onCompose: (anchor: Anchor | null) => void;
    storeUrl: string;
    head: string;
}) {
    const isViewed = viewed !== null && viewed.sha === file.sha;
    const [collapsed, setCollapsed] = useState(isViewed);
    const tokens = useHighlightedLines(file, !collapsed);
    const [drag, setDrag] = useState<{ from: Anchor; to: Anchor } | null>(null);
    const composingHere = composing !== null && composing.path === file.path ? composing : null;
    const selection = drag !== null ? span(drag.from.line, drag.to) : composingHere;
    const selectedText = file.hunks
        .flatMap((hunk) => hunk.lines)
        .filter((line) => selection !== null && isWithin(primaryAnchor(file.path, line), selection))
        .map((line) => line.text)
        .join('\n');

    // Pressing a line's + starts a selection there; dragging onto another line, or shift-pressing its +, stretches it.
    // The form opens once the mouse is let go, so it doesn't push the lines being dragged over out of reach...
    const dragRef = useRef<{ from: Anchor; to: Anchor } | null>(null);
    const press = (anchor: Anchor, extend: boolean, viaKeyboard: boolean) => {
        if (extend && composingHere !== null && composingHere.side === anchor.side) {
            onCompose(span(composingHere.startLine ?? composingHere.line, anchor));
            return;
        }

        if (viaKeyboard) {
            onCompose(anchor);
            return;
        }

        dragRef.current = { from: anchor, to: anchor };
        setDrag(dragRef.current);
        window.addEventListener(
            'mouseup',
            () => {
                const finished = dragRef.current;
                dragRef.current = null;
                setDrag(null);
                if (finished !== null) {
                    onCompose(span(finished.from.line, finished.to));
                }
            },
            { once: true },
        );
    };
    const enter = (anchor: Anchor) => {
        if (dragRef.current !== null && dragRef.current.from.side === anchor.side) {
            dragRef.current = { ...dragRef.current, to: anchor };
            setDrag(dragRef.current);
        }
    };

    const sectionRef = useRef<HTMLElement>(null);

    // Collapsing from the stuck header, partway down a long file, keeps the reader at this file's top rather than
    // wherever the shorter page happens to land...
    const collapse = () => {
        setCollapsed(true);

        const section = sectionRef.current;
        if (section !== null && section.getBoundingClientRect().top < 0) {
            requestAnimationFrame(() => section.scrollIntoView({ block: 'start' }));
        }
    };

    const toggleViewed = () => {
        if (isViewed) {
            router.delete(`/viewed-files/${viewed.id}`, { preserveScroll: true });
            setCollapsed(false);
        } else {
            router.post(viewedUrl, { path: file.path, sha: file.sha }, { preserveScroll: true });
            collapse();
        }
    };

    return (
        <section
            ref={sectionRef}
            className="scroll-mt-[calc(var(--page-header,0px)+8px)] overflow-clip rounded-[10px] border border-stone-200 bg-white"
        >
            <header
                className={`sticky top-(--page-header,0px) z-20 flex items-center gap-2 bg-stone-50 px-3 py-2 text-xs ${collapsed ? '' : 'border-b border-stone-200'}`}
            >
                <button
                    type="button"
                    onClick={() => (collapsed ? setCollapsed(false) : collapse())}
                    aria-expanded={!collapsed}
                    className="flex min-w-0 flex-1 cursor-pointer items-center gap-1.5 text-left"
                >
                    {collapsed ? (
                        <ChevronRightIcon className="size-3.5 flex-none text-stone-500" />
                    ) : (
                        <ChevronDownIcon className="size-3.5 flex-none text-stone-500" />
                    )}
                    <span className="min-w-0 truncate font-mono text-stone-900">
                        {file.previousPath && <span className="text-stone-500">{file.previousPath} → </span>}
                        {file.path}
                    </span>
                </button>
                {collapsed && threads.length > 0 && (
                    <span className="text-stone-500">
                        {threads.length} {threads.length === 1 ? 'thread' : 'threads'}
                    </span>
                )}
                {viewed !== null && !isViewed && <span className="text-amber-700">Changed since viewed</span>}
                <span className="text-stone-500">{file.status}</span>
                <span className="text-emerald-700">+{file.additions}</span>
                <span className="text-[#f53003]">−{file.deletions}</span>
                {file.sha !== null && (
                    <label className="ml-1 flex cursor-pointer items-center gap-1.5 rounded-md border border-stone-200 bg-white px-2 py-0.5 text-stone-500 hover:text-stone-900 has-checked:border-stone-300 has-checked:text-stone-900">
                        <input
                            type="checkbox"
                            checked={isViewed}
                            onChange={toggleViewed}
                            className="accent-stone-900"
                        />
                        Viewed
                    </label>
                )}
            </header>

            {collapsed ? null : file.hunks.length === 0 ? (
                <p className="px-3 py-2.5 text-sm text-stone-500">GitHub doesn't show a diff for this file.</p>
            ) : (
                <table className="w-full table-fixed border-collapse font-mono text-xs leading-5">
                    <colgroup>
                        <col className="w-12" />
                        <col className="w-12" />
                        <col />
                    </colgroup>
                    <tbody>
                        {file.hunks.map((hunk, hunkIndex) => (
                            <Fragment key={hunk.header}>
                                <tr className="bg-sky-50 text-stone-500">
                                    <td colSpan={3} className="truncate px-3 py-1">
                                        {hunk.header}
                                    </td>
                                </tr>
                                {hunk.lines.map((line, index) => {
                                    const anchor = primaryAnchor(file.path, line);
                                    const lineThreads = threads.filter((thread) =>
                                        anchorsOf(file.path, line).some((candidate) => key(candidate) === key(thread)),
                                    );
                                    const isComposing = composing !== null && key(composing) === key(anchor);

                                    return (
                                        <Fragment key={`${hunk.header}-${index}`}>
                                            <DiffRow
                                                line={line}
                                                tokens={tokens?.get(`${hunkIndex}:${index}`)}
                                                isSelected={selection !== null && isWithin(anchor, selection)}
                                                onPress={(extend, viaKeyboard) => press(anchor, extend, viaKeyboard)}
                                                onEnter={() => enter(anchor)}
                                            />
                                            {(lineThreads.length > 0 || isComposing) && (
                                                <tr>
                                                    <td
                                                        colSpan={3}
                                                        className="border-y border-stone-200 bg-stone-50 px-3 py-2 font-sans"
                                                    >
                                                        <div className="flex max-w-[720px] flex-col gap-2">
                                                            {lineThreads.map((thread) => (
                                                                <div
                                                                    key={thread.id}
                                                                    className="rounded-lg border border-stone-200 bg-white"
                                                                >
                                                                    <ThreadCard thread={thread} />
                                                                </div>
                                                            ))}
                                                            {isComposing && (
                                                                <Composer
                                                                    anchor={composingHere ?? anchor}
                                                                    lineText={selectedText}
                                                                    head={head}
                                                                    storeUrl={storeUrl}
                                                                    onDone={() => onCompose(null)}
                                                                />
                                                            )}
                                                        </div>
                                                    </td>
                                                </tr>
                                            )}
                                        </Fragment>
                                    );
                                })}
                            </Fragment>
                        ))}
                    </tbody>
                </table>
            )}
        </section>
    );
}

const rowStyles: Record<DiffLine['kind'], string> = {
    context: '',
    added: 'bg-emerald-50',
    removed: 'bg-red-50',
};

const markers: Record<DiffLine['kind'], string> = { context: ' ', added: '+', removed: '−' };

function DiffRow({
    line,
    tokens,
    isSelected,
    onPress,
    onEnter,
}: {
    line: DiffLine;
    tokens?: ThemedToken[];
    isSelected: boolean;
    onPress: (extend: boolean, viaKeyboard: boolean) => void;
    onEnter: () => void;
}) {
    return (
        <tr
            onMouseEnter={onEnter}
            className={`group/line ${isSelected ? 'bg-amber-100/70 shadow-[inset_3px_0_0_#f59e0b]' : rowStyles[line.kind]}`}
        >
            <td className="relative px-2 text-right text-stone-400 select-none">
                <button
                    type="button"
                    onMouseDown={(event) => {
                        event.preventDefault();
                        onPress(event.shiftKey, false);
                    }}
                    onKeyDown={(event) => {
                        if (event.key === 'Enter' || event.key === ' ') {
                            event.preventDefault();
                            onPress(event.shiftKey, true);
                        }
                    }}
                    title="Add a comment, suggestion or question. Drag, or shift-click another line, to cover several."
                    className="absolute top-0.5 -right-2.5 z-10 grid size-4 cursor-pointer place-items-center rounded bg-[#f53003] text-white opacity-0 group-hover/line:opacity-100 focus-visible:opacity-100"
                >
                    <PlusIcon className="size-3" />
                </button>
                {line.old}
            </td>
            <td className="px-2 text-right text-stone-400 select-none">{line.new}</td>
            <td className="px-3 break-all whitespace-pre-wrap text-stone-900">
                <span className="text-stone-400 select-none">{markers[line.kind]}</span>
                {tokens
                    ? tokens.map((token, index) => (
                          <span key={index} style={{ color: token.color }}>
                              {token.content}
                          </span>
                      ))
                    : line.text}
            </td>
        </tr>
    );
}

function ThreadCard({ thread }: { thread: Thread }) {
    const [editing, setEditing] = useState(false);
    const [expanded, setExpanded] = useState(false);
    const [replying, setReplying] = useState(false);
    const form = useForm({ kind: thread.kind, body: thread.body });

    if (editing) {
        return (
            <form
                className="flex flex-col gap-2 p-2.5"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.patch(`/review-threads/${thread.id}`, {
                        preserveScroll: true,
                        onSuccess: () => setEditing(false),
                    });
                }}
            >
                <KindPicker value={form.data.kind} onChange={(kind) => form.setData('kind', kind)} />
                <BodyField
                    value={form.data.body}
                    onChange={(body) => form.setData('body', body)}
                    error={form.errors.body}
                />
                <div className="flex gap-2">
                    <PrimaryButton disabled={form.processing}>Save</PrimaryButton>
                    <QuietButton
                        onClick={() => {
                            form.reset();
                            setEditing(false);
                        }}
                    >
                        Cancel
                    </QuietButton>
                </div>
            </form>
        );
    }

    return (
        <div className="flex flex-col gap-1.5 p-2.5">
            <div className="flex items-center gap-2 text-xs">
                <span className={`rounded px-1.5 py-px font-medium ${kindStyles[thread.kind]}`}>
                    {kinds.find((kind) => kind.value === thread.kind)?.label}
                </span>
                <ThreadStatus thread={thread} />
                {thread.start_line !== null && (
                    <span className="font-mono text-stone-500">
                        Lines {thread.start_line}–{thread.line}
                    </span>
                )}
                <span className="flex-1" />
                {thread.isOutdated && (
                    <span
                        title="Its file has changed since you wrote this, so the line may have moved"
                        className="rounded bg-amber-50 px-1.5 py-px font-medium text-amber-700"
                    >
                        Outdated
                    </span>
                )}
                {thread.status === 'draft' && (
                    <button
                        type="button"
                        onClick={() => setEditing(true)}
                        className="cursor-pointer text-stone-500 hover:text-stone-900"
                    >
                        Edit
                    </button>
                )}
                {thread.status !== 'draft' && (
                    <button
                        type="button"
                        onClick={() =>
                            thread.resolved_at === null
                                ? router.post(`/review-threads/${thread.id}/resolution`, {}, { preserveScroll: true })
                                : router.delete(`/review-threads/${thread.id}/resolution`, { preserveScroll: true })
                        }
                        className="cursor-pointer text-stone-500 hover:text-stone-900"
                    >
                        {thread.resolved_at === null ? 'Resolve' : 'Reopen'}
                    </button>
                )}
                <button
                    type="button"
                    onClick={() => router.delete(`/review-threads/${thread.id}`, { preserveScroll: true })}
                    className="cursor-pointer text-stone-500 hover:text-[#f53003]"
                >
                    Delete
                </button>
            </div>
            {thread.resolved_at !== null && !expanded ? (
                <button
                    type="button"
                    onClick={() => setExpanded(true)}
                    className="cursor-pointer truncate text-left text-sm text-stone-500 hover:text-stone-900"
                >
                    {thread.body.split('\n')[0]}
                    {thread.replies.length > 0 &&
                        ` · ${thread.replies.length} ${thread.replies.length === 1 ? 'reply' : 'replies'}`}
                </button>
            ) : (
                <>
                    <p className="text-sm whitespace-pre-wrap text-stone-900">{thread.body}</p>
                    {thread.replies.map((reply) => (
                        <ReplyCard key={reply.id} reply={reply} thread={thread} />
                    ))}
                    {thread.status === 'sent' && (
                        <p className="text-xs text-stone-500">Waiting for {thread.sent_to} to answer…</p>
                    )}
                    {thread.status !== 'draft' &&
                        (replying ? (
                            <FollowUpForm thread={thread} onDone={() => setReplying(false)} />
                        ) : (
                            <button
                                type="button"
                                onClick={() => setReplying(true)}
                                className="self-start cursor-pointer text-xs text-stone-500 hover:text-stone-900"
                            >
                                Reply
                            </button>
                        ))}
                </>
            )}
        </div>
    );
}

function ReplyCard({ reply, thread }: { reply: Reply; thread: Thread }) {
    const now = useNow();

    return (
        <div className={`mt-1 border-l-2 pl-2.5 ${reply.author === 'me' ? 'border-stone-300' : 'border-violet-200'}`}>
            <p className="flex items-center gap-1.5 text-xs text-stone-500">
                {reply.author === 'me' ? (
                    <>
                        <span className="text-stone-900">You</span>
                        {reply.sent_at === null ? (
                            <>
                                · Not sent yet ·
                                <button
                                    type="button"
                                    onClick={() => router.delete(`/follow-ups/${reply.id}`, { preserveScroll: true })}
                                    className="cursor-pointer hover:text-[#f53003]"
                                >
                                    Delete
                                </button>
                            </>
                        ) : (
                            <>
                                replied · <time dateTime={reply.created_at}>{timeAgo(reply.created_at, now)}</time>
                            </>
                        )}
                    </>
                ) : (
                    <>
                        <span className="font-mono text-stone-900">{thread.sent_to ?? 'Agent'}</span>
                        answered · <time dateTime={reply.created_at}>{timeAgo(reply.created_at, now)}</time>
                    </>
                )}
                {reply.commit && (
                    <>
                        {' · '}
                        <a
                            href={`https://github.com/${thread.repository}/commit/${reply.commit}`}
                            target="_blank"
                            rel="noreferrer"
                            className="font-mono text-stone-900 underline decoration-stone-300 hover:decoration-stone-900"
                        >
                            {reply.commit.slice(0, 7)}
                        </a>
                    </>
                )}
            </p>
            <p className="mt-0.5 text-sm whitespace-pre-wrap text-stone-900">{reply.body}</p>
        </div>
    );
}

function Composer({
    anchor,
    lineText,
    head,
    storeUrl,
    onDone,
}: {
    anchor: Anchor;
    lineText: string;
    head: string;
    storeUrl: string;
    onDone: () => void;
}) {
    const form = useForm({ commit: head, kind: 'comment' as Kind, body: '' });

    const pickKind = (kind: Kind) => {
        form.setData((data) => ({
            ...data,
            kind,
            body: kind === 'suggestion' && data.body === '' ? `\`\`\`suggestion\n${lineText}\n\`\`\`` : data.body,
        }));
    };

    return (
        <form
            className="flex flex-col gap-2 rounded-lg border border-stone-200 bg-white p-2.5"
            onSubmit={(event) => {
                event.preventDefault();
                // The selection can still change while the form is open, so it's read as the form is sent...
                form.transform((data) => ({
                    ...data,
                    path: anchor.path,
                    side: anchor.side,
                    line: anchor.line,
                    start_line: anchor.startLine ?? null,
                }));
                form.post(storeUrl, { preserveScroll: true, onSuccess: onDone });
            }}
        >
            <KindPicker value={form.data.kind} onChange={pickKind} />
            <BodyField
                value={form.data.body}
                onChange={(body) => form.setData('body', body)}
                error={form.errors.body}
                placeholder={
                    form.data.kind === 'question'
                        ? 'What do you want to know about this line?'
                        : form.data.kind === 'suggestion'
                          ? 'What should it be instead?'
                          : 'Say something about this line'
                }
            />
            <div className="flex gap-2">
                <PrimaryButton disabled={form.processing}>Save draft</PrimaryButton>
                <QuietButton onClick={onDone}>Cancel</QuietButton>
            </div>
        </form>
    );
}

function KindPicker({ value, onChange }: { value: Kind; onChange: (kind: Kind) => void }) {
    return (
        <div role="radiogroup" className="flex gap-1">
            {kinds.map((kind) => (
                <button
                    key={kind.value}
                    type="button"
                    role="radio"
                    aria-checked={value === kind.value}
                    onClick={() => onChange(kind.value)}
                    className={`cursor-pointer rounded-md px-2 py-0.5 text-xs ${
                        value === kind.value
                            ? kindStyles[kind.value] + ' font-medium'
                            : 'text-stone-500 hover:bg-stone-100'
                    }`}
                >
                    {kind.label}
                </button>
            ))}
        </div>
    );
}

function BodyField({
    value,
    onChange,
    error,
    placeholder,
}: {
    value: string;
    onChange: (value: string) => void;
    error?: string;
    placeholder?: string;
}) {
    return (
        <div>
            <textarea
                autoFocus
                rows={3}
                value={value}
                placeholder={placeholder}
                onChange={(event) => onChange(event.target.value)}
                onKeyDown={(event) => {
                    if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                        event.currentTarget.form?.requestSubmit();
                    }
                }}
                className="w-full resize-y rounded-md border border-stone-200 px-2.5 py-1.5 text-sm text-stone-900 focus:outline-2 focus:-outline-offset-1 focus:outline-[#f53003]"
            />
            {error && <p className="mt-1 text-xs text-[#f53003]">{error}</p>}
        </div>
    );
}

function PrimaryButton({ disabled, children }: { disabled?: boolean; children: ReactNode }) {
    return (
        <button
            type="submit"
            disabled={disabled}
            className="inline-flex h-[26px] cursor-pointer items-center rounded-md bg-stone-900 px-2.5 text-xs text-white hover:bg-stone-700 disabled:opacity-50"
        >
            {children}
        </button>
    );
}

function QuietButton({ onClick, children }: { onClick: () => void; children: ReactNode }) {
    return (
        <button
            type="button"
            onClick={onClick}
            className="inline-flex h-[26px] cursor-pointer items-center rounded-md border border-stone-200 px-2.5 text-xs text-stone-500 hover:text-stone-900"
        >
            {children}
        </button>
    );
}

/** The anchors a line answers to: its old line number for what it removed, its new one for the rest. */
function anchorsOf(path: string, line: DiffLine): Anchor[] {
    return [
        ...(line.old !== null && line.kind === 'removed' ? [{ path, side: 'left' as const, line: line.old }] : []),
        ...(line.new !== null ? [{ path, side: 'right' as const, line: line.new }] : []),
    ];
}

function primaryAnchor(path: string, line: DiffLine): Anchor {
    return anchorsOf(path, line)[0];
}

function key({ path, side, line }: Anchor): string {
    return `${path}:${side}:${line}`;
}

function ThreadStatus({ thread }: { thread: Thread }) {
    const now = useNow();

    if (thread.status === 'draft' || thread.sent_at === null) {
        return <span className="text-stone-500">Draft</span>;
    }

    if (thread.resolved_at !== null) {
        return <span className="font-medium text-emerald-700">Resolved</span>;
    }

    if (thread.status === 'answered') {
        return <span className="text-stone-500">Answered</span>;
    }

    return (
        <span className="text-stone-500">
            Sent to <span className="font-mono">{thread.sent_to}</span> ·{' '}
            <time dateTime={thread.sent_at}>{timeAgo(thread.sent_at, now)}</time>
        </span>
    );
}

/** Sends every draft as one message: to the agent already on the pull request, or to a new one the user picks. */
function SendBar({
    url,
    drafts,
    followUps,
    reviewer,
    compact = false,
}: {
    url: string;
    drafts: number;
    followUps: number;
    reviewer?: Loaded<Reviewer>;
    /** One line for the bar across the top once the page has scrolled, rather than a card. */
    compact?: boolean;
}) {
    const form = useForm<{ agent_tool_id: number | null }>({ agent_tool_id: null });
    const error =
        (form.errors as Record<string, string | undefined>).threads ??
        (form.errors as Record<string, string | undefined>).project ??
        form.errors.agent_tool_id;

    const send = (agentToolId: number | null) => {
        form.transform(() => ({ agent_tool_id: agentToolId }));
        form.post(url, { preserveScroll: true });
    };

    const button = drafts + followUps > 0 && reviewer && (
        <SendButton reviewer={reviewer} processing={form.processing} onSend={send} />
    );

    if (compact) {
        return (
            <div className="flex flex-none items-center gap-2.5 text-xs whitespace-nowrap">
                <span className="text-stone-900">{toSend(drafts, followUps)}</span>
                <span className="text-stone-300">·</span>
                <span className="text-stone-500">
                    <Deferred data="reviewer" fallback={<>Looking for its agent…</>}>
                        <ReviewerSummary reviewer={reviewer} compact />
                    </Deferred>
                </span>
                {error && <span className="text-[#f53003]">{error}</span>}
                {button}
            </div>
        );
    }

    return (
        <div className="flex flex-wrap items-center gap-2.5 rounded-[10px] border border-stone-200 bg-white px-3 py-2 text-xs">
            <span className="text-stone-900">{toSend(drafts, followUps)}</span>
            <span className="min-w-0 flex-1 text-stone-500">
                <Deferred data="reviewer" fallback={<>Looking for its agent in Solo…</>}>
                    <ReviewerSummary reviewer={reviewer} />
                </Deferred>
            </span>
            {error && <span className="text-[#f53003]">{error}</span>}
            {button}
        </div>
    );
}

function ReviewerSummary({ reviewer, compact = false }: { reviewer?: Loaded<Reviewer>; compact?: boolean }) {
    if (reviewer === undefined) {
        return null;
    }

    const error = errorOf(reviewer);
    if (error !== null) {
        return <span className="text-[#f53003]">{error}</span>;
    }

    const { project, agent, agentIsRunning } = reviewer as Reviewer;
    const name = agent !== null && <span className="font-mono text-stone-900">{agent}</span>;

    if (compact) {
        if (project === null) {
            return <>No Solo project for this repo</>;
        }

        if (agent === null) {
            return <>No agent running · sending starts one</>;
        }

        return agentIsRunning ? <>Goes to {name}</> : <>{name} stopped · sending starts it again</>;
    }

    if (project === null) {
        return <>No Solo project has this repo as its folder.</>;
    }

    if (agent !== null && !agentIsRunning) {
        return (
            <>
                {name} is stopped in {project}. Sending starts it again.
            </>
        );
    }

    return agent !== null ? (
        <>
            Drafts go to {name} in {project}.
        </>
    ) : (
        <>No agent is working on it in {project}. Sending starts one.</>
    );
}

/** How far through the review the user is, as a line along the bottom edge of the bar, in the app icon's colours. */
function ReviewProgress({ viewed, total }: { viewed: number; total: number }) {
    return (
        <div
            role="progressbar"
            aria-valuenow={viewed}
            aria-valuemin={0}
            aria-valuemax={total}
            aria-label={`${viewed} of ${total} files viewed`}
            className="absolute inset-x-0 -bottom-px h-0.5 bg-stone-200"
        >
            <div
                className="h-full rounded-r-xs bg-linear-to-r from-[#FF7DB4] to-[#654EA3] transition-[width]"
                style={{ width: `${total === 0 ? 0 : (viewed / total) * 100}%` }}
            />
        </div>
    );
}

function SendButton({
    reviewer,
    processing,
    onSend,
}: {
    reviewer: Loaded<Reviewer>;
    processing: boolean;
    onSend: (agentToolId: number | null) => void;
}) {
    const ready = readyOr<Reviewer | null>(reviewer, null);
    if (ready === null || ready.project === null) {
        return null;
    }

    const buttonClass =
        'inline-flex h-[26px] cursor-pointer items-center gap-1 rounded-md bg-stone-900 px-2.5 text-xs whitespace-nowrap text-white hover:bg-stone-700 disabled:opacity-50';

    if (ready.agent !== null) {
        return (
            <button type="button" disabled={processing} onClick={() => onSend(null)} className={buttonClass}>
                {ready.agentIsRunning ? 'Send to agent' : 'Start agent and send'}
            </button>
        );
    }

    return (
        <Dropdown align="end">
            <Dropdown.Trigger>
                <button type="button" disabled={processing} className={`${buttonClass} pr-1.5`}>
                    Start agent and send
                    <ChevronDownIcon className="size-3.5" />
                </button>
            </Dropdown.Trigger>
            <Dropdown.Menu>
                {ready.agentTools.map((tool) => (
                    <Dropdown.Item key={tool.id} onClick={() => onSend(tool.id)}>
                        {tool.name}
                    </Dropdown.Item>
                ))}
            </Dropdown.Menu>
        </Dropdown>
    );
}

function viewedCount(files: ChangedFile[], viewedFiles: ViewedFile[]): number {
    return files.filter((file) => viewedFiles.some((viewed) => viewed.path === file.path && viewed.sha === file.sha))
        .length;
}

/**
 * Each line's highlighted tokens, keyed by hunk and line, once its file is open and its language has loaded. The old
 * and new sides are each highlighted as one stretch of code, and unchanged lines take the new side's tokens.
 */
function useHighlightedLines(file: ChangedFile, enabled: boolean): Map<string, ThemedToken[]> | null {
    const [tokens, setTokens] = useState<Map<string, ThemedToken[]> | null>(null);
    const language = languageOf(file.path);

    useEffect(() => {
        if (!enabled || language === null || tokens !== null) {
            return;
        }

        let cancelled = false;
        const sides = (['old', 'new'] as const).map((side) =>
            file.hunks.flatMap((hunk, hunkIndex) =>
                hunk.lines
                    .map((line, index) => ({ line, key: `${hunkIndex}:${index}` }))
                    .filter(({ line }) => (side === 'old' ? line.kind !== 'added' : line.kind !== 'removed')),
            ),
        );

        Promise.all(
            sides.map((lines) =>
                highlight(
                    lines.map(({ line }) => line.text),
                    language,
                ),
            ),
        )
            .then(([oldTokens, newTokens]) => {
                if (cancelled) {
                    return;
                }

                const byLine = new Map<string, ThemedToken[]>();
                sides[0].forEach(({ key }, index) => byLine.set(key, oldTokens[index]));
                sides[1].forEach(({ key }, index) => byLine.set(key, newTokens[index]));
                setTokens(byLine);
            })
            .catch(() => {
                // An unhighlighted diff is still a diff...
            });

        return () => {
            cancelled = true;
        };
    }, [enabled, language, file, tokens]);

    return tokens;
}

function hasUnsentFollowUp(thread: Thread): boolean {
    return thread.replies.some((reply) => reply.author === 'me' && reply.sent_at === null);
}

/** What's waiting to go to the agent, such as "2 drafts · 1 follow-up". */
function toSend(drafts: number, followUps: number): string {
    const parts = [
        drafts > 0 && `${drafts} ${drafts === 1 ? 'draft' : 'drafts'}`,
        followUps > 0 && `${followUps} ${followUps === 1 ? 'follow-up' : 'follow-ups'}`,
    ].filter(Boolean);

    return parts.length > 0 ? parts.join(' · ') : 'Nothing to send';
}

function FollowUpForm({ thread, onDone }: { thread: Thread; onDone: () => void }) {
    const form = useForm({ body: '' });

    return (
        <form
            className="mt-1 flex flex-col gap-2"
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/review-threads/${thread.id}/follow-ups`, { preserveScroll: true, onSuccess: onDone });
            }}
        >
            <BodyField
                value={form.data.body}
                onChange={(body) => form.setData('body', body)}
                error={form.errors.body}
                placeholder="Ask a follow-up, or push back on the answer"
            />
            <div className="flex gap-2">
                <PrimaryButton disabled={form.processing}>Save reply</PrimaryButton>
                <QuietButton onClick={onDone}>Cancel</QuietButton>
            </div>
        </form>
    );
}

/** A selection from one line to another on the same side, whichever way it was dragged. */
function span(from: number, to: Anchor): Anchor {
    const [start, end] = from < to.line ? [from, to.line] : [to.line, from];

    return start === end ? { path: to.path, side: to.side, line: end } : { ...to, line: end, startLine: start };
}

function isWithin(anchor: Anchor, selection: Anchor): boolean {
    return (
        anchor.path === selection.path &&
        anchor.side === selection.side &&
        anchor.line >= (selection.startLine ?? selection.line) &&
        anchor.line <= selection.line
    );
}

/**
 * Whether the page's header has scrolled out of view, so a compact copy shows at the top instead, and that copy's
 * height, so each file's header can stick just below it.
 */
function useStickyPageHeader() {
    const pageHeaderRef = useRef<HTMLDivElement>(null);
    const compactBarRef = useRef<HTMLDivElement>(null);
    const [stuck, setStuck] = useState(false);
    const [compactBarHeight, setCompactBarHeight] = useState(0);

    useEffect(() => {
        const header = pageHeaderRef.current;
        if (header === null) {
            return;
        }

        const intersection = new IntersectionObserver(([entry]) => setStuck(!entry.isIntersecting));
        intersection.observe(header);

        return () => intersection.disconnect();
    }, []);

    useEffect(() => {
        const bar = compactBarRef.current;
        if (bar === null) {
            return;
        }

        const resize = new ResizeObserver(() => setCompactBarHeight(bar.offsetHeight));
        resize.observe(bar);

        return () => resize.disconnect();
    }, []);

    return { pageHeaderRef, compactBarRef, stuck, compactBarHeight };
}
