import { Form, Link, router } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

import {
    ArrowPathMicroIcon,
    ChevronDownMicroIcon,
    Cog6ToothMicroIcon,
    EllipsisHorizontalIcon,
    ExclamationCircleIcon,
    PlusMicroIcon,
} from '@/components/icons';
import PullRequestIcon from '@/components/PullRequestIcon';
import AppLayout from '@/layouts/AppLayout';
import { routes } from '@/lib/routes';
import type { Client, Filters, PullRequestRow, Repo, TaskRow, WorkList } from '@/types';

interface Props {
    client: Client;
    repos: Repo[];
    work: WorkList;
    filters: Filters;
    is_syncing: boolean;
    sources: string;
    synced_ago: string | null;
    example_key: string;
}

const STATUSES: [string, string][] = [
    ['attention', 'Needs attention'],
    ['in_review', 'In review'],
    ['in_progress', 'In progress'],
    ['to_do', 'To do'],
];

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;

export default function Show({ client, repos, work, filters, is_syncing, sources, synced_ago, example_key }: Props) {
    const [isAddingTask, setIsAddingTask] = useState(false);

    // While a sync runs in the background, keep picking up what it has done so far...
    useEffect(() => {
        if (!is_syncing) return;
        const timer = setInterval(() => router.reload(), 4000);
        return () => clearInterval(timer);
    }, [is_syncing]);

    const filter = (name: keyof Filters, value: string) =>
        router.get(
            routes.clients.show(client.id),
            { ...filters, [name]: value || undefined },
            { preserveState: true, preserveScroll: true },
        );
    const hasFilters = Boolean(filters.assignee || filters.status || filters.repo);
    const hasTasks = work.groups.some((group) => group.tasks.length > 0);

    return (
        <AppLayout title={`${client.name} · ynava`}>
            <div className="header top">
                <div className="grow">
                    <h1>{client.name}</h1>
                    <div className="meta">
                        {plural(work.task_count, 'task')} · {work.open_pull_request_count} open PR
                        {work.open_pull_request_count === 1 ? '' : 's'}
                        {work.attention_count > 0 && (
                            <>
                                {' · '}
                                <span className="attn">
                                    {work.attention_count} need{work.attention_count === 1 ? 's' : ''} attention
                                </span>
                            </>
                        )}
                    </div>
                </div>
                <div className="actions">
                    <Link className="quiet md" href={routes.clients.edit(client.id)}>
                        <Cog6ToothMicroIcon />
                        Client settings
                    </Link>
                    <button className="primary md" type="button" onClick={() => setIsAddingTask(true)}>
                        <PlusMicroIcon />
                        Add task
                    </button>
                </div>
            </div>

            <Form
                className={`add add-task${isAddingTask ? ' open' : ''}`}
                action={routes.clients.tasks(client.id)}
                method="post"
                errorBag="task"
                resetOnSuccess
                onError={() => setIsAddingTask(true)}
            >
                {({ errors }) => (
                    <>
                        <input
                            className="grow"
                            name="ticket"
                            placeholder="Jira ticket (ABC-123) or Trello card link"
                            autoComplete="off"
                            required
                        />
                        <button className="primary" type="submit">
                            Add task
                        </button>
                        {errors.ticket && <p className="field-error">{errors.ticket}</p>}
                    </>
                )}
            </Form>

            <div id="toolbar">
                <form onSubmit={(event) => event.preventDefault()}>
                    <FilterSelect
                        label="Assignee"
                        value={filters.assignee}
                        onChange={(value) => filter('assignee', value)}
                    >
                        <option value="">Anyone</option>
                        {work.assignees.map((assignee) => (
                            <option key={assignee} value={assignee}>
                                {assignee}
                            </option>
                        ))}
                    </FilterSelect>
                    <FilterSelect label="Status" value={filters.status} onChange={(value) => filter('status', value)}>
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
                        onChange={(value) => filter('repo', value)}
                    >
                        <option value="">All</option>
                        {repos.map((repo) => (
                            <option key={repo.id} value={repo.id}>
                                {repo.name}
                            </option>
                        ))}
                    </FilterSelect>
                </form>
                <Form className="sync" action={routes.clients.syncs(client.id)} method="post">
                    <button type="submit" title="Sync now">
                        <ArrowPathMicroIcon />
                        {is_syncing
                            ? `Syncing with ${sources}…`
                            : synced_ago
                              ? `Synced with ${sources} ${synced_ago}`
                              : `Sync with ${sources}`}
                    </button>
                </Form>
            </div>

            {work.is_empty ? (
                <ul className="list">
                    <li className="empty">
                        {hasFilters
                            ? 'Nothing matches these filters.'
                            : 'No tasks or open pull requests yet. Add a task, or add repos in Client settings.'}
                    </li>
                </ul>
            ) : (
                <ul className="list" id="work">
                    {work.attention.length > 0 && (
                        <li>
                            <div className="group">
                                <ExclamationCircleIcon />
                                Needs attention <span className="count">{work.attention.length}</span>
                            </div>
                            {work.attention.map((pullRequest) => (
                                <div key={pullRequest.id} className="attn-row">
                                    <PullRequestIcon state={pullRequest.state} />
                                    <PullRequestNumber pullRequest={pullRequest} />
                                    <span className="pr-title">{pullRequest.title}</span>
                                    <SignalText pullRequest={pullRequest} />
                                    <div className="row-actions">
                                        {hasTasks && (
                                            <select
                                                className="quiet"
                                                aria-label="Link task"
                                                value=""
                                                onChange={(event) =>
                                                    router.patch(
                                                        routes.pullRequests.update(pullRequest.id),
                                                        { task_id: Number(event.target.value) },
                                                        { preserveScroll: true },
                                                    )
                                                }
                                            >
                                                <option value="" disabled>
                                                    Link task
                                                </option>
                                                {work.groups.flatMap((group) =>
                                                    group.tasks.map((task) => (
                                                        <option key={task.id} value={task.id}>
                                                            {task.label} · {task.title}
                                                        </option>
                                                    )),
                                                )}
                                            </select>
                                        )}
                                        <Menu>
                                            <Form
                                                action={routes.pullRequests.destroy(pullRequest.id)}
                                                method="delete"
                                                options={{ preserveScroll: true }}
                                            >
                                                <button className="danger" type="submit">
                                                    Remove
                                                </button>
                                            </Form>
                                        </Menu>
                                    </div>
                                    {pullRequest.author && (
                                        <img
                                            className="avatar sm"
                                            src={`https://github.com/${pullRequest.author}.png?size=40`}
                                            alt={pullRequest.author}
                                            title={pullRequest.author}
                                        />
                                    )}
                                </div>
                            ))}
                        </li>
                    )}

                    {work.groups
                        .filter((group) => group.tasks.length > 0)
                        .map((group) => (
                            <li key={group.stage}>
                                <div className="group">
                                    <span className={`st ${group.stage}`}></span>
                                    {group.label} <span className="count">{group.tasks.length}</span>
                                    <button
                                        className="group-add"
                                        type="button"
                                        aria-label="Add task"
                                        onClick={() => setIsAddingTask(true)}
                                    >
                                        <PlusMicroIcon />
                                    </button>
                                </div>
                                {group.tasks.map((task) => (
                                    <Task key={task.id} task={task} unlinked={work.unlinked} />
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
                                <span key={repo.id}>
                                    {index > 0 && (index === repos.length - 1 ? ' and ' : ', ')}
                                    <b>{repo.name}</b>
                                </span>
                            ))}
                            . PRs link to a task when their branch or title has its key, like {example_key}.
                        </>
                    ) : (
                        'No repos yet, so no pull requests come in.'
                    )}
                </span>
                <Link href={routes.clients.edit(client.id)}>Manage repos</Link>
            </p>
        </AppLayout>
    );
}

function Task({ task, unlinked }: { task: TaskRow; unlinked: PullRequestRow[] }) {
    return (
        <>
            <div className="task">
                <span className={`st ${task.stage}`}></span>
                {task.url ? (
                    <a className="key" href={task.url}>
                        {task.label}
                    </a>
                ) : (
                    <span className="key">{task.label}</span>
                )}
                <span className="title">{task.title}</span>
                <div className="row-actions">
                    <Menu>
                        <Form action={routes.tasks.sync(task.id)} method="post" options={{ preserveScroll: true }}>
                            <button type="submit">Refresh</button>
                        </Form>
                        <Form action={routes.tasks.destroy(task.id)} method="delete" options={{ preserveScroll: true }}>
                            <button className="danger" type="submit">
                                Remove
                            </button>
                        </Form>
                    </Menu>
                </div>
                <Avatar task={task} />
            </div>
            {task.pull_requests.length > 0 ? (
                <ul className="prs">
                    {task.pull_requests.map((pullRequest) => (
                        <li key={pullRequest.id} className="pr">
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
                    {unlinked.length > 0 && (
                        <select
                            className="quiet"
                            aria-label="Link PR"
                            value=""
                            onChange={(event) =>
                                router.post(
                                    routes.tasks.pullRequests(task.id),
                                    { pull_request_id: Number(event.target.value) },
                                    { preserveScroll: true },
                                )
                            }
                        >
                            <option value="" disabled>
                                Link PR
                            </option>
                            {unlinked.map((pullRequest) => (
                                <option key={pullRequest.id} value={pullRequest.id}>
                                    {pullRequest.repo_name} #{pullRequest.number} · {pullRequest.title}
                                </option>
                            ))}
                        </select>
                    )}
                </div>
            )}
        </>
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

function PullRequestNumber({ pullRequest }: { pullRequest: PullRequestRow }) {
    return (
        <a className="pr-number" href={pullRequest.url}>
            {pullRequest.repo_name} #{pullRequest.number}
        </a>
    );
}

function SignalText({ pullRequest }: { pullRequest: PullRequestRow }) {
    return <span className={`signal${pullRequest.signal.is_bad ? ' bad' : ''}`}>{pullRequest.signal.text}</span>;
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

function Menu({ children }: { children: ReactNode }) {
    return (
        <details className="menu">
            <summary className="more" aria-label="More">
                <EllipsisHorizontalIcon />
            </summary>
            <div className="menu-panel">{children}</div>
        </details>
    );
}
