import type { ReactNode } from 'react';

interface Props {
    empty: string;
    error?: string | null;
    children: ReactNode[];
}

/** A card of divided rows, which says so when it has none, or why its source couldn't load them. */
export default function List({ empty, error = null, children }: Props) {
    return (
        <ul className="divide-y divide-stone-200 overflow-hidden rounded-[10px] border border-stone-200 bg-white">
            {error !== null ? (
                <li className="px-3 py-2.5 text-sm text-[#f53003]">{error}</li>
            ) : children.length === 0 ? (
                <li className="px-3 py-2.5 text-sm text-stone-500">{empty}</li>
            ) : (
                children
            )}
        </ul>
    );
}
