<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import CardSearch from './components/CardSearch.vue'
import ConfirmDialog from './components/ConfirmDialog.vue'
import DeckEntries from './components/DeckEntries.vue'
import EntryDialog from './components/EntryDialog.vue'
import { loadCards, type CardIndex, type CardRow } from './database/cards'
import { loadCardDb, readEntries, type Choices, type DeckRow, type Picks } from './database/db'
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
const newDeck = () => new Deck('Inventory')
loadCardDb().then(
    (d) => {
        db.value = d
        deck.value = newDeck()
    },
    (e: unknown) => (dbError.value = String(e)),
)

const entries = ref<DeckRow[]>([])
const dialog = ref<{ card: CardRow; choices: Choices; start: Picks; entry?: number }>()
const dialogError = ref<string>()
const words = (e: unknown) => (e instanceof Error ? e.message : String(e))

function choicesOf(card: CardRow): Choices | undefined {
    try {
        return db.value && (JSON.parse(db.value.choices(card.card_id)) as Choices)
    } catch (e) {
        alert(`${card.name}: ${words(e)}`)
    }
}

function openAdd(card: CardRow) {
    const choices = choicesOf(card)
    if (choices) {
        dialogError.value = undefined
        dialog.value = { card, choices, start: choices.default }
    }
}

function openEdit(row: DeckRow) {
    const card = byId.value.get(row.card_id)
    const choices = card && choicesOf(card)
    if (card && choices) {
        const { id, card_id: _, ...start } = row
        dialogError.value = undefined
        dialog.value = { card, choices, start, entry: id }
    }
}

// I'll probably have to rename all of these when I implement Accessory and SIS managers the one thing at a time.
// These are specific to changing and saving and removing cards. At least for now. Maybe I bust out some OOP
// and make an abstract Manager that supplies stubs for these functions that deck/acc/sis each implement on their own.
// Eh abstraction can come later.
function change(apply: (deck: Deck, db: Cards) => void) {
    if (!db.value || !deck.value) {
        return
    }
    try {
        apply(deck.value, db.value)
        entries.value = readEntries(deck.value)
        dialog.value = undefined
    } catch (e) {
        dialogError.value = words(e)
    }
}

function save(picks: Picks) {
    const open = dialog.value
    if (!open) {
        return
    }
    const { idolized, skill_level, sis_slots, cap_level } = picks
    change((deck, db) =>
        open.entry === undefined
            ? deck.add(db, open.card.card_id, idolized, skill_level, sis_slots, cap_level)
            : deck.edit(db, open.entry, idolized, skill_level, sis_slots, cap_level),
    )
}

function remove() {
    const entry = dialog.value?.entry
    if (entry !== undefined) {
        change((deck) => deck.remove(entry))
    }
}

const confirming = shallowRef<{ message: string; action: string; next: Deck }>()

function replaceDeck(next: Deck, message: string, action: string) {
    if (entries.value.length > 0) {
        confirming.value = { message, action, next }
    } else {
        swap(next)
    }
}

function swap(next: Deck) {
    deck.value?.free()
    deck.value = next
    entries.value = readEntries(next)
    confirming.value = undefined
}

function keep() {
    confirming.value?.next.free()
    confirming.value = undefined
}

function clearDeck() {
    const n = entries.value.length
    replaceDeck(newDeck(), `Remove ${n === 1 ? '1 card' : `all ${n} cards`} from this deck?`, 'Clear')
}
</script>

<template>
    <main>
        <h1>LLSIF Team Builder</h1>
        <p v-if="dbError">{{ dbError }}</p>
        <section v-if="deck">
            <div class="actions">
                <button type="button" :disabled="entries.length === 0" @click="clearDeck">Clear deck</button>
            </div>
            <DeckEntries v-if="entries.length > 0" :entries="entries" :cards="byId" @pick="openEdit" />
            <p v-else>Search below to add cards.</p>
        </section>
        <p v-if="error">{{ error }}</p>
        <template v-else-if="index">
            <CardSearch :cards="index.cards" :addable="deck !== undefined" @add="openAdd" />
        </template>
        <p v-else>Loading cards…</p>
        <EntryDialog
            v-if="dialog"
            :key="dialog.entry ?? `add ${dialog.card.card_id}`"
            :card="dialog.card"
            :choices="dialog.choices"
            :start="dialog.start"
            :editing="dialog.entry !== undefined"
            :error="dialogError"
            @save="save"
            @change="dialogError = undefined"
            @remove="remove"
            @cancel="dialog = undefined"
        />
        <ConfirmDialog
            v-if="confirming"
            :message="confirming.message"
            :action="confirming.action"
            @confirm="swap(confirming.next)"
            @cancel="keep"
        />
    </main>
</template>

<style scoped>
.actions {
    display: flex;
    gap: 0.5em;
    margin-bottom: 0.5em;
}
</style>
