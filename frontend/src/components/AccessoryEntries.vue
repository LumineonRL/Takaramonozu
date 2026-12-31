<script setup lang="ts">
import { computed } from 'vue'
import { accessoryIcon } from '../core/assets'
import type { AccessoryEntryRow, AccessoryRow } from '../database/accessories'

const props = withDefaults(
    defineProps<{ entries: readonly AccessoryEntryRow[]; accessories: ReadonlyMap<number, AccessoryRow>; verb?: string }>(),
    { verb: 'Edit' },
)
const emit = defineEmits<{ pick: [entry: AccessoryEntryRow] }>()

const tiles = computed(() =>
    props.entries.map((entry) => {
        const name = props.accessories.get(entry.acc_id)?.name ?? `#${entry.acc_id}`
        return { entry, title: `${name}: skill level ${entry.skill_level}` }
    }),
)
</script>

<template>
    <ul>
        <li v-for="{ entry, title } in tiles" :key="entry.id">
            <button type="button" :title="title" :aria-label="`${verb} ${title}`" @click="emit('pick', entry)">
                <img :src="accessoryIcon(entry.acc_id)" alt="" loading="lazy" />
                <span class="corner" aria-hidden="true">
                    <span class="tag">{{ entry.skill_level }}</span>
                </span>
            </button>
        </li>
    </ul>
</template>

<style scoped>
ul {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin: 0 0 1em;
    padding: 0;
    list-style: none;
}
li,
li > button,
img {
    display: block;
    width: 64px;
    height: 64px;
}
li > button {
    position: relative;
    padding: 0;
    font: inherit;
    cursor: pointer;
    background: none;
    border: none;
    border-radius: 50%;
}
li > button:hover,
li > button:focus-visible {
    outline: 3px solid #2a6fd6;
    outline-offset: 1px;
}
.corner {
    position: absolute;
    top: 0;
    right: 0;
}
.tag {
    display: block;
    padding: 0 3px;
    font-size: 10px;
    line-height: 12px;
    color: #fff;
    background: rgb(0 0 0 / 75%);
    border-bottom-left-radius: 2px;
}
</style>
