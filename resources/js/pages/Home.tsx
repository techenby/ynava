import { Avatar, Heading, Text } from '@fluxui-dev/react';
import { ArrowPathIcon, ExclamationCircleIcon, TicketIcon, ViewColumnsIcon } from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import type { ReactNode } from 'react';

import List from '../components/List';
import { PullRequestIcon, type Status, repositoryName, withoutKey } from '../components/pull-requests';
import type { Links } from '../components/TaskRow';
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

/** Title and reference on the left; a signal and an action in fixed columns on the right, so they scan down. */
const row = 'grid grid-cols-[14px_minmax(0,1fr)_124px_104px] items-center gap-x-2.5 px-3 text-[13px]';
const button =
    'inline-flex h-[26px] items-center gap-1.5 justify-self-end rounded-md border border-stone-200 bg-white px-[9px] text-xs whitespace-nowrap text-stone-500 hover:text-stone-900';
const icon = 'size-3.5 text-stone-500';

export default function Home({ attention, underway, notices, loadedAt }: Props) {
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
                <button type="button" className={`${button} mt-1`} onClick={() => router.reload()}>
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
                            <PullRequestIcon className={icon} />
                        ) : (
                            <TicketIcon className={icon} />
                        )}
                        <div className="flex min-w-0 items-center gap-2">
                            {item.author && (
                                <Avatar
                                    size="xs"
                                    circle
                                    src={`https://github.com/${item.author}.png?size=40`}
                                    name={item.author}
                                />
                            )}
                            <Title href={item.url}>{item.title}</Title>
                            <Reference>{item.label}</Reference>
                        </div>
                        <Signal status={item.signal} />
                        {item.action ? (
                            <a href={item.action.href} target="_blank" rel="noreferrer" className={button}>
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
                    <UnderwayRow key={task.url} task={task} />
                ))}
            </List>
        </>
    );
}

Home.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function UnderwayRow({ task }: { task: Underway }) {
    const agent = task.agents[0];

    return (
        <li>
            <div className={`${row} min-h-11`}>
                {task.source === 'jira' ? <TicketIcon className={icon} /> : <ViewColumnsIcon className={icon} />}
                <div className="flex min-w-0 items-center gap-2">
                    <Title href={task.url}>{task.title}</Title>
                    <Reference>{task.key}</Reference>
                </div>
                {agent ? (
                    <span
                        title={task.agents.map((running) => `${running.name} · ${running.project}`).join('\n')}
                        className="inline-flex h-5 items-center gap-1.5 justify-self-start rounded-full bg-stone-100 px-2 text-xs whitespace-nowrap text-stone-500"
                    >
                        <span className="size-1.5 rounded-full bg-stone-900" />
                        Agent running
                    </span>
                ) : (
                    <span />
                )}
                <span className="inline-flex h-5 items-center justify-self-end rounded-full bg-stone-100 px-2 text-xs whitespace-nowrap text-stone-500">
                    {task.status}
                </span>
            </div>

            {task.pullRequests.map((pull) => {
                const signal = pull.statuses.find((status) => status.tone !== 'neutral');
                const details = pull.statuses
                    .filter((status) => status.tone === 'neutral')
                    .map((status) => status.label);

                return (
                    <div key={pull.url} className={`${row} -mt-1.5 min-h-9 pb-1.5 pl-9`}>
                        <PullRequestIcon className={icon} />
                        <div className="flex min-w-0 items-center gap-2">
                            <Title href={pull.url} small>
                                {withoutKey(pull.title, task.key)}
                            </Title>
                            <Reference>
                                {[`${repositoryName(pull.repository)} #${pull.number}`, ...details].join(' · ')}
                            </Reference>
                        </div>
                        {signal ? <Signal status={signal} /> : <span />}
                        {signal?.tone === 'ready' ? (
                            <a href={pull.url} target="_blank" rel="noreferrer" className={button}>
                                Merge
                            </a>
                        ) : signal?.label.includes('Checks failing') ? (
                            <a href={`${pull.url}/checks`} target="_blank" rel="noreferrer" className={button}>
                                View checks
                            </a>
                        ) : (
                            <span />
                        )}
                    </div>
                );
            })}
        </li>
    );
}

function Title({ href, small = false, children }: { href: string; small?: boolean; children: ReactNode }) {
    return (
        <a
            href={href}
            target="_blank"
            rel="noreferrer"
            className={`min-w-0 truncate text-stone-900 ${small ? 'text-[13px]' : 'text-sm'}`}
        >
            {children}
        </a>
    );
}

function Reference({ children }: { children: ReactNode }) {
    return <span className="flex-none text-xs whitespace-nowrap text-stone-500">{children}</span>;
}

function Signal({ status }: { status: Status }) {
    return (
        <span
            className={`text-xs font-semibold whitespace-nowrap ${status.tone === 'problem' ? 'text-[#f53003]' : 'text-stone-900'}`}
        >
            {status.label}
        </span>
    );
}
