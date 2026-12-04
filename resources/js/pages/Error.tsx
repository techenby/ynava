import AppLayout from '@/layouts/AppLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <AppLayout title={`${error.status} · ynava`}>
            <div className="header">
                <h1>{error.status}</h1>
            </div>
            <p className="muted">{error.message}</p>
        </AppLayout>
    );
}
