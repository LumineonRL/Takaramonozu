<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef, useTemplateRef } from 'vue'
import ConfirmDialog from './ConfirmDialog.vue'
import LoadReport from './LoadReport.vue'
import SisDialog from './SisDialog.vue'
import { sisIcon } from '../core/assets'
import { download, exportInventory } from '../core/download'
import { byName } from '../core/names'
import {
    loadSis,
    loadSisDb,
    parseSis,
    readSisEntries,
    readSisFile,
    SAVED_SIS,
    saveSis,
    savedSis,
    setSisQuantity,
    type SisEntryRow,
    type SisLoadReport,
    type SisRow,
} from '../database/sis'
import { SisInventory, type Sis } from '../wasm/bindings.js'

defineProps<{ active: boolean }>()

const rows = shallowRef<SisRow[]>()
const db = shallowRef<Sis>()
const inventory = shallowRef<SisInventory>()
const loadError = ref<string>()
Promise.all([loadSis(), loadSisDb()]).then(
    ([index, d]) => {
        rows.value = index.sis
        db.value = d
        restore(d)
    },
    (e: unknown) => (loadError.value = String(e)),
)
window.addEventListener('storage', onStorage)
onUnmounted(() => {
    window.removeEventListener('storage', onStorage)
    pending.value?.inventory.free()
    inventory.value?.free()
    db.value?.free()
})

const query = ref('')
const found = computed(() => byName(rows.value ?? [], query.value))
const entries = ref<SisEntryRow[]>([])
const byId = computed(() => new Map(rows.value?.map((row) => [row.sis_id, row])))
const owned = computed(() => entries.value.map((row) => ({ ...row, name: byId.value.get(row.sis_id)?.name ?? `#${row.sis_id}` })))
const counts = computed(() => new Map(entries.value.map((row) => [row.sis_id, row.entries.length])))
const dialog = ref<{ sis_id: number; name: string; count: number }>()
const dialogError = ref<string>()

function open(row: { sis_id: number; name: string }) {
    dialogError.value = undefined
    dialog.value = { sis_id: row.sis_id, name: row.name, count: counts.value.get(row.sis_id) ?? 0 }
}

function save(quantity: number) {
    if (!dialog.value || !inventory.value || !db.value) {
        return
    }
    try {
        setSisQuantity(inventory.value, db.value, dialog.value.sis_id, quantity)
        entries.value = readSisEntries(inventory.value)
        autosave(inventory.value)
        dialog.value = undefined
    } catch (e) {
        dialogError.value = words(e)
    }
}

const words = (e: unknown) => (e instanceof Error ? e.message : String(e))
const fileInput = useTemplateRef('file')
const readingFile = ref(false)
const saveError = ref<string>()
let unsaved = false
const loadNotice = ref<{ file: string; loaded?: number; report?: SisLoadReport; error?: string; unreadable?: string }>()
const pending = shallowRef<{ file: string; inventory: SisInventory; report: SisLoadReport }>()
const clearing = ref(false)

function show(next: SisInventory) {
    inventory.value?.free()
    inventory.value = next
    entries.value = readSisEntries(next)
    dialog.value = undefined
    clearing.value = false
}

function autosave(current: SisInventory) {
    try {
        saveSis(current)
        unsaved = false
        saveError.value = undefined
    } catch (e) {
        unsaved = true
        saveError.value = words(e)
    }
}

function loadSaved(d: Sis, text: string) {
    const { inventory: saved, report } = parseSis(d, text)
    cancelImport()
    show(saved)
    loadNotice.value = report.rejected.length ? { file: 'Saved SIS', loaded: saved.len(), report } : undefined
}

function restore(d: Sis) {
    let text: string | null = null
    try {
        text = savedSis()
        if (text !== null) {
            loadSaved(d, text)
            return
        }
    } catch (e) {
        if (text === null) {
            saveError.value = words(e)
        } else {
            loadNotice.value = { file: 'Saved SIS', error: words(e), unreadable: text }
        }
    }
    show(new SisInventory('SIS'))
}

function onStorage(e: StorageEvent) {
    if (e.key !== SAVED_SIS || e.newValue === null || !db.value || unsaved) {
        return
    }
    try {
        if (e.newValue === savedSis()) {
            loadSaved(db.value, e.newValue)
        }
    } catch {
        // Keeps current inventory if another tab tries to write bad.
    }
}

function cancelImport() {
    pending.value?.inventory.free()
    pending.value = undefined
}

function acceptImport() {
    if (!pending.value) {
        return
    }
    const { inventory: next, file, report } = pending.value
    pending.value = undefined
    show(next)
    autosave(next)
    loadNotice.value = { file, loaded: next.len(), report }
}

function clearSis() {
    const empty = new SisInventory('SIS')
    show(empty)
    autosave(empty)
    loadNotice.value = undefined
}

