import { Badge, Card, Heading, Link, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';

interface Review {
    repository: string;
    number: number;
    title: string;
    url: string;
    author: string | null;
    isDraft: boolean;
    updatedAt: string;
    reason: 'requested' | 'updated';
}

interface Props {
    reviews: Review[];
}

export default function Index({ reviews }: Props) {
    const repositories = Map.groupBy(reviews, (review) => review.repository);

    return (
        <>
            <Head title="Reviews" />

            <main className="mx-auto flex max-w-4xl flex-col gap-8 p-8">
                <header>
                    <Heading size="xl" level={1}>
                        Reviews
                    </Heading>
                    <Text variant="subtle">Pull requests waiting on you, newest activity first.</Text>
                </header>

                {reviews.length === 0 ? (
                    <Card>
                        <Text>Nothing needs your review.</Text>
                    </Card>
                ) : (
                    [...repositories].map(([repository, pulls]) => (
                        <section key={repository} className="flex flex-col gap-3">
                            <Heading size="lg" level={2}>
                                {repository}
                            </Heading>

                            {pulls.map((pull) => (
                                <Card key={pull.url} size="sm" className="flex items-start justify-between gap-4">
                                    <div className="min-w-0">
                                        <Link href={pull.url} external className="font-medium">
                                            #{pull.number} {pull.title}
                                        </Link>
                                        <Text size="sm" variant="subtle">
                                            {pull.author ?? 'unknown'} · updated {formatDate(pull.updatedAt)}
                                        </Text>
                                    </div>

                                    <div className="flex shrink-0 gap-2">
                                        {pull.isDraft && <Badge size="sm">Draft</Badge>}
                                        {pull.reason === 'requested' ? (
                                            <Badge size="sm" color="blue">
                                                Review requested
                                            </Badge>
                                        ) : (
                                            <Badge size="sm" color="amber">
                                                Changed since your review
                                            </Badge>
                                        )}
                                    </div>
                                </Card>
                            ))}
                        </section>
                    ))
                )}
            </main>
        </>
    );
}

function formatDate(timestamp: string): string {
    return new Date(timestamp).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
}
