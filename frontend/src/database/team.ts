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
