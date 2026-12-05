import { Form, Link, router } from '@inertiajs/react';
import { Fragment, useEffect, useRef, useState, type ReactNode } from 'react';

import ClientHeader, { WorkCounts } from '@/components/ClientHeader';
import {
    ArrowPathMicroIcon,
    CheckCircleMicroIcon,
    CheckMicroIcon,
    ChevronDownMicroIcon,
    ClockMicroIcon,
    CloudMicroIcon,
    Cog6ToothIcon,
    Cog6ToothMicroIcon,
    EllipsisHorizontalIcon,
    GitPullRequestDraftIcon,
    GitPullRequestIcon,
    LinkMicroIcon,
    LucideArrowLeftRightIcon,
    LucideCopyIcon,
    LucideExternalLinkIcon,
    LucideLinkIcon,
    LucideRefreshCwIcon,
    LucideSquareTerminalIcon,
    LucideTrash2Icon,
    MagnifyingGlassMicroIcon,
    PlusMicroIcon,
} from '@/components/icons';
import Popover from '@/components/Popover';
import PullRequestIcon from '@/components/PullRequestIcon';
import AppLayout from '@/layouts/AppLayout';
import { routes } from '@/lib/routes';
import { useShortcut } from '@/lib/shortcuts';
import type { Client, Filters, PullRequestRow, Repo, SyncLine, TaskRow, TaskStage, WorkList } from '@/types';

interface Props {
    client: Client;
    repos: Repo[];
    work: WorkList;
    filters: Filters;
    filter_labels: string[];
    is_new: boolean;
    sync: SyncLine;
    example_key: string;
    added: string | null;
}

const STATUSES: [string, string][] = [
    ['attention', 'No task yet'],
    ['in_review', 'In review'],
    ['in_progress', 'In progress'],
    ['to_do', 'To do'],
];

type OpenPanel =
    | { kind: 'task-menu'; task: TaskRow; anchor: HTMLElement }
    | { kind: 'attention-menu'; pullRequest: PullRequestRow; anchor: HTMLElement }
    | { kind: 'link-pr'; task: TaskRow; anchor: HTMLElement }
    | { kind: 'link-task'; pullRequest: PullRequestRow; anchor: HTMLElement };

