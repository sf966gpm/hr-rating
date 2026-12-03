<script setup lang="ts">
import { computed } from 'vue';
import { categoryClasses, categoryLabels, type RatingCategory } from '../lib/rating';

const props = defineProps<{ category: RatingCategory | null | undefined }>();
const label = computed(() => (props.category ? categoryLabels[props.category] : 'Нет оценок'));
const classes = computed(() => (props.category ? categoryClasses[props.category] : 'bg-[#f1f4f2] text-[#66756c]'));
</script>

<template>
    <span class="inline-flex items-center rounded-md px-2 py-1 text-xs font-semibold" :class="classes">{{
        label
    }}</span>
</template>
