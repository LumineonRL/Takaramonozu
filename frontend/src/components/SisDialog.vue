<script setup lang="ts">
import { onMounted, ref, useTemplateRef, watch } from 'vue'
import { sisIcon } from '../core/assets'

const props = defineProps<{
    sis: { sis_id: number; name: string; count: number }
    error?: string
}>()
const emit = defineEmits<{ save: [quantity: number]; change: []; cancel: [] }>()

const quantity = ref(props.sis.count || 1)
watch(quantity, () => emit('change'))

const dialog = useTemplateRef('dialog')
onMounted(() => dialog.value?.showModal())
</script>

<template>
    <dialog ref="dialog" aria-labelledby="sis-title" @cancel.prevent="emit('cancel')">
        <header>
            <img :src="sisIcon(sis.sis_id)" alt="" />
            <strong id="sis-title">{{ sis.name }}</strong>
        </header>
        <p v-if="sis.count > 9">Choose Quantity.</p>
        <fieldset>
            <legend>Quantity</legend>
            <button
                v-for="n in 9"
                :key="n"
                type="button"
                :aria-pressed="quantity === n"
                @click="quantity = n"
            >
                {{ n }}
            </button>
        </fieldset>
        <p v-if="error" role="alert">{{ error }}</p>
        <footer>
            <button v-if="sis.count" type="button" class="remove" @click="emit('save', 0)">Remove all</button>
            <button type="button" :disabled="quantity > 9" @click="emit('save', quantity)">{{ sis.count ? 'Save' : 'Add' }}</button>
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
