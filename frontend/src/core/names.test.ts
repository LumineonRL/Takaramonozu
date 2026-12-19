import { deepStrictEqual } from 'node:assert'
import { test } from 'node:test'

import { byName } from './names.ts'

const ROWS = [{ name: 'Honoka Bracelet' }, { name: 'Kotori Hairpin' }, { name: 'honoka ring' }]

test('empty query', () => {
    deepStrictEqual(byName(ROWS, '  '), [])
})

test('substring', () => {
    deepStrictEqual(byName(ROWS, ' HONOKA '), [ROWS[0], ROWS[2]])
    deepStrictEqual(byName(ROWS, 'pin'), [ROWS[1]])
    deepStrictEqual(byName(ROWS, 'umi'), [])
})
