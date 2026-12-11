<script setup lang="ts">
import { ref, shallowRef } from 'vue'
import CardSearch from './CardSearch.vue'
import { loadCards, type CardIndex } from './cards'
import { loadCardDb } from './db'
import type { Cards } from './wasm/bindings.js'

const index = ref<CardIndex>()
const error = ref<string>()
loadCards().then(
    (i) => (index.value = i),
    (e: unknown) => (error.value = String(e)),
)

const db = shallowRef<Cards>()
const dbError = ref<string>()
loadCardDb().then(
    (d) => (db.value = d),
    (e: unknown) => (dbError.value = String(e)),
)
</script>

<template>
    <main>
        <h1>LLSIF Team Builder</h1>
        <p v-if="dbError">{{ dbError }}</p>
        <p v-else-if="db">{{ db.len().toLocaleString() }} cards in the simulator.</p>
        <p v-if="error">{{ error }}</p>
        <template v-else-if="index">
            <CardSearch :cards="index.cards" />
        </template>
        <p v-else>Loading cards…</p>
    </main>
</template>
