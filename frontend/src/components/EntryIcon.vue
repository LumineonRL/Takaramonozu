<script setup lang="ts">
import CardIcon from './CardIcon.vue'
import type { CardRow } from '../database/cards'
import type { DeckFileEntry } from '../database/db'

defineProps<{ entry: DeckFileEntry; card: CardRow | undefined }>()
</script>

<template>
    <span class="entry">
        <CardIcon v-if="card" :card="card" :idolized="entry.idolized" />
        <span v-else class="missing">#{{ entry.card_id }}</span>
        <span class="corner" aria-hidden="true">
            <span v-if="entry.cap_level !== 100" class="tag">{{ entry.cap_level }}</span>
            <span v-if="card?.effect" class="tag">{{ entry.skill_level }}</span>
        </span>
        <span v-if="entry.sis_slots > 0" class="tag bottom" aria-hidden="true">{{ entry.sis_slots }} SIS</span>
    </span>
</template>

<style scoped>
.entry {
    position: relative;
    display: block;
    width: 64px;
    height: 64px;
}
.missing {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
}
.corner {
    position: absolute;
    top: 0;
    right: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-end;
}
.tag {
    padding: 0 3px;
    font-size: 10px;
    line-height: 12px;
    white-space: nowrap;
    color: #fff;
    background: rgb(0 0 0 / 75%);
}
.corner .tag {
    border-bottom-left-radius: 2px;
}
.bottom {
    position: absolute;
    bottom: 0;
    left: 50%;
    border-top-left-radius: 2px;
    border-top-right-radius: 2px;
    transform: translateX(-50%);
}
</style>