export default function Show({ client, repos, work, filters, filter_labels, is_new, sync, example_key, added }: Props) {
    /** Which group the Add task box is open in. */
    const [addingTo, setAddingTo] = useState<TaskStage | null>(null);
    const [panel, setPanel] = useState<OpenPanel | null>(null);
    const closePanel = () => setPanel(null);

    // While a sync runs in the background, keep picking up what it has done so far...
    useEffect(() => {
        if (!sync.is_syncing) return;
        const timer = setInterval(() => router.reload(), 4000);
        return () => clearInterval(timer);
    }, [sync.is_syncing]);

    useShortcut(['Meta+,'], () => router.visit(routes.clients.edit(client.id)));

    const filter = (changes: Partial<Record<keyof Filters, string | undefined>>) =>
        router.get(
            routes.clients.show(client.id),
            { ...filters, ...changes },
            { preserveState: true, preserveScroll: true },
        );

    const hasUnseen = work.groups.some((group) =>
        group.tasks.some(
            (task) => task.change_note !== null || task.pull_requests.some((pullRequest) => pullRequest.is_changed),
        ),
    );

    const groups = work.groups.filter((group) => group.tasks.length > 0 || group.stage === addingTo);
    const addTaskBox = (stage: TaskStage) =>
        addingTo === stage && <AddTaskBox client={client} exampleKey={example_key} onClose={() => setAddingTo(null)} />;

    return (
        <AppLayout title={`${client.name} · ynava`}>
            <ClientHeader
                client={client}
                meta={
                    is_new ? (
                        (added ?? 'No tasks yet')
                    ) : (
                        <WorkCounts
                            tasks={work.task_count}
                            openPullRequests={work.open_pull_request_count}
                            attention={work.attention_count}
                        />
                    )
                }
                actions={
                    <>
                        <Link
                            className="quiet md icon"
                            href={routes.clients.edit(client.id)}
                            title="Client settings (⌘,)"
                            aria-label="Client settings"
                        >
                            <Cog6ToothIcon />
                        </Link>
                        <button
                            className="primary md"
                            type="button"
                            onClick={() =>
                                is_new
                                    ? document.querySelector<HTMLInputElement>('#setup input[name="ticket"]')?.focus()
                                    : setAddingTo('to_do')
                            }
                        >
                            <PlusMicroIcon />
                            Add task
                        </button>
                    </>
                }
            />

            {is_new ? (
                <SetupCard client={client} repos={repos} />
            ) : (
                <>
                    <div id="toolbar">
                        <FilterSelect
                            label="Assignee"
                            value={filters.assignee}
                            onChange={(value) => filter({ assignee: value })}
                        >
                            <option value="">Anyone</option>
                            {work.assignees.map((assignee) => (
                                <option key={assignee} value={assignee}>
                                    {assignee}
                                </option>
                            ))}
                        </FilterSelect>
                        <FilterSelect
                            label="Status"
                            value={filters.status}
                            onChange={(value) => filter({ status: value })}
                        >
                            <option value="">All</option>
                            {STATUSES.map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </FilterSelect>
                        <FilterSelect
                            label="Repo"
                            value={filters.repo === null ? null : String(filters.repo)}
                            onChange={(value) => filter({ repo: value })}
                        >
                            <option value="">All</option>
                            {repos.map((repo) => (
                                <option key={repo.id} value={repo.id}>
                                    {repo.name}
                                </option>
                            ))}
                        </FilterSelect>
                        {hasUnseen && (
                            <button
                                className="mark-seen"
                                type="button"
                                onClick={() =>
                                    router.post(
                                        routes.clients.seen(client.id),
                                        {},
                                        { preserveScroll: true, preserveState: true },
                                    )
                                }
                            >
                                <CheckMicroIcon />
                                Mark all seen
                            </button>
                        )}
                        <SyncStatus client={client} sync={sync} />
                    </div>

                    {work.is_empty && addingTo === null ? (
                        <div className="list filtered-empty">
                            No tasks or PRs match{' '}
                            {filter_labels.map((label, index) => (
                                <Fragment key={label}>
                                    {index > 0 && ' · '}
                                    <b>{label}</b>
                                </Fragment>
                            ))}
                            .
                            <button
                                className="quiet"
                                type="button"
                                onClick={() => filter({ assignee: undefined, status: undefined, repo: undefined })}
                            >
                                Clear filters
                            </button>
                        </div>
                    ) : (
                        <ul className="list" id="work">
                            {work.attention.length > 0 && (
                                <li>
                                    <div className="group">
                                        <LucideLinkIcon />
                                        No task yet <span className="count">{work.attention.length}</span>
                                    </div>
                                    {work.attention.map((pullRequest) => (
                                        <div
                                            key={pullRequest.id}
                                            className={`attn-row${panel && 'pullRequest' in panel && panel.pullRequest.id === pullRequest.id ? ' is-open' : ''}`}
                                        >
                                            <PullRequestIcon state={pullRequest.state} />
                                            <PullRequestNumber pullRequest={pullRequest} />
                                            <span className="pr-title">{pullRequest.title}</span>
                                            <SignalText pullRequest={pullRequest} />
                                            <div className="row-actions">
                                                {work.tasks.length > 0 && (
                                                    <button
                                                        className="quiet"
                                                        type="button"
                                                        onClick={(event) =>
                                                            setPanel({
                                                                kind: 'link-task',
                                                                pullRequest,
                                                                anchor: event.currentTarget,
                                                            })
                                                        }
                                                    >
                                                        Link task
                                                    </button>
                                                )}
                                                <MoreButton
                                                    onOpen={(anchor) =>
                                                        setPanel({ kind: 'attention-menu', pullRequest, anchor })
                                                    }
                                                />
                                            </div>
                                            <AuthorAvatar author={pullRequest.author} />
                                        </div>
                                    ))}
                                </li>
                            )}

                            {groups.map((group) => (
                                <li key={group.stage}>
                                    <div className="group">
                                        <span className={`st ${group.stage}`}></span>
                                        {group.label} <span className="count">{group.tasks.length}</span>
                                        <button
                                            className={`group-add${addingTo === group.stage ? ' on' : ''}`}
                                            type="button"
                                            aria-label={`Add task to ${group.label}`}
                                            onClick={() => setAddingTo(group.stage)}
                                        >
                                            <PlusMicroIcon />
                                        </button>
                                    </div>
                                    {addTaskBox(group.stage)}
                                    {group.tasks.map((task) => (
                                        <Task
                                            key={task.id}
                                            task={task}
                                            isMenuOpen={panel !== null && 'task' in panel && panel.task.id === task.id}
                                            onMenu={(anchor) => setPanel({ kind: 'task-menu', task, anchor })}
                                            onLinkPullRequest={(anchor) => setPanel({ kind: 'link-pr', task, anchor })}
                                            canLinkPullRequest={work.open_pull_requests.length > 0}
                                        />
                                    ))}
                                </li>
                            ))}
                        </ul>
                    )}

                    <p id="repos-note">
                        <span>
                            {repos.length > 0 ? (
                                <>
                                    Watching{' '}
                                    {repos.map((repo, index) => (
                                        <Fragment key={repo.id}>
                                            {index > 0 && (index === repos.length - 1 ? ' and ' : ', ')}
                                            <b>{repo.name}</b>
                                        </Fragment>
                                    ))}
                                    . PRs link to a task when their branch or title has its key, like {example_key}.
                                </>
                            ) : (
                                'No repos yet, so no pull requests come in.'
                            )}
                        </span>
                        <Link href={routes.clients.edit(client.id)}>Manage repos</Link>
                    </p>
                </>
            )}

            {panel?.kind === 'task-menu' && (
                <TaskMenu
                    task={panel.task}
                    repos={repos}
                    anchor={panel.anchor}
                    onClose={closePanel}
                    onLinkPullRequest={() => setPanel({ kind: 'link-pr', task: panel.task, anchor: panel.anchor })}
                    onMovePullRequest={(pullRequest) =>
                        setPanel({ kind: 'link-task', pullRequest, anchor: panel.anchor })
                    }
                />
            )}
            {panel?.kind === 'attention-menu' && (
                <AttentionMenu
                    pullRequest={panel.pullRequest}
                    anchor={panel.anchor}
                    onClose={closePanel}
                    onLinkTask={() =>
                        setPanel({ kind: 'link-task', pullRequest: panel.pullRequest, anchor: panel.anchor })
                    }
                />
            )}
            {panel?.kind === 'link-pr' && (
                <LinkPullRequestPicker
                    task={panel.task}
                    pullRequests={work.open_pull_requests}
                    repoCount={repos.length}
                    anchor={panel.anchor}
                    onClose={closePanel}
                />
            )}
            {panel?.kind === 'link-task' && (
                <LinkTaskPicker
                    pullRequest={panel.pullRequest}
                    tasks={work.tasks}
                    anchor={panel.anchor}
                    onClose={closePanel}
                />
            )}
        </AppLayout>
    );
}

function Task({
    task,
    isMenuOpen,
    onMenu,
    onLinkPullRequest,
    canLinkPullRequest,
}: {
    task: TaskRow;
    isMenuOpen: boolean;
    onMenu: (anchor: HTMLElement) => void;
    onLinkPullRequest: (anchor: HTMLElement) => void;
    canLinkPullRequest: boolean;
}) {
    const isChanged = task.change_note !== null;
    const source = task.source === 'jira' ? 'Jira' : 'Trello';
    const seen = useSeenOnRest(task, isChanged || task.pull_requests.some((pullRequest) => pullRequest.is_changed));

    return (
        <div className="task-block" onMouseEnter={seen.start} onMouseLeave={seen.cancel}>
            <div className={`task${isChanged ? ' changed' : ''}${isMenuOpen ? ' is-open' : ''}`}>
                {task.url ? (
                    <a className="key" href={task.url}>
                        {task.label}
                    </a>
                ) : (
                    <span className="key">{task.label}</span>
                )}
                <span className="title">{task.title}</span>
                {isChanged && (
                    <span className="note-new">
                        {task.change_note} · {task.changed_ago}
                    </span>
                )}
                {task.as_of && (
                    <span
                        className="stale"
                        title={`${source} couldn't be reached. This is ${task.as_of.toLowerCase()}.`}
                    >
                        <ClockMicroIcon />
                        {task.as_of}
                    </span>
                )}
                <div className="row-actions">
                    <MoreButton onOpen={onMenu} />
                </div>
                <Avatar task={task} />
            </div>
            {task.pull_requests.length > 0 ? (
                <ul className={`prs${isChanged ? ' changed' : ''}`}>
                    {task.pull_requests.map((pullRequest) => (
                        <li
                            key={pullRequest.id}
                            className={`pr${pullRequest.is_changed && !isChanged ? ' changed' : ''}`}
                        >
                            <PullRequestIcon state={pullRequest.state} />
                            <PullRequestNumber pullRequest={pullRequest} />
                            <span className="pr-title">{pullRequest.title}</span>
                            <SignalText pullRequest={pullRequest} />
                        </li>
                    ))}
                </ul>
            ) : (
                <div className="empty-pr">
                    No PR yet
                    {canLinkPullRequest && (
                        <button
                            className="quiet"
                            type="button"
                            onClick={(event) => onLinkPullRequest(event.currentTarget)}
                        >
                            Link PR
                        </button>
                    )}
                </div>
            )}
        </div>
    );
}

/** How long the pointer rests on a changed task before it counts as seen: long enough that moving
 * down the list doesn't clear everything it passes over. */
const SEEN_AFTER_MS = 1000;

/** Marks a changed task (and its PRs) as seen once the pointer has rested on it for a moment. */
function useSeenOnRest(task: TaskRow, isUnseen: boolean) {
    const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

    const cancel = () => {
        if (timer.current) clearTimeout(timer.current);
        timer.current = null;
    };
    const start = () => {
        if (!isUnseen || timer.current) return;
        timer.current = setTimeout(() => {
            timer.current = null;
            router.post(routes.tasks.seen(task.id), {}, { preserveScroll: true, preserveState: true });
        }, SEEN_AFTER_MS);
    };

    useEffect(() => cancel, []);

    return { start, cancel };
}

/** Where the ticket box opens: inside the group the new task lands in, previewing the ticket as it's typed. */
function AddTaskBox({ client, exampleKey, onClose }: { client: Client; exampleKey: string; onClose: () => void }) {
    const [ticket, setTicket] = useState('');
    const [preview, setPreview] = useState<Preview | null>(null);
    const [isLooking, setIsLooking] = useState(false);
    const input = useRef<HTMLInputElement>(null);

    useEffect(() => input.current?.focus(), []);

    // Look the ticket up once typing pauses, dropping answers to what's since been changed...
    useEffect(() => {
        const typed = ticket.trim();
        if (typed.length < 3) {
            setPreview(null);
            return;
        }

        const controller = new AbortController();
        const timer = setTimeout(async () => {
            setIsLooking(true);
            try {
                const response = await fetch(
                    `${routes.clients.taskPreview(client.id)}?ticket=${encodeURIComponent(typed)}`,
                    { headers: { Accept: 'application/json' }, signal: controller.signal },
                );
                if (response.ok) setPreview((await response.json()) as Preview);
            } catch {
                // A newer lookup replaced this one.
            } finally {
                if (!controller.signal.aborted) setIsLooking(false);
            }
        }, 400);

        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [ticket, client.id]);

    const found = preview?.state === 'found' ? preview.ticket : null;

    return (
        <div id="add-task-box">
            <Form
                className="add"
                action={routes.clients.tasks(client.id)}
                method="post"
                errorBag="task"
                options={{ preserveScroll: true }}
                onSuccess={onClose}
            >
                {({ errors, processing }) => (
                    <>
                        <input
                            ref={input}
                            className="grow"
                            name="ticket"
                            value={ticket}
                            onChange={(event) => setTicket(event.target.value)}
                            onKeyDown={(event) => event.key === 'Escape' && onClose()}
                            placeholder={`Jira key or Trello card link, e.g. ${exampleKey.split('-')[0]}-221`}
                            aria-label="Jira key or Trello card link"
                            autoComplete="off"
                            required
                        />
                        <button className="primary" type="submit" disabled={processing}>
                            Add task
                        </button>
                        <button className="quiet md" type="button" onClick={onClose}>
                            Cancel
                        </button>
                        {errors.ticket && <p className="field-error">{errors.ticket}</p>}
                    </>
                )}
            </Form>

            {found ? (
                <>
                    <div className="task-preview" id="add-task-preview">
                        <div className="preview-head">
                            <span className={`st ${found.stage}`}></span>
                            <span className="key">{found.label}</span>
                            <span className="title">{found.title}</span>
                            {found.status && (
                                <span className="badge">
                                    {found.status} in {found.source === 'jira' ? 'Jira' : 'Trello'}
                                </span>
                            )}
                            <span className="found">
                                <CheckCircleMicroIcon />
                                Found
                            </span>
                        </div>
                        {preview!.will_link.length > 0 && (
                            <>
                                <div className="will-link">
                                    <LinkMicroIcon />
                                    {preview!.will_link.length} open PR{preview!.will_link.length === 1 ? '' : 's'}{' '}
                                    mention {found.label} and will link automatically
                                </div>
                                <ul className="prs">
                                    {preview!.will_link.map((pullRequest) => (
                                        <li key={pullRequest.id} className="pr">
                                            {pullRequest.is_draft ? (
                                                <GitPullRequestDraftIcon />
                                            ) : (
                                                <GitPullRequestIcon />
                                            )}
                                            <a className="pr-number" href={pullRequest.url}>
                                                {pullRequest.repo_name} #{pullRequest.number}
                                            </a>
                                            <span className="pr-title">{pullRequest.title}</span>
                                            <span className="signal">{pullRequest.reason}</span>
                                        </li>
                                    ))}
                                </ul>
                            </>
                        )}
                    </div>
                    <p className="add-hint">
                        Adds to {found.stage_label}, matching its{' '}
                        {found.source === 'jira' ? 'Jira status' : 'Trello list'}. Moves with the ticket after each
                        sync.
                    </p>
                </>
            ) : (
                <p className="add-hint">
                    {isLooking
                        ? 'Looking it up…'
                        : (preview?.message ??
                          'Paste a Jira key or a Trello card link. Its title and status come across with it.')}
                </p>
            )}
        </div>
    );
}

interface Preview {
    state: 'found' | 'invalid' | 'added' | 'not_found';
    message: string | null;
    ticket: {
        label: string;
        title: string;
        status: string | null;
        source: 'jira' | 'trello';
        stage: TaskStage;
        stage_label: string;
    } | null;
    will_link: {
        id: number;
        repo_name: string;
        number: number;
        title: string;
        url: string;
        is_draft: boolean;
        reason: string;
    }[];
}

/** A new client's two steps: watch its repos, then add a first task. */
function SetupCard({ client, repos }: { client: Client; repos: Repo[] }) {
    return (
        <section id="setup">
            <div className="intro">
                <h3>Get {client.name} going</h3>
                <p>Two steps and this page fills in with tasks and the PRs behind them.</p>
            </div>
            <div className="step">
                <span className={`num${repos.length > 0 ? ' done' : ''}`}>
                    {repos.length > 0 ? <CheckMicroIcon /> : 1}
                </span>
                <div className="body">
                    <h4>
                        {repos.length > 0
                            ? `Watching ${repos.length} repo${repos.length === 1 ? '' : 's'}`
                            : 'Add the repos you work in'}
                    </h4>
                    <p>
                        {repos.length > 0
                            ? repos.map((repo) => repo.name).join(', ')
                            : `Watch one or more GitHub repos for this client, like ${client.name.split(' ')[0].toLowerCase()}/storefront.`}
                    </p>
                </div>
                <Link className="quiet md" href={routes.clients.edit(client.id)}>
                    <Cog6ToothMicroIcon />
                    {repos.length > 0 ? 'Manage repos' : 'Add repos in settings'}
                </Link>
            </div>
            <div className="step">
                <span className="num">2</span>
                <div className="body">
                    <h4>Add your first task</h4>
                    <p>Paste a Jira key or a Trello card link. Its title and status come across with it.</p>
                    <Form className="add" action={routes.clients.tasks(client.id)} method="post" errorBag="task">
                        {({ errors, processing }) => (
                            <>
                                <input
                                    className="grow"
                                    name="ticket"
                                    placeholder="Jira key or Trello link, e.g. ABC-12"
                                    autoComplete="off"
                                    required
                                />
                                <button className="primary" type="submit" disabled={processing}>
                                    Add task
                                </button>
                                {errors.ticket && <p className="field-error">{errors.ticket}</p>}
                            </>
                        )}
                    </Form>
                </div>
            </div>
            <div className="auto">
                <ArrowPathMicroIcon />
                Once repos are added, their open PRs show up here by themselves and link to a task when the branch or
                title mentions its key.
            </div>
        </section>
    );
}

/** How the latest sync went: one line when all's well, each source on its own while syncing or after a failure. */
function SyncStatus({ client, sync }: { client: Client; sync: SyncLine }) {
    const failed = sync.sources.filter((source) => source.state === 'failed');
    const syncNow = () => router.post(routes.clients.syncs(client.id), {}, { preserveScroll: true });

    if (!sync.is_syncing && failed.length === 0) {
        return (
            <span className="sync">
                <button className="src-button" type="button" title="Sync now" onClick={syncNow}>
                    <ArrowPathMicroIcon />
                    {sync.synced_ago ? `Synced with ${sync.names} ${sync.synced_ago}` : `Sync with ${sync.names}`}
                </button>
            </span>
        );
    }

    return (
        <span className="sync" id="sync-status">
            {sync.sources.map((source, index) => (
                <Fragment key={source.name}>
                    {index > 0 && <span className="dot">·</span>}
                    {source.state === 'syncing' && (
                        <span className="src busy">
                            <span className="spin"></span>
                            Syncing {source.name}…
                        </span>
                    )}
                    {source.state === 'synced' && (
                        <span className="src">
                            <CheckMicroIcon />
                            {source.name}
                        </span>
                    )}
                    {source.state === 'waiting' && <span className="src waiting">{source.name}</span>}
                    {source.state === 'failed' && (
                        <span className="src off" title={source.error ?? undefined}>
                            <CloudMicroIcon />
                            Couldn&apos;t reach {source.name}
                        </span>
                    )}
                </Fragment>
            ))}
            {failed.length > 0 && !sync.is_syncing && (
                <button className="link" type="button" onClick={syncNow}>
                    Retry
                </button>
            )}
        </span>
    );
}

function TaskMenu({
    task,
    repos,
    anchor,
    onClose,
    onLinkPullRequest,
    onMovePullRequest,
}: {
    task: TaskRow;
    repos: Repo[];
    anchor: HTMLElement;
    onClose: () => void;
    onLinkPullRequest: () => void;
    onMovePullRequest: (pullRequest: PullRequestRow) => void;
}) {
    const source = task.source === 'jira' ? 'Jira' : 'Trello';
    const pullRequests = task.pull_requests;
    const several = pullRequests.length > 1;
    const branches = pullRequests.filter((pullRequest) => pullRequest.branch);
    // Where an agent could work on it: its PRs' repos, or any of the client's when it has none.
    const prRepos = repos.filter((repo) => pullRequests.some((pullRequest) => pullRequest.repo_name === repo.name));
    const agentRepos = prRepos.length > 0 ? prRepos : repos;

    return (
        <Popover anchor={anchor} onClose={onClose} role="menu" label={`${task.label} actions`} className="row-menu">
            <div className="menu-head">
                <b>{task.label}</b>
                <span>
                    {source} · {pullRequests.length} PR{pullRequests.length === 1 ? '' : 's'}
                </span>
            </div>
            {task.url && (
                <MenuLink
                    href={task.url}
                    icon={<LucideExternalLinkIcon />}
                    label={`Open in ${source}`}
                    onClose={onClose}
                />
            )}
            {pullRequests.map((pullRequest) => (
                <MenuLink
                    key={pullRequest.id}
                    href={pullRequest.url}
                    icon={<GitPullRequestIcon />}
                    label="Open PR on GitHub"
                    hint={`#${pullRequest.number}`}
                    onClose={onClose}
                />
            ))}
            <div className="sep"></div>
            {agentRepos.map((repo) => (
                <MenuItem
                    key={repo.id}
                    icon={<LucideSquareTerminalIcon />}
                    label="Start in Solo"
                    hint={repo.name}
                    onSelect={() => {
                        onClose();
                        router.post(routes.tasks.agents(task.id), { repo_id: repo.id }, { preserveScroll: true });
                    }}
                />
            ))}
            <MenuItem
                icon={<LucideRefreshCwIcon />}
                label={`Refresh from ${source}`}
                hint={task.refreshed_ago ?? undefined}
                onSelect={() => {
                    onClose();
                    router.post(routes.tasks.sync(task.id), {}, { preserveScroll: true });
                }}
            />
            <MenuItem icon={<LucideLinkIcon />} label="Link a PR…" onSelect={onLinkPullRequest} />
            {pullRequests.map((pullRequest) => (
                <MenuItem
                    key={pullRequest.id}
                    icon={<LucideArrowLeftRightIcon />}
                    label="Move PR to another task…"
                    hint={several ? `#${pullRequest.number}` : undefined}
                    onSelect={() => onMovePullRequest(pullRequest)}
                />
            ))}
            {branches.map((pullRequest) => (
                <MenuItem
                    key={pullRequest.id}
                    icon={<LucideCopyIcon />}
                    label="Copy branch name"
                    hint={branches.length > 1 ? `#${pullRequest.number}` : undefined}
                    onSelect={() => {
                        void copy(pullRequest.branch!);
                        onClose();
                    }}
                />
            ))}
            <div className="sep"></div>
            <MenuItem
                className="remove-task"
                icon={<LucideTrash2Icon />}
                label="Remove task"
                hint={`Stays in ${source}`}
                onSelect={() => {
                    onClose();
                    router.delete(routes.tasks.destroy(task.id), { preserveScroll: true });
                }}
            />
        </Popover>
    );
}

function AttentionMenu({
    pullRequest,
    anchor,
    onClose,
    onLinkTask,
}: {
    pullRequest: PullRequestRow;
    anchor: HTMLElement;
    onClose: () => void;
    onLinkTask: () => void;
}) {
    return (
        <Popover
            anchor={anchor}
            onClose={onClose}
            role="menu"
            label={`${pullRequest.repo_name} #${pullRequest.number} actions`}
            className="row-menu"
        >
            <div className="menu-head">
                <b>
                    {pullRequest.repo_name} #{pullRequest.number}
                </b>
                <span>No task</span>
            </div>
            <MenuLink
                href={pullRequest.url}
                icon={<LucideExternalLinkIcon />}
                label="Open on GitHub"
                onClose={onClose}
            />
            <div className="sep"></div>
            <MenuItem icon={<LucideLinkIcon />} label="Link to a task…" onSelect={onLinkTask} />
            {pullRequest.branch && (
                <MenuItem
                    icon={<LucideCopyIcon />}
                    label="Copy branch name"
                    onSelect={() => {
                        void copy(pullRequest.branch!);
                        onClose();
                    }}
                />
            )}
            <div className="sep"></div>
            <MenuItem
                className="remove-task"
                icon={<LucideTrash2Icon />}
                label="Remove from ynava"
                hint="Stays on GitHub"
                onSelect={() => {
                    onClose();
                    router.delete(routes.pullRequests.destroy(pullRequest.id), { preserveScroll: true });
                }}
            />
        </Popover>
    );
}

function MenuItem({
    icon,
    label,
    hint,
    className = '',
    onSelect,
}: {
    icon: ReactNode;
    label: string;
    hint?: string;
    className?: string;
    onSelect: () => void;
}) {
    return (
        <button className={`mi ${className}`} role="menuitem" type="button" onClick={onSelect}>
            {icon}
            <span className="lbl">{label}</span>
            {hint && <span className="hint">{hint}</span>}
        </button>
    );
}

function MenuLink({
    href,
    icon,
    label,
    hint,
    onClose,
}: {
    href: string;
    icon: ReactNode;
    label: string;
    hint?: string;
    onClose: () => void;
}) {
    return (
        <a className="mi" role="menuitem" href={href} onClick={onClose}>
            {icon}
            <span className="lbl">{label}</span>
            {hint && <span className="hint">{hint}</span>}
        </a>
    );
}

/** Pick one of the client's open PRs for a task, or paste a link to one. */
function LinkPullRequestPicker({
    task,
    pullRequests,
    repoCount,
    anchor,
    onClose,
}: {
    task: TaskRow;
    pullRequests: PullRequestRow[];
    repoCount: number;
    anchor: HTMLElement;
    onClose: () => void;
}) {
    const [link, setLink] = useState('');
    const [linkError, setLinkError] = useState<string | null>(null);
    const options = pullRequests.filter(
        (pullRequest) => !task.pull_requests.some((linked) => linked.id === pullRequest.id),
    );

    const choose = (pullRequest: PullRequestRow) =>
        router.post(
            routes.tasks.pullRequests(task.id),
            { pull_request_id: pullRequest.id },
            { preserveScroll: true, onSuccess: onClose },
        );
    const linkPasted = () =>
        router.post(
            routes.tasks.pullRequests(task.id),
            { url: link },
            {
                preserveScroll: true,
                errorBag: 'link_pull_request',
                onSuccess: onClose,
                onError: (errors) =>
                    setLinkError(errors.url ?? errors.pull_request_id ?? 'Couldn’t link that pull request.'),
            },
        );

    return (
        <Picker
            anchor={anchor}
            onClose={onClose}
            label={`Link a PR to ${task.label}`}
            placeholder="Search by repo, number or title"
            scope={`Open PRs · ${repoCount} repo${repoCount === 1 ? '' : 's'}`}
            options={options}
            text={(pullRequest) => `${pullRequest.repo_name} #${pullRequest.number} ${pullRequest.title}`}
            noun="PR"
            onChoose={choose}
            renderOption={(pullRequest) => (
                <>
                    <PullRequestIcon state={pullRequest.state} />
                    <span className="num">
                        {pullRequest.repo_name} #{pullRequest.number}
                    </span>
                    <span className="t">{pullRequest.title}</span>
                    <span className="linked">
                        {pullRequest.task_label ? `Linked to ${pullRequest.task_label}` : 'No task'}
                    </span>
                    <AuthorAvatar author={pullRequest.author} />
                </>
            )}
            isDim={(pullRequest) => pullRequest.task_label !== null}
            footer={
                <div className="picker-paste">
                    <label htmlFor="pr-url">Not listed? Paste a PR link</label>
                    <div className="paste-row">
                        <input
                            id="pr-url"
                            type="url"
                            value={link}
                            onChange={(event) => {
                                setLink(event.target.value);
                                setLinkError(null);
                            }}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter') {
                                    event.preventDefault();
                                    linkPasted();
                                }
                            }}
                            placeholder="e.g. github.com/acme/monorepo/pull/3930"
                        />
                        <button className="quiet" type="button" onClick={linkPasted} disabled={!link.trim()}>
                            Link
                        </button>
                    </div>
                    {linkError && <p className="field-error">{linkError}</p>}
                </div>
            }
        />
    );
}

