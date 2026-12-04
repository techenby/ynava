import { Form } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import { routes } from '@/lib/routes';
import type { Client, Repo } from '@/types';

interface Props {
    client: Client;
    repos: Repo[];
    tasks: { id: number; label: string }[];
}

export default function Edit({ client, repos, tasks }: Props) {
    return (
        <AppLayout title={`${client.name} settings · ynava`}>
            <div className="header top">
                <div className="grow">
                    <h1>{client.name}</h1>
                    <div className="meta">Client settings</div>
                </div>
            </div>

            <h2>Repos</h2>
            {repos.length > 0 && (
                <div className="repos">
                    {repos.map((repo) => (
                        <span key={repo.id} className="chip">
                            <a href={`https://github.com/${repo.full_name}`} title={repo.full_name}>
                                {repo.name}
                            </a>
                            <Form action={routes.repos.destroy(repo.id)} method="delete">
                                <button type="submit" aria-label={`Remove ${repo.full_name}`}>
                                    ×
                                </button>
                            </Form>
                        </span>
                    ))}
                </div>
            )}
            <Form className="add" action={routes.clients.repos(client.id)} method="post" errorBag="repo" resetOnSuccess>
                {({ errors }) => (
                    <>
                        <input
                            className="grow"
                            name="full_name"
                            placeholder="owner/repo, e.g. acme/monorepo"
                            autoComplete="off"
                            required
                        />
                        <button className="primary" type="submit">
                            Add repo
                        </button>
                        {errors.full_name && <p className="field-error">{errors.full_name}</p>}
                    </>
                )}
            </Form>

            <h2>Add a pull request</h2>
            {repos.length > 0 ? (
                <>
                    <Form
                        className="add"
                        action={routes.clients.pullRequests(client.id)}
                        method="post"
                        errorBag="pull_request"
                        resetOnSuccess
                    >
                        {({ errors }) => (
                            <>
                                <select name="repo_id" required>
                                    {repos.map((repo) => (
                                        <option key={repo.id} value={repo.id}>
                                            {repo.name}
                                        </option>
                                    ))}
                                </select>
                                <input
                                    className="number"
                                    name="number"
                                    placeholder="PR #"
                                    inputMode="numeric"
                                    autoComplete="off"
                                    required
                                />
                                <select name="task_id" defaultValue="">
                                    <option value="">No ticket</option>
                                    {tasks.map((task) => (
                                        <option key={task.id} value={task.id}>
                                            {task.label}
                                        </option>
                                    ))}
                                </select>
                                <button className="primary" type="submit">
                                    Add PR
                                </button>
                                {(['repo_id', 'number', 'task_id'] as const).map(
                                    (field) =>
                                        errors[field] && (
                                            <p key={field} className="field-error">
                                                {errors[field]}
                                            </p>
                                        ),
                                )}
                            </>
                        )}
                    </Form>
                    <p className="muted">
                        Open pull requests come in by themselves when ynava syncs; add one here only if it isn&apos;t
                        picked up.
                    </p>
                </>
            ) : (
                <p className="muted">Add a repo first.</p>
            )}

            <h2>Delete client</h2>
            <Form action={routes.clients.destroy(client.id)} method="delete">
                <button className="quiet danger" type="submit">
                    Delete {client.name}
                </button>
            </Form>
        </AppLayout>
    );
}
