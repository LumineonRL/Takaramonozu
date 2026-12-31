<!-- Lovingly lifted from burrito's Field.vue. -->
<script setup lang="ts">
defineProps<{ label: string }>()
</script>

<template>
    <div class="field" role="group" :aria-label="label">
        <div class="label">{{ label }}</div>
        <div class="content"><slot /></div>
    </div>
</template>

<style scoped>
.field {
    display: flex;
    flex-direction: column;
    margin: 1rem 0;
}
.label {
    padding: 0.25rem 0;
    font-weight: 600;
}
@media (min-width: 640px) {
    .field {
        flex-direction: row;
    }
    .label {
        flex: 1 1 0;
    }
    .content {
        flex: 3 1 0;
    }
}
</style>
