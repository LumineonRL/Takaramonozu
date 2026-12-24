import type { Attribute } from './cards'
import type { Report } from './db'
import init, { max_deck_bytes, Sis, SisInventory } from '../wasm/bindings.js'

export interface SisRow {
    sis_id: number
    name: string
    attribute: Attribute
    effect: 'self flat boost' | 'self percent boost' | 'all percent boost' | 'charm' | 'heal' | 'trick'
    slots: number
}

export interface SisIndex {
    version: number
    sis: SisRow[]
}

export async function loadSis(): Promise<SisIndex> {
    const response = await fetch(`${import.meta.env.BASE_URL}sis-index.json`)
    if (!response.ok) {
        throw new Error(`sis-index.json: ${response.status}`)
    }
    return (await response.json()) as SisIndex
}

/* `sis.rkyv` */
export async function loadSisDb(): Promise<Sis> {
    const [, response] = await Promise.all([init(), fetch(`${import.meta.env.BASE_URL}sis.rkyv`)])
    if (!response.ok) {
        throw new Error(`sis.rkyv: ${response.status}`)
    }
    return new Sis(new Uint8Array(await response.arrayBuffer()))
}

export interface SisEntryRow {
    sis_id: number
    entries: number[]
}

export function readSisEntries(inventory: SisInventory): SisEntryRow[] {
    const ids = inventory.ids()
    const { entries } = JSON.parse(inventory.to_json()) as { entries: number[] }
    const rows = new Map<number, SisEntryRow>()
    entries.forEach((sis_id, i) => {
        const row = rows.get(sis_id) ?? { sis_id, entries: [] }
        row.entries.push(ids[i]!)
        rows.set(sis_id, row)
    })
    return [...rows.values()].sort((a, b) => a.sis_id - b.sis_id)
}

export function setSisQuantity(inventory: SisInventory, db: Sis, sisId: number, quantity: number) {
    if (!Number.isInteger(quantity) || quantity < 0 || quantity > 9) {
        throw new RangeError('SIS quantity must be between 0 and 9')
    }
    const ids = readSisEntries(inventory).find((row) => row.sis_id === sisId)?.entries ?? []
    for (const id of ids.slice(quantity)) {
        inventory.remove(id)
    }
    const added: number[] = []
    try {
        for (let i = ids.length; i < quantity; i++) {
            added.push(inventory.add(db, sisId))
        }
    } catch (e) {
        // SIS inventories work a little differently from cards and accessories.
        // When editing a SIS inventory, you can directly change how many are owned.
        // So need to make sure it doesn't overflow the maximum allowed capacity.
        for (const id of added) {
            inventory.remove(id)
        }
        throw e
    }
}

export type SisLoadReport = Report<{ sis_id: number }>

export function parseSis(db: Sis, json: string): { inventory: SisInventory; report: SisLoadReport } {
    const loaded = SisInventory.parse(db, json)
    const report = JSON.parse(loaded.report) as SisLoadReport
    return { inventory: loaded.into_inventory(), report }
}

export const SAVED_SIS = 'inventory.sis'

export function saveSis(inventory: SisInventory, storage: Pick<Storage, 'setItem'> = localStorage) {
    storage.setItem(SAVED_SIS, inventory.to_json())
}

export function savedSis(storage: Pick<Storage, 'getItem'> = localStorage): string | null {
    return storage.getItem(SAVED_SIS)
}

export async function readSisFile(db: Sis, file: Blob): Promise<{ inventory: SisInventory; report: SisLoadReport }> {
    const max = max_deck_bytes()
    if (file.size > max) {
        throw new Error(`larger than any SIS file (over ${max / 1024} KB)`)
    }
    return parseSis(db, await file.text())
}
