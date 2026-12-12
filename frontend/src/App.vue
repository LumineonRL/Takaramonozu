<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import CardSearch from './CardSearch.vue'
import DeckEntries from './DeckEntries.vue'
import { loadCards, type CardIndex, type CardRow } from './cards'
import { loadCardDb, type DeckFile, type DeckFileEntry } from './db'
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
const addError = ref<string>()
function add(card: CardRow) {
    if (!db.value || !deck.value) {
        return
    }
    try {
        deck.value.add_default(db.value, card.card_id)
        entries.value = (JSON.parse(deck.value.to_json()) as DeckFile).entries
        addError.value = undefined
    } catch (e) {
        addError.value = `${card.name}: ${e instanceof Error ? e.message : String(e)}`
    }
}
</script>

<template>
    <main>
        <h1>LLSIF Team Builder</h1>
        <p v-if="dbError">{{ dbError }}</p>
        <section v-if="deck">
            <p v-if="addError">{{ addError }}</p>
            <DeckEntries v-if="entries.length > 0" :entries="entries" :cards="byId" />
            <p v-else>Search below to add cards.</p>
        </section>
        <p v-if="error">{{ error }}</p>
        <template v-else-if="index">
            <CardSearch :cards="index.cards" :addable="deck !== undefined" @add="add" />
        </template>
        <p v-else>Loading cards…</p>
    </main>
</template>
