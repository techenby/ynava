import { Avatar, Heading, Text } from '@fluxui-dev/react';
import { ExclamationCircleIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import {
    type PullRequest,
    PullRequestIcon,
    type Status,
    Statuses,
    repositoryName,
} from '../../components/pull-requests';
import AppLayout from '../../layouts/AppLayout';

interface Review {
    repository: string;
    number: number;
    title: string;
    url: string;
    reviewUrl: string;
    author: string | null;
    isDraft: boolean;
    updatedAt: string;
    reason: 'requested' | 'updated';
}

interface Props {
    reviews: Review[];
    ownPullRequests: PullRequest[];
}

export default function Index({ reviews, ownPullRequests }: Props) {
    const ready = ownPullRequests.filter((pull) => pull.statuses.some((status) => status.tone === 'ready')).length;

    return (
        <>
            <Head title="Pull requests" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Pull requests
                </Heading>
                <Text size="sm" className="mt-1 text-stone-500">
                    {reviews.length} to review · {ownPullRequests.length} of yours open
                    {ready > 0 && ` · ${ready} ready to merge`}
                </Text>
            </header>

            <SectionHeading count={reviews.length} attention={reviews.length > 0}>
                Needs your review
            </SectionHeading>
            <List empty="Nothing needs your review.">
                {reviews.map((review) => (
                    <Row
                        key={review.url}
                        pull={review}
                        statuses={[
                            review.reason === 'updated'
                                ? { label: 'Changed since your review', tone: 'problem' }
                                : { label: 'Review requested', tone: 'neutral' },
                            ...(review.isDraft ? [{ label: 'Draft', tone: 'neutral' } as const] : []),
                        ]}
                        action={{ label: 'Review', href: review.reviewUrl }}
                    />
                ))}
            </List>

            <SectionHeading count={ownPullRequests.length}>Your PRs</SectionHeading>
            <List empty="You have no open pull requests.">
                {ownPullRequests.map((pull) => (
                    <Row
                        key={pull.url}
                        pull={pull}
                        statuses={pull.statuses}
                        action={
                            pull.statuses.some((status) => status.label === 'Checks failing')
                                ? { label: 'View checks', href: `${pull.url}/checks` }
                                : undefined
                        }
                    />
                ))}
            </List>
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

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

function List({ empty, children }: { empty: string; children: ReactNode[] }) {
    return (
        <ul className="divide-y divide-stone-200 rounded-[10px] border border-stone-200 bg-white">
            {children.length === 0 ? <li className="px-3 py-2.5 text-sm text-stone-500">{empty}</li> : children}
        </ul>
    );
}

interface RowProps {
    pull: { repository: string; number: number; title: string; url: string; author: string | null };
    statuses: Status[];
    action?: { label: string; href: string };
}

function Row({ pull, statuses, action }: RowProps) {
    return (
        <li className="flex items-center gap-2.5 px-3 py-[9px] text-[13px]">
            <PullRequestIcon />
            <a href={pull.url} target="_blank" rel="noreferrer" className="font-semibold whitespace-nowrap">
                {repositoryName(pull.repository)} #{pull.number}
            </a>
            <span className="min-w-0 truncate text-sm">{pull.title}</span>
            <Statuses statuses={statuses} />
            <span className="flex-1" />
            {action && (
                <a
                    href={action.href}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex h-[26px] flex-none items-center rounded-md border border-stone-200 px-[9px] text-xs text-stone-500 hover:text-stone-900"
                >
                    {action.label}
                </a>
            )}
            {pull.author && (
                <Avatar size="xs" circle src={`https://github.com/${pull.author}.png?size=40`} name={pull.author} />
            )}
        </li>
    );
}
