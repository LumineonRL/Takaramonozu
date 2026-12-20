<script setup lang="ts" generic="K">
import { computed } from 'vue'
import type { Report } from '../database/db'

const props = defineProps<{
    file: string
    loaded?: number
    report?: Report<K>
    error?: string
    names: ReadonlyMap<number, { name: string }>
    keyOf: (row: K) => number
    units?: readonly [string, string]
}>()
const emit = defineEmits<{ dismiss: [] }>()

const MAX_LINES = 50
const MAX_ERROR = 300

const count = (n: number, one: string, many: string) => `${n} ${n === 1 ? one : many}`
const clip = (text: string) => (text.length > MAX_ERROR ? `${text.slice(0, MAX_ERROR)}…` : text)
const name = (row: K) => {
    const id = props.keyOf(row)
    return props.names.get(id)?.name ?? `#${id}`
}

const lines = computed(() => {
    const report = props.report
    if (!report) {
        return []
    }
    const left = report.rejected.map((r) => ({ row: r.row, text: `Left out ${name(r)}: ${r.problems.join(', ')}` }))
    const changed = report.repaired.map((r) => ({ row: r.row, text: `Changed ${name(r)}: ${r.repairs.join(', ')}` }))
    return [...left, ...changed].sort((a, b) => a.row - b.row)
})
</script>

<template>
    <div role="status">
        <p v-if="error">{{ file }} not loaded: {{ clip(error) }}</p>
        <template v-else-if="report">
            <p>
                Loaded {{ count(loaded ?? 0, ...(units ?? ['card', 'cards'])) }} from {{ file }}.
                <template v-if="report.repaired.length">
                    {{ count(report.repaired.length, 'entry', 'entries') }} changed.
                </template>
                <template v-if="report.rejected.length">
                    {{ count(report.rejected.length, 'entry', 'entries') }} left out.
                </template>
            </p>
            <ul v-if="lines.length">
                <li v-for="line in lines.slice(0, MAX_LINES)" :key="line.row">
                    Entry {{ line.row + 1 }}: {{ line.text }}
                </li>
                <li v-if="lines.length > MAX_LINES">…and {{ lines.length - MAX_LINES }} more.</li>
            </ul>
        </template>
        <slot />
        <button type="button" @click="emit('dismiss')">Dismiss</button>
    </div>
</template>

<style scoped>
div {
    overflow-wrap: anywhere;
    margin-bottom: 0.5em;
    border-left: 3px solid #2a6fd6;
    padding: 0.25em 0.75em;
}
p,
ul {
    margin: 0 0 0.25em;
}
</style>
