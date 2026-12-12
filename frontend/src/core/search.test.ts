import { deepStrictEqual } from 'node:assert'
import { test } from 'node:test'

import type { CardRow } from '../database/cards'
import { search } from './search.ts'

const CARDS: CardRow[] = [
    {
        card_id: 5,
        name: '5 Shizuku',
        rarity: 'N',
        attribute: 'Pure',
        character: 'Shizuku',
        promo: false,
        effect: null,
        trigger: null,
    },
    {
        card_id: 64,
        name: 'Initial Hanayo',
        rarity: 'UR',
        attribute: 'Pure',
        character: 'Koizumi Hanayo',
        promo: false,
        effect: 'Healer',
        trigger: 'Rhythm Icons',
    },
    {
        card_id: 65,
        name: 'Season 1 BD Bonus Honoka',
        rarity: 'UR',
        attribute: 'Smile',
        character: 'Kosaka Honoka',
        promo: true,
        effect: 'Scorer',
        trigger: 'Combo',
    },
    {
        card_id: 90,
        name: 'Animal Nico',
        rarity: 'SR',
        attribute: 'Smile',
        character: 'Yazawa Nico',
        promo: false,
        effect: 'Scorer',
        trigger: 'Score',
    },
    {
        card_id: 1449,
        name: 'School Unity Rin',
        rarity: 'UR',
        attribute: 'Smile',
        character: 'Hoshizora Rin',
        promo: false,
        effect: 'Scorer',
        trigger: 'Year Group',
    },
    {
        card_id: 2000,
        name: 'Maid Karin',
        rarity: 'UR',
        attribute: 'Cool',
        character: 'Asaka Karin',
        promo: false,
        effect: 'Perfect Lock',
        trigger: 'Time',
    },
    {
        card_id: 2001,
        name: 'Maid Shizuku',
        rarity: 'SSR',
        attribute: 'Cool',
        character: 'Osaka Shizuku',
        promo: false,
        effect: 'Amplify',
        trigger: 'Perfects',
    },
]

function ids(query: string): number[] {
    return search(CARDS, query).map((card) => card.card_id)
}

test('empty query', () => {
    deepStrictEqual(ids(''), [])
    deepStrictEqual(ids('   '), [])
})

test('keywords', () => {
    deepStrictEqual(ids('#64'), [64])
    deepStrictEqual(ids('#'), [])
    deepStrictEqual(ids('UR'), [64, 65, 1449, 2000])
    deepStrictEqual(ids('n'), [5])
    deepStrictEqual(ids('cool'), [2000, 2001])
    deepStrictEqual(ids('score'), [65, 90, 1449])
    deepStrictEqual(ids('points'), [90])
    deepStrictEqual(ids('chain'), [1449])
    deepStrictEqual(ids('promo'), [65])
})

test('unions', () => {
    deepStrictEqual(ids('ur smile score'), [65, 1449])
    deepStrictEqual(ids('ur  smile   combo'), [65])
    deepStrictEqual(ids('ur pure plock'), [])
})

test('partial names', () => {
    deepStrictEqual(ids('rin'), [1449])
    deepStrictEqual(ids('kar'), [2000])
    deepStrictEqual(ids('ari'), [2000])
})

test('n turned niji', () => {
    deepStrictEqual(ids('shizuku'), [5, 2001])
})

test('card name fallback if no character found', () => {
    deepStrictEqual(ids('bonus'), [65])
    deepStrictEqual(ids('maid'), [2000, 2001])
    deepStrictEqual(ids('maid cool amp'), [2001])
    deepStrictEqual(ids('constructor'), [])
})
