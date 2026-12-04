import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { routes } from '@/lib/routes';

interface Props {
    client: { id: number; name: string };
    /** "4 tasks · 7 open PRs · 3 need attention", or "Added today" for a new client. */
    meta: ReactNode;
    tab: 'tasks' | 'settings';
    actions?: ReactNode;
}

/** The client's name and counts, with its Tasks and Settings tabs. */
export default function ClientHeader({ client, meta, tab, actions }: Props) {
    return (
        <>
            <div className="header top">
                <div className="grow">
                    <h1>{client.name}</h1>
                    <div className="meta">{meta}</div>
                </div>
                {actions && <div className="actions">{actions}</div>}
            </div>
            <nav id="client-tabs" aria-label={client.name}>
                <Link href={routes.clients.show(client.id)} aria-current={tab === 'tasks' ? 'page' : undefined}>
                    Tasks
                </Link>
                <Link href={routes.clients.edit(client.id)} aria-current={tab === 'settings' ? 'page' : undefined}>
                    Settings
                </Link>
            </nav>
        </>
    );
}

/** "4 tasks · 7 open PRs · 3 need attention". */
export function WorkCounts({
    tasks,
    openPullRequests,
    attention,
}: {
    tasks: number;
    openPullRequests: number;
    attention: number;
}) {
    return (
        <>
            {tasks} task{tasks === 1 ? '' : 's'} · {openPullRequests} open PR{openPullRequests === 1 ? '' : 's'}
            {attention > 0 && (
                <>
                    {' · '}
                    <span className="attn">
                        {attention} need{attention === 1 ? 's' : ''} attention
                    </span>
                </>
            )}
        </>
    );
}
