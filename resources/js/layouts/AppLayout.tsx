import { ClipboardDocumentCheckIcon, FolderIcon, HomeIcon } from '@fluxui-dev/react/icons';
import { Link, usePage } from '@inertiajs/react';
import type { ComponentType, ReactNode } from 'react';

import { PullRequestIcon } from '../components/pull-requests';

const sections: { href: string; label: string; icon: ComponentType<{ className?: string }> }[] = [
    { href: '/', label: 'Home', icon: HomeIcon },
    { href: '/pull-requests', label: 'Pull requests', icon: RailPullRequestIcon },
    { href: '/tasks', label: 'Tasks', icon: ClipboardDocumentCheckIcon },
    { href: '/projects', label: 'Projects', icon: FolderIcon },
];

/** `wide` gives pages like a pull request's diff the whole window rather than a reading column. */
export default function AppLayout({ children, wide = false }: { children: ReactNode; wide?: boolean }) {
    const { url } = usePage();

    return (
        <div className="flex min-h-screen bg-stone-50 text-stone-900">
            <nav className="sticky top-0 flex h-screen w-[72px] flex-none flex-col items-center gap-2.5 border-r border-stone-200 bg-white py-3.5">
                {sections.map(({ href, label, icon: Icon }) => {
                    const active = href === '/' ? url === '/' : url.startsWith(href);

                    return (
                        <Link
                            key={href}
                            href={href}
                            prefetch={['mount', 'hover']}
                            cacheFor={['30s', '5m']}
                            title={label}
                            aria-current={active ? 'page' : undefined}
                            className={`grid size-10 place-items-center rounded-[10px] ${
                                active
                                    ? 'bg-linear-135 from-[#FF7DB4] to-[#654EA3] text-white'
                                    : 'text-stone-500 hover:bg-stone-100'
                            }`}
                        >
                            <Icon className="size-5" />
                        </Link>
                    );
                })}
            </nav>

            <main className={`mx-auto w-full px-5 pt-6 pb-12 ${wide ? 'max-w-[1400px]' : 'max-w-[920px]'}`}>
                {children}
            </main>
        </div>
    );
}

function RailPullRequestIcon({ className }: { className?: string }) {
    return <PullRequestIcon className={`shrink-0 ${className ?? ''}`} strokeWidth={1.75} />;
}
