<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, router, useForm } from '@inertiajs/vue3';
import { Archive, ArchiveRestore, ClipboardList, Plus, X } from '@lucide/vue';
import { DialogContent, DialogDescription, DialogOverlay, DialogPortal, DialogRoot, DialogTitle } from 'reka-ui';
import AppLayout from '../../layouts/AppLayout.vue';

interface Criterion {
    id: number;
    name: string;
    question: string;
    penalty: number;
    archived: boolean;
}
const props = defineProps<{ criteria: Criterion[] }>();
const showArchived = ref(false);
const dialogOpen = ref(false);
const editingId = ref<number | null>(null);
const form = useForm({ name: '', question: '', penalty: 10 });
const activeCriteria = computed(() => props.criteria.filter((criterion) => !criterion.archived));
const archivedCriteria = computed(() => props.criteria.filter((criterion) => criterion.archived));
const visibleCriteria = computed(() => (showArchived.value ? props.criteria : activeCriteria.value));
const activePenalty = computed(() => activeCriteria.value.reduce((sum, criterion) => sum + criterion.penalty, 0));

function openCreate() {
    editingId.value = null;
    form.reset();
    form.clearErrors();
    form.penalty = 10;
    dialogOpen.value = true;
}

function openEdit(criterion: Criterion) {
    editingId.value = criterion.id;
    form.clearErrors();
    form.name = criterion.name;
    form.question = criterion.question;
    form.penalty = criterion.penalty;
    dialogOpen.value = true;
}

function saveCriterion() {
    const options = {
        onSuccess: () => {
            dialogOpen.value = false;
        },
    };
    if (editingId.value) form.put(`/criteria/${editingId.value}`, options);
    else form.post('/criteria', options);
}

function archiveCriterion(criterion: Criterion) {
    if (
        !window.confirm(`Архивировать критерий «${criterion.name}»? Он останется в истории и не войдёт в новые анкеты.`)
    )
        return;
    router.post(`/criteria/${criterion.id}/archive`);
}

function restoreCriterion(criterion: Criterion) {
    router.post(`/criteria/${criterion.id}/restoration`);
}
</script>

