import type { Attribute, CardRow, Effect, Rarity, Trigger } from '../database/cards'

export const RARITIES = new Map<string, Rarity>([
    ['n', 'N'],
    ['r', 'R'],
    ['sr', 'SR'],
    ['ssr', 'SSR'],
    ['ur', 'UR'],
])

export const ATTRIBUTES = new Map<string, Attribute>([
    ['smile', 'Smile'],
    ['pure', 'Pure'],
    ['cool', 'Cool'],
])

export const EFFECTS = new Map<string, Effect>([
    ['score', 'Scorer'],
    ['heal', 'Healer'],
    ['plock', 'Perfect Lock'],
    ['encore', 'Encore'],
    ['amp', 'Amplify'],
    ['trick', 'Total Trick'],
    ['psu', 'Perfect Score Up'],
    ['sru', 'Skill Rate Up'],
    ['param', 'Appeal Boost'],
    ['cf',  'Combo Bonus Up'],
    ['sync', 'Sync'],
])

export const TRIGGERS = new Map<string, Trigger>([
    ['note', 'Rhythm Icons'],
    ['perfect', 'Perfects'],
    ['combo', 'Combo'],
    ['time', 'Time'],
    ['points', 'Score'],
    ['star', 'Star Notes'],
    ['chain', 'Year Group'],
])

type Test = (card: CardRow) => boolean

export function search(cards: readonly CardRow[], query: string): CardRow[] {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean)
    if (words.length === 0) {
        return []
    }
    const characters = [...new Set(cards.map((card) => card.character))]
    const tests = words.map((word) => test(word, characters))
    return cards.filter((card) => tests.every((t) => t(card)))
}

function test(word: string, characters: readonly string[]): Test {
    if (word.startsWith('#')) {
        const id = Number(word.slice(1))
        return (card) => card.card_id === id
    }
    if (word === 'promo') {
        return (card) => card.promo
    }
    const rarity = RARITIES.get(word)
    if (rarity) {
        return (card) => card.rarity === rarity
    }
    const attribute = ATTRIBUTES.get(word)
    if (attribute) {
        return (card) => card.attribute === attribute
    }
    const effect = EFFECTS.get(word)
    if (effect) {
        return (card) => card.effect === effect
    }
    const trigger = TRIGGERS.get(word)
    if (trigger) {
        return (card) => card.trigger === trigger
    }
    const named = closest(word, characters)
    if (named.size > 0) {
        return (card) => named.has(card.character)
    }
    return (card) => card.name.toLowerCase().includes(word)
}

function closest(word: string, characters: readonly string[]): Set<string> {
    const ranks = [
        (part: string) => part === word,
        (part: string) => part.startsWith(word),
        (part: string) => part.includes(word),
    ]
    for (const rank of ranks) {
        const found = characters.filter((name) => name.toLowerCase().split(' ').some(rank))
        if (found.length > 0) {
            return new Set(found)
        }
    }
    return new Set()
}
