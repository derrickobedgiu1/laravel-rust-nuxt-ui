import inertia from '@inertiajs/vite';
import ui from '@nuxt/ui/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { execFile } from 'node:child_process';
import { mkdir, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import type { Plugin } from 'vite';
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
            'resources/js/actions/**',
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
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            'resources/js/actions/**',
            '.github/**',
        ],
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
        routes(),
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

const ACTIONS_DIR = 'resources/js/actions';
const HANDLERS = 'app::http::handlers::';
const METHODS = ['get', 'post', 'put', 'patch', 'delete'];

type RouteEntry = { methods: string[]; uri: string; handler: string };

/**
 * Writes a helper for each route handler to resources/js/actions, from
 * `route:list --json`, so the frontend links to the routes Rust defines.
 * Runs while `vite dev` does, or once with `npm run routes:generate`.
 */
function routes(): Plugin {
    let running: Promise<void> | undefined;
    let pending = false;
    let timer: ReturnType<typeof setTimeout> | undefined;

    return {
        name: 'laravel-rust-routes',
        apply: 'serve',
        configureServer(server) {
            const logger = server.config.logger;

            const regenerate = () => {
                if (running) {
                    pending = true;
                    return;
                }

                running = generateRoutes()
                    .then((changed) => {
                        if (changed.length > 0) {
                            logger.info(
                                `routes: updated ${changed.join(', ')}`,
                            );
                        }
                    })
                    // A Rust file that doesn't compile yet keeps the previous helpers...
                    .catch((error: Error) =>
                        logger.warn(
                            `routes: couldn't read the routes, so the helpers in ${ACTIONS_DIR} are unchanged.\n${error.message.trim()}`,
                        ),
                    )
                    .finally(() => {
                        running = undefined;

                        if (pending) {
                            pending = false;
                            regenerate();
                        }
                    });
            };

            regenerate();

            server.watcher.add(['src/routes', 'src/http/handlers']);
            server.watcher.on('all', (_event, file) => {
                if (
                    !/src[\\/](routes|http[\\/]handlers)[\\/].*\.rs$/.test(file)
                ) {
                    return;
                }

                clearTimeout(timer);
                timer = setTimeout(regenerate, 300);
            });
        },
    };
}

async function generateRoutes(): Promise<string[]> {
    const { stdout } = await promisify(execFile)(
        'cargo',
        ['run', '--quiet', '--', 'route:list', '--json'],
        { maxBuffer: 16 * 1024 * 1024 },
    );

    const files = new Map<string, Map<string, string>>();

    for (const entry of JSON.parse(stdout) as RouteEntry[]) {
        if (!entry.handler.startsWith(HANDLERS)) {
            continue;
        }

        const method = entry.methods
            .map((name) => name.toLowerCase())
            .find((name) => METHODS.includes(name));

        if (!method) {
            continue;
        }

        const segments = entry.handler.slice(HANDLERS.length).split('::');
        const name = segments.pop() as string;
        const file = `${segments.join('/')}.ts`;
        const helpers = files.get(file) ?? new Map<string, string>();

        if (!helpers.has(name)) {
            helpers.set(name, helper(name, method, entry.uri));
        }

        files.set(file, helpers);
    }

    const changed: string[] = [];

    for (const [file, helpers] of files) {
        if (
            await writeIfChanged(path.join(ACTIONS_DIR, file), source(helpers))
        ) {
            changed.push(file);
        }
    }

    for (const file of await existingFiles(ACTIONS_DIR)) {
        if (!files.has(file)) {
            await rm(path.join(ACTIONS_DIR, file));
            changed.push(`${file} (removed)`);
        }
    }

    return changed;
}

function helper(name: string, method: string, uri: string): string {
    const params = [...uri.matchAll(/\{\*?(\w+)(\?)?\}/g)].map(
        ([, param, optional]) =>
            `${param.replace(/_(\w)/g, (_, letter: string) => letter.toUpperCase())}${optional ? '?' : ''}: Param`,
    );

    const types =
        params.length > 0 ? `<'${method}', [${params.join(', ')}]>` : '';

    return `/** ${method.toUpperCase()} ${uri} */\nexport const ${name} = route${types}('${method}', '${uri}');`;
}

function source(helpers: Map<string, string>): string {
    const usesParams = [...helpers.values()].some((code) =>
        code.includes('Param]'),
    );
    const imports = usesParams ? '{ route, type Param }' : '{ route }';

    return [
        '// Generated from `route:list --json` by vite.config.ts. Do not edit.',
        `import ${imports} from '@/lib/route';`,
        '',
        [...helpers.values()].join('\n\n'),
        '',
        `export default { ${[...helpers.keys()].join(', ')} };`,
        '',
    ].join('\n');
}

async function writeIfChanged(
    file: string,
    contents: string,
): Promise<boolean> {
    const current = await readFile(file, 'utf8').catch(() => undefined);

    if (current === contents) {
        return false;
    }

    await mkdir(path.dirname(file), { recursive: true });
    await writeFile(file, contents);

    return true;
}

async function existingFiles(dir: string): Promise<string[]> {
    const entries = await readdir(dir, {
        recursive: true,
        withFileTypes: true,
    }).catch(() => []);

    return entries
        .filter((entry) => entry.isFile() && entry.name.endsWith('.ts'))
        .map((entry) =>
            path
                .relative(dir, path.join(entry.parentPath, entry.name))
                .split(path.sep)
                .join('/'),
        );
}

if (
    process.argv[1] &&
    path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
    generateRoutes()
        .then((changed) =>
            console.log(
                changed.length > 0
                    ? `Updated ${changed.join(', ')}`
                    : 'Routes are up to date.',
            ),
        )
        .catch((error: Error) => {
            console.error(error.message);
            process.exitCode = 1;
        });
}
