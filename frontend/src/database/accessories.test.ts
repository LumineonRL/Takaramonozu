import { deepStrictEqual, equal, rejects, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import {
    parseAccessories,
    readAccessoryFile,
    readAccessoryEntries,
    SAVED_ACCESSORIES,
    saveAccessories,
    savedAccessories,
    type AccessoryIndex,
} from './accessories.ts'
import { SAVED_DECK } from './db.ts'
import { Accessories, AccessoryInventory, initSync, max_accessories, max_deck_bytes, skill_level_range } from '../wasm/bindings.js'

const ROOT = new URL('../../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

const index = JSON.parse(read('archive/accessories-index.json').toString()) as AccessoryIndex
const accessories = new Accessories(read('archive/accessories.rkyv'))
const [first, second] = index.accessories.map((a) => a.acc_id)

interface AccessoryFile {
    name: string
    entries: { acc_id: number; skill_level: number }[]
}

test('all accs in accessories.rkyv', () => {
    equal(accessories.len(), index.accessories.length)
})

test('refuse wrong acc file', () => {
    throws(() => new Accessories(read('archive/cards.rkyv')), /bad rkyv/)
    const bytes = read('archive/accessories.rkyv')
    bytes[0] ^= 0xff
    throws(() => new Accessories(bytes), /bad rkyv/)
})

test('accessory add validates using manager', () => {
    const inv = new AccessoryInventory('add')
    equal(inv.add(accessories, first!, 8), 0)
    throws(() => inv.add(accessories, 0, 1), /invalid acc_id/)
    throws(() => inv.add(accessories, 65536 + first!, 1), /invalid acc_id/)
    for (const level of [0, 9, 1.5, NaN]) {
        throws(() => inv.add(accessories, first!, level), /skill level not in 1\.\.=8/, String(level))
    }
    throws(() => inv.add(accessories, 0.5, 1.5), /invalid acc_id, skill level/)
    equal(inv.len(), 1)
    inv.free()
})

test('full accessory inventory rejects another copy', () => {
    const inv = new AccessoryInventory('full')
    const capacity = max_accessories()
    for (let i = 0; i < capacity; i++) {
        inv.add(accessories, first!, 1)
    }
    throws(() => inv.add(accessories, first!, 1), /accessory inventory is full/)
    equal(inv.len(), capacity)
    inv.free()
})

test('accessory remove', () => {
    const inv = new AccessoryInventory('remove')
    for (const id of [first!, second!, first!]) {
        inv.add(accessories, id, 1)
    }
    inv.remove(1)
    deepStrictEqual(Array.from(inv.ids()), [0, 2])
    throws(() => inv.remove(1), /no such entry/)
    throws(() => inv.remove(-1), /no such entry/)
    equal(inv.add(accessories, second!, 2), 1)
    equal(inv.len(), 3)
    inv.free()
})

test('accessory edit keeps id and position', () => {
    const inv = new AccessoryInventory('edit')
    for (const id of [first!, second!, first!]) {
        inv.add(accessories, id, 1)
    }
    const levels = () => (JSON.parse(inv.to_json()) as AccessoryFile).entries.map((e) => [e.acc_id, e.skill_level])
    inv.edit(accessories, 1, 6)
    deepStrictEqual(Array.from(inv.ids()), [0, 1, 2])
    deepStrictEqual(levels(), [[first, 1], [second, 6], [first, 1]])
    for (const level of [0, 9, 1.5, NaN]) {
        throws(() => inv.edit(accessories, 1, level), /skill level not in 1\.\.=8/, String(level))
    }
    inv.remove(2)
    for (const entry of [2, 3, -1, 0.5]) {
        throws(() => inv.edit(accessories, entry, 4), /no such entry/, String(entry))
    }
    deepStrictEqual(levels(), [[first, 1], [second, 6]])
    inv.free()
})

test('skill_level_range', () => {
    deepStrictEqual(Array.from(skill_level_range()), [1, 8])
})

test('accessory to_json', () => {
    const file: AccessoryFile = {
        name: 'Mocki',
        entries: [
            { acc_id: first!, skill_level: 3 },
            { acc_id: second!, skill_level: 8 },
        ],
    }
    const inv = new AccessoryInventory(file.name)
    for (const { acc_id, skill_level } of file.entries) {
        inv.add(accessories, acc_id, skill_level)
    }
    equal(inv.name(), file.name)
    const text = inv.to_json()
    equal(text, JSON.stringify(file, null, 2))
    const back = new AccessoryInventory(file.name)
    for (const { acc_id, skill_level } of (JSON.parse(text) as AccessoryFile).entries) {
        back.add(accessories, acc_id, skill_level)
    }
    equal(back.to_json(), text)
    inv.free()
    back.free()
})

const rows = (inv: AccessoryInventory) => readAccessoryEntries(inv).map(({ acc_id, skill_level }) => ({ acc_id, skill_level }))

test('accessory file loads', () => {
    const file: AccessoryFile = { name: 'mine', entries: [{ acc_id: first!, skill_level: 2 }, { acc_id: second!, skill_level: 8 }] }
    const { inventory, report } = parseAccessories(accessories, JSON.stringify(file))
    equal(inventory.name(), 'mine')
    deepStrictEqual(rows(inventory), file.entries)
    deepStrictEqual(report, { repaired: [], rejected: [] })
    inventory.free()
})

test('accessory file reports bad rows and keeps good ones', () => {
    const entries = [
        { acc_id: first!, skill_level: 2 },
        { acc_id: 0, skill_level: 1 },
        { acc_id: second!, skill_level: 9 },
        { acc_id: second!, skill_level: 4 },
    ]
    const { inventory, report } = parseAccessories(accessories, JSON.stringify({ name: 'bad', entries }))
    deepStrictEqual(rows(inventory), [entries[0], entries[3]])
    deepStrictEqual(report, {
        repaired: [],
        rejected: [
            { row: 1, acc_id: 0, problems: ['invalid acc_id'] },
            { row: 2, acc_id: second, problems: ['skill level not in 1..=8'] },
        ],
    })
    inventory.free()
})

test('refuse non-accessory file', () => {
    for (const text of ['', 'not json', '[]', '{"entries": []}', '{"name": "x", "entries": [{"acc_id": 70000}]}', '{"name": "x", "entries": [{"skill_level": 1}]}']) {
        throws(() => parseAccessories(accessories, text), Error, text)
    }
})

test('refuse oversized accessory file', async () => {
    const max = max_deck_bytes()
    const doc = JSON.stringify({ name: 'big', entries: [] })
    const fits = doc + ' '.repeat(max - doc.length)
    const { inventory } = await readAccessoryFile(accessories, new Blob([fits]))
    equal(inventory.len(), 0)
    inventory.free()
    throws(() => parseAccessories(accessories, fits + ' '), /Accessory file too big/)
    await rejects(readAccessoryFile(accessories, new Blob([fits + ' '])), /larger than any accessory file \(over 1024 KB\)/)
})

test('accessory export and import', () => {
    const inv = new AccessoryInventory('trip')
    for (const [id, level] of [[first!, 3], [second!, 8], [first!, 1]] as const) {
        inv.add(accessories, id, level)
    }
    inv.remove(1)
    const text = inv.to_json()
    const { inventory, report } = parseAccessories(accessories, text)
    equal(inventory.to_json(), text)
    deepStrictEqual(report, { repaired: [], rejected: [] })
    inv.free()
    inventory.free()
})

test('saved accessories independent of deck and I guess sis too eventually', () => {
    const stored = new Map([[SAVED_DECK, 'my cards']])
    const storage = {
        getItem: (key: string) => stored.get(key) ?? null,
        setItem: (key: string, value: string) => void stored.set(key, value),
    }
    equal(savedAccessories(storage), null)
    const inv = new AccessoryInventory('mine')
    inv.add(accessories, first!, 2)
    inv.add(accessories, first!, 8)
    saveAccessories(inv, storage)
    deepStrictEqual([...stored], [[SAVED_DECK, 'my cards'], [SAVED_ACCESSORIES, inv.to_json()]])
    const { inventory, report } = parseAccessories(accessories, savedAccessories(storage)!)
    equal(inventory.to_json(), inv.to_json())
    deepStrictEqual(report, { repaired: [], rejected: [] })
    inventory.free()
    inv.free()
})
