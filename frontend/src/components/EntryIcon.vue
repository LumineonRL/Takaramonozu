<script setup lang="ts">
import CardIcon from './CardIcon.vue'
import { accessoryIcon } from '../core/assets'
import type { CardRow } from '../database/cards'
import type { DeckFileEntry } from '../database/db'
import type { Member } from '../database/team'

defineProps<{ entry: DeckFileEntry; card: CardRow | undefined; member?: Member }>()
</script>

<template>
    <span class="entry">
        <CardIcon v-if="card" :card="card" :idolized="entry.idolized" />
        <span v-else class="missing">#{{ entry.card_id }}</span>
        <template v-if="member?.accessory">
            <img class="accessory" :src="accessoryIcon(member.accessory.acc_id)" alt="" />
            <span class="tag level" aria-hidden="true">{{ member.accessory.skill_level }}</span>
        </template>
        <span class="corner" aria-hidden="true">
            <span v-if="entry.cap_level !== 100" class="tag">{{ entry.cap_level }}</span>
            <span v-if="card?.effect" class="tag">{{ entry.skill_level }}</span>
        </span>
        <span v-if="entry.sis_slots > 0" class="tag bottom" aria-hidden="true">
            <template v-if="member">{{ member.slotsUsed }}/</template>{{ entry.sis_slots }} SIS
        </span>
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
.accessory,
.level {
    position: absolute;
    top: 0;
    left: 0;
}
.accessory {
    width: 24px;
    height: 24px;
}
.level {
    border-bottom-right-radius: 2px;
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
