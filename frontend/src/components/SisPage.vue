<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef } from 'vue'
import { byName } from '../core/names'
import { loadSis, loadSisDb, readSisEntries, type SisEntryRow, type SisRow } from '../database/sis'
import { SisInventory, type Sis } from '../wasm/bindings.js'

const rows = shallowRef<SisRow[]>()
const db = shallowRef<Sis>()
const inventory = shallowRef<SisInventory>()
const loadError = ref<string>()
Promise.all([loadSis(), loadSisDb()]).then(
    ([index, d]) => {
        rows.value = index.sis
        db.value = d
        inventory.value = new SisInventory('SIS')
    },
    (e: unknown) => (loadError.value = String(e)),
)
onUnmounted(() => {
    inventory.value?.free()
    db.value?.free()
})

const query = ref('')
const found = computed(() => byName(rows.value ?? [], query.value))
const entries = ref<SisEntryRow[]>([])
const byId = computed(() => new Map(rows.value?.map((row) => [row.sis_id, row])))
const owned = computed(() => entries.value.map((row) => ({ ...row, name: byId.value.get(row.sis_id)?.name ?? `#${row.sis_id}` })))
const counts = computed(() => new Map(entries.value.map((row) => [row.sis_id, row.entries.length])))
const changeError = ref<string>()

function change(apply: (inventory: SisInventory, db: Sis) => void) {
    if (!inventory.value || !db.value) {
        return
    }
    try {
        apply(inventory.value, db.value)
        entries.value = readSisEntries(inventory.value)
        changeError.value = undefined
    } catch (e) {
        changeError.value = e instanceof Error ? e.message : String(e)
    }
}
</script>

<template>
    <section>
        <h2>School Idol Skills</h2>
        <p v-if="loadError" role="alert">{{ loadError }}</p>
        <p v-else-if="!inventory">Loading SIS…</p>
        <template v-else>
            <div class="owned">
                <ul v-if="owned.length">
                    <li v-for="row in owned" :key="row.sis_id">
                        <button type="button" :aria-label="`Remove one ${row.name}`" @click="change((inv) => inv.remove(row.entries.at(-1)!))">
                            Remove
                        </button>
                        {{ row.name }} × {{ row.entries.length }}
                    </li>
                </ul>
                <p v-else>Search below to add SIS.</p>
            </div>
            <label>Search by name <input v-model="query" type="search" /></label>
            <p v-if="query.trim() && found.length === 0">No SIS match.</p>
            <ul v-if="found.length">
                <li v-for="row in found" :key="row.sis_id">
                    <button type="button" :aria-label="`Add ${row.name}`" @click="change((inv, d) => inv.add(d, row.sis_id))">Add</button>
                    {{ row.name }} — {{ row.attribute }}, {{ row.effect }}, {{ row.slots }} {{ row.slots === 1 ? 'slot' : 'slots' }}
                    <template v-if="counts.has(row.sis_id)">({{ counts.get(row.sis_id) }} owned)</template>
                </li>
            </ul>
            <p v-if="changeError" role="alert">{{ changeError }}</p>
        </template>
    </section>
</template>

<style scoped>
.owned {
    height: 12em;
    margin-bottom: 0.5em;
    overflow-y: auto;
}
[role='alert'] {
    position: sticky;
    bottom: 0;
    background: Canvas;
}
</style>
