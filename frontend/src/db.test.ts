// Compare wasm rkyv against regular x86-64 rkyv.

import { deepStrictEqual, equal, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import type { CardIndex } from './cards'
import type { DeckFile } from './db.ts'
import { Cards, Deck, initSync } from './wasm/bindings.js'

const ROOT = new URL('../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

const index = JSON.parse(read('archive/cards-index.json').toString()) as CardIndex

test('all cards in cards.rkyv', () => {
    const cards = new Cards(read('archive/cards.rkyv'))
    equal(cards.len(), index.cards.length)
    cards.free()
})

test('corrupt header refused', () => {
    const bytes = read('archive/cards.rkyv')
    bytes[0] ^= 0xff
    throws(() => new Cards(bytes), /bad rkyv/)
})

test('refuse wrong file', () => {
    throws(() => new Cards(read('archive/sis.rkyv')), /bad rkyv/)
})

const cards = new Cards(read('archive/cards.rkyv'))
const entries = (deck: Deck) => (JSON.parse(deck.to_json()) as DeckFile).entries

test('adding multiple of same card', () => {
    const deck = new Deck('dupes')
    equal(deck.add_default(cards, 64), 0)
    equal(deck.add_default(cards, 64), 1)
    equal(deck.len(), 2)
    const scouted = { card_id: 64, idolized: false, skill_level: 1, cap_level: 100 }
    for (const entry of entries(deck)) {
        const { sis_slots: _, ...rest } = entry
        deepStrictEqual(rest, scouted)
    }
})

test('promos preidolized', () => {
    const promo = index.cards.find((card) => card.promo)
    if (!promo) {
        throw new Error('no promo in the index')
    }
    const deck = new Deck('promo')
    deck.add_default(cards, promo.card_id)
    equal(entries(deck)[0]?.idolized, true)
})

test('rejections', () => {
    const deck = new Deck('bad')
    throws(() => deck.add_default(cards, 0), /invalid card_id/)
    for (let i = 0; i < 300; i++) {
        deck.add_default(cards, 64)
    }
    throws(() => deck.add_default(cards, 64), /deck is full/)
    equal(deck.len(), 300)
})

// Should never actually happen in the first place buttttt can never be too safe.
test('reject invalid id', () => {
    const deck = new Deck('wrap')
    for (const id of [65536 + 64, -65536 + 64, -1, 64.5, NaN, Infinity]) {
        throws(() => deck.add_default(cards, id), /invalid card_id/, String(id))
    }
    equal(deck.len(), 0)
})
