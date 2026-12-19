// Compare wasm rkyv against regular x86-64 rkyv.

import { deepStrictEqual, equal, rejects, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import type { AccessoryIndex } from './accessories'
import type { CardIndex } from './cards'
import { deckFileName, parseDeck, readDeckFile, readEntries, SAVED_DECK, saveDeck, savedDeck, type Choices, type DeckFile } from './db.ts'
import { Cards, Deck, initSync, max_deck_bytes, max_gallery } from '../wasm/bindings.js'

const ROOT = new URL('../../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

const MAX_GALLERY = 5002
const MAX_NAME_CHARS = 100
const index = JSON.parse(read('archive/cards-index.json').toString()) as CardIndex

test('all cards in cards.rkyv', () => {
    const cards = new Cards(read('archive/cards.rkyv'))
    equal(cards.len(), index.cards.length)
    cards.free()
})

test('accessory index rows are acc_ids', () => {
    const accs = JSON.parse(read('archive/accessories-index.json').toString()) as AccessoryIndex
    const raw = JSON.parse(read('data/accessories.json').toString()) as Record<string, unknown>
    deepStrictEqual(accs.accessories.map((a) => a.acc_id), Object.keys(raw).map(Number))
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

const choices = (id: number) => JSON.parse(cards.choices(id)) as Choices

test('choice defaults', () => {
    for (const card of index.cards.slice(0, 400)) {
        const deck = new Deck('defaults')
        deck.add_default(cards, card.card_id)
        const { card_id: _, ...added } = entries(deck)[0]!
        deepStrictEqual(added, choices(card.card_id).default, String(card.card_id))
    }
})

test('promo defaults', () => {
    const promo = index.cards.find((card) => card.promo && card.rarity === 'UR')!
    const c = choices(promo.card_id)
    equal(c.unidolized, false)
    deepStrictEqual(c.cap_level, [100, 500])
    deepStrictEqual(c.skill_level, [1, 8])
})

test('SL and sis bounds are validated', () => {
    const c = choices(64)
    const [, [, slots]] = c.sis_slots
    const deck = new Deck('picks')
    equal(deck.add(cards, 64, true, 8, slots, 100), 0)
    deepStrictEqual(entries(deck)[0], { card_id: 64, idolized: true, skill_level: 8, sis_slots: slots, cap_level: 100 })
    throws(() => deck.add(cards, 64, true, 9, slots, 100), /skill level not in 1\.\.=8/)
    throws(() => deck.add(cards, 64, true, 8, slots + 1, 100), /sis slots/)
    throws(() => deck.add(cards, 64, true, 8.5, slots, 100), /skill level/)
    throws(() => deck.add(cards, 64, true, NaN, NaN, 100), /skill level.*, sis slots/)
    equal(deck.len(), 1)
})

test('Idolized UR level cap', () => {
    const ur = index.cards.find((card) => card.rarity === 'UR' && !card.promo)!
    const [, [base]] = choices(ur.card_id).sis_slots
    const deck = new Deck('cap')
    deck.add(cards, ur.card_id, true, 1, base, 500)
    equal(entries(deck)[0]?.cap_level, 500)
    throws(() => deck.add(cards, ur.card_id, true, 1, base, 501), /cap level/)
    throws(() => deck.add(cards, ur.card_id, true, 1, base, 65536 + 300), /cap level/)
})

test('reject invalid card', () => {
    throws(() => cards.choices(0), /invalid card_id/)
    throws(() => cards.choices(65536 + 64), /invalid card_id/)
})

test('edits keep card and id', () => {
    const deck = new Deck('edit')
    deck.add_default(cards, 64)
    const id = deck.add_default(cards, 64)
    const [, [, slots]] = choices(64).sis_slots
    deck.edit(cards, id, true, 8, slots, 100)
    deepStrictEqual(readEntries(deck)[1], { card_id: 64, idolized: true, skill_level: 8, sis_slots: slots, cap_level: 100, id })
    equal(readEntries(deck)[0]?.skill_level, 1)
})

test('cancel edit doesnt modify', () => {
    const deck = new Deck('refused')
    const id = deck.add_default(cards, 64)
    const before = readEntries(deck)
    throws(() => deck.edit(cards, id, true, 9, 4, 100), /skill level/)
    throws(() => deck.edit(cards, id, true, 8.5, NaN, 100), /skill level.*, sis slots/)
    deepStrictEqual(readEntries(deck), before)
})

test('ids post removal', () => {
    const deck = new Deck('remove')
    for (const id of [64, 65, 67]) {
        deck.add_default(cards, id)
    }
    deck.remove(1)
    deepStrictEqual(
        readEntries(deck).map(({ id, card_id }) => [id, card_id]),
        [
            [0, 64],
            [2, 67],
        ],
    )
    deck.edit(cards, 2, true, 2, choices(67).sis_slots[1][0], 100)
    equal(readEntries(deck)[1]?.skill_level, 2)
    throws(() => deck.remove(1), /no such entry/)
    throws(() => deck.edit(cards, 1, true, 1, 4, 100), /no such entry/)
    // The lowest gaps are filled first because that's how the Rust side is set up.
    // I think the intention was to make it easier to check that less than 300 cards were in a deck?
    equal(deck.add_default(cards, 79), 1)
    deepStrictEqual(
        readEntries(deck).map(({ card_id }) => card_id),
        [64, 79, 67],
    )
})

test('wrapping ids refused', () => {
    const deck = new Deck('ids')
    deck.add_default(cards, 64)
    for (const id of [65536, -65536, 0.5, NaN, 65535]) {
        throws(() => deck.remove(id), /no such entry/, String(id))
    }
    equal(deck.len(), 1)
})

// This is Mocki. She's a mock deck to help test loading and exporting. Thanks, Mocki!
function mockDeckFile(): DeckFile {
    const ur = index.cards.find((card) => card.rarity === 'UR' && !card.promo)!
    const promo = index.cards.find((card) => card.promo)!
    return {
        name: 'Mocki Nishikino',
        gallery: [315, 1021, MAX_GALLERY],
        entries: [
            { card_id: 64, idolized: false, skill_level: 1, sis_slots: choices(64).sis_slots[0][0], cap_level: 100 },
            { card_id: ur.card_id, idolized: true, skill_level: 8, sis_slots: choices(ur.card_id).sis_slots[1][1], cap_level: 350 },
            { card_id: promo.card_id, idolized: true, skill_level: 3, sis_slots: choices(promo.card_id).sis_slots[1][0], cap_level: 100 },
        ],
    }
}

test('loading then exporting the same deck', () => {
    const text = JSON.stringify(mockDeckFile(), null, 2)
    const { deck, report } = parseDeck(cards, text)
    deepStrictEqual(report, { repaired: [], rejected: [] })
    equal(deck.len(), 3)
    equal(deck.to_json(), text)
})

test('deck loader reports rows with invalid data', () => {
    const promo = index.cards.find((card) => card.promo)!
    const row = (card_id: number, idolized: boolean, skill_level: number, sis_slots: number) =>
        ({ card_id, idolized, skill_level, sis_slots, cap_level: 100 })
    const file: DeckFile = {
        name: 'rows',
        gallery: [1, 2, 3],
        entries: [
            row(64, false, 1, choices(64).sis_slots[0][0]),
            row(0, false, 1, 0),
            row(promo.card_id, false, 1, choices(promo.card_id).sis_slots[1][0]),
            row(64, false, 9, choices(64).sis_slots[0][0]),
        ],
    }
    const { deck, report } = parseDeck(cards, JSON.stringify(file))
    equal(deck.len(), 2)
    deepStrictEqual(report, {
        repaired: [{ row: 2, id: 1, card_id: promo.card_id, repairs: ['idolized (card ships pre-idolized)'] }],
        rejected: [
            { row: 1, card_id: 0, problems: ['invalid card_id'] },
            { row: 3, card_id: 64, problems: ['skill level not in 1..=8'] },
        ],
    })
    const back = JSON.parse(deck.to_json()) as DeckFile
    deepStrictEqual([back.name, back.gallery], ['rows', [1, 2, 3]])
})

test('reject non-deck file when loading a deck', () => {
    const entry = { card_id: 64, idolized: false, sis_slots: 1 }
    for (const [text, why] of [
        ['{', /EOF/],
        [JSON.stringify({ entries: [] }), /missing field `name`/],
        [JSON.stringify({ name: 'g', gallery: [MAX_GALLERY + 1, 0, 0], entries: [] }), new RegExp(`gallery bonus past ${MAX_GALLERY}`)],
        [JSON.stringify({ name: 'id', entries: [{ ...entry, card_id: 65536 + 64 }] }), /65600/],
        [JSON.stringify({ name: 'row', entries: [{ card_id: 64 }] }), /missing field/],
        [JSON.stringify({ name: 'a'.repeat(MAX_NAME_CHARS + 1), entries: [] }), new RegExp(`name over ${MAX_NAME_CHARS} characters`)],
    ] as const) {
        throws(() => parseDeck(cards, text), why, text)
    }
})

test('reject file over size limit', async () => {
    const max = max_deck_bytes()
    const doc = JSON.stringify({ name: 'big', entries: [] })
    const fits = doc + ' '.repeat(max - doc.length)
    equal(parseDeck(cards, fits).deck.len(), 0)
    equal((await readDeckFile(cards, new Blob([fits]))).deck.len(), 0)
    throws(() => parseDeck(cards, fits + ' '), /Deck file too big/)
    await rejects(readDeckFile(cards, new Blob([fits + ' '])), /larger than any deck file \(over 1024 KB\)/)
})

test('gallery uses integers in 0 to max_gallery', () => {
    equal(max_gallery(), MAX_GALLERY)
    const deck = new Deck('g')
    deepStrictEqual(Array.from(deck.gallery()), [0, 0, 0])
    deck.set_gallery(1, 2, MAX_GALLERY)
    deepStrictEqual(Array.from(deck.gallery()), [1, 2, MAX_GALLERY])
    for (const bad of [MAX_GALLERY + 1, -1, 1.5, NaN, Infinity]) {
        throws(() => deck.set_gallery(0, bad, 0), new RegExp(`gallery bonus not in 0\\.\\.=${MAX_GALLERY}`), String(bad))
    }
    deepStrictEqual(Array.from(deck.gallery()), [1, 2, MAX_GALLERY])
    deepStrictEqual((JSON.parse(deck.to_json()) as DeckFile).gallery, [1, 2, MAX_GALLERY])
    deck.free()
})

test('file name character limit', () => {
    // Today I learned that VSC displays emoji if you paste them in.
    // I had to search engine an emoji website to copy and paste from.
    // I don't know where people normally get their emoji from.
    for (const name of ['', 'a'.repeat(MAX_NAME_CHARS), '😀'.repeat(MAX_NAME_CHARS)]) {
        const deck = new Deck(name)
        equal(deck.name(), name)
        const back = parseDeck(cards, deck.to_json()).deck
        equal(back.name(), name)
        deck.free()
        back.free()
    }
    for (const name of ['a'.repeat(MAX_NAME_CHARS + 1), '😀'.repeat(MAX_NAME_CHARS + 1)]) {
        throws(() => new Deck(name), new RegExp(`name over ${MAX_NAME_CHARS} characters`))
    }
})

test('deck exports', () => {
    const file = mockDeckFile()
    const deck = new Deck(file.name)
    for (const { card_id, idolized, skill_level, sis_slots, cap_level } of file.entries) {
        deck.add(cards, card_id, idolized, skill_level, sis_slots, cap_level)
    }
    deck.set_gallery(...file.gallery)
    equal(deck.name(), file.name)
    equal(deck.to_json(), JSON.stringify(file, null, 2))
    deck.free()
})

test('export file name', () => {
    for (const [name, safe] of [
        ['Inventory', 'Inventory.json'],
        ["μ's 2nd years", "μ's 2nd years.json"],
        ['にこにー', 'にこにー.json'],
        ['sample.json', 'sample.json'],
        ['../../etc/passwd', 'etc_passwd.json'],
        ['C:\\Users\\me\\deck', 'C_Users_me_deck.json'],
        ['\u202Egnp.exe', 'gnp.exe.json'],
        ['a<b>c:"d|e?f*', 'a_b_c_d_e_f.json'],
        ['line\nbreak\u0000', 'line_break.json'],
        ['', 'deck.json'],
        ['...', 'deck.json'],
    ] as const) {
        equal(deckFileName(name), safe, name)
    }
    equal(deckFileName('x'.repeat(1_000_000)), `${'x'.repeat(100)}.json`)
})

test('loading a saved deck', () => {
    const stored = new Map<string, string>()
    const storage = { getItem: (key: string) => stored.get(key) ?? null, setItem: (key: string, value: string) => void stored.set(key, value) }
    equal(savedDeck(storage), null)
    const text = JSON.stringify(mockDeckFile(), null, 2)
    const { deck } = parseDeck(cards, text)
    saveDeck(deck, storage)
    deepStrictEqual([...stored.keys()], [SAVED_DECK])
    equal(savedDeck(storage), text)
    const { deck: back, report } = parseDeck(cards, savedDeck(storage)!)
    deepStrictEqual(report, { repaired: [], rejected: [] })
    equal(back.to_json(), text)
    deck.free()
    back.free()
})
