<script setup lang="ts">
import { computed } from 'vue';
import { categoryColors, type RatingCategory } from '../lib/rating';

const props = defineProps<{ rating: number | null; category?: RatingCategory | null; size?: 'normal' | 'small' }>();
const color = computed(() => (props.category ? categoryColors[props.category] : '#16803e'));
const score = computed(() => Math.max(0, Math.min(100, props.rating ?? 0)));
const label = computed(() =>
    props.rating == null ? '—' : `${props.rating.toLocaleString('ru-RU', { maximumFractionDigits: 1 })}%`,
);
</script>

<template>
    <div
        class="score-ring"
        :class="size === 'small' ? 'score-ring-small' : ''"
        :style="{ '--score': `${score}%`, '--ring-color': color }"
        role="img"
        :aria-label="`Рейтинг ${label}`"
    >
        <div class="ring-center"><strong>{{ label }}</strong><span>из 100</span></div>
    </div>
</template>

<style scoped>
.score-ring {
    width: 166px;
    height: 166px;
    display: grid;
    place-items: center;
    position: relative;
    border-radius: 50%;
    margin: 20px auto;
    background: conic-gradient(var(--ring-color) var(--score), #e7ece8 0);
}
.score-ring::before {
    content: '';
    position: absolute;
    inset: 12px;
    border-radius: 50%;
    background: #fff;
}
.ring-center {
    position: relative;
    text-align: center;
}
.ring-center strong {
    display: block;
    font-size: 35px;
    line-height: 1.1;
    letter-spacing: -1.5px;
}
.ring-center span {
    display: block;
    margin-top: 4px;
    color: #718078;
    font-size: 12px;
}
.score-ring-small {
    width: 54px;
    height: 54px;
    margin: 0;
}
.score-ring-small::before {
    inset: 5px;
}
.score-ring-small .ring-center strong {
    font-size: 12px;
    letter-spacing: -0.3px;
}
.score-ring-small .ring-center span {
    display: none;
}
@media (max-width: 640px) {
    .score-ring {
        width: 145px;
        height: 145px;
    }
}
</style>
