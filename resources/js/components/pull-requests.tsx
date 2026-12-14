export interface Status {
    label: string;
    tone: 'neutral' | 'problem' | 'ready';
}

export interface PullRequest {
    repository: string;
    number: number;
    title: string;
    url: string;
    author: string | null;
    updatedAt: string;
    statuses: Status[];
}

const tones: Record<Status['tone'], string> = {
    neutral: 'text-stone-500',
    problem: 'text-[#f53003]',
    ready: 'font-semibold text-stone-900',
};

/** One status on its own, in a row's status column. */
export function Signal({ status }: { status: Status }) {
    return <span className={`text-xs whitespace-nowrap ${tones[status.tone]}`}>{status.label}</span>;
}

export function Statuses({ statuses }: { statuses: Status[] }) {
    return (
        <span className="text-xs whitespace-nowrap">
            {statuses.map((status, index) => (
                <span key={status.label} className={tones[status.tone]}>
                    {index > 0 && <span className="font-normal text-stone-500"> · </span>}
                    {status.label}
                </span>
            ))}
        </span>
    );
}

export function PullRequestIcon({ className = 'size-3.5 flex-none text-stone-500', strokeWidth = 2 }) {
    return (
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={strokeWidth}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className={className}
        >
            <circle cx="18" cy="18" r="3" />
            <circle cx="6" cy="6" r="3" />
            <path d="M13 6h3a2 2 0 0 1 2 2v7" />
            <line x1="6" x2="6" y1="9" y2="21" />
        </svg>
    );
}

/** A draft pull request: the same shape, with a dashed stem for the part not yet ready. */
export function DraftPullRequestIcon({ className = 'size-3.5 flex-none text-stone-500' }) {
    return (
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth={2}
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className={className}
        >
            <circle cx="18" cy="18" r="3" />
            <circle cx="6" cy="6" r="3" />
            <path d="M18 6V5" />
            <path d="M18 11v-1" />
            <line x1="6" x2="6" y1="9" y2="21" />
        </svg>
    );
}

/** The pull request's title without the task key it starts with, like "AC-184: ", when it's shown under that task. */
export function withoutKey(title: string, key: string): string {
    const prefix = new RegExp(`^\\s*\\[?${key.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\]?\\s*[:\\-–—]?\\s*`, 'i');

    return title.replace(prefix, '') || title;
}

export function repositoryName(repository: string): string {
    return repository.split('/').pop() ?? repository;
}
