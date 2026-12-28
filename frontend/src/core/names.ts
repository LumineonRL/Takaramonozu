import type { CardRow } from '../database/cards'
import type { DeckFileEntry } from '../database/db'

/** For accs and SIS to search by who can equip them */
export function byName<T extends { name: string }>(rows: readonly T[], query: string): T[] {
    const needle = query.trim().toLowerCase()
    return needle ? rows.filter((row) => row.name.toLowerCase().includes(needle)) : []
}

export function describeEntry(entry: DeckFileEntry, card: CardRow | undefined): string {
    const form = entry.idolized ? 'idolized' : 'unidolized'
    const skill = card?.effect ? `, skill level ${entry.skill_level}` : ''
    return `${card?.name ?? `#${entry.card_id}`}: ${form}${skill}, ${entry.sis_slots} SIS slots, cap level ${entry.cap_level}`
}
