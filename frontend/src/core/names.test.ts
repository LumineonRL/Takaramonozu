import { deepStrictEqual } from 'node:assert'
import { test } from 'node:test'

import { byName, describeMember } from './names.ts'

const ROWS = [{ name: 'Honoka Bracelet' }, { name: 'Kotori Hairpin' }, { name: 'honoka ring' }]

test('empty query', () => {
    deepStrictEqual(byName(ROWS, '  '), [])
})

test('substring', () => {
    deepStrictEqual(byName(ROWS, ' HONOKA '), [ROWS[0], ROWS[2]])
    deepStrictEqual(byName(ROWS, 'pin'), [ROWS[1]])
    deepStrictEqual(byName(ROWS, 'umi'), [])
})

test('accs and sis on cards', () => {
    const entry = { id: 0, card_id: 64, idolized: true, skill_level: 3, sis_slots: 8, cap_level: 100 }
    const bare = '#64: idolized, 8 SIS slots, level cap 100'
    deepStrictEqual(describeMember({ entry, sis: [], slotsUsed: 0 }, undefined), bare)
    const accessory = { id: 1, acc_id: 19, skill_level: 7, name: 'Pendant' }
    deepStrictEqual(describeMember({ entry, accessory, sis: [], slotsUsed: 0 }, undefined), `${bare}; SL 7 Pendant equipped.`)
    const row = { sis_id: 2, name: 'Pure Kiss', attribute: 'Pure', effect: 'self flat boost', slots: 1 } as const
    const sis = [{ id: 0, sis_id: 2, row }, { id: 1, sis_id: 9 }]
    deepStrictEqual(describeMember({ entry, accessory, sis, slotsUsed: 1 }, undefined), `${bare}; SL 7 Pendant, Pure Kiss, #9 equipped.`)
    deepStrictEqual(describeMember({ entry, sis, slotsUsed: 1 }, undefined), `${bare}; Pure Kiss, #9 equipped.`)
})
