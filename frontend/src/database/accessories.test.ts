import { deepStrictEqual, equal, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import type { AccessoryIndex } from './accessories'
import { Accessories, AccessoryInventory, initSync, skill_level_range } from '../wasm/bindings.js'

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
