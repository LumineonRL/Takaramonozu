<script setup lang="ts">
import { computed, ref, shallowRef, useTemplateRef } from 'vue'
import AccessoryPage from './components/AccessoryPage.vue'
import CardSearch from './components/CardSearch.vue'
import ConfirmDialog from './components/ConfirmDialog.vue'
import DeckEntries from './components/DeckEntries.vue'
import EntryDialog from './components/EntryDialog.vue'
import LoadReport from './components/LoadReport.vue'
import MemoryGallery from './components/MemoryGallery.vue'
import SimulatePage from './components/SimulatePage.vue'
import SisPage from './components/SisPage.vue'
import { download, exportInventory } from './core/download'
import { pageOf, PAGES } from './core/pages'
import { loadCards, type CardIndex, type CardRow } from './database/cards'
import {
    loadCardDb,
    parseDeck,
    readDeckFile,
    readEntries,
    SAVED_DECK,
    saveDeck,
    savedDeck,
    type Choices,
    type DeckRow,
    type LoadReport as Report,
    type Picks,
} from './database/db'
import { Deck, max_gallery, type Cards } from './wasm/bindings.js'

const page = ref(pageOf(location.hash))
window.addEventListener('hashchange', () => (page.value = pageOf(location.hash)))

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
        show(restoreDeck(d))
    },
    (e: unknown) => (dbError.value = String(e)),
)

const accessoryPage = useTemplateRef('accessoryPage')
const sisPage = useTemplateRef('sisPage')

