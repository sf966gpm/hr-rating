<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Link, router, useForm } from '@inertiajs/vue3';
import { ArrowLeft, ArrowRight, Check, CircleCheck, FileText, LoaderCircle, UserRound } from '@lucide/vue';
import AppLayout from '../../layouts/AppLayout.vue';
import CategoryBadge from '../../components/CategoryBadge.vue';
import ScoreRing from '../../components/ScoreRing.vue';
import { formatRating, type RatingCategory } from '../../lib/rating';

interface Criterion {
    id: number;
    name: string;
    question: string;
    penalty: number;
}
interface RecruiterLookup {
    id: number;
    telegram_username: string;
    rating: number | null;
    category: RatingCategory | null;
    review_count: number;
}
interface FormData {
    telegram_username: string;
    date: string;
    comment: string;
    answers: Record<number, boolean | null>;
}

const props = defineProps<{
    criteria: Criterion[];
    lookup: RecruiterLookup | null;
    lookup_complete: boolean;
    username: string;
}>();

function localDate() {
    const today = new Date();
    return `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`;
}
function normalizeUsername(value: string) {
    const trimmed = value.trim();
    return (trimmed.startsWith('@') ? trimmed.slice(1) : trimmed).toLowerCase();
}
function validUsername(value: string) {
    return /^[a-z0-9_]{4,32}$/.test(normalizeUsername(value));
}

const form = useForm<FormData>({ telegram_username: props.username, date: localDate(), comment: '', answers: {} });
const step = ref(1);
const questionIndex = ref(0);
const lookupPending = ref(false);
const lookupFailed = ref(false);
const saveFailed = ref(false);
const usernameWasEdited = ref(false);
let lookupTimer: ReturnType<typeof setTimeout> | undefined;
let lookupVersion = 0;

watch(
    () => props.username,
    (username) => {
        if (!usernameWasEdited.value && username) form.telegram_username = username;
    },
);

const normalizedUsername = computed(() => normalizeUsername(form.telegram_username));
const usernameFormatValid = computed(() => validUsername(form.telegram_username));
const lookupMatchesInput = computed(
    () => !lookupFailed.value && props.lookup_complete && props.username === normalizedUsername.value,
);
const existingRecruiter = computed(() => (lookupMatchesInput.value ? props.lookup : null));
const checkedAsNew = computed(() => lookupMatchesInput.value && props.lookup === null);
const lookupError = computed(() => form.errors.telegram_username);
const selectedCriterion = computed(() => props.criteria[questionIndex.value]);
const answeredCount = computed(
    () => props.criteria.filter((criterion) => typeof form.answers[criterion.id] === 'boolean').length,
);
const penaltyTotal = computed(() =>
    props.criteria.reduce(
        (total, criterion) => total + (form.answers[criterion.id] === false ? criterion.penalty : 0),
        0,
    ),
);
const previewRating = computed(() => Math.max(0, 100 - penaltyTotal.value));
const penaltyAnswers = computed(() => props.criteria.filter((criterion) => form.answers[criterion.id] === false));
const previewCategory = computed<RatingCategory>(() =>
    previewRating.value >= 80
        ? 'excellent'
        : previewRating.value >= 60
          ? 'good'
          : previewRating.value >= 40
            ? 'satisfactory'
            : 'blacklist',
);
const dateIsValid = computed(() => Boolean(form.date) && form.date <= localDate());
const canLeaveFirstStep = computed(
    () =>
        usernameFormatValid.value &&
        lookupMatchesInput.value &&
        dateIsValid.value &&
        Boolean(form.comment.trim()) &&
        props.criteria.length > 0,
);
const allAnswered = computed(() => props.criteria.length > 0 && answeredCount.value === props.criteria.length);

function refreshLookup() {
    clearTimeout(lookupTimer);
    lookupVersion++;
    lookupPending.value = false;
    lookupFailed.value = false;
    form.clearErrors('telegram_username');
    if (!usernameFormatValid.value) return;

    const version = lookupVersion;
    lookupPending.value = true;
    lookupTimer = setTimeout(() => {
        router.get(
            '/reviews/create',
            { telegram_username: normalizedUsername.value },
            {
                only: ['lookup', 'lookup_complete', 'username'],
                preserveState: true,
                preserveScroll: true,
                replace: true,
                onError: () => {
                    lookupFailed.value = true;
                },
                onNetworkError: () => {
                    lookupFailed.value = true;
                },
                onHttpException: () => {
                    lookupFailed.value = true;
                },
                onFinish: () => {
                    if (version === lookupVersion) lookupPending.value = false;
                },
            },
        );
    }, 300);
}

