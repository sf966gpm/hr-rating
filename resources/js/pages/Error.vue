<script setup lang="ts">
defineProps<{ error: { status: number; message: string } }>();
</script>

<template>
    <main class="flex min-h-screen items-center justify-center gap-4 px-6">
        <span class="border-r border-zinc-300 pr-4 text-lg font-medium">{{ error.status }}</span>
        <p class="text-sm">{{ error.message }}</p>
    </main>
</template>
