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
    deepStrictEqual(describeMember({ entry }, undefined), bare)
    const accessory = { id: 1, acc_id: 19, skill_level: 7, name: 'Pendant' }
    deepStrictEqual(describeMember({ entry, accessory }, undefined), `${bare}; SL 7 Pendant equipped.`)
})
