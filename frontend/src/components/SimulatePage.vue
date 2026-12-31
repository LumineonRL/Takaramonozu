<!-- The team row and the editor are mostly lovingly borrowed from burrito's TeamEditor.vue. -->
<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue'
import DeckEntries from './DeckEntries.vue'
import MemberEditor from './MemberEditor.vue'
import TeamDisplay from './TeamDisplay.vue'
import type { CardRow } from '../database/cards'
import type { DeckRow } from '../database/db'
import {
    byRestriction,
    groupChoices,
    membersOf,
    readLanes,
    type AccessoryStock,
    type Context,
    type SisStock,
} from '../database/team'
import { Team, type Cards, type Deck } from '../wasm/bindings.js'

const props = defineProps<{
    deck: Deck
    db: Cards
    entries: readonly DeckRow[]
    cards: ReadonlyMap<number, CardRow>
    accessories: AccessoryStock | null
    sis: SisStock | null
}>()

let team = new Team()
const lanes = ref(readLanes(team))
const selected = ref<number>()
onUnmounted(() => team.free())

/** Cards work slightly differently from accs and SIS. Cards load first, then the others. */
const ctx = computed<Context | undefined>(() => {
    const { accessories, sis } = props
    if (accessories?.db && accessories.inventory && sis?.db && sis.inventory) {
        return [props.deck, props.db, accessories.inventory, accessories.db, sis.inventory, sis.db]
    }
})
const loadError = computed(() => props.accessories?.loadError ?? props.sis?.loadError)

watch(
    [
        () => props.deck,
        () => props.accessories?.inventory,
        () => props.sis?.inventory,
        () => props.entries,
        () => props.accessories?.entries,
        () => props.sis?.entries,
    ],
    ([deck, accessories, sis], [oldDeck, oldAccessories, oldSis]) => {
        if (deck !== oldDeck) {
            team.free()
            team = new Team()
        }
        if (accessories !== oldAccessories) {
            team.strip_accessories()
        }
        if (sis !== oldSis) {
            team.strip_sis()
        }
        if (ctx.value) {
            team.refit(...ctx.value)
        } else {
            team.drop_missing(deck)
        }
        lanes.value = readLanes(team)
    },
)

const members = computed(() => membersOf(lanes.value, props.entries, props.accessories, props.sis))
const member = computed(() => (selected.value === undefined ? undefined : members.value[selected.value]))
const choices = computed(() => {
    if (selected.value === undefined || member.value) {
        return []
    }
    const ids = new Set(team.card_choices(props.deck, selected.value))
    return props.entries.filter((entry) => ids.has(entry.id))
})
const accessoryChoices = computed(() => {
    if (selected.value === undefined || !member.value || member.value.accessory || !ctx.value || !props.accessories) {
        return []
    }
    const ids = new Set(team.accessory_choices(...ctx.value, selected.value))
    const free = props.accessories.entries.filter((entry) => ids.has(entry.id))
    return byRestriction(free, props.accessories.byId, member.value.entry.card_id)
})
const sisChoices = computed(() =>
    selected.value === undefined || !member.value || !ctx.value || !props.sis
        ? []
        : groupChoices(team.sis_choices(...ctx.value, selected.value), props.sis.entries),
)

function change(apply: (lane: number) => void) {
    if (selected.value !== undefined) {
        apply(selected.value)
        lanes.value = readLanes(team)
    }
}

function equip(apply: (lane: number, ctx: Context) => void) {
    const current = ctx.value
    if (current) {
        change((lane) => apply(lane, current))
    }
}

function move(direction: -1 | 1) {
    change((lane) => {
        team.swap(lane, lane + direction)
        selected.value = lane + direction
    })
}
</script>

<template>
    <section>
        <TeamDisplay v-model="selected" :members="members" :cards="cards" />
        <p v-if="entries.length === 0">Add cards on the <a href="#deck">Deck page</a> to build a team with them.</p>
        <p v-else-if="selected === undefined">Click lane to edit.</p>
        <div v-else class="surface">
            <template v-if="member">
                <div class="moves">
                    <button type="button" aria-label="Move left" :disabled="selected === 0" @click="move(-1)">◄</button>
                    <button type="button" aria-label="Clear lane" @click="change((lane) => team.clear(lane))">✗</button>
                    <button type="button" aria-label="Move right" :disabled="selected === lanes.length - 1" @click="move(1)">►</button>
                </div>
                <MemberEditor
                    v-if="ctx && accessories && sis"
                    :member="member"
                    :accessories="accessories.byId"
                    :accessory-choices="accessoryChoices"
                    :sis="sis.byId"
                    :sis-choices="sisChoices"
                    @equip-accessory="(entry) => equip((lane, ctx) => team.equip_accessory(...ctx, lane, entry))"
                    @unequip-accessory="change((lane) => team.unequip_accessory(lane))"
                    @equip-sis="(entry) => equip((lane, ctx) => team.equip_sis(...ctx, lane, entry))"
                    @unequip-sis="(entry) => change((lane) => team.unequip_sis(lane, entry))"
                />
                <p v-else-if="loadError" role="alert">Accessories and SIS can't be equipped: {{ loadError }}</p>
                <p v-else>Loading accessories and SIS…</p>
            </template>
            <p v-else-if="choices.length === 0">You might want to add more cards to your deck..</p>
            <DeckEntries
                v-else
                :entries="choices"
                :cards="cards"
                verb="Pick"
                @click.capture="(e: MouseEvent) => e.detail > 1 && e.stopPropagation()"
                @pick="(entry) => change((lane) => team.equip_card(deck, lane, entry.id))"
            />
        </div>
    </section>
</template>

<style scoped>
section {
    max-width: 56rem;
    margin: 0 auto;
}
p {
    text-align: center;
}
.surface {
    margin: 2rem 0;
    padding: 1rem;
    border-radius: 0.75rem;
    background: color-mix(in srgb, currentColor 5%, transparent);
    box-shadow:
        0 20px 25px -5px rgb(0 0 0 / 0.1),
        0 8px 10px -6px rgb(0 0 0 / 0.1);
}
.moves {
    display: flex;
    justify-content: center;
    gap: 0.5rem;
}
@media (min-width: 640px) {
    .surface {
        padding: 2rem;
    }
}
</style>
