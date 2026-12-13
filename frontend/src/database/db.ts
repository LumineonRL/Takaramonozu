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

export interface LoadReport {
    repaired: { row: number; id: number; card_id: number; repairs: string[] }[]
    rejected: { row: number; card_id: number; problems: string[] }[]
}

export function parseDeck(db: Cards, json: string): { deck: Deck; report: LoadReport } {
    const loaded = Deck.parse(db, json)
    const report = JSON.parse(loaded.report) as LoadReport
    return { deck: loaded.into_deck(), report }
}

export async function readDeckFile(db: Cards, file: Blob): Promise<{ deck: Deck; report: LoadReport }> {
    const max = max_deck_bytes()
    if (file.size > max) {
        throw new Error(`larger than any deck file (over ${max / 1024} KB)`)
    }
    return parseDeck(db, await file.text())
}
