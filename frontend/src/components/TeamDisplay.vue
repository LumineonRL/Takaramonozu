<!-- Mostly burrito's TeamDisplay.vue. Actually more like entirely. -->
<script setup lang="ts">
import { computed } from 'vue'
import EntryIcon from './EntryIcon.vue'
import { describeEntry } from '../core/names'
import type { CardRow } from '../database/cards'
import type { DeckRow } from '../database/db'

const props = defineProps<{ members: readonly (DeckRow | undefined)[]; cards: ReadonlyMap<number, CardRow> }>()
const selected = defineModel<number>()

const CENTER = 4
const slots = computed(() =>
    props.members.map((entry, lane) => {
        const card = entry && props.cards.get(entry.card_id)
        const label = lane === CENTER ? 'Center' : `${lane + 1}`
        return { entry, card, label, title: entry ? describeEntry(entry, card) : 'empty' }
    }),
)
</script>

<template>
    <ol :class="{ picking: selected !== undefined }">
        <li v-for="({ entry, card, label, title }, lane) in slots" :key="lane">
            <button
                type="button"
                :title="title"
                :aria-label="`Lane ${lane + 1}${lane === CENTER ? ' (center)' : ''}, ${title}`"
                :aria-pressed="selected === lane"
                @click="selected = selected === lane ? undefined : lane"
            >
                <EntryIcon v-if="entry" :entry="entry" :card="card" />
            </button>
            <span aria-hidden="true">{{ label }}</span>
        </li>
    </ol>
</template>

<style scoped>
ol {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
}
li {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    font-size: 0.75rem;
}
button {
    width: 64px;
    height: 64px;
    padding: 0;
    font: inherit;
    cursor: pointer;
    background: color-mix(in srgb, currentColor 10%, transparent);
    border: none;
    border-radius: 50%;
    transition: opacity 150ms cubic-bezier(0.4, 0, 0.2, 1);
}
.picking button:not([aria-pressed='true'], :hover, :focus-visible, :empty) {
    opacity: 0.25;
}
button[aria-pressed='true'] {
    box-shadow: 0 0 0 4px currentColor;
}
button:focus-visible {
    outline: 3px solid #2a6fd6;
    outline-offset: 5px;
}
</style>
