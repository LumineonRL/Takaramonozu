<script setup lang="ts">
import { cardIcon, frameBackground, frameBadge } from '../core/assets'
import type { CardRow } from '../database/cards'

defineProps<{ card: CardRow; idolized: boolean }>()
</script>

<template>
    <span class="icon" role="img" :aria-label="card.name">
        <img :src="frameBackground(card.attribute)" alt="" loading="lazy" />
        <img :key="card.card_id" :src="cardIcon(card.card_id, idolized)" alt="" loading="lazy" />
        <img :src="frameBadge(card.attribute, card.rarity)" alt="" loading="lazy" />
    </span>
</template>

<style scoped>
.icon {
    position: relative;
    display: inline-block;
    width: 64px;
    height: 64px;
    vertical-align: middle;
}
img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
}
</style>