async function importFile() {
    const input = fileInput.value
    const file = input?.files?.[0]
    if (!input || !file || !db.value) {
        return
    }
    input.value = ''
    readingFile.value = true
    try {
        pending.value = { file: file.name, ...(await readSisFile(db.value, file)) }
        if (inventory.value?.is_empty()) {
            acceptImport()
        }
    } catch (e) {
        loadNotice.value = { file: file.name, error: words(e) }
    } finally {
        readingFile.value = false
    }
}
</script>

<template>
    <Teleport defer to="#notices">
        <p v-if="saveError" :class="{ 'save-error': active }" role="alert">Save failed: {{ saveError }} Export to keep these SIS.</p>
        <LoadReport
            v-if="loadNotice"
            :file="loadNotice.file"
            :loaded="loadNotice.loaded"
            :report="loadNotice.report"
            :error="loadNotice.error"
            :names="byId"
            :key-of="(r: { sis_id: number }) => r.sis_id"
            :units="['SIS', 'SIS']"
            @dismiss="loadNotice = undefined"
        >
            <button v-if="loadNotice.unreadable !== undefined" type="button" @click="download('saved-sis.json', loadNotice.unreadable)">
                Download
            </button>
        </LoadReport>
    </Teleport>
    <section v-show="active">
        <h2>School Idol Skills</h2>
        <p v-if="loadError" role="alert">{{ loadError }}</p>
        <p v-else-if="!inventory">Loading SIS…</p>
        <template v-else>
            <div class="actions">
                <button type="button" :disabled="readingFile" @click="fileInput?.click()">Import</button>
                <input ref="file" type="file" accept=".json,application/json" hidden @change="importFile" />
                <button type="button" @click="exportInventory(inventory, 'sis')">Export</button>
                <button type="button" :disabled="readingFile || entries.length === 0" @click="clearing = true">Clear SIS</button>
            </div>
            <ConfirmDialog
                v-if="pending"
                :message="`Replace the ${inventory.len()} SIS here with the ${pending.inventory.len()} SIS in ${pending.file}?`"
                action="Replace"
                @confirm="acceptImport"
                @cancel="cancelImport"
            />
            <ConfirmDialog
                v-if="clearing"
                :message="`Remove ${inventory.len() === 1 ? '1 SIS' : `all ${inventory.len()} SIS`} from this inventory?`"
                action="Clear"
                @confirm="clearSis"
                @cancel="clearing = false"
            />
            <SisDialog
                v-if="dialog"
                :sis="dialog"
                :error="dialogError"
                @save="save"
                @change="dialogError = undefined"
                @cancel="dialog = undefined"
            />
            <ul v-if="owned.length" class="owned">
                <li v-for="row in owned" :key="row.sis_id">
                    <button
                        type="button"
                        :title="`${row.name} × ${row.entries.length}`"
                        :aria-label="`Edit ${row.name}, ${row.entries.length} owned`"
                        @click="open(row)"
                    >
                        <img :src="sisIcon(row.sis_id)" width="64" height="64" alt="" loading="lazy" />
                        <span>{{ row.entries.length }}</span>
                    </button>
                </li>
            </ul>
            <p v-else>Search below to add SIS.</p>
            <label>Search by name <input v-model="query" type="search" /></label>
            <p v-if="query.trim() && found.length === 0">No SIS match.</p>
            <ul v-if="found.length" class="results">
                <li v-for="row in found" :key="row.sis_id">
                    <button type="button" :aria-label="`${counts.has(row.sis_id) ? 'Edit' : 'Add'} ${row.name}`" @click="open(row)">
                        {{ counts.has(row.sis_id) ? 'Edit' : 'Add' }}
                    </button>
                    <img :src="sisIcon(row.sis_id)" width="40" height="40" alt="" loading="lazy" />
                    <span>
                        {{ row.name }} — {{ row.attribute }}, {{ row.effect }}, {{ row.slots }} {{ row.slots === 1 ? 'slot' : 'slots' }}
                        <template v-if="counts.has(row.sis_id)">({{ counts.get(row.sis_id) }} owned)</template>
                    </span>
                </li>
            </ul>
        </template>
    </section>
</template>

<style scoped>
ul {
    padding: 0;
}
.actions {
    display: flex;
    gap: 0.5em;
    margin-bottom: 0.5em;
}
.results li {
    display: grid;
    grid-template-columns: auto auto 1fr;
    align-items: center;
    gap: 0.5em;
    overflow-wrap: anywhere;
}
.owned {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    list-style: none;
}
.owned button {
    display: block;
    position: relative;
    padding: 0;
    font: inherit;
    cursor: pointer;
    background: none;
    border: none;
    border-radius: 50%;
}
.owned button:hover,
.owned button:focus-visible {
    outline: 3px solid #2a6fd6;
    outline-offset: 1px;
}
.owned img {
    display: block;
}
.owned span {
    position: absolute;
    top: 0;
    right: 0;
    padding: 0 3px;
    font-size: 10px;
    line-height: 12px;
    color: #fff;
    background: rgb(0 0 0 / 75%);
    border-bottom-left-radius: 2px;
}
.save-error {
    position: sticky;
    top: 0;
    background: Canvas;
    z-index: 1;
}
</style>
