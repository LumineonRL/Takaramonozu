<script setup lang="ts">
import { computed } from 'vue'
import CardIcon from './CardIcon.vue'
import type { CardRow } from './cards'
import type { DeckFileEntry } from './db'

const props = defineProps<{ entries: readonly DeckFileEntry[]; cards: ReadonlyMap<number, CardRow> }>()

const rows = computed(() => props.entries.map((entry) => ({ entry, card: props.cards.get(entry.card_id) })))
</script>

<template>
    <table>
        <thead>
            <tr>
                <th></th>
                <th>Name</th>
                <th>Form</th>
                <th>Skill level</th>
                <th>SIS slots</th>
                <th>Cap level</th>
            </tr>
        </thead>
        <tbody>
            <tr v-for="({ entry, card }, i) in rows" :key="i">
                <td><CardIcon v-if="card" :card="card" :idolized="entry.idolized" /></td>
                <td>{{ card?.name ?? `#${entry.card_id}` }}</td>
                <td>{{ entry.idolized ? 'Idolized' : 'Unidolized' }}</td>
                <td>{{ entry.skill_level }}</td>
                <td>{{ entry.sis_slots }}</td>
                <td>{{ entry.cap_level }}</td>
            </tr>
        </tbody>
    </table>
</template>

<style scoped>
th {
    text-align: left;
}
td,
th {
    padding-right: 1em;
}
</style>
