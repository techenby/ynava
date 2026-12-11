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

// Starting an agent changes what the other pages show, so their prefetched copies are out of date.
router.on('start', (event) => {
    if (event.detail.visit.method !== 'get') {
        router.flushAll();
    }
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
