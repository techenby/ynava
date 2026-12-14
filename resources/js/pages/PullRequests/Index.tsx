import { Avatar, Heading, Text } from '@fluxui-dev/react';
import { ExclamationCircleIcon, SparklesIcon } from '@fluxui-dev/react/icons';
import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import List from '../../components/List';
import {
    DraftPullRequestIcon,
    type PullRequest,
    PullRequestIcon,
    type Status,
    Statuses,
    repositoryName,
} from '../../components/pull-requests';
import AppLayout from '../../layouts/AppLayout';
import { type Loaded, errorOf, readyOr } from '../../lib/loaded';
import { timeAgo, useNow } from '../../lib/time';

interface Review {
    repository: string;
    number: number;
    title: string;
    url: string;
    reviewUrl: string;
    author: string | null;
    isDraft: boolean;
    isPersonal: boolean;
    updatedAt: string;
    reason: 'requested' | 'updated';
}

interface OwnPullRequest extends PullRequest {
    isDraft: boolean;
    isPersonal: boolean;
    agent: string | null;
}

interface Props {
    reviews: Loaded<Review[]>;
    ownPullRequests: Loaded<OwnPullRequest[]>;
}

/** What a row shows, whichever list it's in. */
interface Row {
    repository: string;
    isPersonal: boolean;
    number: number;
    title: string;
    url: string;
    isDraft: boolean;
    author: string | null;
    agent: string | null;
    updatedAt: string;
    statuses: Status[];
    action: { label: string; href: string } | null;
}

export default function Index(props: Props) {
    const now = useNow();
    const reviews = readyOr(props.reviews, []).map(reviewRow);
    const own = sortByUrgency(readyOr(props.ownPullRequests, []).map(ownRow));

    const failing = own.filter((pull) => has(pull, 'problem')).length;
    const ready = own.filter((pull) => has(pull, 'ready')).length;
    const drafts = own.filter((pull) => pull.isDraft).length;

    return (
        <>
            <Head title="Pull requests" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Pull requests
                </Heading>
                <Text size="sm" className="mt-1 text-xs text-stone-500">
                    {reviews.length === 0 ? 'Nothing to review' : `${reviews.length} to review`}
                    {failing > 0 && (
                        <>
                            {' · '}
                            <span className="text-[#f53003]">{failing} need fixing</span>
                        </>
                    )}
                    {ready > 0 && ` · ${ready} ready to merge`}
                    {drafts > 0 && ` · ${drafts} ${drafts === 1 ? 'draft' : 'drafts'}`}
                </Text>
            </header>

            <SectionHeading count={reviews.length} attention={reviews.length > 0}>
                Needs your review
            </SectionHeading>
            <GroupedList rows={reviews} now={now} empty="Nothing needs your review." error={errorOf(props.reviews)} />

            <SectionHeading count={own.length}>Your PRs</SectionHeading>
            <GroupedList
                rows={own}
                now={now}
                empty="You have no open pull requests."
                error={errorOf(props.ownPullRequests)}
            />
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function reviewRow(review: Review): Row {
    return {
        ...review,
        agent: null,
        statuses: [
            review.reason === 'updated'
                ? { label: 'Changed since your review', tone: 'problem' }
                : { label: 'Review requested', tone: 'neutral' },
        ],
        action: { label: 'Review', href: review.reviewUrl },
    };
}

function ownRow(pull: OwnPullRequest): Row {
    const failing = pull.statuses.some((status) => status.label === 'Checks failing');
    const ready = pull.statuses.some((status) => status.tone === 'ready');

    return {
        ...pull,
        // Every row here is the user's own, so a face says nothing; the agent label says who's working on it.
        author: null,
        statuses: pull.statuses.filter((status) => status.label !== 'Draft'),
        action: failing
            ? { label: 'View checks', href: `${pull.url}/checks` }
            : ready
              ? { label: 'Merge', href: pull.url }
              : null,
    };
}

function has(row: Row, tone: Status['tone']): boolean {
    return row.statuses.some((status) => status.tone === tone);
}

/** Problems first, then ready to merge, then the rest, each newest first. */
function sortByUrgency(rows: Row[]): Row[] {
    const tier = (row: Row) => (has(row, 'problem') ? 0 : has(row, 'ready') ? 1 : 2);

    return [...rows].sort((a, b) => tier(a) - tier(b) || b.updatedAt.localeCompare(a.updatedAt));
}

function SectionHeading({
    count,
    attention = false,
    children,
}: {
    count: number;
    attention?: boolean;
    children: ReactNode;
}) {
    return (
        <h2 className="mt-7 mb-2.5 flex items-center gap-1.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
            {attention && <ExclamationCircleIcon className="size-[15px] text-[#f53003]" />}
            {children}
            <span className="font-normal tracking-normal">{count}</span>
        </h2>
    );
}

/** Rows under a heading for each repo, in the order their first row comes. */
function GroupedList({ rows, now, empty, error }: { rows: Row[]; now: number; empty: string; error: string | null }) {
    const repositories = Map.groupBy(rows, (row) => row.repository);

    return (
        <List empty={empty} error={error}>
            {[...repositories].flatMap(([repository, pulls]) => [
                <li
                    key={repository}
                    className="flex items-center gap-1 bg-stone-50 px-3 py-1.5 text-xs font-semibold text-stone-500"
                >
                    {repositoryName(repository)}
                    <span className="font-normal">· {pulls[0].isPersonal ? 'Personal' : 'Work'}</span>
                </li>,
                ...pulls.map((pull) => <PullRequestRow key={pull.url} pull={pull} now={now} />),
            ])}
        </List>
    );
}

function PullRequestRow({ pull, now }: { pull: Row; now: number }) {
    return (
        <li className="flex items-center gap-2.5 px-3 py-[9px] text-[13px] hover:bg-stone-100">
            <Link
                href={`/pull-requests/${pull.repository}/${pull.number}`}
                prefetch="hover"
                className="flex min-w-0 flex-1 items-center gap-2.5"
            >
                {pull.isDraft ? <DraftPullRequestIcon /> : <PullRequestIcon />}
                {pull.author && (
                    <Avatar size="xs" circle src={`https://github.com/${pull.author}.png?size=40`} name={pull.author} />
                )}
                <span className="min-w-0 truncate text-sm text-stone-900">{pull.title}</span>
                <span className="text-xs whitespace-nowrap text-stone-500">#{pull.number}</span>
                {pull.agent && (
                    <span className="flex flex-none items-center gap-1 text-xs whitespace-nowrap text-stone-500">
                        <SparklesIcon className="size-3.5 flex-none" />
                        {pull.agent}
                    </span>
                )}
            </Link>
            {pull.isDraft && <span className="text-xs text-stone-500">Draft</span>}
            <Statuses statuses={pull.statuses} />
            {pull.action && (
                <a
                    href={pull.action.href}
                    target="_blank"
                    rel="noreferrer"
                    className="-my-px inline-flex h-[26px] flex-none items-center rounded-md border border-stone-200 bg-white px-2.5 text-xs whitespace-nowrap text-stone-500 hover:text-stone-900"
                >
                    {pull.action.label}
                </a>
            )}
            <time
                dateTime={pull.updatedAt}
                className="w-[52px] flex-none text-right text-xs whitespace-nowrap text-stone-500"
            >
                {timeAgo(pull.updatedAt, now)}
            </time>
        </li>
    );
}
