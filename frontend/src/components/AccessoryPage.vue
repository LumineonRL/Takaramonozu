<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef, useTemplateRef } from 'vue'
import AccessoryDialog from './AccessoryDialog.vue'
import AccessoryEntries from './AccessoryEntries.vue'
import ConfirmDialog from './ConfirmDialog.vue'
import LoadReport from './LoadReport.vue'
import { accessoryIcon } from '../core/assets'
import { download, exportInventory } from '../core/download'
import { byName } from '../core/names'
import {
    loadAccessories,
    loadAccessoryDb,
    parseAccessories,
    readAccessoryEntries,
    readAccessoryFile,
    SAVED_ACCESSORIES,
    saveAccessories,
    savedAccessories,
    type AccessoryEntryRow,
    type AccessoryLoadReport,
    type AccessoryRow,
} from '../database/accessories'
import { AccessoryInventory, skill_level_range, type Accessories } from '../wasm/bindings.js'

defineProps<{ active: boolean }>()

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
        show(restore(d))
    },
    (e: unknown) => (loadError.value = String(e)),
)
onUnmounted(() => {
    window.removeEventListener('storage', onStorage)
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
        autosave(inventory.value)
        dialog.value = undefined
    } catch (e) {
        dialogError.value = words(e)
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

defineExpose({ db, inventory, entries, byId, loadError })

const words = (e: unknown) => (e instanceof Error ? e.message : String(e))
const count = (n: number) => (n === 1 ? '1 accessory' : `${n} accessories`)
const fileInput = useTemplateRef('file')
const readingFile = ref(false)
const loadNotice = ref<{ file: string; loaded?: number; report?: AccessoryLoadReport; error?: string; unreadable?: string }>()
const confirming = shallowRef<{ message: string; action: string; answer: (yes: boolean) => void }>()
const saveError = ref<string>()
let unsaved = false
const SAVED_LABEL = 'Saved accessories'

function show(next: AccessoryInventory) {
    inventory.value?.free()
    inventory.value = next
    dialog.value = undefined
    entries.value = readAccessoryEntries(next)
}

function autosave(current: AccessoryInventory) {
    try {
        saveAccessories(current)
        unsaved = false
        saveError.value = undefined
    } catch (e) {
        unsaved = true
        saveError.value = words(e)
    }
}

function restore(accessories: Accessories): AccessoryInventory {
    let text: string | null = null
    try {
        text = savedAccessories()
    } catch (e) {
        saveError.value = words(e)
    }
    if (text !== null) {
        try {
            const { inventory: saved, report } = parseAccessories(accessories, text)
            if (report.repaired.length > 0 || report.rejected.length > 0) {
                loadNotice.value = { file: SAVED_LABEL, loaded: saved.len(), report }
            }
            return saved
        } catch (e) {
            loadNotice.value = { file: SAVED_LABEL, error: words(e), unreadable: text }
        }
    }
    return new AccessoryInventory('Accessories')
}

function onStorage(e: StorageEvent) {
    if (e.key !== SAVED_ACCESSORIES || e.newValue === null || !db.value || unsaved) {
        return
    }
    try {
        // In case newer save occurs while this event is still queued up.
        if (e.newValue !== savedAccessories()) {
            return
        }
        const { inventory: next } = parseAccessories(db.value, e.newValue)
        confirming.value?.answer(false)
        show(next)
    } catch {
        // Keeps current inventory if another tab tries to write bad dad.
    }
}
window.addEventListener('storage', onStorage)

function ask(message: string, action: string): Promise<boolean> {
    return new Promise((resolve) => {
        confirming.value = {
            message,
            action,
            answer: (yes) => {
                confirming.value = undefined
                resolve(yes)
            },
        }
    })
}

async function replaceAccessories(next: AccessoryInventory, message: string, action: string): Promise<boolean> {
    if (entries.value.length > 0 && !(await ask(message, action))) {
        next.free()
        return false
    }
    show(next)
    loadNotice.value = undefined
    autosave(next)
    return true
}

function clearAccessories() {
    const n = entries.value.length
    const message = `Remove ${n === 1 ? '1 accessory' : `all ${n} accessories`} from this inventory?`
    void replaceAccessories(new AccessoryInventory('Accessories'), message, 'Clear')
}

async function importFile() {
    const input = fileInput.value
    const file = input?.files?.[0]
    if (!input || !file || !db.value) {
        return
    }
    input.value = ''
    let parsed
    readingFile.value = true
    try {
        parsed = await readAccessoryFile(db.value, file)
    } catch (e) {
        loadNotice.value = { file: file.name, error: words(e) }
        return
    } finally {
        readingFile.value = false
    }
    const { inventory: next, report } = parsed
    const n = next.len()
    const message = `Replace the ${count(entries.value.length)} here with the ${count(n)} in ${file.name}?`
    if (await replaceAccessories(next, message, 'Replace')) {
        loadNotice.value = { file: file.name, loaded: n, report }
    }
}
</script>

<template>
    <p v-if="saveError" role="alert">Save failed: {{ saveError }} Export to keep these accessories.</p>
    <LoadReport
        v-if="loadNotice"
        :file="loadNotice.file"
        :loaded="loadNotice.loaded"
        :report="loadNotice.report"
        :error="loadNotice.error"
        :names="byId"
        :key-of="(r: { acc_id: number }) => r.acc_id"
        :units="['accessory', 'accessories']"
        @dismiss="loadNotice = undefined"
    >
        <button v-if="loadNotice.unreadable !== undefined" type="button" @click="download('saved-accessories.json', loadNotice.unreadable)">
            Download
        </button>
    </LoadReport>
    <p v-if="loadError" v-show="active">{{ loadError }}</p>
    <p v-else-if="!inventory" v-show="active">Loading accessories…</p>
    <div v-else v-show="active">
        <div class="actions">
            <button type="button" :disabled="readingFile" @click="fileInput?.click()">Import</button>
            <input ref="file" type="file" accept=".json,application/json" hidden @change="importFile" />
            <button type="button" @click="exportInventory(inventory, 'accessories')">Export</button>
            <button type="button" :disabled="readingFile || entries.length === 0" @click="clearAccessories">Clear accessories</button>
        </div>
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
    <ConfirmDialog
        v-if="confirming"
        :message="confirming.message"
        :action="confirming.action"
        @confirm="confirming.answer(true)"
        @cancel="confirming.answer(false)"
    />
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
.actions {
    display: flex;
    gap: 0.5em;
    margin-bottom: 0.5em;
}
.results {
    overflow-x: auto;
}
th {
    text-align: left;
}
</style>
