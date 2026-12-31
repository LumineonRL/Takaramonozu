import { deepStrictEqual, equal, throws } from 'node:assert'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

import type { AccessoryIndex } from './accessories.ts'
import { readEntries } from './db.ts'
import { readSisEntries, type SisIndex } from './sis.ts'
import { byRestriction, groupChoices, membersOf, readLanes, type Context } from './team.ts'
import { Accessories, AccessoryInventory, Cards, Deck, initSync, Sis, SisInventory, Team } from '../wasm/bindings.js'

const ROOT = new URL('../../../', import.meta.url)
const read = (path: string) => readFileSync(new URL(path, ROOT))

initSync({ module: read('frontend/src/wasm/bindings_bg.wasm') })

const cards = new Cards(read('archive/cards.rkyv'))
const accessories = new Accessories(read('archive/accessories.rkyv'))
const sis = new Sis(read('archive/sis.rkyv'))
const accessoryRows = new Map(
    (JSON.parse(read('archive/accessories-index.json').toString()) as AccessoryIndex).accessories.map((row) => [row.acc_id, row]),
)
const sisRows = new Map((JSON.parse(read('archive/sis-index.json').toString()) as SisIndex).sis.map((row) => [row.sis_id, row]))

//** The below is for testing the `refit` functions.
// It takes a Hanayo card ID, places a Hanayo accessory on her, the modifies the slot
// the ensure the accessory is unequipped. It also checks that that doesn't happen with a generic acc.
// and then it runs several SIS through. */

/** A Pure Healer. */
const HANAYO = 64
/** Made for a different Hanayo card. */
const TALISMAN = 8
/** Anyone can wear it. */
const PENDANT = 19
const [PURE_KISS, PURE_PERFUME, PURE_VEIL, PURE_CHARM, PURE_HEAL, SMILE_HEAL] = [2, 5, 29, 34, 35, 32]
const _ = null

function deckOf(n: number): Deck {
    const deck = new Deck('team')
    for (let i = 0; i < n; i++) {
        deck.add_default(cards, HANAYO)
    }
    return deck
}

const cardsOf = (team: Team) => readLanes(team).map((lane) => lane && lane.card)

function dressed(lanes: number, accs: [accId: number, level: number][], skills: number[]) {
    const deck = new Deck('team')
    const accInv = new AccessoryInventory('accs')
    const inv = new SisInventory('sis')
    accs.forEach(([id, level]) => accInv.add(accessories, id, level))
    skills.forEach((id) => inv.add(sis, id))
    const team = new Team()
    for (let lane = 0; lane < lanes; lane++) {
        team.equip_card(deck, lane, deck.add(cards, HANAYO, true, 1, 8, 100))
    }
    const ctx: Context = [deck, cards, accInv, accessories, inv, sis]
    return { deck, accs: accInv, inv, team, ctx }
}

test('new teams empty lanes', () => {
    deepStrictEqual(readLanes(new Team()), [_, _, _, _, _, _, _, _, _])
})

test('assign deck entry to lane', () => {
    const deck = deckOf(3)
    const team = new Team()
    team.equip_card(deck, 0, 1)
    throws(() => team.equip_card(deck, 8, 1), /already on this team/)
    team.equip_card(deck, 8, 2)
    deepStrictEqual(cardsOf(team), [1, _, _, _, _, _, _, _, 2])
    deepStrictEqual(Array.from(team.card_choices(deck, 4)), [0])
    deepStrictEqual(Array.from(team.card_choices(deck, 0)), [0, 1])
    throws(() => team.equip_card(deck, 4, 3), /no such entry/)
})

test('swap and clear deck entries', () => {
    const deck = deckOf(2)
    const team = new Team()
    team.equip_card(deck, 0, 0)
    team.equip_card(deck, 1, 1)
    team.swap(0, 1)
    deepStrictEqual(cardsOf(team).slice(0, 3), [1, 0, _])
    team.swap(1, 2)
    deepStrictEqual(cardsOf(team).slice(0, 3), [1, _, 0])
    team.clear(0)
    deepStrictEqual(cardsOf(team).slice(0, 3), [_, _, 0])
    deepStrictEqual(Array.from(team.card_choices(deck, 0)), [1])
})

