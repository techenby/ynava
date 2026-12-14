import { Heading } from '@fluxui-dev/react';
import { ArrowLeftIcon } from '@fluxui-dev/react/icons';
import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { outlineButton } from '../components/rows';
import AppLayout from '../layouts/AppLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const [title, description] =
        error.status === 404 ? ['Page not found', "This page doesn't exist or has moved."] : [error.message, null];

    return (
        <>
            <Head title={title} />

            <header>
                <Heading level={1} className="text-[22px] leading-[33px] font-bold text-stone-900">
                    {title}
                </Heading>
                {description && <p className="mt-1 text-sm text-stone-500">{description}</p>}
            </header>

            <Link href="/" className={`${outlineButton} mt-5`}>
                <ArrowLeftIcon className="size-3.5" />
                Home
            </Link>
        </>
    );
}

Error.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
