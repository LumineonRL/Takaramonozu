<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef, useTemplateRef } from 'vue'
import ConfirmDialog from './ConfirmDialog.vue'
import LoadReport from './LoadReport.vue'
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
    type SisEntryRow,
    type SisLoadReport,
    type SisRow,
} from '../database/sis'
import { SisInventory, type Sis } from '../wasm/bindings.js'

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
const changeError = ref<string>()

let removedButton: { bounds: DOMRect; until: number } | undefined

function remove(row: SisEntryRow, event: MouseEvent) {
    if (event.detail > 0 && removedButton && event.timeStamp < removedButton.until) {
        const { left, right, top, bottom } = removedButton.bounds
        if (event.clientX >= left && event.clientX <= right && event.clientY >= top && event.clientY <= bottom) {
            return
        }
    }
    change((inv) => {
        inv.remove(row.entries.at(-1)!)
        if (row.entries.length === 1 && event.detail > 0 && event.currentTarget instanceof HTMLButtonElement) {
            removedButton = { bounds: event.currentTarget.getBoundingClientRect(), until: event.timeStamp + 500 }
        }
    })
}

function change(apply: (inventory: SisInventory, db: Sis) => void) {
    if (!inventory.value || !db.value) {
        return
    }
    try {
        removedButton = undefined
        apply(inventory.value, db.value)
        entries.value = readSisEntries(inventory.value)
        changeError.value = undefined
        autosave(inventory.value)
    } catch (e) {
        changeError.value = words(e)
    }
}

const words = (e: unknown) => (e instanceof Error ? e.message : String(e))
const fileInput = useTemplateRef('file')
const readingFile = ref(false)
const saveError = ref<string>()
let unsaved = false
const loadNotice = ref<{ file: string; loaded?: number; report?: SisLoadReport; error?: string; unreadable?: string }>()
const pending = shallowRef<{ file: string; inventory: SisInventory; report: SisLoadReport }>()

function show(next: SisInventory) {
    inventory.value?.free()
    inventory.value = next
    entries.value = readSisEntries(next)
    changeError.value = undefined
    removedButton = undefined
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
    <section>
        <h2>School Idol Skills</h2>
        <p v-if="loadError" role="alert">{{ loadError }}</p>
        <p v-else-if="!inventory">Loading SIS…</p>
        <template v-else>
            <p v-if="saveError" class="save-error" role="alert">Save failed: {{ saveError }} Export to keep these SIS.</p>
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
            <button type="button" :disabled="readingFile" @click="fileInput?.click()">Import</button>
            <input ref="file" type="file" accept=".json,application/json" hidden @change="importFile" />
            <button type="button" @click="exportInventory(inventory, 'sis')">Export</button>
            <ConfirmDialog
                v-if="pending"
                :message="`Replace the ${inventory.len()} SIS here with the ${pending.inventory.len()} SIS in ${pending.file}?`"
                action="Replace"
                @confirm="acceptImport"
                @cancel="cancelImport"
            />
            <div class="owned">
                <ul v-if="owned.length">
                    <li v-for="row in owned" :key="row.sis_id">
                        <button type="button" :aria-label="`Remove one ${row.name}`" @click="remove(row, $event)">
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
.save-error {
    top: 0;
    bottom: auto;
}
</style>