function onUsernameInput() {
    usernameWasEdited.value = true;
    refreshLookup();
}

function onDateInput() {
    form.clearErrors('date');
}

function goNext() {
    if (step.value === 1 && canLeaveFirstStep.value) {
        step.value = 2;
        questionIndex.value = 0;
        return;
    }
    if (step.value === 2 && selectedCriterion.value && typeof form.answers[selectedCriterion.value.id] === 'boolean') {
        if (questionIndex.value < props.criteria.length - 1) questionIndex.value++;
        else if (allAnswered.value) step.value = 3;
    }
}

function goBack() {
    if (step.value === 3) {
        step.value = 2;
        questionIndex.value = props.criteria.length - 1;
    } else if (step.value === 2 && questionIndex.value > 0) questionIndex.value--;
    else if (step.value === 2) step.value = 1;
}

function chooseAnswer(answer: boolean) {
    const criterion = selectedCriterion.value;
    if (!criterion) return;
    form.answers[criterion.id] = answer;
}

function jumpTo(index: number) {
    if (index >= 0 && index < props.criteria.length) questionIndex.value = index;
}

function submit() {
    if (!allAnswered.value || !canLeaveFirstStep.value || form.processing) return;
    saveFailed.value = false;
    form.transform((data) => ({
        telegram_username: normalizedUsername.value,
        date: data.date,
        comment: data.comment.trim(),
        answers: props.criteria.map((criterion) => ({
            criterion_id: criterion.id,
            answer: data.answers[criterion.id] as boolean,
        })),
    }));
    form.post('/reviews', {
        onNetworkError: () => {
            saveFailed.value = true;
        },
        onHttpException: () => {
            saveFailed.value = true;
        },
    });
}

const steps = ['Рекрутер и комментарий', 'Оценка по критериям', 'Результат'];
</script>