/** Pick which of the client's tasks a PR belongs to. */
function LinkTaskPicker({
    pullRequest,
    tasks,
    anchor,
    onClose,
}: {
    pullRequest: PullRequestRow;
    tasks: WorkList['tasks'];
    anchor: HTMLElement;
    onClose: () => void;
}) {
    const choose = (task: WorkList['tasks'][number]) =>
        router.patch(
            routes.pullRequests.update(pullRequest.id),
            { task_id: task.id },
            { preserveScroll: true, onSuccess: onClose },
        );

    return (
        <Picker
            anchor={anchor}
            onClose={onClose}
            label={`Link ${pullRequest.repo_name} #${pullRequest.number} to a task`}
            placeholder="Search by key or title"
            scope={`Tasks · ${tasks.length}`}
            options={tasks}
            text={(task) => `${task.label} ${task.title}`}
            noun="task"
            onChoose={choose}
            renderOption={(task) => (
                <>
                    <span className="num">{task.label}</span>
                    <span className="t">{task.title}</span>
                    {task.label === pullRequest.task_label && <span className="linked">Linked</span>}
                </>
            )}
            isDim={(task) => task.label === pullRequest.task_label}
        />
    );
}

/** A searchable list in a popover: arrows move, Enter chooses, Escape closes. */
function Picker<T extends { id: number }>({
    anchor,
    onClose,
    label,
    placeholder,
    scope,
    options,
    text,
    noun,
    onChoose,
    renderOption,
    isDim,
    footer,
}: {
    anchor: HTMLElement;
    onClose: () => void;
    label: string;
    placeholder: string;
    scope: string;
    options: T[];
    text: (option: T) => string;
    noun: string;
    onChoose: (option: T) => void;
    renderOption: (option: T) => ReactNode;
    isDim: (option: T) => boolean;
    footer?: ReactNode;
}) {
    const [query, setQuery] = useState('');
    const [active, setActive] = useState(0);
    const search = useRef<HTMLInputElement>(null);

    useEffect(() => search.current?.focus(), []);

    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    const matches = options.filter((option) => words.every((word) => text(option).toLowerCase().includes(word)));
    const count = `${matches.length} ${query ? 'matching ' : ''}${noun}${matches.length === 1 ? '' : 's'}`;

    return (
        <Popover anchor={anchor} onClose={onClose} align="start" label={label} className="picker">
            <div className="picker-search">
                <MagnifyingGlassMicroIcon />
                <input
                    ref={search}
                    value={query}
                    placeholder={placeholder}
                    aria-label={placeholder}
                    onChange={(event) => {
                        setQuery(event.target.value);
                        setActive(0);
                    }}
                    onKeyDown={(event) => {
                        if (event.key === 'ArrowDown') {
                            event.preventDefault();
                            setActive((index) => Math.min(index + 1, matches.length - 1));
                        } else if (event.key === 'ArrowUp') {
                            event.preventDefault();
                            setActive((index) => Math.max(index - 1, 0));
                        } else if (event.key === 'Enter' && matches[active]) {
                            event.preventDefault();
                            onChoose(matches[active]);
                        }
                    }}
                />
                <span className="scope">{scope}</span>
            </div>
            <div className="picker-label">{count}</div>
            <ul className="picker-list" role="listbox">
                {matches.map((option, index) => (
                    <li
                        key={option.id}
                        role="option"
                        aria-selected={index === active}
                        className={`opt${index === active ? ' active' : ''}${isDim(option) ? ' dim' : ''}`}
                        onMouseEnter={() => setActive(index)}
                        onClick={() => onChoose(option)}
                    >
                        {renderOption(option)}
                    </li>
                ))}
            </ul>
            {footer}
            <div className="picker-foot">
                <span>
                    <kbd>↑</kbd> <kbd>↓</kbd> to choose
                </span>
                <span>
                    <kbd>↵</kbd> to link
                </span>
                <span>
                    <kbd>esc</kbd> to close
                </span>
            </div>
        </Popover>
    );
}

