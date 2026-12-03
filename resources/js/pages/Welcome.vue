<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import { ArrowDown, ArrowUp, ArrowUpDown, ClipboardCheck, Search, ShieldAlert, UsersRound } from '@lucide/vue';
import AppLayout from '../layouts/AppLayout.vue';
import CategoryBadge from '../components/CategoryBadge.vue';
import { categoryColors, categoryLabels, formatDate, formatRating, type RatingCategory } from '../lib/rating';

interface RecruiterRow {
    id: number;
    telegram_username: string;
    rating: number | null;
    category: RatingCategory | null;
    review_count: number;
    last_review_date: string | null;
}
interface Stats {
    recruiter_count: number;
    average_rating: number | null;
    review_count: number;
    blacklist_count: number;
}
interface CategoryCount {
    category: RatingCategory;
    count: number;
    share: number;
}
interface MonthRating {
    month: string;
    average: number | null;
}
interface Props {
    recruiters: RecruiterRow[];
    stats: Stats;
    category_counts: CategoryCount[];
    monthly_ratings: MonthRating[];
    search: string;
    category: string | null;
    sort: string | null;
    direction: string | null;
}

const props = defineProps<Props>();
const search = ref(props.search ?? '');
const category = ref(props.category ?? '');
const sort = ref(props.sort ?? 'last_review');
const direction = ref(props.direction ?? 'desc');
let searchTimer: ReturnType<typeof setTimeout> | undefined;

watch(
    () => props.search,
    (value) => {
        search.value = value ?? '';
    },
);
watch(
    () => props.category,
    (value) => {
        category.value = value ?? '';
    },
);
watch(
    () => props.sort,
    (value) => {
        sort.value = value ?? 'last_review';
    },
);
watch(
    () => props.direction,
    (value) => {
        direction.value = value ?? 'desc';
    },
);

const ratedTotal = computed(() => props.category_counts.reduce((sum, item) => sum + item.count, 0));
const donutStyle = computed(() => {
    if (!ratedTotal.value) return { background: 'conic-gradient(#e7ece8 0 100%)' };
    let edge = 0;
    const slices = props.category_counts.map((item) => {
        const start = edge;
        edge += (item.count / ratedTotal.value) * 100;
        return `${categoryColors[item.category]} ${start}% ${edge}%`;
    });
    return { background: `conic-gradient(${slices.join(', ')})` };
});

function visit(filters: { search?: string; category?: string; sort?: string; direction?: string }) {
    router.get(
        '/',
        {
            search: filters.search ?? search.value,
            category: filters.category ?? category.value,
            sort: filters.sort ?? sort.value,
            direction: filters.direction ?? direction.value,
        },
        { preserveState: true, preserveScroll: true, replace: true },
    );
}

function searchChanged() {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => visit({}), 250);
}

function sortBy(column: string) {
    if (sort.value === column) direction.value = direction.value === 'asc' ? 'desc' : 'asc';
    else {
        sort.value = column;
        direction.value = column === 'telegram' ? 'asc' : 'desc';
    }
    visit({});
}

function resetFilters() {
    search.value = '';
    category.value = '';
    sort.value = 'last_review';
    direction.value = 'desc';
    visit({ search: '', category: '', sort: 'last_review', direction: 'desc' });
}

function monthLabel(month: string) {
    const [year, number] = month.split('-').map(Number);
    return new Intl.DateTimeFormat('ru-RU', { month: 'short' }).format(new Date(year, number - 1, 1)).replace('.', '');
}

function sortIcon(column: string) {
    return sort.value !== column ? ArrowUpDown : direction.value === 'asc' ? ArrowUp : ArrowDown;
}
</script>

