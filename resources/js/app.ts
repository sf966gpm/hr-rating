import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import { createApp, h } from 'vue';

void createInertiaApp({
    setup({ el, App, props, plugin }) {
        if (!el) throw new Error('Inertia root element is missing');
        createApp({ render: () => h(App, props) }).use(plugin).mount(el);
    },
    progress: { color: '#16803e' },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
