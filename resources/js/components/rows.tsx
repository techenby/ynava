import type { ReactNode } from 'react';

/** Title and reference on the left; a signal and an action in fixed columns on the right, so they scan down. */
export const row = 'grid grid-cols-[14px_minmax(0,1fr)_124px_104px] items-center gap-x-2.5 px-3 text-[13px]';

export const rowIcon = 'size-3.5 text-stone-500';

export const outlineButton =
    'inline-flex h-[26px] items-center gap-1.5 justify-self-end rounded-md border border-stone-200 bg-white px-[9px] text-xs whitespace-nowrap text-stone-500 hover:text-stone-900';

export function RowTitle({ href, small = false, children }: { href: string; small?: boolean; children: ReactNode }) {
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

export function Reference({ children }: { children: ReactNode }) {
    return <span className="flex-none text-xs whitespace-nowrap text-stone-500">{children}</span>;
}
