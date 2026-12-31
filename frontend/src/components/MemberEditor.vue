<!-- Lovingly lifted from burrito's MemberEditor.vue and MemberAccessoryEditor.vue. -->
<script setup lang="ts">
import AccessoryEntries from './AccessoryEntries.vue'
import Field from './Field.vue'
import { accessoryIcon } from '../core/assets'
import type { AccessoryEntryRow, AccessoryRow } from '../database/accessories'
import type { Member } from '../database/team'

defineProps<{
    member: Member
    accessories: ReadonlyMap<number, AccessoryRow>
    accessoryChoices: readonly AccessoryEntryRow[]
}>()
const emit = defineEmits<{
    equipAccessory: [entry: number]
    unequipAccessory: []
}>()
</script>

<template>
    <Field label="Accessory">
        <div v-if="member.accessory" class="worn">
            <img :src="accessoryIcon(member.accessory.acc_id)" width="64" height="64" alt="" />
            <span>{{ member.accessory.name }}, skill level {{ member.accessory.skill_level }}</span>
            <button type="button" aria-label="Take off accessory" @click="emit('unequipAccessory')">✗</button>
        </div>
        <AccessoryEntries
            v-else-if="accessoryChoices.length > 0"
            :entries="accessoryChoices"
            :accessories="accessories"
            verb="Equip"
            @pick="(entry) => emit('equipAccessory', entry.id)"
        />
        <p v-else>No free accessories fit this card. Add more on the <a href="#accessory">Accessory page</a>.</p>
    </Field>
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
