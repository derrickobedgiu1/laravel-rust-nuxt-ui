import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import ui from '@nuxt/ui/vue-plugin';
import RootLayout from '@/layouts/RootLayout.vue';

void createInertiaApp({
    serverHead: true,
    layout: () => RootLayout,
    withApp: (app) => {
        app.use(ui);
    },
    progress: {
        color: '#4B5563',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
