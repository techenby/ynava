import { Avatar, Heading, Text } from '@fluxui-dev/react';
import { ExclamationCircleIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';

interface Review {
    repository: string;
    number: number;
    title: string;
    url: string;
    reviewUrl: string;
    author: string | null;
    isDraft: boolean;
    updatedAt: string;
    reason: 'requested' | 'updated' | 'open';
}

interface Props {
    reviews: Review[];
}

export default function Index({ reviews }: Props) {
    const updated = reviews.filter((review) => review.reason === 'updated').length;

    return (
        <>
            <Head title="Reviews" />

            <div className="min-h-screen bg-stone-50 text-stone-900">
                <main className="mx-auto max-w-[920px] px-5 pt-6 pb-12">
                    <header>
                        <Heading level={1} className="text-[22px] font-bold text-stone-900">
                            Reviews
                        </Heading>
                        <Text size="sm" className="mt-1 text-stone-500">
                            {count(reviews.length, 'PR')}
                            {updated > 0 && (
                                <>
                                    {' · '}
                                    <span className="text-[#f53003]">{updated} changed since your review</span>
                                </>
                            )}
                        </Text>
                    </header>

                    <h2 className="mt-7 mb-2.5 flex items-center gap-1.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                        <ExclamationCircleIcon className="size-[15px] text-[#f53003]" />
                        Needs your review
                        <span className="font-normal tracking-normal">{reviews.length}</span>
                    </h2>

                    <ul className="divide-y divide-stone-200 rounded-[10px] border border-stone-200 bg-white">
                        {reviews.length === 0 ? (
                            <li className="px-3 py-2.5 text-sm text-stone-500">Nothing needs your review.</li>
                        ) : (
                            reviews.map((review) => <ReviewRow key={review.url} review={review} />)
                        )}
                    </ul>
                </main>
            </div>
        </>
    );
}

function ReviewRow({ review }: { review: Review }) {
    return (
        <li className="flex items-center gap-2.5 px-3 py-[9px] text-[13px]">
            <PullRequestIcon />
            <a href={review.url} target="_blank" rel="noreferrer" className="font-semibold whitespace-nowrap">
                {repositoryName(review.repository)} #{review.number}
            </a>
            <span className="min-w-0 truncate text-sm">{review.title}</span>
            <span className="text-xs whitespace-nowrap">
                {review.reason === 'updated' ? (
                    <span className="text-[#f53003]">Changed since your review</span>
                ) : (
                    <span className="text-stone-500">
                        {review.reason === 'requested' ? 'Review requested' : 'Open'}
                    </span>
                )}
                {review.isDraft && <span className="text-stone-500"> · draft</span>}
            </span>
            <span className="flex-1" />
            <a
                href={review.reviewUrl}
                target="_blank"
                rel="noreferrer"
                className="inline-flex h-[26px] flex-none items-center rounded-md border border-stone-200 px-[9px] text-xs text-stone-500 hover:text-stone-900"
            >
                Review
            </a>
            {review.author && (
                <Avatar size="xs" circle src={`https://github.com/${review.author}.png?size=40`} name={review.author} />
            )}
        </li>
    );
}

function PullRequestIcon() {
    return (
        <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className="size-3.5 flex-none text-stone-500"
        >
            <circle cx="18" cy="18" r="3" />
            <circle cx="6" cy="6" r="3" />
            <path d="M13 6h3a2 2 0 0 1 2 2v7" />
            <line x1="6" x2="6" y1="9" y2="21" />
        </svg>
    );
}

function repositoryName(repository: string): string {
    return repository.split('/').pop() ?? repository;
}

function count(amount: number, noun: string): string {
    return `${amount} ${noun}${amount === 1 ? '' : 's'}`;
}
