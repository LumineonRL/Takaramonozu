<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import { byName } from '../core/names'
import { loadSis, type SisRow } from '../database/sis'

const rows = shallowRef<SisRow[]>()
const loadError = ref<string>()
const query = ref('')
const found = computed(() => byName(rows.value ?? [], query.value))

loadSis().then(
    (index) => (rows.value = index.sis),
    (e: unknown) => (loadError.value = String(e)),
)
</script>

<template>
    <section>
        <h2>School Idol Skills</h2>
        <p v-if="loadError" role="alert">{{ loadError }}</p>
        <p v-else-if="!rows">Loading SIS…</p>
        <template v-else>
            <label>Search by name <input v-model="query" type="search" /></label>
            <p v-if="query.trim() && found.length === 0">No SIS match.</p>
            <ul v-if="found.length">
                <li v-for="row in found" :key="row.sis_id">
                    {{ row.name }} — {{ row.attribute }}, {{ row.effect }}, {{ row.slots }} {{ row.slots === 1 ? 'slot' : 'slots' }}
                </li>
            </ul>
        </template>
    </section>
</template>
