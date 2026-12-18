export interface AccessoryRow {
    acc_id: number
    name: string
    card_id: number | null
    character: string | null
}

export interface AccessoryIndex {
    version: number
    accessories: AccessoryRow[]
}

export async function loadAccessories(): Promise<AccessoryIndex> {
    const response = await fetch(`${import.meta.env.BASE_URL}accessories-index.json`)
    if (!response.ok) {
        throw new Error(`accessories-index.json: ${response.status}`)
    }
    return (await response.json()) as AccessoryIndex
}