function MoreButton({ onOpen }: { onOpen: (anchor: HTMLElement) => void }) {
    return (
        <button
            className="more"
            type="button"
            aria-label="More"
            aria-haspopup="menu"
            onClick={(event) => onOpen(event.currentTarget)}
        >
            <EllipsisHorizontalIcon />
        </button>
    );
}

function Avatar({ task }: { task: TaskRow }) {
    if (task.assignee_avatar_url) {
        return (
            <img
                className="avatar"
                src={task.assignee_avatar_url}
                alt={task.assignee ?? ''}
                title={task.assignee ?? undefined}
            />
        );
    }
    if (task.assignee) {
        const initials = task.assignee
            .split(' ')
            .slice(0, 2)
            .map((word) => word.charAt(0))
            .join('')
            .toUpperCase();
        return (
            <span className="avatar initials" title={task.assignee}>
                {initials}
            </span>
        );
    }
    return <span className="avatar none" title="Unassigned"></span>;
}

function AuthorAvatar({ author }: { author: string | null }) {
    if (!author) return null;
    return <img className="avatar sm" src={`https://github.com/${author}.png?size=40`} alt={author} title={author} />;
}

function PullRequestNumber({ pullRequest }: { pullRequest: PullRequestRow }) {
    return (
        <a className="pr-number" href={pullRequest.url}>
            {pullRequest.repo_name} #{pullRequest.number}
        </a>
    );
}

/** "Changes requested · Checks passing", with only the parts that are a problem in red. */
function SignalText({ pullRequest }: { pullRequest: PullRequestRow }) {
    const parts = pullRequest.signal.parts.map((part, index) => (
        <Fragment key={index}>
            {index > 0 && ' · '}
            {part.is_bad ? <span className="bad">{part.text}</span> : part.text}
        </Fragment>
    ));

    if (pullRequest.checks_running) {
        return (
            <span className="signal running">
                <span className="spin"></span>
                {parts}
            </span>
        );
    }
    return <span className="signal">{parts}</span>;
}

function FilterSelect({
    label,
    value,
    onChange,
    children,
}: {
    label: string;
    value: string | null;
    onChange: (value: string) => void;
    children: ReactNode;
}) {
    return (
        <label className="filter">
            {label}:{' '}
            <select value={value ?? ''} onChange={(event) => onChange(event.target.value)}>
                {children}
            </select>
            <ChevronDownMicroIcon />
        </label>
    );
}

async function copy(text: string) {
    try {
        await navigator.clipboard.writeText(text);
    } catch {
        const field = Object.assign(document.createElement('textarea'), { value: text });
        document.body.append(field);
        field.select();
        document.execCommand('copy');
        field.remove();
    }
}
