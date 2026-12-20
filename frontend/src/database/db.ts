// Not a real db, but the rkyvs kind of serve that role.

import init, { Cards, Deck, max_deck_bytes } from '../wasm/bindings.js'

/* `cards.rkyv` */
export async function loadCardDb(): Promise<Cards> {
    const [, response] = await Promise.all([init(), fetch(`${import.meta.env.BASE_URL}cards.rkyv`)])
    if (!response.ok) {
        throw new Error(`cards.rkyv: ${response.status}`)
    }
    return new Cards(new Uint8Array(await response.arrayBuffer()))
}

export interface DeckFileEntry {
    card_id: number
    idolized: boolean
    skill_level: number
    sis_slots: number
    cap_level: number
}

export interface DeckFile {
    name: string
    gallery: [number, number, number]
    entries: DeckFileEntry[]
}

export type Picks = Omit<DeckFileEntry, 'card_id'>

export interface Choices {
    unidolized: boolean
    skill_level: [number, number]
    /** [base, max], unidolized, idolized. */
    sis_slots: [[number, number], [number, number]]
    /** Only shows if idolized and UR. */
    cap_level: [number, number] | null
    default: Picks
}

export type DeckRow = DeckFileEntry & { id: number }

export function readEntries(deck: Deck): DeckRow[] {
    const ids = deck.ids()
    const { entries } = JSON.parse(deck.to_json()) as DeckFile
    return entries.map((entry, i) => ({ ...entry, id: ids[i]! }))
}

/** `K` is the row's external key. So the card or acc id and eventually SIS id. */
export interface Report<K> {
    repaired: (K & { row: number; id: number; repairs: string[] })[]
    rejected: (K & { row: number; problems: string[] })[]
}

export type LoadReport = Report<{ card_id: number }>

export function parseDeck(db: Cards, json: string): { deck: Deck; report: LoadReport } {
    const loaded = Deck.parse(db, json)
    const report = JSON.parse(loaded.report) as LoadReport
    return { deck: loaded.into_deck(), report }
}

/** `localStorage` */
export const SAVED_DECK = 'inventory.cards'

/** Throws if the browser storage is full or gets blocked. */
export function saveDeck(deck: Deck, storage: Pick<Storage, 'setItem'> = localStorage) {
    storage.setItem(SAVED_DECK, deck.to_json())
}

export function savedDeck(storage: Pick<Storage, 'getItem'> = localStorage): string | null {
    return storage.getItem(SAVED_DECK)
}

const MAX_FILE_NAME = 100

/** In case the filename has a `/` or something. */
export function deckFileName(name: string): string {
    // Machine-generated regex. Man I used to write so much regex does anyone write their own regex anymore?
    // I guess that's a dumb question when the vast majority of people don't write their own anything anymore...
    // People don't even write their own code comments!
    const safe = name.replace(/\.json$/i, '').replace(/[^\p{L}\p{M}\p{N} _.()'!-]+/gu, '_')
    const kept = [...safe].slice(0, MAX_FILE_NAME).join('').replace(/^[ ._]+|[ ._]+$/g, '')
    return `${kept || 'deck'}.json`
}

export async function readDeckFile(db: Cards, file: Blob): Promise<{ deck: Deck; report: LoadReport }> {
    const max = max_deck_bytes()
    if (file.size > max) {
        throw new Error(`larger than any deck file (over ${max / 1024} KB)`)
    }
    return parseDeck(db, await file.text())
}
