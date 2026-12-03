import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { writeFileSync } from 'node:fs';
import { fileURLToPath, URL } from 'node:url';
import { defineConfig, lazyPlugins } from 'vite-plus';

const appUrl = new URL(process.env.APP_URL || 'http://localhost:8000');
const hmrHost = process.env.VITE_HMR_HOST || appUrl.hostname;
const hmrAppUrl = new URL(appUrl);
hmrAppUrl.hostname = hmrHost;
const proxied = process.env.VITE_DEV_PROXY === 'true';
const proxyBase = '/__vite/';

export default defineConfig(({ command }) => ({
    base: proxied && command === 'serve' ? proxyBase : undefined,
    resolve: { alias: { '@': fileURLToPath(new URL('./resources/js', import.meta.url)) } },
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
            transformOnServe: (code, url) => (proxied ? code.replaceAll(`${url}/`, '/') : code),
        }),
        {
            name: 'compose-vite-hot-url',
            apply: 'serve',
            enforce: 'post',
            configureServer(server) {
                if (proxied) {
                    // Laravel reads this file to generate the browser's asset URLs.
                    server.httpServer?.once('listening', () => writeFileSync('public/hot', proxyBase.slice(0, -1)));
                }
            },
        },
        inertia(),
        vue(),
        tailwindcss(),
    ]),
    server: {
        host: proxied ? '0.0.0.0' : 'localhost',
        port: 5173,
        strictPort: true,
        hmr: proxied ? undefined : { host: hmrHost },
        cors: proxied ? false : {
            origin: [...new Set([appUrl.origin, hmrAppUrl.origin, 'http://localhost:8000', 'http://127.0.0.1:8000'])],
        },
        watch: {
            // Container bind mounts may not forward filesystem events to Vite.
            usePolling: process.env.VITE_USE_POLLING === 'true',
            ignored: ['**/storage/**', '**/target/**'],
        },
    },
}));
