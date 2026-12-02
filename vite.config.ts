import inertia from '@inertiajs/vite';
import ui from '@nuxt/ui/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            'auto-imports.d.ts',
            'components.d.ts',
        ],
        options: { denyWarnings: true, typeAware: true },
    },
    fmt: {
        printWidth: 80,
        tabWidth: 4,
        singleQuote: true,
        semi: true,
        singleAttributePerLine: false,
        htmlWhitespaceSensitivity: 'css',
        ignorePatterns: ['**/*.md', 'resources/views/**', '.github/**'],
        sortTailwindcss: {
            stylesheet: 'resources/css/app.css',
        },
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        vue({
            template: {
                transformAssetUrls: {
                    base: null,
                    includeAbsolute: false,
                },
            },
        }),
        ui({
            router: 'inertia',
            icon: {
                clientBundle: { scan: true },
            },
            ui: {
                colors: {
                    neutral: 'neutral',
                },
                input: { defaultVariants: { variant: 'subtle' } },
                select: { defaultVariants: { variant: 'subtle' } },
                textarea: { defaultVariants: { variant: 'subtle' } },
                selectMenu: { defaultVariants: { variant: 'subtle' } },
                inputMenu: { defaultVariants: { variant: 'subtle' } },
                inputNumber: { defaultVariants: { variant: 'subtle' } },
                inputTags: { defaultVariants: { variant: 'subtle' } },
                inputDate: { defaultVariants: { variant: 'subtle' } },
                inputTime: { defaultVariants: { variant: 'subtle' } },
                pinInput: { defaultVariants: { variant: 'subtle' } },
            },
        }),
    ]),
    ssr: {
        noExternal: ['@nuxt/ui'],
    },
    server: {
        host: 'localhost',
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**', '**/.agents/**'] },
    },
});
