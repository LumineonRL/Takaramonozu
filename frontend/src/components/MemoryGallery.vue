<script setup lang="ts">
import { ref, watch } from 'vue'

const props = defineProps<{ values: readonly number[]; max: number; error?: { index: number; message: string } }>()
const emit = defineEmits<{ set: [index: number, value: number] }>()

const ATTRIBUTES = ['Smile', 'Pure', 'Cool'] as const

// This is just what has been typed so far I wasn't really sure how to represent it.
const drafts = ref<(number | string)[]>([...props.values])
watch(
    () => props.values,
    (values) => (drafts.value = [...values]),
)
</script>

<template>
    <fieldset>
        <legend>Memory gallery</legend>
        <label v-for="(attribute, i) in ATTRIBUTES" :key="attribute">
            {{ attribute }}
            <input
                v-model="drafts[i]"
                type="number"
                min="0"
                :max
                step="1"
                :aria-invalid="error?.index === i || undefined"
                :aria-describedby="error?.index === i ? 'gallery-error' : undefined"
                @change="emit('set', i, ($event.target as HTMLInputElement).valueAsNumber)"
            />
        </label>
        <p v-if="error" id="gallery-error" role="alert">
            {{ ATTRIBUTES[error.index] }} not saved: {{ error.message }}
        </p>
    </fieldset>
</template>

<style scoped>
fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25em 1em;
    align-items: center;
    margin: 0 0 0.5em;
    border: none;
    padding: 0;
}
legend {
    float: left;
    padding: 0;
    margin-right: 0.25em;
}
input {
    width: 5em;
}
p {
    flex-basis: 100%;
    margin: 0;
}
</style>
