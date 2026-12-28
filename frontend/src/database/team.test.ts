import { deepStrictEqual, equal, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import { readLanes } from './team.ts'
import { Cards, Deck, initSync, Team } from '../wasm/bindings.js'

const ROOT = new URL('../../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

const cards = new Cards(read('archive/cards.rkyv'))
const HANAYO = 64
const _ = null

function deckOf(n: number): Deck {
    const deck = new Deck('team')
    for (let i = 0; i < n; i++) {
        deck.add_default(cards, HANAYO)
    }
    return deck
}

test('new teams empty lanes', () => {
    deepStrictEqual(readLanes(new Team()), [_, _, _, _, _, _, _, _, _])
})

test('assign deck entry to lane', () => {
    const deck = deckOf(3)
    const team = new Team()
    team.equip_card(deck, 0, 1)
    throws(() => team.equip_card(deck, 8, 1), /already on this team/)
    team.equip_card(deck, 8, 2)
    deepStrictEqual(readLanes(team), [1, _, _, _, _, _, _, _, 2])
    deepStrictEqual(Array.from(team.card_choices(deck, 4)), [0])
    deepStrictEqual(Array.from(team.card_choices(deck, 0)), [0, 1])
    throws(() => team.equip_card(deck, 4, 3), /no such entry/)
})

test('swap and clear deck entries', () => {
    const deck = deckOf(2)
    const team = new Team()
    team.equip_card(deck, 0, 0)
    team.equip_card(deck, 1, 1)
    team.swap(0, 1)
    deepStrictEqual(readLanes(team).slice(0, 3), [1, 0, _])
    team.swap(1, 2)
    deepStrictEqual(readLanes(team).slice(0, 3), [1, _, 0])
    team.clear(0)
    deepStrictEqual(readLanes(team).slice(0, 3), [_, _, 0])
    deepStrictEqual(Array.from(team.card_choices(deck, 0)), [1])
})

test('team refuses invalid lanes and deck entries and accs and sis', () => {
    const deck = deckOf(1)
    const team = new Team()
    for (const lane of [9, -1, 65536, 0.5, NaN]) {
        throws(() => team.equip_card(deck, lane, 0), /invalid lane/, String(lane))
        throws(() => team.swap(0, lane), /no such lane/, String(lane))
        throws(() => team.clear(lane), /no such lane/, String(lane))
        throws(() => team.card_choices(deck, lane), /no such lane/, String(lane))
    }
    for (const entry of [-1, 65535, 65536, 0.5, NaN]) {
        throws(() => team.equip_card(deck, 0, entry), /no such entry/, String(entry))
    }
    deepStrictEqual(readLanes(team), readLanes(new Team()))
})

test('remove deleted card from team', () => {
    const deck = deckOf(2)
    const team = new Team()
    team.equip_card(deck, 0, 0)
    team.equip_card(deck, 4, 1)
    deck.remove(0)
    team.drop_missing(deck)
    deepStrictEqual(readLanes(team), [_, _, _, _, 1, _, _, _, _])
    equal(deck.add_default(cards, HANAYO), 0)
    deepStrictEqual(readLanes(team), [_, _, _, _, 1, _, _, _, _])
})