<template>
    <AppLayout active="criteria" title="Критерии">
        <div class="mb-6 flex flex-wrap items-end justify-between gap-4">
            <div>
                <h1 class="text-[28px] font-bold tracking-tight sm:text-[30px]">Критерии оценки</h1>
                <p class="mt-1.5 text-sm text-[#718078]">Настройка вопросов и штрафов для анкеты рекрутера</p>
            </div>
            <button
                type="button"
                class="inline-flex min-h-10 items-center gap-2 rounded-lg bg-[#16803e] px-4 py-2 text-sm font-semibold text-white shadow-sm transition hover:bg-[#146c35]"
                @click="openCreate"
            >
                <Plus class="size-4" />Добавить критерий
            </button>
        </div>

        <section class="mb-6 grid gap-3 sm:grid-cols-3">
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm">
                <p class="text-sm font-medium text-[#718078]">Активные критерии</p>
                <p class="mt-2 text-3xl font-bold">{{ activeCriteria.length }}</p>
                <p class="mt-1 text-xs text-[#829087]">Используются в новой анкете</p>
            </article>
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm">
                <p class="text-sm font-medium text-[#718078]">Сумма штрафов</p>
                <p class="mt-2 text-3xl font-bold">{{ activePenalty }}</p>
                <p class="mt-1 text-xs text-[#829087]">Оценка не опускается ниже нуля</p>
            </article>
            <article class="rounded-xl border border-[#e0e7e2] bg-white p-4 shadow-sm">
                <p class="text-sm font-medium text-[#718078]">Архив</p>
                <p class="mt-2 text-3xl font-bold">{{ archivedCriteria.length }}</p>
                <p class="mt-1 text-xs text-[#829087]">Исключены из новых оценок</p>
            </article>
        </section>

        <section class="overflow-hidden rounded-xl border border-[#e0e7e2] bg-white shadow-sm">
            <div class="flex flex-wrap items-center justify-between gap-3 p-4 sm:px-5">
                <div>
                    <h2 class="font-semibold">Справочник</h2>
                    <p class="mt-1 text-xs text-[#718078]">Критерии отображаются в порядке добавления</p>
                </div>
                <label class="inline-flex items-center gap-2 text-sm text-[#516158]"
                    ><input v-model="showArchived" type="checkbox" class="size-4 accent-[#16803e]" />Показать
                    архивные</label
                >
            </div>
            <div v-if="!visibleCriteria.length" class="border-t border-[#edf1ee] px-5 py-12 text-center">
                <ClipboardList class="mx-auto mb-3 size-8 text-[#93a198]" />
                <h3 class="font-semibold">{{ showArchived ? 'Архив пуст' : 'Активных критериев нет' }}</h3>
                <p class="mt-1 text-sm text-[#718078]">
                    {{
                        showArchived
                            ? 'Архивированных критериев пока нет.'
                            : 'Добавьте критерий, чтобы использовать его в новых анкетах.'
                    }}
                </p>
            </div>
            <div v-else class="overflow-x-auto border-t border-[#edf1ee]">
                <table class="criteria-table w-full min-w-[720px] border-collapse text-left text-sm">
                    <thead class="bg-[#fafcfa] text-xs font-medium text-[#718078]">
                        <tr>
                            <th class="px-4 py-3 sm:px-5">Критерий</th>
                            <th class="px-4 py-3 sm:px-5">Вопрос</th>
                            <th class="px-4 py-3 sm:px-5">Штраф</th>
                            <th class="px-4 py-3 text-right sm:px-5">Действия</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr
                            v-for="criterion in visibleCriteria"
                            :key="criterion.id"
                            class="border-t border-[#edf1ee]"
                            :class="criterion.archived ? 'bg-[#fafbfa] text-[#718078]' : ''"
                        >
                            <td class="px-4 py-3.5 sm:px-5">
                                <p class="font-semibold">{{ criterion.name }}</p>
                                <span
                                    v-if="criterion.archived"
                                    class="mt-1 inline-block rounded bg-[#eef1ef] px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide"
                                    >В архиве</span
                                >
                            </td>
                            <td class="max-w-[460px] whitespace-normal px-4 py-3.5 sm:px-5">
                                {{ criterion.question }}
                            </td>
                            <td class="px-4 py-3.5">
                                <span class="rounded-md bg-[#fff1f2] px-2 py-1 text-xs font-bold text-[#b42330]"
                                    >−{{ criterion.penalty }}</span
                                >
                            </td>
                            <td class="whitespace-nowrap px-4 py-3.5 text-right">
                                <div class="flex justify-end gap-1.5">
                                    <button
                                        v-if="criterion.archived"
                                        type="button"
                                        class="inline-flex h-8 items-center gap-1.5 rounded-md border border-[#dce5de] bg-white px-2.5 text-xs font-semibold hover:bg-[#f1f7f2]"
                                        @click="restoreCriterion(criterion)"
                                    >
                                        <ArchiveRestore class="size-3.5" />Восстановить
                                    </button>
                                    <template v-else
                                        ><button
                                            type="button"
                                            class="h-8 rounded-md border border-[#dce5de] bg-white px-2.5 text-xs font-semibold hover:bg-[#f1f7f2]"
                                            @click="openEdit(criterion)"
                                        >
                                            Изменить</button
                                        ><button
                                            type="button"
                                            class="inline-flex h-8 items-center gap-1 rounded-md px-2 text-xs font-semibold text-[#a5383c] hover:bg-[#fff1f2]"
                                            :aria-label="`Архивировать ${criterion.name}`"
                                            @click="archiveCriterion(criterion)"
                                        >
                                            <Archive class="size-3.5" />Архив
                                        </button></template
                                    >
                                </div>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <p class="border-t border-[#edf1ee] px-4 py-3 text-xs text-[#829087] sm:px-5">
                Критерии не удаляются физически: архив сохраняет связи с историческими ответами.
            </p>
        </section>

        <DialogRoot v-model:open="dialogOpen">
            <DialogPortal>
                <DialogOverlay class="fixed inset-0 z-40 bg-[#183021]/40" />
                <DialogContent
                    class="fixed left-1/2 top-1/2 z-50 max-h-[90vh] w-[min(520px,calc(100%-2rem))] -translate-x-1/2 -translate-y-1/2 overflow-y-auto rounded-2xl border border-[#dce5de] bg-white text-[#17251e] shadow-2xl focus:outline-none"
                >
                    <form class="grid gap-5 p-5 sm:p-6" @submit.prevent="saveCriterion">
                        <div class="flex items-center justify-between">
                            <div>
                                <DialogTitle class="text-lg font-bold">{{
                                    editingId ? 'Редактировать критерий' : 'Добавить критерий'
                                }}</DialogTitle
                                ><DialogDescription class="mt-1 text-xs text-[#718078]"
                                    >Поля обязательны для заполнения</DialogDescription
                                >
                            </div>
                            <button
                                type="button"
                                class="rounded-md p-1.5 text-[#718078] hover:bg-[#f1f7f2]"
                                aria-label="Закрыть"
                                @click="dialogOpen = false"
                            >
                                <X class="size-4" />
                            </button>
                        </div>
                        <label class="grid gap-1.5 text-sm font-semibold"
                            >Название<input
                                v-model="form.name"
                                maxlength="100"
                                required
                                class="h-10 rounded-lg border border-[#dce5de] px-3 font-normal outline-none focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15"
                                placeholder="Например, Компетентность"
                            /><span v-if="form.errors.name" class="text-xs font-normal text-[#b42330]">{{
                                form.errors.name
                            }}</span></label
                        >
                        <label class="grid gap-1.5 text-sm font-semibold"
                            >Вопрос<textarea
                                v-model="form.question"
                                required
                                rows="3"
                                class="resize-y rounded-lg border border-[#dce5de] px-3 py-2 font-normal outline-none focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15"
                                placeholder="Сформулируйте вопрос с ответом Да или Нет"
                            ></textarea
                            ><span v-if="form.errors.question" class="text-xs font-normal text-[#b42330]">{{
                                form.errors.question
                            }}</span></label
                        >
                        <label class="grid gap-1.5 text-sm font-semibold"
                            >Штраф (баллы)<input
                                v-model.number="form.penalty"
                                type="number"
                                min="0"
                                max="100"
                                step="1"
                                required
                                class="h-10 rounded-lg border border-[#dce5de] px-3 font-normal outline-none focus:border-[#16803e] focus:ring-2 focus:ring-[#16803e]/15"
                            /><span class="text-xs font-normal text-[#718078]"
                                >Применяется при ответе «Нет». Изменение влияет на расчёт исторических оценок.</span
                            ><span v-if="form.errors.penalty" class="text-xs font-normal text-[#b42330]">{{
                                form.errors.penalty
                            }}</span></label
                        >
                        <div class="flex justify-end gap-2 border-t border-[#edf1ee] pt-4">
                            <button
                                type="button"
                                class="h-10 rounded-lg border border-[#dce5de] px-4 text-sm font-semibold hover:bg-[#f4f7f5]"
                                @click="dialogOpen = false"
                            >
                                Отмена</button
                            ><button
                                type="submit"
                                class="h-10 rounded-lg bg-[#16803e] px-4 text-sm font-semibold text-white hover:bg-[#146c35] disabled:opacity-50"
                                :disabled="form.processing"
                            >
                                {{ form.processing ? 'Сохранение…' : 'Сохранить' }}
                            </button>
                        </div>
                    </form>
                </DialogContent>
            </DialogPortal>
        </DialogRoot>
    </AppLayout>
</template>
