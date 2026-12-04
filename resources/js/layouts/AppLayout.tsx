import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Cog6ToothIcon, HomeIcon, PlusIcon } from '@/components/icons';
import { routes } from '@/lib/routes';
import type { SharedProps } from '@/types';

export default function AppLayout({
    title,
    className,
    children,
}: {
    title: string;
    className?: string;
    children: ReactNode;
}) {
    const { rail, status, error } = usePage<SharedProps>().props;

    return (
        <>
            <Head title={title} />
            <nav className="rail" aria-label="Clients">
                <Link
                    className={`rail-item icon${rail.is_home ? ' active' : ''}`}
                    href={routes.clients.index()}
                    title="Home"
                    aria-current={rail.is_home ? 'page' : undefined}
                >
                    <HomeIcon />
                </Link>
                <span className="rail-sep"></span>
                {rail.clients.map((client) => (
                    <Link
                        key={client.id}
                        className={`rail-item${client.is_current ? ' active' : ''}`}
                        href={routes.clients.show(client.id)}
                        title={client.name}
                        aria-current={client.is_current ? 'page' : undefined}
                    >
                        {client.initials}
                    </Link>
                ))}
                <Link className="rail-item add" href={`${routes.clients.index()}#add-client`} title="Add client">
                    <PlusIcon />
                </Link>
                <Link
                    className={`rail-item icon rail-foot${rail.is_settings ? ' active' : ''}`}
                    href={routes.settings.show()}
                    title="Settings"
                    aria-current={rail.is_settings ? 'page' : undefined}
                >
                    <Cog6ToothIcon />
                </Link>
            </nav>
            <main className={className}>
                {status && <div className="flash">{status}</div>}
                {error && <div className="alert">{error}</div>}
                {children}
            </main>
        </>
    );
}