test('team refuses invalid lanes and deck entries and accs and sis', () => {
    const deck = deckOf(1)
    const team = new Team()
    for (const lane of [9, -1, 65536, 0.5, NaN]) {
        throws(() => team.equip_card(deck, lane, 0), /invalid lane/, String(lane))
        throws(() => team.swap(0, lane), /invalid lane/, String(lane))
        throws(() => team.clear(lane), /invalid lane/, String(lane))
        throws(() => team.card_choices(deck, lane), /invalid lane/, String(lane))
    }
    for (const entry of [-1, 65535, 65536, 0.5, NaN]) {
        throws(() => team.equip_card(deck, 0, entry), /no such entry/, String(entry))
    }
    deepStrictEqual(cardsOf(team), cardsOf(new Team()))
})

test('remove deleted card from team', () => {
    const deck = deckOf(2)
    const team = new Team()
    team.equip_card(deck, 0, 0)
    team.equip_card(deck, 4, 1)
    deck.remove(0)
    team.drop_missing(deck)
    deepStrictEqual(cardsOf(team), [_, _, _, _, 1, _, _, _, _])
    equal(deck.add_default(cards, HANAYO), 0)
    deepStrictEqual(cardsOf(team), [_, _, _, _, 1, _, _, _, _])
})

test('one accessory per lane', () => {
    const { team, ctx } = dressed(2, [[PENDANT, 3], [PENDANT, 1]], [])
    deepStrictEqual(Array.from(team.accessory_choices(...ctx, 0)), [0, 1])
    deepStrictEqual(Array.from(team.accessory_choices(...ctx, 2)), [], 'no card')
    team.equip_accessory(...ctx, 0, 0)
    deepStrictEqual(readLanes(team)[0], { card: 0, accessory: 0, sis: [] })
    deepStrictEqual(Array.from(team.accessory_choices(...ctx, 1)), [1])
    throws(() => team.equip_accessory(...ctx, 1, 0), /already on this team/)
    throws(() => team.equip_accessory(...ctx, 2, 1), /no card in this lane/)
    throws(() => team.equip_accessory(...ctx, 1, 2), /no such entry/)
    throws(() => team.equip_accessory(...ctx, 9, 1), /invalid lane/)
    team.unequip_accessory(0)
    throws(() => team.unequip_accessory(0), /no such entry/)
    deepStrictEqual(Array.from(team.accessory_choices(...ctx, 1)), [0, 1])
})

