<script setup lang="ts">
import { computed } from 'vue'
import CardIcon from './CardIcon.vue'
import type { CardRow } from '../database/cards'
import type { DeckFileEntry, DeckRow } from '../database/db'

const props = defineProps<{ entries: readonly DeckRow[]; cards: ReadonlyMap<number, CardRow> }>()
const emit = defineEmits<{ pick: [entry: DeckRow] }>()

const tiles = computed(() =>
    props.entries.map((entry) => {
        const card = props.cards.get(entry.card_id)
        return { entry, card, title: describe(entry, card) }
    }),
)

function describe(entry: DeckFileEntry, card: CardRow | undefined): string {
    const form = entry.idolized ? 'idolized' : 'unidolized'
    const skill = card?.effect ? `, skill level ${entry.skill_level}` : ''
    return `${card?.name ?? `#${entry.card_id}`}: ${form}${skill}, ${entry.sis_slots} SIS slots, cap level ${entry.cap_level}`
}
</script>

<template>
    <ul>
        <li v-for="{ entry, card, title } in tiles" :key="entry.id">
            <button type="button" :title="title" :aria-label="`Edit ${title}`" @click="emit('pick', entry)">
                <CardIcon v-if="card" :card="card" :idolized="entry.idolized" />
                <span v-else class="missing">#{{ entry.card_id }}</span>
                <span class="corner" aria-hidden="true">
                    <span v-if="entry.cap_level !== 100" class="tag">{{ entry.cap_level }}</span>
                    <span v-if="card?.effect" class="tag">{{ entry.skill_level }}</span>
                </span>
                <span v-if="entry.sis_slots > 0" class="tag bottom" aria-hidden="true">{{ entry.sis_slots }} SIS</span>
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
    position: relative;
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
.missing {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
}
.corner {
    position: absolute;
    top: 0;
    right: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
}
.tag {
    padding: 0 3px;
    font-size: 10px;
    line-height: 12px;
    white-space: nowrap;
    color: #fff;
    background: rgb(0 0 0 / 75%);
}
.corner .tag {
    border-bottom-left-radius: 2px;
}
.bottom {
    position: absolute;
    bottom: 0;
    left: 50%;
    border-top-left-radius: 2px;
    border-top-right-radius: 2px;
    transform: translateX(-50%);
}
</style>
