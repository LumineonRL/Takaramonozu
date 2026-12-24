import type { Attribute, Rarity } from '../database/cards'

const ASSETS = 'https://lumineonrl.github.io/takaramonozu-assets'

export function cardIcon(cardId: number, idolized: boolean): string {
    return `${ASSETS}/card/${cardId}/${idolized ? 'icon_idolized' : 'icon'}.png`
}

export function frameBackground(attribute: Attribute): string {
    return `${ASSETS}/frame/bg_${attribute.toLowerCase()}.png`
}

export function frameBadge(attribute: Attribute, rarity: Rarity): string {
    return `${ASSETS}/frame/badge_${attribute.toLowerCase()}_${rarity.toLowerCase()}.png`
}

export function accessoryIcon(accId: number): string {
    return `${ASSETS}/accessory/${accId}.png`
}

export function sisIcon(sisId: number): string {
    return `${ASSETS}/sis/${sisId}.png`
}
