/** For accs and SIS to search by who can equip them */
export function byName<T extends { name: string }>(rows: readonly T[], query: string): T[] {
    const needle = query.trim().toLowerCase()
    return needle ? rows.filter((row) => row.name.toLowerCase().includes(needle)) : []
}
