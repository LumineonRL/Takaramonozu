<script setup lang="ts">
import { computed, ref } from 'vue'
import CardIcon from './CardIcon.vue'
import type { CardRow } from '../database/cards'
import { ATTRIBUTES, EFFECTS, RARITIES, search, TRIGGERS } from '../core/search'

const props = defineProps<{ cards: readonly CardRow[]; addable: boolean }>()
const emit = defineEmits<{ add: [card: CardRow] }>()

const LIMIT = 200
const query = ref('')
const found = computed(() => search(props.cards, query.value))

function keys(words: Map<string, string>): string {
    return [...words.keys()].join(', ')
}

function glossed(words: Map<string, string>): string {
    return [...words].map(([word, name]) => (word === name.toLowerCase() ? word : `${word} (${name})`)).join(', ')
}
</script>

<template>
    <section>
        <label>Search <input v-model="query" type="search" /></label>
        <dl>
            <dt>ID</dt>
            <dd>#64</dd>
            <dt>Rarity</dt>
            <dd>{{ keys(RARITIES) }}</dd>
            <dt>Attribute</dt>
            <dd>{{ keys(ATTRIBUTES) }}</dd>
            <dt>Effect</dt>
            <dd>{{ glossed(EFFECTS) }}</dd>
            <dt>Trigger</dt>
            <dd>{{ glossed(TRIGGERS) }}</dd>
            <dt>Promo</dt>
            <dd>promo</dd>
            <dt>Anything else</dt>
            <dd>any part of a character's or card's name</dd>
        </dl>
        <p v-if="query.trim() && found.length === 0">No cards match.</p>
        <p v-if="found.length > LIMIT">Showing {{ LIMIT }} of {{ found.length }}.</p>
        <div v-if="found.length > 0" class="results">
            <table>
                <thead>
                    <tr>
                        <th v-if="addable"></th>
                        <th></th>
                        <th>#</th>
                        <th>Name</th>
                        <th>Rarity</th>
                        <th>Attribute</th>
                        <th>Effect</th>
                        <th>Trigger</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="card in found.slice(0, LIMIT)" :key="card.card_id">
                        <td v-if="addable"><button type="button" @click="emit('add', card)">Add</button></td>
                        <td><CardIcon :card="card" idolized /></td>
                        <td>{{ card.card_id }}</td>
                        <td>{{ card.name }}</td>
                        <td>{{ card.rarity }}{{ card.promo ? ' promo' : '' }}</td>
                        <td>{{ card.attribute }}</td>
                        <td>{{ card.effect ?? '—' }}</td>
                        <td>{{ card.trigger ?? '—' }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>

<style scoped>
dl {
    display: grid;
    grid-template-columns: max-content auto;
    gap: 0 1em;
}
dt {
    font-weight: bold;
}
dd {
    margin: 0;
}
.results {
    overflow-x: auto;
}
th {
    text-align: left;
}
td,
th {
    padding-right: 1em;
}
</style>