<template>
    <AppLayout active="reviews" title="Новая оценка">
        <Link
            :href="existingRecruiter ? `/recruiters/${existingRecruiter.id}` : '/'"
            class="mb-3 inline-flex items-center gap-2 rounded-md px-2 py-1.5 text-sm font-medium text-[#64736a] hover:bg-[#eaf1ec]"
            ><ArrowLeft class="size-4" />К реестру</Link
        >
        <div class="mb-5">
            <h1 class="text-[28px] font-bold tracking-tight sm:text-[30px]">Оценка рекрутера</h1>
            <p class="mt-1.5 text-sm text-[#718078]">Оцените качество взаимодействия по шагам</p>
        </div>

        <ol class="mb-6 grid grid-cols-3 gap-2 sm:mb-8" aria-label="Этапы оценки">
            <li
                v-for="(label, index) in steps"
                :key="label"
                class="flex flex-col items-center gap-2 text-center text-[11px] font-semibold sm:text-sm"
                :class="step === index + 1 ? 'text-[#166534]' : step > index + 1 ? 'text-[#16803e]' : 'text-[#829087]'"
            >
                <span
                    class="grid size-9 place-items-center rounded-full border text-sm sm:size-10"
                    :class="
                        step >= index + 1 ? 'border-[#16803e] bg-[#16803e] text-white' : 'border-[#d0dbd3] bg-[#f9fbf9]'
                    "
                >
                    <Check v-if="step > index + 1" class="size-4" /><template v-else>{{ index + 1 }}</template></span
                >{{ label }}
            </li>
        </ol>

        <div
            v-if="!props.criteria.length"
            class="mb-4 rounded-xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-900"
            role="status"
        >
            <strong>Справочник критериев не заполнен.</strong> Сохранение оценки недоступно.
            <Link href="/criteria" class="font-semibold underline">Открыть критерии</Link>
        </div>

        <div class="grid items-start gap-4 xl:grid-cols-[minmax(0,1fr)_310px]">
            <section
                class="flex min-h-[410px] flex-col overflow-hidden rounded-xl border border-[#e0e7e2] bg-white shadow-sm"
            >
                <div v-if="step === 1" class="flex-1 p-5 sm:p-7">
                    <div class="mb-6 flex items-center gap-3">
                        <span class="grid size-11 place-items-center rounded-xl bg-[#e2f3e7] text-[#16803e]"
                            ><UserRound class="size-5"
                        /></span>
                        <div>
                            <h2 class="text-xl font-bold tracking-tight">Информация о рекрутере</h2>
                            <p class="mt-1 text-sm text-[#718078]">Укажите дату и опишите взаимодействие.</p>
                        </div>
                    </div>
                    <div class="grid gap-4 sm:grid-cols-[1.2fr_1fr]">
                        <label class="grid gap-1.5 text-sm font-semibold"
                            >Telegram username
                            <span class="relative"
                                ><span class="absolute left-3 top-1/2 -translate-y-1/2 font-normal text-[#829087]"
                                    >@</span
                                ><input
                                    v-model="form.telegram_username"
                                    type="text"
                                    autocomplete="off"
                                    maxlength="33"
                                    class="h-11 w-full rounded-lg border border-[#dce5de] pl-7 pr-3 font-normal lowercase outline-none focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15"
                                    placeholder="example_hr"
                                    @input="onUsernameInput" /></span
                            ><span class="text-xs font-normal text-[#829087]"
                                >От 4 до 32 символов: латиница, цифры и _</span
                            ><span v-if="lookupError" class="text-xs font-normal text-[#b42330]">{{ lookupError }}</span
                            ><span
                                v-else-if="form.telegram_username && !usernameFormatValid"
                                class="text-xs font-normal text-[#b42330]"
                                >Проверьте формат username.</span
                            ></label
                        >
                        <label class="grid content-start gap-1.5 text-sm font-semibold"
                            >Дата оценки<input
                                v-model="form.date"
                                type="date"
                                :max="localDate()"
                                class="h-11 rounded-lg border border-[#dce5de] px-3 font-normal outline-none focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15"
                                @input="onDateInput"
                            /><span v-if="form.errors.date" class="text-xs font-normal text-[#b42330]">{{
                                form.errors.date
                            }}</span></label
                        >
                    </div>
                    <div
                        v-if="lookupPending"
                        class="mt-4 flex items-center gap-2 rounded-lg border border-[#e0e7e2] bg-[#fafcfa] p-3 text-sm text-[#64736a]"
                        role="status"
                    >
                        <LoaderCircle class="size-4 animate-spin" />Проверяем рекрутера в локальном реестре…
                    </div>
                    <div
                        v-else-if="lookupFailed"
                        class="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-[#fecaca] bg-[#fef2f2] p-3 text-sm text-[#991b1b]"
                        role="alert"
                    >
                        <span>Не удалось проверить рекрутера. Проверьте соединение и повторите попытку.</span>
                        <button type="button" class="font-semibold underline" @click="refreshLookup">
                            Повторить проверку
                        </button>
                    </div>
                    <div
                        v-else-if="lookupMatchesInput && existingRecruiter"
                        class="mt-4 rounded-lg border border-[#cce8d4] bg-[#f0fdf4] p-3 text-sm text-[#166534]"
                        role="status"
                    >
                        <p class="font-semibold">Рекрутер найден: @{{ existingRecruiter.telegram_username }}</p>
                        <p class="mt-1">
                            Рейтинг: {{ formatRating(existingRecruiter.rating) }} · оценок:
                            {{ existingRecruiter.review_count }}
                        </p>
                    </div>
                    <div
                        v-else-if="lookupMatchesInput && checkedAsNew"
                        class="mt-4 rounded-lg border border-[#e0e7e2] bg-[#fafcfa] p-3 text-sm text-[#516158]"
                        role="status"
                    >
                        <p class="font-semibold">Новый рекрутер</p>
                        <p class="mt-1">Запись будет создана после сохранения оценки.</p>
                    </div>
                    <div
                        v-else-if="form.telegram_username && usernameFormatValid"
                        class="mt-4 rounded-lg border border-[#e0e7e2] bg-[#fafcfa] p-3 text-sm text-[#718078]"
                    >
                        Проверка начнётся после ввода username.
                    </div>
                    <label class="mt-5 grid gap-1.5 text-sm font-semibold"
                        >Комментарий<textarea
                            v-model="form.comment"
                            rows="5"
                            class="resize-y rounded-lg border border-[#dce5de] px-3 py-2 font-normal outline-none focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15"
                            placeholder="Кратко опишите ситуацию и итог общения…"
                        ></textarea
                        ><span v-if="form.errors.comment" class="text-xs font-normal text-[#b42330]">{{
                            form.errors.comment
                        }}</span></label
                    >
                </div>

                <div v-else-if="step === 2 && selectedCriterion" class="flex-1 p-5 sm:p-7">
                    <div class="mb-5 flex items-center justify-between gap-3 border-b border-[#e8eee9] pb-4">
                        <span class="text-sm text-[#718078]"
                            >Критерий {{ questionIndex + 1 }} из {{ props.criteria.length }}</span
                        ><span class="rounded-md bg-[#fff1f2] px-2.5 py-1 text-xs font-bold text-[#b42330]"
                            >Штраф: −{{ selectedCriterion.penalty }}</span
                        >
                    </div>
                    <div class="mb-5 flex items-center gap-3">
                        <span class="grid size-11 place-items-center rounded-xl bg-[#e2f3e7] text-[#16803e]"
                            ><FileText class="size-5"
                        /></span>
                        <h2 class="text-xl font-bold tracking-tight sm:text-2xl">{{ selectedCriterion.name }}</h2>
                    </div>
                    <p class="mb-6 text-lg font-semibold leading-relaxed">{{ selectedCriterion.question }}</p>
                    <div class="grid gap-2.5">
                        <button
                            type="button"
                            class="answer-option"
                            :class="{ 'answer-yes-selected': form.answers[selectedCriterion.id] === true }"
                            :aria-pressed="form.answers[selectedCriterion.id] === true"
                            @click="chooseAnswer(true)"
                        >
                            <span class="answer-radio"></span><span>Да</span><strong>0</strong>
                        </button>
                        <button
                            type="button"
                            class="answer-option"
                            :class="{ 'answer-no-selected': form.answers[selectedCriterion.id] === false }"
                            :aria-pressed="form.answers[selectedCriterion.id] === false"
                            @click="chooseAnswer(false)"
                        >
                            <span class="answer-radio"></span><span>Нет</span
                            ><strong>−{{ selectedCriterion.penalty }}</strong>
                        </button>
                    </div>
                    <nav class="mt-5 flex flex-wrap gap-1.5" aria-label="Переход к критерию">
                        <button
                            v-for="(criterion, index) in props.criteria"
                            :key="criterion.id"
                            type="button"
                            class="grid size-8 place-items-center rounded-md border text-xs font-semibold"
                            :class="[
                                index === questionIndex
                                    ? 'border-[#16803e] ring-1 ring-[#16803e] text-[#166534]'
                                    : typeof form.answers[criterion.id] === 'boolean'
                                      ? 'border-[#b9ddc3] bg-[#eaf7ed] text-[#166534]'
                                      : 'border-[#dce5de] text-[#718078]',
                            ]"
                            :aria-label="`Критерий ${index + 1}`"
                            :aria-current="index === questionIndex ? 'step' : undefined"
                            @click="jumpTo(index)"
                        >
                            {{ index + 1 }}
                        </button>
                    </nav>
                    <p class="mt-3 text-xs text-[#718078]">Ответьте на каждый критерий, чтобы перейти к результату.</p>
                </div>

                <div v-else class="flex-1 p-5 sm:p-7">
                    <div class="mb-5 flex items-center gap-3">
                        <span class="grid size-11 place-items-center rounded-xl bg-[#e2f3e7] text-[#16803e]"
                            ><CircleCheck class="size-5"
                        /></span>
                        <div>
                            <h2 class="text-xl font-bold tracking-tight">Результат оценки</h2>
                            <p class="mt-1 text-sm text-[#718078]">Проверьте данные перед сохранением.</p>
                        </div>
                    </div>
                    <div
                        class="mb-5 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#e0e7e2] bg-[#f5faf6] p-4"
                    >
                        <div>
                            <strong class="text-2xl">{{ formatRating(previewRating) }}</strong>
                            <div class="mt-1 text-sm text-[#64736a]">@{{ normalizedUsername }} · {{ form.date }}</div>
                        </div>
                        <CategoryBadge :category="previewCategory" />
                    </div>
                    <h3 class="mb-2 text-sm font-semibold">Комментарий</h3>
                    <p class="mb-5 whitespace-pre-wrap rounded-lg bg-[#fafcfa] p-3 text-sm">{{ form.comment }}</p>
                    <h3 class="mb-2 text-sm font-semibold">Ответы анкеты</h3>
                    <ul class="divide-y divide-[#edf1ee] rounded-lg border border-[#e7ece8]">
                        <li
                            v-for="criterion in props.criteria"
                            :key="criterion.id"
                            class="flex items-center justify-between gap-3 px-3 py-2.5 text-sm"
                        >
                            <span>{{ criterion.name }}</span
                            ><strong :class="form.answers[criterion.id] ? 'text-[#16803e]' : 'text-[#b42330]'">{{
                                form.answers[criterion.id] ? 'Да · 0' : `Нет · −${criterion.penalty}`
                            }}</strong>
                        </li>
                    </ul>
                    <p v-if="form.errors.answers" class="mt-3 text-sm text-[#b42330]">{{ form.errors.answers }}</p>
                    <p
                        v-if="saveFailed"
                        class="mt-3 rounded-lg border border-[#fecaca] bg-[#fef2f2] p-3 text-sm text-[#991b1b]"
                        role="alert"
                    >
                        Не удалось сохранить оценку. Проверьте соединение и попробуйте ещё раз.
                    </p>
                </div>

                <footer class="flex items-center justify-between gap-2 border-t border-[#e8eee9] px-5 py-4 sm:px-7">
                    <Link
                        v-if="step === 1"
                        :href="existingRecruiter ? `/recruiters/${existingRecruiter.id}` : '/'"
                        class="inline-flex min-h-10 items-center rounded-lg border border-[#dce5de] px-4 text-sm font-semibold hover:bg-[#f4f7f5]"
                        >Отмена</Link
                    >
                    <button
                        v-else
                        type="button"
                        class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-[#dce5de] px-4 text-sm font-semibold hover:bg-[#f4f7f5]"
                        @click="goBack"
                    >
                        <ArrowLeft class="size-4" />Назад
                    </button>
                    <button
                        v-if="step < 3"
                        type="button"
                        class="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[#16803e] px-4 text-sm font-semibold text-white hover:bg-[#146c35] disabled:cursor-not-allowed disabled:opacity-45"
                        :disabled="
                            step === 1
                                ? !canLeaveFirstStep
                                : !selectedCriterion || typeof form.answers[selectedCriterion.id] !== 'boolean'
                        "
                        @click="goNext"
                    >
                        {{ step === 2 && questionIndex === props.criteria.length - 1 ? 'К результату' : 'Далее'
                        }}<ArrowRight class="size-4" />
                    </button>
                    <button
                        v-else
                        type="button"
                        class="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[#16803e] px-4 text-sm font-semibold text-white hover:bg-[#146c35] disabled:cursor-not-allowed disabled:opacity-45"
                        :disabled="form.processing || !allAnswered"
                        @click="submit"
                    >
                        <LoaderCircle v-if="form.processing" class="size-4 animate-spin" /><Check
                            v-else
                            class="size-4"
                        />{{ form.processing ? 'Сохраняем…' : 'Сохранить оценку' }}
                    </button>
                </footer>
            </section>

            <aside class="rounded-xl border border-[#e0e7e2] bg-white p-5 shadow-sm xl:sticky xl:top-[88px]">
                <h2 class="font-semibold">{{ step === 3 ? 'Итоговая оценка' : 'Текущая оценка' }}</h2>
                <ScoreRing :rating="previewRating" :category="previewCategory" />
                <div class="flex justify-center"><CategoryBadge :category="previewCategory" /></div>
                <div class="my-4 h-px bg-[#e8eee9]"></div>
                <div class="flex justify-between gap-3 border-b border-[#edf1ee] py-3 text-sm">
                    <span class="text-[#718078]">Заполнено критериев</span
                    ><strong>{{ answeredCount }} из {{ props.criteria.length }}</strong>
                </div>
                <div class="flex justify-between gap-3 border-b border-[#edf1ee] py-3 text-sm">
                    <span class="text-[#718078]">Сумма штрафов</span
                    ><strong :class="penaltyTotal ? 'text-[#b42330]' : ''">{{
                        penaltyTotal ? `−${penaltyTotal}` : '0'
                    }}</strong>
                </div>
                <div v-if="penaltyAnswers.length" class="mt-3 space-y-2">
                    <div
                        v-for="criterion in penaltyAnswers"
                        :key="criterion.id"
                        class="flex justify-between gap-2 text-xs"
                    >
                        <span>{{ criterion.name }}</span
                        ><strong class="whitespace-nowrap text-[#b42330]">−{{ criterion.penalty }}</strong>
                    </div>
                </div>
                <div v-else class="mt-3 flex items-center gap-2 rounded-lg bg-[#eff8f1] p-3 text-xs text-[#166534]">
                    <CircleCheck class="size-4 shrink-0" />Пока без штрафов
                </div>
                <p class="mt-3 text-xs leading-relaxed text-[#829087]">
                    Предварительная оценка рассчитывается по штрафам из справочника критериев.
                </p>
            </aside>
        </div>
    </AppLayout>
</template>
