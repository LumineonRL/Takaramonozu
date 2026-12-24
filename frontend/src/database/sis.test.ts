import { deepStrictEqual, equal, rejects, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import { parseSis, readSisEntries, readSisFile, SAVED_SIS, saveSis, savedSis, setSisQuantity, type SisIndex } from './sis.ts'
import { initSync, max_deck_bytes, max_sis, Sis, SisInventory } from '../wasm/bindings.js'

const ROOT = new URL('../../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

const MAX_SIS = max_sis()
const index = JSON.parse(read('archive/sis-index.json').toString()) as SisIndex
const sis = new Sis(read('archive/sis.rkyv'))
const [first, second] = index.sis.map((s) => s.sis_id)

test('all sis in sis.rkyv', () => {
    equal(sis.len(), index.sis.length)
})

test('refuse wrong sis file', () => {
    throws(() => new Sis(read('archive/accessories.rkyv')), /bad rkyv/)
    const bytes = read('archive/sis.rkyv')
    bytes[0] ^= 0xff
    throws(() => new Sis(bytes), /bad rkyv/)
})

test('sis add validates with manager', () => {
    const inv = new SisInventory('add')
    equal(inv.add(sis, first!), 0)
    for (const id of [0, 65536 + first!, first! - 65536, first! + 0.5, NaN]) {
        throws(() => inv.add(sis, id), /invalid sis_id/, String(id))
    }
    equal(inv.len(), 1)
    inv.free()
})

test('sis remove', () => {
    const inv = new SisInventory('remove')
    for (const id of [first!, second!, first!]) {
        inv.add(sis, id)
    }
    inv.remove(0)
    inv.remove(1)
    deepStrictEqual(Array.from(inv.ids()), [2])
    throws(() => inv.remove(1), /no such entry/)
    throws(() => inv.remove(-1), /no such entry/)
    equal(inv.add(sis, second!), 0)
    equal(inv.len(), 2)
    inv.free()
})

test('sis to_json has bare ids', () => {
    const file = { name: 'Mocki', entries: [first!, second!, second!] }
    const inv = new SisInventory(file.name)
    deepStrictEqual(file.entries.map((id) => inv.add(sis, id)), [0, 1, 2])
    equal(inv.name(), file.name)
    equal(inv.to_json(), JSON.stringify(file, null, 2))
    inv.free()
})

test('sis grouping', () => {
    const inv = new SisInventory('rows')
    deepStrictEqual(readSisEntries(inv), [])
    for (const id of [second!, first!, second!]) {
        inv.add(sis, id)
    }
    deepStrictEqual(readSisEntries(inv), [
        { sis_id: first, entries: [1] },
        { sis_id: second, entries: [0, 2] },
    ])
    inv.remove(0)
    deepStrictEqual(readSisEntries(inv), [
        { sis_id: first, entries: [1] },
        { sis_id: second, entries: [2] },
    ])
    inv.add(sis, first!)
    deepStrictEqual(readSisEntries(inv), [
        { sis_id: first, entries: [0, 1] },
        { sis_id: second, entries: [2] },
    ])
    inv.free()
})

test('SIS quantity totals', () => {
    const inv = new SisInventory('quantities')
    inv.add(sis, first!)
    inv.add(sis, second!)
    setSisQuantity(inv, sis, first!, 9)
    equal(inv.len(), 10)
    for (const n of [-1, 1.5, 10]) {
        throws(() => setSisQuantity(inv, sis, first!, n), RangeError)
    }
    setSisQuantity(inv, sis, first!, 1)
    deepStrictEqual(Array.from(inv.ids()), [0, 1])
    setSisQuantity(inv, sis, first!, 0)
    deepStrictEqual(readSisEntries(inv), [{ sis_id: second, entries: [1] }])
    inv.free()
})

test('SIS quantity capacity overflow prevention', () => {
    const inv = new SisInventory('almost full')
    for (let i = 0; i < MAX_SIS - 1; i++) {
        inv.add(sis, first!)
    }
    const before = inv.to_json()
    throws(() => setSisQuantity(inv, sis, second!, 2), /SIS inventory is full/)
    equal(inv.to_json(), before)
    setSisQuantity(inv, sis, second!, 1)
    equal(inv.len(), MAX_SIS)
    inv.free()
})

test('full sis inventory says sorry friend I am full', () => {
    const inv = new SisInventory('full')
    for (let i = 0; i < MAX_SIS; i++) {
        inv.add(sis, first!)
    }
    throws(() => inv.add(sis, first!), /SIS inventory is full/)
    equal(inv.len(), MAX_SIS)
    inv.free()
})

test('SIS import', async () => {
    const file = { name: 'mine', entries: [first, 0, second, first] }
    const { inventory, report } = await readSisFile(sis, new Blob([JSON.stringify(file)]))
    deepStrictEqual(JSON.parse(inventory.to_json()), { name: 'mine', entries: [first, second, first] })
    deepStrictEqual(report, {
        repaired: [],
        rejected: [{ row: 1, sis_id: 0, problems: ['invalid sis_id'] }],
    })
    inventory.free()
})

test('refuse the bad', async () => {
    throws(() => parseSis(sis, '{"name":"bad","entries":[{"sis_id":1}]}'), Error)
    const big = ' '.repeat(max_deck_bytes() + 1)
    throws(() => parseSis(sis, big), /SIS file too big/)
    await rejects(readSisFile(sis, new Blob([big])), /larger than any SIS file/)
})

test('SIS round trip', () => {
    const stored = new Map<string, string>()
    const storage = {
        getItem: (key: string) => stored.get(key) ?? null,
        setItem: (key: string, value: string) => void stored.set(key, value),
    }
    equal(savedSis(storage), null)
    const inv = new SisInventory('mine')
    inv.add(sis, first!)
    saveSis(inv, storage)
    equal(stored.get(SAVED_SIS), inv.to_json())
    const { inventory, report } = parseSis(sis, savedSis(storage)!)
    equal(inventory.to_json(), inv.to_json())
    deepStrictEqual(report, { repaired: [], rejected: [] })
    inventory.free()
    inv.free()
})
