export const PAGES = [
    { id: 'about', label: 'About' },
    { id: 'deck', label: 'Deck' },
    { id: 'accessory', label: 'Accessory' },
    { id: 'sis', label: 'SIS' },
    { id: 'simulate', label: 'Simulate' },
] as const

export type Page = (typeof PAGES)[number]['id']

export function pageOf(hash: string): Page {
    return PAGES.find((page) => `#${page.id}` === hash)?.id ?? 'about'
}
