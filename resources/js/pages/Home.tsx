import { Avatar, Heading, Text } from '@fluxui-dev/react';
import { ArrowPathIcon, ExclamationCircleIcon, TicketIcon } from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import type { ReactNode } from 'react';

import List from '../components/List';
import { PullRequestIcon, Signal, type Status } from '../components/pull-requests';
import { Reference, RowTitle, outlineButton, row, rowIcon } from '../components/rows';
import TaskRow, { type Links } from '../components/TaskRow';
import AppLayout from '../layouts/AppLayout';
import { timeAgo, useNow } from '../lib/time';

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
    source: 'jira' | 'trello';
    key: string;
    title: string;
    url: string;
    status: string;
}

interface Props {
    attention: Attention[];
    underway: Underway[];
    notices: string[];
    loadedAt: string;
}

export default function Home({ attention, underway, notices, loadedAt }: Props) {
    // Rows without a face keep its place, so every title in the list starts in line.
    const hasAuthors = attention.some((item) => item.author);

    return (
        <>
            <Head title="Home" />

            <header className="flex items-start justify-between gap-4">
                <div>
                    <Heading level={1} className="text-[22px] leading-[33px] font-bold text-stone-900">
                        Home
                    </Heading>
                    <p className="mt-1 text-xs text-stone-500">Updated {timeAgo(loadedAt, useNow())}</p>
                </div>
                <button type="button" className={`${outlineButton} mt-1`} onClick={() => router.reload()}>
                    <ArrowPathIcon className="size-3.5" />
                    Refresh
                </button>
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
                    <li key={item.url + item.signal.label} className={`${row} min-h-11`}>
                        {item.kind === 'pull_request' ? (
                            <PullRequestIcon className={rowIcon} />
                        ) : (
                            <TicketIcon className={rowIcon} />
                        )}
                        <div className="flex min-w-0 items-center gap-2">
                            {item.author ? (
                                <Avatar
                                    size="xs"
                                    circle
                                    src={`https://github.com/${item.author}.png?size=40`}
                                    name={item.author}
                                />
                            ) : (
                                hasAuthors && <span aria-hidden="true" className="size-6 flex-none" />
                            )}
                            <RowTitle href={item.url}>{item.title}</RowTitle>
                            <Reference>{item.label}</Reference>
                        </div>
                        <Signal status={item.signal} />
                        {item.action ? (
                            <a href={item.action.href} target="_blank" rel="noreferrer" className={outlineButton}>
                                {item.action.label}
                            </a>
                        ) : (
                            <span />
                        )}
                    </li>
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
                        source={task.source}
                        links={task}
                    />
                ))}
            </List>
        </>
    );
}

Home.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
