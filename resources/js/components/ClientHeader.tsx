import type { ReactNode } from 'react';

interface Props {
    client: { id: number; name: string };
    /** "4 tasks · 7 open PRs · 3 without a task", or "Added today" for a new client. */
    meta: ReactNode;
    actions?: ReactNode;
}

/** The client's name and counts, with the page's buttons. */
export default function ClientHeader({ client, meta, actions }: Props) {
    return (
        <div className="header top">
            <div className="grow">
                <h1>{client.name}</h1>
                <div className="meta">{meta}</div>
            </div>
            {actions && <div className="actions">{actions}</div>}
        </div>
    );
}

/** "4 tasks · 7 open PRs · 3 without a task". */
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
                    <span>{attention} without a task</span>
                </>
            )}
        </>
    );
}
