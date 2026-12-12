export type Rarity = 'N' | 'R' | 'SR' | 'SSR' | 'UR'
export type Attribute = 'Smile' | 'Pure' | 'Cool'
export type Effect =
    | 'Scorer'
    | 'Healer'
    | 'Perfect Lock'
    | 'Encore'
    | 'Amplify'
    | 'Total Trick'
    | 'Perfect Score Up'
    | 'Skill Rate Up'
    | 'Appeal Boost'
    | 'Combo Bonus Up'
    | 'Sync'
export type Trigger =
    | 'Rhythm Icons'
    | 'Perfects'
    | 'Combo'
    | 'Time'
    | 'Score'
    | 'Star Notes'
    | 'Year Group'

export interface CardRow {
    card_id: number
    name: string
    rarity: Rarity
    attribute: Attribute
    character: string
    promo: boolean
    effect: Effect | null
    trigger: Trigger | null
}

export interface CardIndex {
    version: number
    cards: CardRow[]
}

export async function loadCards(): Promise<CardIndex> {
    const response = await fetch(`${import.meta.env.BASE_URL}cards-index.json`)
    if (!response.ok) {
        throw new Error(`cards-index.json: ${response.status}`)
    }
    return (await response.json()) as CardIndex
}