<template>
    <AppLayout active="recruiters" title="Рекрутеры">
        <div class="mb-6 flex flex-wrap items-end justify-between gap-4">
            <div>
                <h1 class="text-[28px] font-bold tracking-tight sm:text-[30px]">Реестр рекрутеров</h1>
                <p class="mt-1.5 text-sm text-[#718078]">История взаимодействий и оценка качества найма</p>
            </div>
            <Link
                href="/reviews/create"
                class="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[#16803e] px-4 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-[#146c35] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#16803e]"
                ><ClipboardCheck class="size-4" />Добавить оценку</Link
            >
        </div>

        <section class="mb-6 grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4" aria-label="Сводные показатели">
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm sm:p-5">
                <p class="flex items-center justify-between text-sm font-medium text-[#718078]">
                    Всего рекрутеров <UsersRound class="size-4 text-[#16803e]" />
                </p>
                <p class="mt-2 text-3xl font-bold tracking-tight">{{ props.stats.recruiter_count }}</p>
                <p class="mt-1 text-xs text-[#829087]">В личном реестре</p>
            </article>
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm sm:p-5">
                <p class="flex items-center justify-between text-sm font-medium text-[#718078]">
                    Средний рейтинг <span class="text-[#16803e]">%</span>
                </p>
                <p class="mt-2 text-3xl font-bold tracking-tight">{{ formatRating(props.stats.average_rating) }}</p>
                <p class="mt-1 text-xs text-[#829087]">По рекрутерам с оценками</p>
            </article>
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm sm:p-5">
                <p class="flex items-center justify-between text-sm font-medium text-[#718078]">
                    Всего оценок <ClipboardCheck class="size-4 text-[#16803e]" />
                </p>
                <p class="mt-2 text-3xl font-bold tracking-tight">{{ props.stats.review_count }}</p>
                <p class="mt-1 text-xs text-[#829087]">Сохранённых анкет</p>
            </article>
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm sm:p-5">
                <p class="flex items-center justify-between text-sm font-medium text-[#718078]">
                    В блэклисте <ShieldAlert class="size-4 text-[#b42330]" />
                </p>
                <p class="mt-2 text-3xl font-bold tracking-tight">{{ props.stats.blacklist_count }}</p>
                <p class="mt-1 text-xs text-[#829087]">Рейтинг ниже 40%</p>
            </article>
        </section>

        <section class="mb-7 grid gap-4 xl:grid-cols-2" aria-label="Аналитика рейтинга">
            <article class="min-w-0 rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm sm:p-5">
                <h2 class="font-semibold">Распределение рейтингов</h2>
                <p class="mt-1 text-xs text-[#718078]">По общему рейтингу рекрутеров</p>
                <div class="mt-4 flex flex-wrap items-center gap-5 sm:gap-7">
                    <div
                        class="relative grid size-[132px] shrink-0 place-items-center rounded-full sm:size-[150px]"
                        :style="donutStyle"
                    >
                        <div
                            class="grid size-[88px] place-content-center rounded-full bg-white text-center sm:size-[102px]"
                        >
                            <strong class="text-2xl">{{ ratedTotal }}</strong
                            ><span class="text-[11px] text-[#718078]">с оценками</span>
                        </div>
                    </div>
                    <ul class="min-w-[190px] flex-1 space-y-3">
                        <li
                            v-for="item in props.category_counts"
                            :key="item.category"
                            class="flex items-center gap-2 text-sm"
                        >
                            <span
                                class="size-2.5 rounded-[3px]"
                                :style="{ backgroundColor: categoryColors[item.category] }"
                            ></span
                            ><span>{{ categoryLabels[item.category] }}</span
                            ><strong class="ml-auto whitespace-nowrap text-xs"
                                >{{ item.count }} · {{ Math.round(item.share * 100) }}%</strong
                            >
                        </li>
                    </ul>
                </div>
            </article>
            <article class="min-w-0 rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm sm:p-5">
                <h2 class="font-semibold">Динамика среднего рейтинга</h2>
                <p class="mt-1 text-xs text-[#718078]">Среднее отдельных оценок по месяцу</p>
                <div class="mt-5 grid grid-cols-[34px_1fr] gap-2">
                    <div class="flex h-[150px] flex-col justify-between pb-5 text-[10px] text-[#829087]">
                        <span>100%</span><span>75%</span><span>50%</span><span>25%</span><span>0%</span>
                    </div>
                    <div
                        class="relative flex h-[150px] items-end justify-around gap-2 border-b border-[#e0e7e2] bg-[linear-gradient(to_top,transparent_24.5%,#e8eee9_25%,transparent_25.5%,transparent_49.5%,#e8eee9_50%,transparent_50.5%,transparent_74.5%,#e8eee9_75%,transparent_75.5%)] px-1"
                    >
                        <div
                            v-for="item in props.monthly_ratings"
                            :key="item.month"
                            class="relative flex h-full max-w-12 flex-1 items-end justify-center"
                        >
                            <div
                                v-if="item.average !== null"
                                class="w-3/4 rounded-t-md bg-[#70bd8d] transition-colors last:bg-[#16803e]"
                                :style="{ height: `${Math.max(item.average, 1)}%` }"
                                :title="formatRating(item.average)"
                            ></div>
                            <span
                                v-if="item.average !== null"
                                class="absolute text-[10px] font-semibold text-[#166534]"
                                :style="{ bottom: `calc(${Math.max(item.average, 1)}% + 3px)` }"
                                >{{ Math.round(item.average) }}%</span
                            >
                            <span v-else class="absolute bottom-1 text-xs text-[#829087]">—</span>
                            <span class="absolute top-[calc(100%+6px)] text-[11px] text-[#718078]">{{
                                monthLabel(item.month)
                            }}</span>
                        </div>
                    </div>
                </div>
            </article>
        </section>

        <div class="mb-3 flex items-center justify-between">
            <div>
                <h2 class="text-lg font-semibold">Рекрутеры</h2>
                <p class="text-xs text-[#718078]">Личный реестр</p>
            </div>
        </div>
        <section class="overflow-hidden rounded-xl border border-[#e0e7e2] bg-white shadow-sm">
            <div class="flex flex-wrap items-center justify-between gap-3 p-4">
                <div class="flex w-full flex-wrap gap-2 sm:w-auto">
                    <label class="relative min-w-[210px] flex-1 sm:flex-none"
                        ><span class="sr-only">Поиск по Telegram username</span
                        ><Search class="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-[#829087]" /><input
                            v-model="search"
                            type="search"
                            class="h-10 w-full rounded-lg border border-[#dce5de] bg-white pl-9 pr-3 text-sm outline-none transition placeholder:text-[#9aa79f] focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15 sm:w-[250px]"
                            placeholder="Поиск по Telegram"
                            @input="searchChanged"
                    /></label>
                    <label
                        ><span class="sr-only">Фильтр по рейтингу</span
                        ><select
                            v-model="category"
                            class="h-10 w-full rounded-lg border border-[#dce5de] bg-white px-3 text-sm outline-none focus:border-[#16803e] sm:w-auto"
                            @change="visit({})"
                        >
                            <option value="">Все рейтинги</option>
                            <option v-for="(label, key) in categoryLabels" :key="key" :value="key">{{ label }}</option>
                        </select></label
                    >
                    <button
                        type="button"
                        class="h-10 rounded-lg px-3 text-sm font-medium text-[#617168] transition hover:bg-[#f1f7f2]"
                        @click="resetFilters"
                    >
                        Сбросить
                    </button>
                </div>
                <p class="text-xs text-[#829087]">Найдено: {{ props.recruiters.length }}</p>
            </div>
            <div v-if="!props.recruiters.length" class="border-t border-[#edf1ee] px-5 py-12 text-center">
                <h3 class="text-base font-semibold">
                    {{ props.stats.recruiter_count ? 'Ничего не найдено' : 'Рекрутеры отсутствуют' }}
                </h3>
                <p class="mx-auto mt-2 max-w-sm text-sm text-[#718078]">
                    {{
                        props.stats.recruiter_count
                            ? 'Измените запрос или сбросьте фильтры.'
                            : 'Добавьте первую оценку, чтобы создать запись рекрутера.'
                    }}
                </p>
                <Link
                    v-if="!props.stats.recruiter_count"
                    href="/reviews/create"
                    class="mt-4 inline-flex min-h-10 items-center rounded-lg bg-[#16803e] px-4 text-sm font-semibold text-white hover:bg-[#146c35]"
                    >Добавить оценку</Link
                >
                <button
                    v-else
                    type="button"
                    class="mt-4 text-sm font-semibold text-[#16803e] hover:underline"
                    @click="resetFilters"
                >
                    Сбросить поиск и фильтры
                </button>
            </div>
            <div v-else class="overflow-x-auto border-t border-[#edf1ee]">
                <table class="w-full min-w-[760px] border-collapse text-left text-sm">
                    <thead class="bg-[#fafcfa] text-xs font-medium text-[#718078]">
                        <tr>
                            <th class="px-4 py-3 sm:px-5">
                                <button
                                    class="inline-flex items-center gap-1.5 hover:text-[#17251e]"
                                    @click="sortBy('telegram')"
                                >
                                    Telegram <component :is="sortIcon('telegram')" class="size-3.5" />
                                </button>
                            </th>
                            <th class="px-4 py-3 sm:px-5">
                                <button
                                    class="inline-flex items-center gap-1.5 hover:text-[#17251e]"
                                    @click="sortBy('rating')"
                                >
                                    Рейтинг <component :is="sortIcon('rating')" class="size-3.5" />
                                </button>
                            </th>
                            <th class="px-4 py-3 sm:px-5">
                                <button
                                    class="inline-flex items-center gap-1.5 hover:text-[#17251e]"
                                    @click="sortBy('count')"
                                >
                                    Количество оценок <component :is="sortIcon('count')" class="size-3.5" />
                                </button>
                            </th>
                            <th class="px-4 py-3 sm:px-5">
                                <button
                                    class="inline-flex items-center gap-1.5 hover:text-[#17251e]"
                                    @click="sortBy('last_review')"
                                >
                                    Последняя оценка <component :is="sortIcon('last_review')" class="size-3.5" />
                                </button>
                            </th>
                            <th class="px-4 py-3"></th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="recruiter in props.recruiters"
                            :key="recruiter.id"
                            class="border-t border-[#edf1ee] transition hover:bg-[#fbfdfb]"
                        >
                            <td class="px-4 py-3.5 sm:px-5">
                                <Link
                                    :href="`/recruiters/${recruiter.id}`"
                                    class="flex items-center gap-2.5 font-semibold hover:text-[#16803e]"
                                    ><span
                                        class="grid size-8 place-items-center rounded-lg border border-[#e8ece9] bg-[#f5f7f5] text-[#64736a]"
                                        >@</span
                                    >@{{ recruiter.telegram_username }}</Link
                                >
                            </td>
                            <td class="px-4 py-3.5 sm:px-5">
                                <div class="flex flex-wrap items-center gap-2.5">
                                    <span class="min-w-[48px] font-semibold tabular-nums">{{
                                        formatRating(recruiter.rating)
                                    }}</span
                                    ><span class="h-1.5 w-16 overflow-hidden rounded-full bg-[#eceff0]"
                                        ><span
                                            class="block h-full rounded-full"
                                            :style="{
                                                width: `${recruiter.rating ?? 0}%`,
                                                backgroundColor: recruiter.category
                                                    ? categoryColors[recruiter.category]
                                                    : '#aab4ad',
                                            }"
                                        ></span></span
                                    ><CategoryBadge :category="recruiter.category" />
                                </div>
                            </td>
                            <td class="px-4 py-3.5 tabular-nums text-[#516158] sm:px-5">
                                {{ recruiter.review_count }}
                            </td>
                            <td class="px-4 py-3.5 tabular-nums text-[#718078] sm:px-5">
                                {{ formatDate(recruiter.last_review_date) }}
                            </td>
                            <td class="px-4 py-3.5 text-right">
                                <Link
                                    :href="`/recruiters/${recruiter.id}`"
                                    class="rounded-md px-2 py-1.5 text-xs font-semibold text-[#16803e] hover:bg-[#edf5ef]"
                                    >Открыть</Link
                                >
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <div
                v-if="props.recruiters.length"
                class="flex justify-between border-t border-[#edf1ee] px-4 py-3 text-xs text-[#829087]"
            >
                <span>Показано {{ props.recruiters.length }} из {{ props.stats.recruiter_count }}</span
                ><span>Все записи</span>
            </div>
        </section>
    </AppLayout>
</template>
