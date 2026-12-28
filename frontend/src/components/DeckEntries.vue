<script setup lang="ts">
import { computed } from 'vue'
import EntryIcon from './EntryIcon.vue'
import { describeEntry } from '../core/names'
import type { CardRow } from '../database/cards'
import type { DeckRow } from '../database/db'

const props = withDefaults(
    defineProps<{ entries: readonly DeckRow[]; cards: ReadonlyMap<number, CardRow>; verb?: string }>(),
    { verb: 'Edit' },
)
const emit = defineEmits<{ pick: [entry: DeckRow] }>()

const tiles = computed(() =>
    props.entries.map((entry) => {
        const card = props.cards.get(entry.card_id)
        return { entry, card, title: describeEntry(entry, card) }
    }),
)
</script>

<template>
    <ul>
        <li v-for="{ entry, card, title } in tiles" :key="entry.id">
            <button type="button" :title="title" :aria-label="`${verb} ${title}`" @click="emit('pick', entry)">
                <EntryIcon :entry="entry" :card="card" />
            </button>
        </li>
    </ul>
</template>

<style scoped>
ul {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 0 0 1em;
    padding: 0;
    list-style: none;
}
li,
li > button {
    width: 64px;
    height: 64px;
}
li > button {
    display: block;
    padding: 0;
    font: inherit;
    cursor: pointer;
    background: none;
    border: none;
    border-radius: 50%;
}
li > button:hover,
li > button:focus-visible {
    outline: 3px solid #2a6fd6;
    outline-offset: 1px;
}
</style>
