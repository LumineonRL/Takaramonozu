<script setup lang="ts">
import { computed, onMounted, ref, useTemplateRef, watch } from 'vue'
import CardIcon from './CardIcon.vue'
import type { CardRow } from '../database/cards'
import type { Choices, Picks } from '../database/db'

// `start` is the default when adding. `editing` is the same except it adds a Remove and Save button.
const props = defineProps<{ card: CardRow; choices: Choices; start: Picks; editing: boolean; error?: string }>()
const emit = defineEmits<{ save: [picks: Picks]; change: []; remove: []; cancel: [] }>()

const idolized = ref(props.start.idolized)
const skillLevel = ref(props.start.skill_level)
const sisSlots = ref(props.start.sis_slots)
const capLevel = ref(props.start.cap_level)

const span = ([lo, hi]: readonly [number, number]) => Array.from({ length: hi - lo + 1 }, (_, i) => lo + i)
const slotRange = computed(() => props.choices.sis_slots[idolized.value ? 1 : 0])
const capRange = computed(() => (idolized.value ? props.choices.cap_level : null))

// Flips the number of SIS slots visible based on what's valid for that idolization.
watch(slotRange, ([lo, hi]) => (sisSlots.value = Math.min(Math.max(sisSlots.value, lo), hi)))
watch([idolized, skillLevel, sisSlots, capLevel], () => emit('change'))

const dialog = useTemplateRef('dialog')
onMounted(() => dialog.value?.showModal())

function save() {
    emit('save', {
        idolized: idolized.value,
        skill_level: skillLevel.value,
        sis_slots: sisSlots.value,
        cap_level: capRange.value ? Number(capLevel.value) : props.choices.default.cap_level,
    })
}
</script>

<template>
    <dialog ref="dialog" aria-labelledby="add-title" @cancel.prevent="emit('cancel')">
        <header>
            <CardIcon :card="card" :idolized="idolized" />
            <div>
                <strong id="add-title">{{ card.name }}</strong>
                <div>{{ card.rarity }} {{ card.attribute }}</div>
                <div v-if="card.effect">{{ card.effect }} · {{ card.trigger }}</div>
            </div>
        </header>
        <fieldset>
            <legend>Form</legend>
            <button type="button" :aria-pressed="!idolized" :disabled="!choices.unidolized" @click="idolized = false">
                Unidolized
            </button>
            <button type="button" :aria-pressed="idolized" @click="idolized = true">Idolized</button>
        </fieldset>
        <fieldset v-if="choices.skill_level[1] > choices.skill_level[0]">
            <legend>Skill level</legend>
            <button
                v-for="n in span(choices.skill_level)"
                :key="n"
                type="button"
                :aria-pressed="skillLevel === n"
                @click="skillLevel = n"
            >
                {{ n }}
            </button>
        </fieldset>
        <fieldset>
            <legend>SIS slots</legend>
            <button
                v-for="n in span(slotRange)"
                :key="n"
                type="button"
                :aria-pressed="sisSlots === n"
                @click="sisSlots = n"
            >
                {{ n }}
            </button>
        </fieldset>
        <fieldset v-if="capRange">
            <legend>Cap level</legend>
            <input v-model.number="capLevel" type="range" :min="capRange[0]" :max="capRange[1]" aria-label="Cap level" />
            <input v-model.number="capLevel" type="number" :min="capRange[0]" :max="capRange[1]" aria-label="Cap level" />
        </fieldset>
        <p v-if="error" role="alert">{{ error }}</p>
        <footer>
            <button v-if="editing" type="button" class="remove" @click="emit('remove')">Remove</button>
            <button type="button" @click="save">{{ editing ? 'Save' : 'Add' }}</button>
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
input[type='number'] {
    width: 5em;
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
