<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef } from 'vue'
import { accessoryIcon } from '../core/assets'
import { byName } from '../core/names'
import {
    loadAccessories,
    loadAccessoryDb,
    readAccessoryEntries,
    type AccessoryEntryRow,
    type AccessoryRow,
} from '../database/accessories'
import { AccessoryInventory, type Accessories } from '../wasm/bindings.js'

const LIMIT = 200
const rows = ref<AccessoryRow[]>()
const db = shallowRef<Accessories>()
const inventory = shallowRef<AccessoryInventory>()
const loadError = ref<string>()
Promise.all([loadAccessories(), loadAccessoryDb()]).then(
    ([index, d]) => {
        rows.value = index.accessories
        db.value = d
        inventory.value = new AccessoryInventory('Accessories')
    },
    (e: unknown) => (loadError.value = String(e)),
)
onUnmounted(() => {
    inventory.value?.free()
    db.value?.free()
})

const byId = computed(() => new Map(rows.value?.map((row) => [row.acc_id, row])))
const query = ref('')
const found = computed(() => byName(rows.value ?? [], query.value))
const level = ref(1)
const entries = ref<AccessoryEntryRow[]>([])
const error = ref<string>()

function change(apply: (inventory: AccessoryInventory, db: Accessories) => void) {
    if (!inventory.value || !db.value) {
        return
    }
    try {
        apply(inventory.value, db.value)
        error.value = undefined
    } catch (e) {
        error.value = e instanceof Error ? e.message : String(e)
    }
    entries.value = readAccessoryEntries(inventory.value)
}
</script>

<template>
    <p v-if="loadError">{{ loadError }}</p>
    <p v-else-if="!inventory">Loading accessories…</p>
    <template v-else>
        <table v-if="entries.length > 0">
            <tbody>
                <tr v-for="entry in entries" :key="entry.id">
                    <td><img :src="accessoryIcon(entry.acc_id)" alt="" loading="lazy" /></td>
                    <td>{{ byId.get(entry.acc_id)?.name ?? `#${entry.acc_id}` }}</td>
                    <td>Skill level {{ entry.skill_level }}</td>
                    <td><button type="button" @click="change((inv) => inv.remove(entry.id))">Remove</button></td>
                </tr>
            </tbody>
        </table>
        <p v-else>Search below to add accessories.</p>
        <label>Search <input v-model="query" type="search" @input="error = undefined" /></label>
        <label>Skill level <input v-model.number="level" type="number" min="1" max="8" step="1" @input="error = undefined" /></label>
        <p v-if="error" role="alert">{{ error }}</p>
        <p v-if="query.trim() && found.length === 0">No accessories match.</p>
        <p v-if="found.length > LIMIT">Showing {{ LIMIT }} of {{ found.length }}.</p>
        <div v-if="found.length > 0" class="results">
            <table>
                <thead>
                    <tr>
                        <th></th>
                        <th></th>
                        <th>#</th>
                        <th>Name</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="row in found.slice(0, LIMIT)" :key="row.acc_id">
                        <td><button type="button" @click="change((inv, d) => inv.add(d, row.acc_id, level))">Add</button></td>
                        <td><img :src="accessoryIcon(row.acc_id)" alt="" loading="lazy" /></td>
                        <td>{{ row.acc_id }}</td>
                        <td>{{ row.name }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </template>
</template>

<style scoped>
img {
    width: 64px;
    height: 64px;
    vertical-align: middle;
}
td {
    padding-right: 1em;
}
label {
    margin-right: 1em;
}
.results {
    overflow-x: auto;
}
th {
    text-align: left;
}
</style>
