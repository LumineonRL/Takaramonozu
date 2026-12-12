<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import AddDialog from './components/AddDialog.vue'
import CardSearch from './components/CardSearch.vue'
import DeckEntries from './components/DeckEntries.vue'
import { loadCards, type CardIndex, type CardRow } from './database/cards'
import { loadCardDb, type Choices, type DeckFile, type DeckFileEntry, type Picks } from './database/db'
import { Deck, type Cards } from './wasm/bindings.js'

const index = ref<CardIndex>()
const error = ref<string>()
loadCards().then(
    (i) => (index.value = i),
    (e: unknown) => (error.value = String(e)),
)
const byId = computed(() => new Map(index.value?.cards.map((card) => [card.card_id, card])))

const db = shallowRef<Cards>()
const dbError = ref<string>()
const deck = shallowRef<Deck>()
loadCardDb().then(
    (d) => {
        db.value = d
        deck.value = new Deck('Inventory')
    },
    (e: unknown) => (dbError.value = String(e)),
)

const entries = ref<DeckFileEntry[]>([])
const adding = ref<{ card: CardRow; choices: Choices }>()
const addError = ref<string>()
const words = (e: unknown) => (e instanceof Error ? e.message : String(e))

function open(card: CardRow) {
    if (!db.value) {
        return
    }
    addError.value = undefined
    try {
        adding.value = { card, choices: JSON.parse(db.value.choices(card.card_id)) as Choices }
    } catch (e) {
        alert(`${card.name}: ${words(e)}`)
    }
}

function add(picks: Picks) {
    if (!db.value || !deck.value || !adding.value) {
        return
    }
    const { card_id } = adding.value.card
    try {
        deck.value.add(db.value, card_id, picks.idolized, picks.skill_level, picks.sis_slots, picks.cap_level)
        entries.value = (JSON.parse(deck.value.to_json()) as DeckFile).entries
        adding.value = undefined
    } catch (e) {
        addError.value = words(e)
    }
}
</script>

<template>
    <main>
        <h1>LLSIF Team Builder</h1>
        <p v-if="dbError">{{ dbError }}</p>
        <section v-if="deck">
            <DeckEntries v-if="entries.length > 0" :entries="entries" :cards="byId" />
            <p v-else>Search below to add cards.</p>
        </section>
        <p v-if="error">{{ error }}</p>
        <template v-else-if="index">
            <CardSearch :cards="index.cards" :addable="deck !== undefined" @add="open" />
        </template>
        <p v-else>Loading cards…</p>
        <AddDialog
            v-if="adding"
            :key="adding.card.card_id"
            :card="adding.card"
            :choices="adding.choices"
            :error="addError"
            @add="add"
            @edit="addError = undefined"
            @cancel="adding = undefined"
        />
    </main>
</template>
