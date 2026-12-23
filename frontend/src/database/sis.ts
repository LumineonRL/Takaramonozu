import type { Attribute } from './cards'
import init, { Sis, type SisInventory } from '../wasm/bindings.js'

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
