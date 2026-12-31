<script setup lang="ts">
import { sisIcon } from '../core/assets'

defineProps<{ tiles: readonly { sis_id: number; title: string; label: string; tag: string | number }[] }>()
const emit = defineEmits<{ pick: [index: number] }>()
</script>

<template>
    <ul>
        <li v-for="({ sis_id, title, label, tag }, i) in tiles" :key="sis_id">
            <button type="button" :title="title" :aria-label="label" @click="emit('pick', i)">
                <img :src="sisIcon(sis_id)" width="64" height="64" alt="" loading="lazy" />
                <span aria-hidden="true">{{ tag }}</span>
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
button {
    display: block;
    position: relative;
    padding: 0;
    font: inherit;
    cursor: pointer;
    background: none;
    border: none;
    border-radius: 50%;
}
button:hover,
button:focus-visible {
    outline: 3px solid #2a6fd6;
    outline-offset: 1px;
}
img {
    display: block;
}
span {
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
</style>