test('card accessories need max level for the rest of the character', () => {
    const { accs, team, ctx } = dressed(1, [[TALISMAN, 7], [TALISMAN, 8]], [])
    deepStrictEqual(Array.from(team.accessory_choices(...ctx, 0)), [1])
    throws(() => team.equip_accessory(...ctx, 0, 0), /this card can't equip it/)
    team.equip_accessory(...ctx, 0, 1)
    accs.edit(accessories, 1, 7)
    team.refit(...ctx)
    equal(readLanes(team)[0]!.accessory, null)
})

test('sis rules', () => {
    const { team, ctx } = dressed(2, [], [PURE_KISS, PURE_KISS, PURE_VEIL, PURE_CHARM, PURE_HEAL, SMILE_HEAL])
    deepStrictEqual(Array.from(team.sis_choices(...ctx, 0)), [0, 1, 2, 4])
    throws(() => team.equip_sis(...ctx, 0, 3), /this card can't equip it/, 'charm on a healer')
    throws(() => team.equip_sis(...ctx, 0, 5), /this card can't equip it/, 'other attribute')
    team.equip_sis(...ctx, 0, 0)
    throws(() => team.equip_sis(...ctx, 0, 1), /card already has this SIS/)
    throws(() => team.equip_sis(...ctx, 1, 0), /already on this team/)
    team.equip_sis(...ctx, 0, 2)
    throws(() => team.equip_sis(...ctx, 0, 4), /not enough SIS slots/)
    deepStrictEqual(Array.from(team.sis_choices(...ctx, 0)), [])
    deepStrictEqual(Array.from(team.sis_choices(...ctx, 1)), [1, 4])
    team.unequip_sis(0, 2)
    throws(() => team.unequip_sis(0, 2), /no such entry/)
    deepStrictEqual(readLanes(team)[0]!.sis, [0])
})

test('refit after inventory edits', () => {
    const { deck, accs, inv, team, ctx } = dressed(2, [[PENDANT, 1], [PENDANT, 1]], [PURE_VEIL, PURE_PERFUME, PURE_KISS, PURE_KISS])
    team.equip_accessory(...ctx, 0, 0)
    team.equip_accessory(...ctx, 1, 1)
    for (const id of [0, 1, 2]) {
        team.equip_sis(...ctx, 0, id)
    }
    team.equip_sis(...ctx, 1, 3)
    const before = readLanes(team)
    team.refit(...ctx)
    deepStrictEqual(readLanes(team), before)

    deck.edit(cards, 0, true, 1, 5, 100)
    accs.remove(1)
    inv.remove(3)
    team.refit(...ctx)
    equal(accs.add(accessories, PENDANT, 1), 1)
    equal(inv.add(sis, PURE_KISS), 3)
    deepStrictEqual(readLanes(team).slice(0, 2), [
        { card: 0, accessory: 0, sis: [0, 2] },
        { card: 1, accessory: null, sis: [] },
    ])
})

test('strip and keep', () => {
    const { team, ctx } = dressed(1, [[PENDANT, 1]], [PURE_KISS])
    team.equip_accessory(...ctx, 0, 0)
    team.equip_sis(...ctx, 0, 0)
    team.swap(0, 4)
    deepStrictEqual(readLanes(team)[4], { card: 0, accessory: 0, sis: [0] })
    team.strip_accessories()
    deepStrictEqual(readLanes(team)[4], { card: 0, accessory: null, sis: [0] })
    team.strip_sis()
    deepStrictEqual(readLanes(team)[4], { card: 0, accessory: null, sis: [] })
})

test('lane matches card acc sis inventory', () => {
    const { deck, inv, team, ctx } = dressed(1, [[PENDANT, 3]], [PURE_VEIL, PURE_KISS, PURE_KISS])
    team.equip_accessory(...ctx, 0, 0)
    team.equip_sis(...ctx, 0, 2)
    team.equip_sis(...ctx, 0, 0)
    const accs = { entries: [{ id: 0, acc_id: PENDANT, skill_level: 3 }], byId: accessoryRows }
    const [first, ...rest] = membersOf(readLanes(team), readEntries(deck), accs, { entries: readSisEntries(inv), byId: sisRows })
    equal(first!.entry.card_id, HANAYO)
    deepStrictEqual(first!.accessory, { id: 0, acc_id: PENDANT, skill_level: 3, name: 'UR Amethyst Pendant' })
    deepStrictEqual(first!.sis.map(({ id, row }) => [id, row!.name]), [[2, 'Pure Kiss'], [0, 'Pure Veil']])
    equal(first!.slotsUsed, 5)
    deepStrictEqual(rest, Array(8).fill(undefined))
    deepStrictEqual(membersOf(readLanes(new Team()), [], null, null), Array(9).fill(undefined))
})

test('accessory equipment filter', () => {
    const owned = [PENDANT, 66, TALISMAN, 20].map((acc_id, id) => ({ id, acc_id, skill_level: 8 }))
    const card = accessoryRows.get(TALISMAN)!.card_id!
    deepStrictEqual(byRestriction(owned, accessoryRows, card).map(({ id }) => id), [2, 1, 0, 3])
})

test('all copies of a given sis are treated the same', () => {
    const entries = [
        { sis_id: PURE_KISS!, entries: [0, 2, 5] },
        { sis_id: PURE_VEIL!, entries: [1] },
    ]
    deepStrictEqual(groupChoices(Uint32Array.of(2, 5), entries), [{ sis_id: PURE_KISS, free: [2, 5] }])
})
