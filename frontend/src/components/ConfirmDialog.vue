<script setup lang="ts">
import { onMounted, useTemplateRef } from 'vue'

defineProps<{ message: string; action: string }>()
const emit = defineEmits<{ confirm: []; cancel: [] }>()

const dialog = useTemplateRef('dialog')
onMounted(() => dialog.value?.showModal())
</script>

<template>
    <dialog ref="dialog" aria-describedby="confirm-message" @cancel.prevent="emit('cancel')">
        <p id="confirm-message">{{ message }}</p>
        <footer>
            <button type="button" @click="emit('confirm')">{{ action }}</button>
            <button type="button" autofocus @click="emit('cancel')">Cancel</button>
        </footer>
    </dialog>
</template>

<style scoped>
p {
    margin: 0 0 1em;
}
footer {
    display: flex;
    gap: 0.5em;
    justify-content: flex-end;
}
</style>
