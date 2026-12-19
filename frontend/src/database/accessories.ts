import init, { Accessories, type AccessoryInventory } from '../wasm/bindings.js'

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
