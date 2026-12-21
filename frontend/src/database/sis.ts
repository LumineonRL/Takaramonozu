import type { Attribute } from './cards'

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
