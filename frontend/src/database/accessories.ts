import type { Report } from './db'
import init, { Accessories, AccessoryInventory, max_deck_bytes } from '../wasm/bindings.js'

export interface AccessoryRow {
    acc_id: number
    name: string
    card_id: number | null
    character: string | null
}

export interface AccessoryIndex {
    version: number
    accessories: AccessoryRow[]
}

export async function loadAccessories(): Promise<AccessoryIndex> {
    const response = await fetch(`${import.meta.env.BASE_URL}accessories-index.json`)
    if (!response.ok) {
        throw new Error(`accessories-index.json: ${response.status}`)
    }
    return (await response.json()) as AccessoryIndex
}

/* `accessories.rkyv` */
export async function loadAccessoryDb(): Promise<Accessories> {
    const [, response] = await Promise.all([init(), fetch(`${import.meta.env.BASE_URL}accessories.rkyv`)])
    if (!response.ok) {
        throw new Error(`accessories.rkyv: ${response.status}`)
    }
    return new Accessories(new Uint8Array(await response.arrayBuffer()))
}

export interface AccessoryFileEntry {
    acc_id: number
    skill_level: number
}

export type AccessoryEntryRow = AccessoryFileEntry & { id: number }

export function readAccessoryEntries(inventory: AccessoryInventory): AccessoryEntryRow[] {
    const ids = inventory.ids()
    const { entries } = JSON.parse(inventory.to_json()) as { entries: AccessoryFileEntry[] }
    return entries.map((entry, i) => ({ ...entry, id: ids[i]! }))
}

export type AccessoryLoadReport = Report<{ acc_id: number }>

export function parseAccessories(db: Accessories, json: string): { inventory: AccessoryInventory; report: AccessoryLoadReport } {
    const loaded = AccessoryInventory.parse(db, json)
    const report = JSON.parse(loaded.report) as AccessoryLoadReport
    return { inventory: loaded.into_inventory(), report }
}

export const SAVED_ACCESSORIES = 'inventory.accessories'

export function saveAccessories(inventory: AccessoryInventory, storage: Pick<Storage, 'setItem'> = localStorage) {
    storage.setItem(SAVED_ACCESSORIES, inventory.to_json())
}

export function savedAccessories(storage: Pick<Storage, 'getItem'> = localStorage): string | null {
    return storage.getItem(SAVED_ACCESSORIES)
}

export async function readAccessoryFile(db: Accessories, file: Blob): Promise<{ inventory: AccessoryInventory; report: AccessoryLoadReport }> {
    const max = max_deck_bytes()
    if (file.size > max) {
        throw new Error(`larger than any accessory file (over ${max / 1024} KB)`)
    }
    return parseAccessories(db, await file.text())
}
