import { equal } from 'node:assert'
import { test } from 'node:test'

import { PAGES, pageOf } from './pages.ts'

test('each page has its own hash', () => {
    for (const { id } of PAGES) {
        equal(pageOf(`#${id}`), id)
    }
})

test('any other hash is the About page', () => {
    for (const hash of ['', '#', '#Deck', '#deck/', '#deck?x', '# deck', 'deck', '#__proto__', '#<img src=x onerror=alert(1)>']) {
        equal(pageOf(hash), 'about', hash)
    }
})
