<script setup lang="ts">
import { usePage, Link } from '@inertiajs/vue3';
import { ClipboardList, LayoutDashboard, Plus, ShieldCheck } from '@lucide/vue';

defineProps<{
    active: 'recruiters' | 'reviews' | 'criteria';
    title: string;
}>();

const page = usePage();
</script>

<template>
    <div class="min-h-screen bg-[#f5f8f6] text-[#17251e]">
        <aside
            class="fixed inset-y-0 left-0 z-20 hidden w-[228px] flex-col border-r border-[#e0e7e2] bg-[#fbfdfb] px-4 py-6 lg:flex"
        >
            <Link href="/" class="mb-9 flex items-center gap-3 px-2 text-[19px] font-bold tracking-tight">
                <span class="grid size-9 place-items-center rounded-xl bg-[#16803e] text-white"
                    ><ShieldCheck class="size-5"
                /></span>
                hr-rating
            </Link>
            <p class="mb-2 px-3 text-[11px] font-semibold uppercase tracking-[.12em] text-[#829087]">Рабочая область</p>
            <nav class="grid gap-1" aria-label="Основная навигация">
                <Link href="/" class="nav-item" :class="{ 'nav-item-active': active === 'recruiters' }"
                    ><LayoutDashboard class="size-[18px]" />Рекрутеры</Link
                >
                <Link href="/reviews/create" class="nav-item" :class="{ 'nav-item-active': active === 'reviews' }"
                    ><Plus class="size-[18px]" />Оценить рекрутера</Link
                >
                <Link href="/criteria" class="nav-item" :class="{ 'nav-item-active': active === 'criteria' }"
                    ><ClipboardList class="size-[18px]" />Критерии</Link
                >
            </nav>
            <div class="mt-auto border-t border-[#e0e7e2] px-2 pt-4 text-xs">
                <p class="flex items-center gap-2 font-medium">
                    <span class="size-2 rounded-full bg-[#22a35a]"></span>Личный реестр
                </p>
                <p class="mt-1 text-[#829087]">Оценка качества взаимодействия</p>
            </div>
        </aside>

        <div class="min-w-0 lg:pl-[228px]">
            <header class="sticky top-0 z-10 border-b border-[#e0e7e2] bg-white/95 backdrop-blur">
                <div class="flex h-16 items-center justify-between px-4 sm:px-7">
                    <div class="flex items-center gap-3 text-sm text-[#718078]">
                        <span class="font-bold text-[#16803e] lg:hidden">hr-rating</span>
                        <span class="hidden lg:inline">hr-rating</span><span>/</span
                        ><strong class="font-semibold text-[#17251e]">{{ title }}</strong>
                    </div>
                    <span class="rounded-md border border-[#e0e7e2] px-2 py-1 text-xs text-[#718078]"
                        >Локальное приложение</span
                    >
                </div>
                <nav
                    class="flex gap-1 overflow-x-auto border-t border-[#eef2ef] px-3 py-2 lg:hidden"
                    aria-label="Основная навигация"
                >
                    <Link href="/" class="mobile-nav-item" :class="{ 'mobile-nav-active': active === 'recruiters' }"
                        >Рекрутеры</Link
                    >
                    <Link
                        href="/reviews/create"
                        class="mobile-nav-item"
                        :class="{ 'mobile-nav-active': active === 'reviews' }"
                        >Оценить</Link
                    >
                    <Link
                        href="/criteria"
                        class="mobile-nav-item"
                        :class="{ 'mobile-nav-active': active === 'criteria' }"
                        >Критерии</Link
                    >
                </nav>
            </header>

            <main class="mx-auto w-full max-w-[1380px] px-4 py-6 sm:px-7 sm:py-8">
                <slot />
            </main>
        </div>

        <div
            v-if="typeof page.flash.toast === 'string'"
            role="status"
            class="fixed bottom-5 right-5 z-50 max-w-[calc(100vw-2.5rem)] rounded-xl bg-[#17251e] px-4 py-3 text-sm font-medium text-white shadow-xl"
        >
            {{ page.flash.toast }}
        </div>
    </div>
</template>
