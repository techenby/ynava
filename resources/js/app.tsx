import '../css/app.css';
import { FluxProvider } from '@fluxui-dev/react/inertia';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#654EA3',
    },
    withApp: (app) => <FluxProvider>{app}</FluxProvider>,
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
