import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { CodeBracketSquareIcon, TicketIcon, ViewColumnsIcon } from '@/components/icons';
import AppLayout from '@/layouts/AppLayout';
import { routes } from '@/lib/routes';
import { useShortcut } from '@/lib/shortcuts';
import type { Client } from '@/types';

interface Tracker {
    state: 'connected' | 'failed' | 'not_set_up' | 'unused';
    summary: string | null;
    error: string | null;
}

interface Props {
    client: Client;
    rail_initials: string;
    counts: { tasks: number; open_pull_requests: number; attention: number; all_tasks: number };
    repos: { id: number; full_name: string; owner: string; name: string; open_pull_requests: number }[];
    github_synced_ago: string | null;
    trackers: { jira: Tracker; trello: Tracker };
    example_key: string;
}

/** The initials the rail makes from a name when none are chosen: "AH" for "Acme Health". */
function madeUpInitials(name: string) {
    const words = name.trim().split(/\s+/).filter(Boolean);
    const letters = words.length > 1 ? words[0][0] + words[1][0] : (words[0] ?? '').slice(0, 2);
    return letters.toUpperCase();
}

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;

export default function Edit({ client, counts, repos, github_synced_ago, trackers, example_key }: Props) {
    const [name, setName] = useState(client.name);
    const [initials, setInitials] = useState(client.initials ?? '');
    const preview = initials.trim().toUpperCase() || madeUpInitials(name);

    useShortcut(['Escape', 'Meta+['], () => router.visit(routes.clients.show(client.id)));

    return (
        <AppLayout title={`${client.name} settings · ynava`} className="settings">
            <div className="header top">
                <h1 className="crumbs">
                    <Link href={routes.clients.show(client.id)} title="Back to tasks (Esc)">
                        {client.name}
                    </Link>
                    <span className="sep" aria-hidden>
                        /
                    </span>
                    Settings
                </h1>
            </div>

            <section className="sec" id="identity">
                <h2>Name</h2>
                <p className="lede">Shown on the client page and, as initials, in the left rail.</p>
                <Form
                    className="card"
                    action={routes.clients.update(client.id)}
                    method="put"
                    errorBag="details"
                    options={{ preserveScroll: true }}
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="fields">
                                <div className="field">
                                    <label htmlFor="name">Client name</label>
                                    <input
                                        id="name"
                                        name="name"
                                        value={name}
                                        onChange={(event) => setName(event.target.value)}
                                        required
                                    />
                                </div>
                                <div className="field">
                                    <label htmlFor="initials">Initials</label>
                                    <input
                                        id="initials"
                                        name="initials"
                                        value={initials}
                                        placeholder={madeUpInitials(name)}
                                        maxLength={3}
                                        onChange={(event) => setInitials(event.target.value)}
                                    />
                                </div>
                                {errors.name && <p className="field-error">{errors.name}</p>}
                                {errors.initials && <p className="field-error">{errors.initials}</p>}
                            </div>
                            <div className="card-foot">
                                <span className="rail-preview">
                                    <span className="rail-item active">{preview}</span>
                                    In the rail
                                </span>
                                <button className="primary" type="submit" disabled={processing}>
                                    Save
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </section>

            <section className="sec" id="repos">
                <h2>Repos</h2>
                <p className="lede">
                    Open PRs from these repos show on the client page. A PR links to a task when its branch or title has
                    its key, like <span className="nowrap">{example_key}</span>.
                </p>
                <div className="card">
                    {repos.length > 0 && (
                        <ul className="list flat">
                            {repos.map((repo) => (
                                <li key={repo.id} className="repo-row">
                                    <CodeBracketSquareIcon />
                                    <a className="key" href={`https://github.com/${repo.full_name}`}>
                                        <span className="owner">{repo.owner}/</span>
                                        {repo.name}
                                    </a>
                                    <span className="info">
                                        {plural(repo.open_pull_requests, 'open PR')}
                                        {github_synced_ago && ` · synced ${github_synced_ago}`}
                                    </span>
                                    <Form
                                        action={routes.repos.destroy(repo.id)}
                                        method="delete"
                                        options={{ preserveScroll: true }}
                                    >
                                        <button
                                            className="remove"
                                            type="submit"
                                            title={`Remove ${repo.full_name}`}
                                            aria-label={`Remove ${repo.full_name}`}
                                        >
                                            ×
                                        </button>
                                    </Form>
                                </li>
                            ))}
                        </ul>
                    )}
                    <Form
                        className={`add-row${repos.length > 0 ? '' : ' first'}`}
                        action={routes.clients.repos(client.id)}
                        method="post"
                        errorBag="repo"
                        resetOnSuccess
                        options={{ preserveScroll: true }}
                    >
                        {({ errors, processing }) => (
                            <>
                                <input
                                    name="full_name"
                                    placeholder="owner/repo, e.g. acme/monorepo"
                                    autoComplete="off"
                                    required
                                />
                                <button className="primary" type="submit" disabled={processing}>
                                    Add repo
                                </button>
                                {errors.full_name && <p className="field-error">{errors.full_name}</p>}
                            </>
                        )}
                    </Form>
                </div>
            </section>

            <section className="sec" id="trackers">
                <h2>Trackers</h2>
                <p className="lede">
                    Where this client&apos;s tasks come from. Add a task by its Jira key or a Trello card link.
                </p>
                <ul className="list">
                    <li className="tracker">
                        <span className="logo">
                            <TicketIcon />
                        </span>
                        <div>
                            <div className="name">Jira</div>
                            <div className="sub">{trackers.jira.summary ?? 'No Jira tasks yet'}</div>
                        </div>
                        <div className="acts">
                            <TrackerState tracker={trackers.jira} name="Jira" />
                        </div>
                    </li>
                    <li className="tracker">
                        <span className="logo">
                            <ViewColumnsIcon />
                        </span>
                        <div>
                            <div className="name">Trello</div>
                            <div className="sub">{trackers.trello.summary ?? 'No Trello cards yet'}</div>
                        </div>
                        <div className="acts">
                            <TrackerState tracker={trackers.trello} name="Trello" />
                            {trackers.trello.state === 'not_set_up' && (
                                <Link className="quiet" href={routes.settings.show()}>
                                    Set up in Settings
                                </Link>
                            )}
                        </div>
                    </li>
                </ul>
            </section>

            <section className="sec" id="danger">
                <div className="card danger-card">
                    <div className="danger-body">
                        <div>
                            <div className="name">Delete {client.name}</div>
                            <div className="sub">
                                Removes its {plural(counts.all_tasks, 'task')} and {plural(repos.length, 'repo')} from
                                ynava. Nothing changes in GitHub, Jira or Trello.
                            </div>
                        </div>
                        <Form action={routes.clients.destroy(client.id)} method="delete">
                            <button className="quiet md danger" type="submit">
                                Delete client
                            </button>
                        </Form>
                    </div>
                </div>
            </section>
        </AppLayout>
    );
}

function TrackerState({ tracker, name }: { tracker: Tracker; name: string }) {
    switch (tracker.state) {
        case 'connected':
            return (
                <span className="sub state">
                    <span className="dot"></span>
                    Connected
                </span>
            );
        case 'failed':
            return (
                <span className="sub state" title={tracker.error ?? undefined}>
                    <span className="dot off"></span>
                    Couldn&apos;t reach {name}
                </span>
            );
        case 'not_set_up':
            return <span className="sub state">Not set up</span>;
        default:
            return null;
    }
}
