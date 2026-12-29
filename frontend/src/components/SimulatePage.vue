<!-- The team row and the editor are mostly lovingly borrowed from burrito's TeamEditor.vue. -->
<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue'
import DeckEntries from './DeckEntries.vue'
import TeamDisplay from './TeamDisplay.vue'
import type { CardRow } from '../database/cards'
import type { DeckRow } from '../database/db'
import { readLanes } from '../database/team'
import { Team, type Deck } from '../wasm/bindings.js'

const props = defineProps<{ deck: Deck; entries: readonly DeckRow[]; cards: ReadonlyMap<number, CardRow> }>()

let team = new Team()
const lanes = ref(readLanes(team))
const selected = ref<number>()
onUnmounted(() => team.free())

watch([() => props.deck, () => props.entries], ([deck], [previous]) => {
    if (deck === previous) {
        team.drop_missing(deck)
    } else {
        team.free()
        team = new Team()
    }
    lanes.value = readLanes(team)
})

const byEntry = computed(() => new Map(props.entries.map((entry) => [entry.id, entry])))
const members = computed(() => lanes.value.map((lane) => (lane ? byEntry.value.get(lane.card) : undefined)))
const filled = computed(() => selected.value !== undefined && lanes.value[selected.value] !== null)
const choices = computed(() => {
    if (selected.value === undefined || filled.value) {
        return []
    }
    const ids = new Set(team.card_choices(props.deck, selected.value))
    return props.entries.filter((entry) => ids.has(entry.id))
})

function change(apply: (lane: number) => void) {
    if (selected.value !== undefined) {
        apply(selected.value)
        lanes.value = readLanes(team)
    }
}

function move(direction: -1 | 1) {
    change((lane) => {
        team.swap(lane, lane + direction)
        selected.value = lane + direction
    })
}
</script>

<template>
    <section>
        <TeamDisplay v-model="selected" :members="members" :cards="cards" />
        <p v-if="entries.length === 0">Add cards on the <a href="#deck">Deck page</a> to build a team with them.</p>
        <p v-else-if="selected === undefined">Click lane to edit.</p>
        <div v-else class="surface">
            <div v-if="filled" class="moves">
                <button type="button" aria-label="Move left" :disabled="selected === 0" @click="move(-1)">◄</button>
                <button type="button" aria-label="Clear lane" @click="change((lane) => team.clear(lane))">✗</button>
                <button type="button" aria-label="Move right" :disabled="selected === lanes.length - 1" @click="move(1)">►</button>
            </div>
            <p v-else-if="choices.length === 0">You might want to add more cards to your deck..</p>
            <DeckEntries
                v-else
                :entries="choices"
                :cards="cards"
                verb="Pick"
                @pick="(entry) => change((lane) => team.equip_card(deck, lane, entry.id))"
            />
        </div>
    </section>
</template>

<style scoped>
section {
    max-width: 56rem;
    margin: 0 auto;
}
p {
    text-align: center;
}
.surface {
    margin: 2rem 0;
    padding: 1rem;
    border-radius: 0.75rem;
    background: color-mix(in srgb, currentColor 5%, transparent);
    box-shadow:
        0 20px 25px -5px rgb(0 0 0 / 0.1),
        0 8px 10px -6px rgb(0 0 0 / 0.1);
}
.moves {
    display: flex;
    justify-content: center;
    gap: 0.5rem;
}
@media (min-width: 640px) {
    .surface {
        padding: 2rem;
    }
}
</style>
