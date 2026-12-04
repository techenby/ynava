import { Form, Link } from '@inertiajs/react';

import AppLayout from '@/layouts/AppLayout';
import { routes } from '@/lib/routes';

interface ClientListItem {
    id: number;
    name: string;
    repos_count: number;
    tasks_count: number;
}

const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`;

export default function Index({ clients }: { clients: ClientListItem[] }) {
    return (
        <AppLayout title="ynava">
            <div className="header">
                <h1>Clients</h1>
            </div>

            <h2>Add a client</h2>
            <Form className="add" action={routes.clients.store()} method="post" errorBag="client" resetOnSuccess>
                {({ errors }) => (
                    <>
                        <input
                            className="grow"
                            id="add-client"
                            name="name"
                            placeholder="Client name"
                            autoComplete="off"
                            required
                        />
                        <button className="primary" type="submit">
                            Add client
                        </button>
                        {errors.name && <p className="field-error">{errors.name}</p>}
                    </>
                )}
            </Form>

            <h2>All clients</h2>
            <ul className="list">
                {clients.map((client) => (
                    <li key={client.id} className="row">
                        <Link className="key grow" href={routes.clients.show(client.id)}>
                            {client.name}
                        </Link>
                        <span className="muted">
                            {plural(client.repos_count, 'repo')} · {plural(client.tasks_count, 'task')}
                        </span>
                    </li>
                ))}
                {clients.length === 0 && <li className="empty">No clients yet.</li>}
            </ul>
        </AppLayout>
    );
}
