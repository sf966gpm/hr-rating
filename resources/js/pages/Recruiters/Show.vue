<script setup lang="ts">
import { ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import { ArrowLeft, ArrowRight, ExternalLink, Plus, UserRound } from '@lucide/vue';
import AppLayout from '../../layouts/AppLayout.vue';
import CategoryBadge from '../../components/CategoryBadge.vue';
import ScoreRing from '../../components/ScoreRing.vue';
import { formatDate, formatRating, type RatingCategory } from '../../lib/rating';

interface Answer {
    criterion_id: number;
    name: string;
    question: string;
    answer: boolean;
    penalty: number;
    applied_penalty: number;
}
interface Review {
    id: number;
    date: string;
    rating: number;
    category: RatingCategory;
    comment: string;
    answers: Answer[];
}
interface Recruiter {
    id: number;
    telegram_username: string;
    created_at: string;
    rating: number | null;
    category: RatingCategory | null;
    review_count: number;
    last_review_date: string | null;
    reviews: Review[];
}

const props = defineProps<{ recruiter: Recruiter }>();
const openReview = ref<number | null>(null);
</script>

<template>
    <AppLayout active="recruiters" title="Карточка рекрутера">
        <Link
            href="/"
            class="mb-4 inline-flex items-center gap-2 rounded-md px-2 py-1.5 text-sm font-medium text-[#64736a] hover:bg-[#eaf1ec] hover:text-[#17251e]"
            ><ArrowLeft class="size-4" />К реестру</Link
        >
        <div class="mb-6 flex flex-wrap items-center justify-between gap-4">
            <div class="flex items-center gap-3">
                <span class="grid size-12 place-items-center rounded-xl border border-[#e0e7e2] bg-white text-[#16803e]"
                    ><UserRound class="size-6"
                /></span>
                <div>
                    <h1 class="text-[26px] font-bold tracking-tight">
                        <a
                            :href="`https://t.me/${props.recruiter.telegram_username}`"
                            target="_blank"
                            rel="noopener noreferrer"
                            class="inline-flex items-center gap-2 decoration-[#16803e] decoration-2 underline-offset-4 hover:text-[#16803e] hover:underline"
                            :aria-label="`Открыть Telegram профиль @${props.recruiter.telegram_username} в новой вкладке`"
                        >
                            @{{ props.recruiter.telegram_username }}<ExternalLink class="size-4 text-[#718078]" />
                        </a>
                    </h1>
                    <p class="mt-1 text-sm text-[#718078]">Карточка рекрутера</p>
                </div>
            </div>
            <div class="flex flex-wrap gap-2">
                <a
                    :href="`https://t.me/${props.recruiter.telegram_username}`"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-[#dce5de] bg-white px-3 text-sm font-medium hover:bg-[#f1f7f2]"
                    >Telegram <ExternalLink class="size-4"
                /></a>
                <Link
                    :href="`/reviews/create?telegram_username=${encodeURIComponent(props.recruiter.telegram_username)}`"
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[#16803e] px-4 text-sm font-semibold text-white hover:bg-[#146c35]"
                    ><Plus class="size-4" />Добавить оценку</Link
                >
            </div>
        </div>

        <div class="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_300px]">
            <section class="overflow-hidden rounded-xl border border-[#e0e7e2] bg-white shadow-sm">
                <div class="border-b border-[#e0e7e2] px-5 py-4">
                    <h2 class="font-semibold">История оценок</h2>
                    <p class="mt-1 text-xs text-[#718078]">Сначала последние взаимодействия</p>
                </div>
                <div v-if="!props.recruiter.reviews.length" class="px-5 py-12 text-center">
                    <p class="font-semibold">Оценок пока нет</p>
                    <p class="mt-1 text-sm text-[#718078]">Добавьте первую оценку этого рекрутера.</p>
                </div>
                <div
                    v-for="review in props.recruiter.reviews"
                    :key="review.id"
                    class="border-b border-[#edf1ee] last:border-0"
                >
                    <button
                        type="button"
                        class="flex w-full items-center justify-between gap-4 px-4 py-4 text-left transition hover:bg-[#fbfdfb] sm:px-5"
                        :aria-expanded="openReview === review.id"
                        @click="openReview = openReview === review.id ? null : review.id"
                    >
                        <span class="min-w-0 flex-1"
                            ><strong class="block text-sm">{{ formatDate(review.date) }}</strong
                            ><span class="mt-1 block truncate text-sm text-[#718078]">{{ review.comment }}</span></span
                        >
                        <span class="flex shrink-0 items-center gap-2"
                            ><CategoryBadge :category="review.category" /><span
                                class="rounded-md bg-[#f1f6f2] px-2 py-1 text-sm font-bold tabular-nums text-[#17251e]"
                                >{{ formatRating(review.rating) }}</span
                            ><ArrowRight
                                class="size-4 text-[#829087] transition-transform"
                                :class="{ 'rotate-90': openReview === review.id }"
                        /></span>
                    </button>
                    <div
                        v-if="openReview === review.id"
                        class="border-t border-[#edf1ee] bg-[#fcfdfc] px-4 py-4 sm:px-5"
                    >
                        <h3 class="mb-3 text-sm font-semibold">Ответы на критерии</h3>
                        <div class="divide-y divide-[#edf1ee] rounded-lg border border-[#e7ece8] bg-white">
                            <div
                                v-for="answer in review.answers"
                                :key="answer.criterion_id"
                                class="flex flex-wrap items-center justify-between gap-3 px-3 py-3 sm:px-4"
                            >
                                <div class="min-w-[180px] flex-1">
                                    <p class="text-sm font-semibold">{{ answer.name }}</p>
                                    <p class="mt-0.5 text-xs text-[#718078]">{{ answer.question }}</p>
                                </div>
                                <span
                                    class="shrink-0 text-xs font-bold"
                                    :class="answer.answer ? 'text-[#16803e]' : 'text-[#b42330]'"
                                    >{{ answer.answer ? 'Да · 0' : `Нет · −${answer.applied_penalty}` }}</span
                                >
                            </div>
                        </div>
                        <div class="mt-4 rounded-lg bg-[#f3f7f4] p-3">
                            <p class="mb-1 text-xs font-semibold text-[#64736a]">Комментарий</p>
                            <p class="whitespace-pre-wrap text-sm">{{ review.comment }}</p>
                        </div>
                    </div>
                </div>
            </section>

            <aside class="rounded-xl border border-[#e0e7e2] bg-white p-5 shadow-sm">
                <h2 class="text-sm font-semibold">Общий рейтинг</h2>
                <ScoreRing :rating="props.recruiter.rating" :category="props.recruiter.category" />
                <div class="flex justify-center"><CategoryBadge :category="props.recruiter.category" /></div>
                <p class="mt-2 text-center text-xs text-[#829087]">Среднее всех оценок</p>
                <div class="my-4 h-px bg-[#e8eee9]"></div>
                <dl class="divide-y divide-[#edf1ee] text-sm">
                    <div class="flex justify-between gap-3 py-3">
                        <dt class="text-[#718078]">Количество оценок</dt>
                        <dd class="font-semibold tabular-nums">{{ props.recruiter.review_count }}</dd>
                    </div>
                    <div class="flex justify-between gap-3 py-3">
                        <dt class="text-[#718078]">Добавлен</dt>
                        <dd class="text-right font-semibold">{{ formatDate(props.recruiter.created_at) }}</dd>
                    </div>
                    <div class="flex justify-between gap-3 py-3">
                        <dt class="text-[#718078]">Последняя оценка</dt>
                        <dd class="text-right font-semibold">{{ formatDate(props.recruiter.last_review_date) }}</dd>
                    </div>
                </dl>
            </aside>
        </div>
    </AppLayout>
</template>
