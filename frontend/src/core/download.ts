import type { AccessoryInventory, Deck, SisInventory } from '../wasm/bindings.js'

type Fallback = 'deck' | 'accessories' | 'sis'

const MAX_FILE_NAME = 100

/** In case the filename has a `/` or something. */
export function inventoryFileName(name: string, fallback: Fallback): string {
    // Machine-generated regex. Man I used to write so much regex does anyone write their own regex anymore?
    // I guess that's a dumb question when the vast majority of people don't write their own anything anymore...
    // People don't even write their own code comments!
    const safe = name.replace(/\.json$/i, '').replace(/[^\p{L}\p{M}\p{N} _.()'!-]+/gu, '_')
    const kept = [...safe].slice(0, MAX_FILE_NAME).join('').replace(/^[ ._]+|[ ._]+$/g, '')
    return `${kept || fallback}.json`
}

export function exportInventory(inventory: Deck | AccessoryInventory | SisInventory, fallback: Fallback) {
    download(inventoryFileName(inventory.name(), fallback), inventory.to_json())
}

export function download(fileName: string, text: string) {
    const url = URL.createObjectURL(new Blob([text], { type: 'application/json' }))
    const link = document.createElement('a')
    link.href = url
    link.download = fileName
    link.click()
    // Apparently some browsers need this I don't know I just follow the tutorials.
    setTimeout(() => URL.revokeObjectURL(url), 60_000)
}
