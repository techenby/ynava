import { Avatar, Heading, Text } from '@fluxui-dev/react';
import { ExclamationCircleIcon, TicketIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import List from '../components/List';
import { PullRequestIcon, type Status, Statuses } from '../components/pull-requests';
import TaskRow, { type Links } from '../components/TaskRow';
import AppLayout from '../layouts/AppLayout';

interface Attention {
    kind: 'pull_request' | 'task';
    label: string;
    title: string;
    url: string;
    signal: Status;
    action: { label: string; href: string } | null;
    author: string | null;
}

interface Underway extends Links {
    key: string;
    title: string;
    url: string;
    status: string;
}

interface Props {
    attention: Attention[];
    underway: Underway[];
    notices: string[];
}

export default function Home({ attention, underway, notices }: Props) {
    return (
        <>
            <Head title="Home" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Home
                </Heading>
                <Text size="sm" className="mt-1 text-stone-500">
                    {attention.length > 0 ? (
                        <span className="text-[#f53003]">{attention.length} need attention</span>
                    ) : (
                        'Nothing needs you'
                    )}
                    {' · '}
                    {underway.length} in progress
                </Text>
            </header>

            {notices.map((notice) => (
                <Text key={notice} size="sm" className="mt-3 text-[#f53003]">
                    {notice} What it would add is missing below.
                </Text>
            ))}

            <h2 className="mt-7 mb-2.5 flex items-center gap-1.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                {attention.length > 0 && <ExclamationCircleIcon className="size-[15px] text-[#f53003]" />}
                Needs attention
                <span className="font-normal tracking-normal">{attention.length}</span>
            </h2>
            <List empty="Nothing needs you right now.">
                {attention.map((item) => (
                    <AttentionRow key={item.url} item={item} />
                ))}
            </List>

            <h2 className="mt-7 mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                In progress
                <span className="ml-1.5 font-normal tracking-normal">{underway.length}</span>
            </h2>
            <List empty="Nothing in progress.">
                {underway.map((task) => (
                    <TaskRow
                        key={task.url}
                        label={task.key}
                        url={task.url}
                        title={task.title}
                        status={task.status}
                        links={task}
                    />
                ))}
            </List>
        </>
    );
}

Home.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function AttentionRow({ item }: { item: Attention }) {
    return (
        <li className="flex items-center gap-2.5 px-3 py-[9px] text-[13px]">
            {item.kind === 'pull_request' ? (
                <PullRequestIcon />
            ) : (
                <TicketIcon className="size-3.5 flex-none text-stone-500" />
            )}
            <a href={item.url} target="_blank" rel="noreferrer" className="font-semibold whitespace-nowrap">
                {item.label}
            </a>
            <span className="min-w-0 truncate text-sm">{item.title}</span>
            <Statuses statuses={[item.signal]} />
            <span className="flex-1" />
            {item.action && (
                <a
                    href={item.action.href}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex h-[26px] flex-none items-center rounded-md border border-stone-200 px-[9px] text-xs text-stone-500 hover:text-stone-900"
                >
                    {item.action.label}
                </a>
            )}
            {item.author && (
                <Avatar size="xs" circle src={`https://github.com/${item.author}.png?size=40`} name={item.author} />
            )}
        </li>
    );
}
