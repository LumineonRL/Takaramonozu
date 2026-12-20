import { equal } from 'node:assert'
import { test } from 'node:test'

import { inventoryFileName } from './download.ts'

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
        equal(inventoryFileName(name, 'deck'), safe, name)
    }
    equal(inventoryFileName('x'.repeat(1_000_000), 'deck'), `${'x'.repeat(100)}.json`)
})

test('accessory export file name', () => {
    equal(inventoryFileName('Accessories', 'accessories'), 'Accessories.json')
    equal(inventoryFileName('../にこ.json', 'accessories'), 'にこ.json')
    equal(inventoryFileName('...', 'accessories'), 'accessories.json')
})
