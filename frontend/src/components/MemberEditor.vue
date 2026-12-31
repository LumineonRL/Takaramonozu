<!-- Lovingly lifted from burrito's MemberEditor.vue and MemberAccessoryEditor.vue. -->
<script setup lang="ts">
import { computed } from 'vue'
import AccessoryEntries from './AccessoryEntries.vue'
import Field from './Field.vue'
import SisEntries from './SisEntries.vue'
import { accessoryIcon } from '../core/assets'
import type { AccessoryEntryRow, AccessoryRow } from '../database/accessories'
import type { SisRow } from '../database/sis'
import type { Member, SisChoice } from '../database/team'

const props = defineProps<{
    member: Member
    accessories: ReadonlyMap<number, AccessoryRow>
    accessoryChoices: readonly AccessoryEntryRow[]
    sis: ReadonlyMap<number, SisRow>
    sisChoices: readonly SisChoice[]
}>()
const emit = defineEmits<{
    equipAccessory: [entry: number]
    unequipAccessory: []
    equipSis: [entry: number]
    unequipSis: [entry: number]
}>()

const slots = (n: number) => (n === 1 ? '1 slot' : `${n} slots`)

const worn = computed(() =>
    props.member.sis.map(({ sis_id, row }) => {
        const label = `Take off ${row?.name ?? `#${sis_id}`}`
        return { sis_id, title: label, label, tag: '✗' }
    }),
)
const offered = computed(() =>
    props.sisChoices.map(({ sis_id, free }) => {
        const row = props.sis.get(sis_id)
        const title = `${row?.name ?? `#${sis_id}`}: ${slots(row?.slots ?? 0)}, ${free.length} free`
        return { sis_id, title, label: `Equip ${title}`, tag: slots(row?.slots ?? 0) }
    }),
)
</script>

<template>
    <div @click.capture="(e) => e.detail > 1 && e.stopPropagation()">
        <Field label="Accessory">
            <div v-if="member.accessory" class="worn">
                <img :src="accessoryIcon(member.accessory.acc_id)" width="64" height="64" alt="" />
                <span>{{ member.accessory.name }}, skill level {{ member.accessory.skill_level }}</span>
                <button type="button" aria-label="Remove accessory" @click="emit('unequipAccessory')">✗</button>
            </div>
            <AccessoryEntries
                v-else-if="accessoryChoices.length > 0"
                :entries="accessoryChoices"
                :accessories="accessories"
                verb="Equip"
                @pick="(entry) => emit('equipAccessory', entry.id)"
            />
            <p v-else>No valid accessories for this card.</p>
        </Field>
        <Field label="SIS">
            <p>{{ member.slotsUsed }} of {{ slots(member.entry.sis_slots) }} used</p>
            <SisEntries v-if="worn.length > 0" :tiles="worn" @pick="(i) => emit('unequipSis', member.sis[i]!.id)" />
            <SisEntries v-if="offered.length > 0" :tiles="offered" @pick="(i) => emit('equipSis', sisChoices[i]!.free[0]!)" />
            <p v-else-if="member.slotsUsed < member.entry.sis_slots">No valid SIS for this card.</p>
        </Field>
    </div>
</template>

<style scoped>
p {
    margin: 0 0 0.5em;
    padding: 0.25rem 0;
}
.worn {
    display: flex;
    align-items: center;
    gap: 0.5em;
}
</style>
