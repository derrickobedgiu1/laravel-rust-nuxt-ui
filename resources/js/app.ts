import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import ui from '@nuxt/ui/vue-plugin';
import AppLayout from '@/layouts/AppLayout.vue';
import AuthLayout from '@/layouts/AuthLayout.vue';
import RootLayout from '@/layouts/RootLayout.vue';
import SettingsLayout from '@/layouts/settings/Layout.vue';
import { initializeFlashToast } from '@/lib/flashToast';

void createInertiaApp({
    serverHead: true,
    layout: (name) => {
        switch (true) {
            case name === 'Welcome' || name === 'Error':
                return RootLayout;
            case name.startsWith('auth/'):
                return [RootLayout, AuthLayout];
            case name.startsWith('settings/'):
                return [RootLayout, AppLayout, SettingsLayout];
            default:
                return [RootLayout, AppLayout];
        }
    },
    withApp: (app) => {
        app.use(ui);
    },
    progress: {
        color: '#4B5563',
    },
});

initializeFlashToast();

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
