import type { AccessoryEntryRow, AccessoryRow } from './accessories'
import type { DeckRow } from './db'
import type { SisEntryRow, SisRow } from './sis'
import type { Accessories, AccessoryInventory, Cards, Deck, Sis, SisInventory, Team } from '../wasm/bindings.js'

export interface Lane {
    card: number
    accessory: number | null
    sis: number[]
}

export function readLanes(team: Team): (Lane | null)[] {
    return JSON.parse(team.lanes()) as (Lane | null)[]
}

export type Context = readonly [Deck, Cards, AccessoryInventory, Accessories, SisInventory, Sis]

/** Specifically the contents from the acc and SIS pages that a team needs. */
export interface Stock<Db, Inventory, Entry, Row> {
    db?: Db
    inventory?: Inventory
    entries: readonly Entry[]
    byId: ReadonlyMap<number, Row>
    loadError?: string
}
export type AccessoryStock = Stock<Accessories, AccessoryInventory, AccessoryEntryRow, AccessoryRow>
export type SisStock = Stock<Sis, SisInventory, SisEntryRow, SisRow>

export interface WornSis {
    id: number
    sis_id: number
    row?: SisRow
}

export interface Member {
    entry: DeckRow
    accessory?: AccessoryEntryRow & { name: string }
    sis: WornSis[]
    slotsUsed: number
}

export function membersOf(
    lanes: readonly (Lane | null)[],
    deck: readonly DeckRow[],
    accessories: AccessoryStock | null,
    sis: SisStock | null,
): (Member | undefined)[] {
    const cards = new Map(deck.map((entry) => [entry.id, entry]))
    const worn = new Map(accessories?.entries.map((entry) => [entry.id, entry]))
    const kinds = new Map(sis?.entries.flatMap(({ sis_id, entries }) => entries.map((id) => [id, sis_id] as const)))
    return lanes.map((lane) => {
        const entry = lane ? cards.get(lane.card) : undefined
        if (!lane || !entry) {
            return undefined
        }
        const accessory = lane.accessory === null ? undefined : worn.get(lane.accessory)
        const skills = lane.sis.map((id) => {
            const sis_id = kinds.get(id) ?? 0
            return { id, sis_id, row: sis?.byId.get(sis_id) }
        })
        return {
            entry,
            accessory: accessory && { ...accessory, name: accessories?.byId.get(accessory.acc_id)?.name ?? `#${accessory.acc_id}` },
            sis: skills,
            slotsUsed: skills.reduce((n, { row }) => n + (row?.slots ?? 0), 0),
        }
    })
}

/** Accessories are filtered in the following order:
 * 1) card
 * 2) character
 * 3) all other restrictions */
export function byRestriction(
    choices: readonly AccessoryEntryRow[],
    accessories: ReadonlyMap<number, AccessoryRow>,
    cardId: number,
): AccessoryEntryRow[] {
    const rank = ({ acc_id }: AccessoryEntryRow) => {
        const owner = accessories.get(acc_id)?.card_id ?? null
        return owner === cardId ? 0 : owner === null ? 2 : 1
    }
    return [...choices].sort((a, b) => rank(a) - rank(b))
}

export interface SisChoice {
    sis_id: number
    free: number[]
}

export function groupChoices(choices: Iterable<number>, entries: readonly SisEntryRow[]): SisChoice[] {
    const ids = new Set(choices)
    return entries
        .map((row) => ({ sis_id: row.sis_id, free: row.entries.filter((id) => ids.has(id)) }))
        .filter(({ free }) => free.length > 0)
}