const entries = ref<DeckRow[]>([])
const gallery = ref<number[]>([])
const galleryError = ref<{ index: number; message: string }>()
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
// Edit: We might be fine.
function change(apply: (deck: Deck, db: Cards) => void) {
    if (!db.value || !deck.value) {
        return
    }
    try {
        apply(deck.value, db.value)
        entries.value = readEntries(deck.value)
        autosave()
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

function readGallery(from: Deck) {
    gallery.value = Array.from(from.gallery())
    galleryError.value = undefined
}

function setGallery(index: number, value: number) {
    if (!deck.value) {
        return
    }
    const next = [...gallery.value]
    next[index] = value
    try {
        deck.value.set_gallery(next[0]!, next[1]!, next[2]!)
        readGallery(deck.value)
        autosave()
    } catch (e) {
        galleryError.value = { index, message: words(e) }
    }
}

const loadNotice = ref<{ file: string; loaded?: number; report?: Report; error?: string }>()
const confirming = shallowRef<{ message: string; action: string; answer: (yes: boolean) => void }>()

function ask(message: string, action: string): Promise<boolean> {
    return new Promise((resolve) => {
        confirming.value = {
            message,
            action,
            answer: (yes) => {
                confirming.value = undefined
                resolve(yes)
            },
        }
    })
}

async function replaceDeck(next: Deck, message: string, action: string): Promise<boolean> {
    if (entries.value.length > 0 && !(await ask(message, action))) {
        next.free()
        return false
    }
    show(next)
    loadNotice.value = undefined
    unreadable.value = undefined
    autosave()
    return true
}

function show(next: Deck) {
    deck.value?.free()
    deck.value = next
    dialog.value = undefined
    entries.value = readEntries(next)
    readGallery(next)
}

const SAVED_LABEL = 'Saved deck'
const saveError = ref<string>()
let unsaved = false
const unreadable = ref<string>()

function autosave() {
    if (!deck.value) {
        return
    }
    try {
        saveDeck(deck.value)
        unsaved = false
        saveError.value = undefined
    } catch (e) {
        unsaved = true
        saveError.value = words(e)
    }
}

function restoreDeck(db: Cards): Deck {
    let text
    try {
        text = savedDeck()
    } catch (e) {
        saveError.value = words(e)
        return newDeck()
    }
    if (text === null) {
        return newDeck()
    }
    try {
        const { deck: saved, report } = parseDeck(db, text)
        if (report.repaired.length > 0 || report.rejected.length > 0) {
            loadNotice.value = { file: SAVED_LABEL, loaded: saved.len(), report }
        }
        return saved
    } catch (e) {
        unreadable.value = text
        loadNotice.value = { file: SAVED_LABEL, error: words(e) }
        return newDeck()
    }
}

window.addEventListener('storage', (e) => {
    if (e.key !== SAVED_DECK || e.newValue === null || !db.value || unsaved) {
        return
    }
    try {
        // In case newer save occurs while this event is still queued up.
        if (e.newValue !== savedDeck()) {
            return
        }
        const { deck: next } = parseDeck(db.value, e.newValue)
        confirming.value?.answer(false)
        show(next)
    } catch {
        // is this supposed to be empty what else would you do here?
    }
})

function dismissNotice() {
    loadNotice.value = undefined
    unreadable.value = undefined
}

const cardCount = (n: number) => (n === 1 ? '1 card' : `${n} cards`)

function clearDeck() {
    const n = entries.value.length
    void replaceDeck(newDeck(), `Remove ${n === 1 ? '1 card' : `all ${n} cards`} from this deck?`, 'Clear')
}

const fileInput = useTemplateRef('file')
const readingFile = ref(false)

async function importFile() {
    const input = fileInput.value
    const file = input?.files?.[0]
    if (!input || !file || !db.value) {
        return
    }
    input.value = ''
    let parsed
    readingFile.value = true
    try {
        parsed = await readDeckFile(db.value, file)
    } catch (e) {
        loadNotice.value = { file: file.name, error: words(e) }
        return
    } finally {
        readingFile.value = false
    }
    const { deck: next, report } = parsed
    const n = next.len()
    const message = `Replace the ${cardCount(entries.value.length)} in this deck with the ${cardCount(n)} in ${file.name}?`
    if (await replaceDeck(next, message, 'Replace')) {
        loadNotice.value = { file: file.name, loaded: n, report }
    }
}
</script>

<template>
    <header>
        <h1>LLSIF Team Builder</h1>
        <nav aria-label="Pages">
            <a v-for="{ id, label } in PAGES" :key="id" :href="`#${id}`" :aria-current="page === id ? 'page' : undefined">
                {{ label }}
            </a>
        </nav>
    </header>
    <main>
        <p v-if="dbError">{{ dbError }}</p>
        <p v-if="saveError" role="alert">Save failed: {{ saveError }} Export to keep this deck.</p>
        <LoadReport
            v-if="loadNotice"
            v-bind="loadNotice"
            :names="byId"
            :key-of="(r: { card_id: number }) => r.card_id"
            @dismiss="dismissNotice"
        >
            <button v-if="unreadable" type="button" @click="download('saved-deck.json', unreadable)">
                Download
            </button>
        </LoadReport>
        <div id="notices"></div>
        <AccessoryPage ref="accessoryPage" :active="page === 'accessory'" />
        <SisPage ref="sisPage" :active="page === 'sis'" />
        <div v-show="page === 'deck'">
            <section v-if="deck">
                <div class="actions">
                    <button type="button" :disabled="readingFile" @click="fileInput?.click()">Import</button>
                    <input ref="file" type="file" accept=".json,application/json" hidden @change="importFile" />
                    <button type="button" @click="exportInventory(deck, 'deck')">Export</button>
                    <button type="button" :disabled="readingFile || entries.length === 0" @click="clearDeck">Clear deck</button>
                </div>
                <MemoryGallery :values="gallery" :max="max_gallery()" :error="galleryError" @set="setGallery" />
                <DeckEntries v-if="entries.length > 0" :entries="entries" :cards="byId" @pick="openEdit" />
                <p v-else>Search below to add cards.</p>
            </section>
            <p v-if="error">{{ error }}</p>
            <template v-else-if="index">
                <CardSearch :cards="index.cards" :addable="deck !== undefined" @add="openAdd" />
            </template>
            <p v-else>Loading cards…</p>
        </div>
        <SimulatePage
            v-if="deck && db"
            v-show="page === 'simulate'"
            :deck="deck"
            :db="db"
            :entries="entries"
            :cards="byId"
            :accessories="accessoryPage"
            :sis="sisPage"
        />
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
            @confirm="confirming.answer(true)"
            @cancel="confirming.answer(false)"
        />
    </main>
</template>

<style scoped>
:global(body) {
    margin: 0;
}
header {
    padding-top: 1rem;
    background: color-mix(in srgb, currentColor 5%, transparent);
    box-shadow:
        0 10px 15px -3px rgb(0 0 0 / 0.1),
        0 4px 6px -4px rgb(0 0 0 / 0.1);
}
h1 {
    margin: 0;
    text-align: center;
    font-size: 1.5rem;
    line-height: 2rem;
}
nav {
    display: flex;
    max-width: 42rem;
    margin: 1rem auto 0;
}
nav a {
    flex: 1 1 0;
    padding: 0.5rem;
    border-bottom: 2px solid transparent;
    color: inherit;
    text-align: center;
    text-decoration: none;
    transition: border-color 150ms cubic-bezier(0.4, 0, 0.2, 1);
}
nav a:hover {
    border-bottom-color: color-mix(in srgb, currentColor 50%, transparent);
}
nav a:active {
    border-bottom-color: color-mix(in srgb, currentColor 25%, transparent);
}
nav a[aria-current='page'] {
    border-bottom-color: currentColor;
}
main {
    padding: 1rem;
}
@media (min-width: 640px) {
    header {
        padding-top: 2rem;
        margin-bottom: 1rem;
    }
    h1 {
        font-size: 3rem;
        line-height: 1;
    }
    nav {
        margin-top: 2rem;
    }
    nav a {
        padding: 1rem;
    }
    main {
        margin-bottom: 1rem;
    }
}
.actions {
    display: flex;
    gap: 0.5em;
    margin-bottom: 0.5em;
}
#notices {
    display: contents;
}
</style>
