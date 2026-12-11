// Compare wasm rkyv against regular x86-64 rkyv.

import { equal, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import { Cards, initSync } from './wasm/bindings.js'

const ROOT = new URL('../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

test('all cards in cards.rkyv', () => {
    const index = JSON.parse(read('archive/cards-index.json').toString()) as { cards: unknown[] }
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
