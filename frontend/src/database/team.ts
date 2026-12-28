import type { Team } from '../wasm/bindings.js'

/** deck entry id for each lane. */
export function readLanes(team: Team): (number | null)[] {
    return JSON.parse(team.lanes()) as (number | null)[]
}
