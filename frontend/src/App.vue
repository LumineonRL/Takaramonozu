<script setup lang="ts">
import { ref } from 'vue'
import { loadCards, type CardIndex } from './cards'

const index = ref<CardIndex>()
const error = ref<string>()
loadCards().then(
    (i) => (index.value = i),
    (e: unknown) => (error.value = String(e)),
)
</script>

<template>
    <main>
        <h1>LLSIF Team Builder</h1>
        <p v-if="error">{{ error }}</p>
        <p v-else-if="index">{{ index.cards.length }} cards.</p>
        <p v-else>Loading cards…</p>
    </main>
</template>
