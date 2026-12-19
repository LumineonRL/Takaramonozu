<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef } from 'vue'
import AccessoryDialog from './AccessoryDialog.vue'
import AccessoryEntries from './AccessoryEntries.vue'
import { accessoryIcon } from '../core/assets'
import { byName } from '../core/names'
import {
    loadAccessories,
    loadAccessoryDb,
    readAccessoryEntries,
    type AccessoryEntryRow,
    type AccessoryRow,
} from '../database/accessories'
import { AccessoryInventory, skill_level_range, type Accessories } from '../wasm/bindings.js'

const LIMIT = 200
const rows = ref<AccessoryRow[]>()
const db = shallowRef<Accessories>()
const inventory = shallowRef<AccessoryInventory>()
const loadError = ref<string>()
const levels = shallowRef<readonly [number, number]>([1, 1])
Promise.all([loadAccessories(), loadAccessoryDb()]).then(
    ([index, d]) => {
        rows.value = index.accessories
        db.value = d
        const [lo, hi] = skill_level_range()
        levels.value = [lo!, hi!]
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
const entries = ref<AccessoryEntryRow[]>([])
const dialog = ref<{ accessory: AccessoryRow; start: number; entry?: number }>()
const dialogError = ref<string>()

function openAdd(accessory: AccessoryRow) {
    dialogError.value = undefined
    dialog.value = { accessory, start: levels.value[0] }
}

function openEdit(entry: AccessoryEntryRow) {
    const accessory = byId.value.get(entry.acc_id)
    if (accessory) {
        dialogError.value = undefined
        dialog.value = { accessory, start: entry.skill_level, entry: entry.id }
    }
}

function change(apply: (inventory: AccessoryInventory, db: Accessories) => void) {
    if (!inventory.value || !db.value) {
        return
    }
    try {
        apply(inventory.value, db.value)
        entries.value = readAccessoryEntries(inventory.value)
        dialog.value = undefined
    } catch (e) {
        dialogError.value = e instanceof Error ? e.message : String(e)
    }
}

function save(skillLevel: number) {
    const open = dialog.value
    if (open) {
        change((inv, d) => {
            if (open.entry === undefined) {
                inv.add(d, open.accessory.acc_id, skillLevel)
            } else {
                inv.edit(d, open.entry, skillLevel)
            }
        })
    }
}

function remove() {
    const entry = dialog.value?.entry
    if (entry !== undefined) {
        change((inv) => inv.remove(entry))
    }
}
</script>

<template>
    <p v-if="loadError">{{ loadError }}</p>
    <p v-else-if="!inventory">Loading accessories…</p>
    <template v-else>
        <AccessoryEntries v-if="entries.length > 0" :entries="entries" :accessories="byId" @pick="openEdit" />
        <p v-else>Search below to add accessories.</p>
        <label>Search <input v-model="query" type="search" /></label>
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
                        <td><button type="button" @click="openAdd(row)">Add</button></td>
                        <td><img :src="accessoryIcon(row.acc_id)" alt="" loading="lazy" /></td>
                        <td>{{ row.acc_id }}</td>
                        <td>{{ row.name }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
        <AccessoryDialog
            v-if="dialog"
            :key="dialog.entry ?? `add ${dialog.accessory.acc_id}`"
            :accessory="dialog.accessory"
            :levels="levels"
            :start="dialog.start"
            :editing="dialog.entry !== undefined"
            :error="dialogError"
            @save="save"
            @change="dialogError = undefined"
            @remove="remove"
            @cancel="dialog = undefined"
        />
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
.results {
    overflow-x: auto;
}
th {
    text-align: left;
}
</style>
