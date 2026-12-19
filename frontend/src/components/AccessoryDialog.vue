<script setup lang="ts">
import { onMounted, ref, useTemplateRef, watch } from 'vue'
import { accessoryIcon } from '../core/assets'
import type { AccessoryRow } from '../database/accessories'

const props = defineProps<{
    accessory: AccessoryRow
    levels: readonly [number, number]
    start: number
    editing: boolean
    error?: string
}>()
const emit = defineEmits<{ save: [skillLevel: number]; change: []; remove: []; cancel: [] }>()

const skillLevel = ref(props.start)
const span = ([lo, hi]: readonly [number, number]) => Array.from({ length: hi - lo + 1 }, (_, i) => lo + i)
watch(skillLevel, () => emit('change'))

const dialog = useTemplateRef('dialog')
onMounted(() => dialog.value?.showModal())
</script>

<template>
    <dialog ref="dialog" aria-labelledby="accessory-title" @cancel.prevent="emit('cancel')">
        <header>
            <img :src="accessoryIcon(accessory.acc_id)" alt="" />
            <strong id="accessory-title">{{ accessory.name }}</strong>
        </header>
        <fieldset>
            <legend>Skill level</legend>
            <button
                v-for="n in span(levels)"
                :key="n"
                type="button"
                :aria-pressed="skillLevel === n"
                @click="skillLevel = n"
            >
                {{ n }}
            </button>
        </fieldset>
        <p v-if="error" role="alert">{{ error }}</p>
        <footer>
            <button v-if="editing" type="button" class="remove" @click="emit('remove')">Remove</button>
            <button type="button" @click="emit('save', skillLevel)">{{ editing ? 'Save' : 'Add' }}</button>
            <button type="button" @click="emit('cancel')">Cancel</button>
        </footer>
    </dialog>
</template>

<style scoped>
header {
    display: flex;
    gap: 0.75em;
    align-items: center;
    margin-bottom: 0.5em;
}
img {
    width: 64px;
    height: 64px;
}
fieldset {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    align-items: center;
    margin: 0 0 0.5em;
    border: none;
    padding: 0;
}
legend {
    padding: 0;
    margin-bottom: 2px;
}
fieldset button {
    min-width: 2.5em;
    height: 2.5em;
    border-radius: 1.25em;
}
fieldset button[aria-pressed='true'] {
    color: #fff;
    background: #2a6fd6;
    border-color: #2a6fd6;
}
footer {
    display: flex;
    gap: 0.5em;
    justify-content: flex-end;
}
.remove {
    margin-right: auto;
}
</style>
