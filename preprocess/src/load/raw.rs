// So the goal is to convert static data .json into an rkyv file.
// But we need to load that in first with serde.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;
use serde::de::IgnoredAny;
use simulator::card::{CardId, LeaderSkillId};
use simulator::scalar::Roster;
use simulator::sis::SisId;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawCard {
    pub card_id: u16,
    pub display_name: String,
    pub rarity: String,
    pub attribute: String,
    pub character: String,
    /// For variants of the same character with different tags. E.g. `"Shibuya Kanon (2nd year)"`.
    #[serde(default)]
    pub counts_as: Option<String>,
    pub is_promo: bool,
    pub is_preidolized_non_promo: bool,
    pub stats: RawForms,
    pub leader_skill: RawLeader,
    pub skill: RawSkill,
}

impl RawCard {
    #[must_use]
    pub const fn key(&self) -> CardId {
        CardId(self.card_id)
    }

    /// Name of the character for resolving group bonus and accessory and all that.
    /// All `Shibuya Kanon` are the same.
    #[must_use]
    pub fn entry(&self) -> &str {
        self.counts_as.as_deref().unwrap_or(&self.character)
    }
}

/// Takes the card's character and also assigns its variant.
/// So this is what actually differentiates the 1st year and 2nd year Kanons.
#[must_use]
pub fn roster(cards: &[RawCard]) -> Roster {
    Roster::with_variants(
        cards.iter().map(|c| c.character.as_str()),
        cards
            .iter()
            .filter_map(|c| Some((c.counts_as.as_deref()?, c.character.as_str()))),
    )
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawForms {
    pub unidolized: RawStats,
    pub idolized: RawStats,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawStats {
    pub smile: u16,
    pub pure: u16,
    pub cool: u16,
    pub hp: u8,
    pub sis_base: u8,
    pub sis_max: u8,
    // Image is a TODO item for the eventual frontend, but has
    // no bearing on the simulator itself.
    pub image: IgnoredAny,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawLeader {
    pub leader_attribute: Option<String>,
    pub leader_secondary_attribute: Option<String>,
    pub leader_value: Option<f64>,
    pub extra: RawLeaderExtra,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawLeaderExtra {
    pub leader_extra_attribute: Option<String>,
    pub leader_extra_target: Option<String>,
    pub leader_extra_value: Option<f64>,
}

/// One entry of `unique_leader_skills.json`.
///
/// The same shape as [`RawLeader`] with an id bolted on. Kept separate rather
/// than flattened because `serde(flatten)` and `deny_unknown_fields` do not
/// compose.
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawUniqueLeader {
    pub leader_skill_id: u16,
    pub leader_attribute: Option<String>,
    pub leader_secondary_attribute: Option<String>,
    pub leader_value: Option<f64>,
    pub extra: RawLeaderExtra,
}

impl RawUniqueLeader {
    #[must_use]
    pub const fn key(&self) -> LeaderSkillId {
        LeaderSkillId(self.leader_skill_id)
    }

    /// Clones, which is irrelevant on a 313-entry cross-check that runs offline.
    #[must_use]
    pub fn to_leader(&self) -> RawLeader {
        RawLeader {
            leader_attribute: self.leader_attribute.clone(),
            leader_secondary_attribute: self.leader_secondary_attribute.clone(),
            leader_value: self.leader_value,
            extra: RawLeaderExtra {
                leader_extra_attribute: self.extra.leader_extra_attribute.clone(),
                leader_extra_target: self.extra.leader_extra_target.clone(),
                leader_extra_value: self.extra.leader_extra_value,
            },
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSkill {
    // Always `1..=len`, so it carries nothing the length does not.
    pub level: Vec<u8>,
    // This one is just "" in `cards.json` when empty, not null. `cards.json` is very inconsistent but I don't think
    // it's worth fixing.
    #[serde(rename = "type")]
    pub effect: String,
    pub activation: String,
    pub threshold: Vec<Option<f64>>,
    pub chance: Vec<f64>,
    pub value: Vec<Option<f64>>,
    pub duration: Vec<Option<f64>>,
    pub target: Option<String>,
}

impl RawSkill {
    #[must_use]
    pub fn is_present(&self) -> bool {
        !self.effect.is_empty()
    }

    #[must_use]
    pub fn target(&self) -> Option<&str> {
        self.target.as_deref().filter(|t| !t.is_empty())
    }
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawAccessory {
    pub character: String,
    /// Entirely cosmetic
    pub name: String,
    pub card_id: String,
    /// One `[smile, pure, cool]` row per level.
    pub stats: Vec<[u16; 3]>,
    pub skill: RawAccessorySkill,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawAccessorySkill {
    pub target: String,
    pub trigger: RawTrigger,
    pub effect: RawEffect,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawTrigger {
    pub chances: Vec<u8>,
    /// Only ever used for Spark threshold
    pub values: Vec<u8>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawEffect {
    #[serde(rename = "type")]
    pub effect: String,
    pub durations: Vec<f64>,
    pub values: Vec<u32>,
}

impl RawAccessory {
    /// `None` when the accessory may be equipped on anything.
    #[must_use]
    pub fn card_id(&self) -> Option<&str> {
        Some(self.card_id.as_str()).filter(|s| !s.is_empty())
    }

    #[must_use]
    pub fn character(&self) -> Option<&str> {
        Some(self.character.as_str()).filter(|s| !s.is_empty())
    }
}

impl RawAccessorySkill {
    #[must_use]
    pub fn target(&self) -> Option<&str> {
        Some(self.target.as_str()).filter(|s| !s.is_empty())
    }
}

pub type RawAccessories = BTreeMap<u16, RawAccessory>;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSis {
    pub id: u16,
    pub name: String,
    pub effect: String,
    pub slots: u8,
    pub attribute: String,
    pub group: String,
    pub equip_restriction: String,
    pub target: String,
    pub value: f64,
}

impl RawSis {
    #[must_use]
    pub const fn key(&self) -> SisId {
        SisId(self.id)
    }

    /// `None` on everything not a Nonet.
    #[must_use]
    pub fn group(&self) -> Option<&str> {
        Some(self.group.as_str()).filter(|s| !s.is_empty())
    }

    /// `None` on everything without a restriction.
    #[must_use]
    pub fn restriction(&self) -> Option<&str> {
        Some(self.equip_restriction.as_str()).filter(|s| !s.is_empty())
    }
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawSong {
    pub title: String,
    pub difficulty: String,
    pub group: String,
    pub attribute: String,
    pub notes: Vec<RawNote>,
}

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct RawNote {
    pub start_time: f64,
    pub end_time: f64,
    pub position: u8,
    pub is_star: bool,
    pub is_swing: bool,
}

impl RawSong {
    #[must_use]
    pub fn group(&self) -> Option<&str> {
        Some(self.group.as_str()).filter(|s| !s.is_empty())
    }
}

pub type RawSongs = BTreeMap<String, RawSong>;

/// `additional_leader_skill_map.json` maps a `leader_extra_target` name to the
/// character names it corresponds to.
pub type RawTargetMap = HashMap<String, Vec<String>>;

/// # Errors
/// Any deviation from the schema above, including an unknown field.
pub fn parse(bytes: &[u8]) -> serde_json::Result<Vec<RawCard>> {
    serde_json::from_slice(bytes)
}

/// # Errors
/// Anything that is not an object of string arrays.
pub fn parse_target_map(bytes: &[u8]) -> serde_json::Result<RawTargetMap> {
    serde_json::from_slice(bytes)
}

/// # Errors
/// Any deviation from [`RawAccessory`].
pub fn parse_accessories(bytes: &[u8]) -> serde_json::Result<RawAccessories> {
    serde_json::from_slice(bytes)
}

/// # Errors
/// Any deviation from [`RawSis`].
pub fn parse_sis(bytes: &[u8]) -> serde_json::Result<Vec<RawSis>> {
    serde_json::from_slice(bytes)
}

/// # Errors
/// Any deviation from [`RawUniqueLeader`].
pub fn parse_unique_leaders(bytes: &[u8]) -> serde_json::Result<Vec<RawUniqueLeader>> {
    serde_json::from_slice(bytes)
}

/// # Errors
/// Any deviation from [`RawSong`].
pub fn parse_songs(bytes: &[u8]) -> serde_json::Result<RawSongs> {
    serde_json::from_slice(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Base skill level is 1..=8 for accessories as for cards and also stores the
    /// row index of its last row.
    const BASE_ROWS: usize = 8;
    const LAST_BASE: usize = 7;

    fn cards() -> Vec<RawCard> {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/cards.json");
        let bytes = std::fs::read(path).expect("cards.json");
        parse(&bytes).expect("schema")
    }

    fn accessories() -> RawAccessories {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/accessories.json");
        let bytes = std::fs::read(path).expect("accessories.json");
        parse_accessories(&bytes).expect("schema")
    }

    fn songs() -> RawSongs {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/songs.json");
        let bytes = std::fs::read(path).expect("songs.json");
        parse_songs(&bytes).expect("schema")
    }

    #[test]
    fn parses_every_card_with_unique_ids() {
        let cards = cards();
        assert_eq!(cards.len(), 3828);
        let mut ids: Vec<u16> = cards.iter().map(|c| c.card_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 3828);
    }

    /// The parallel arrays are a table, and `level` is only ever its row numbers.
    #[test]
    fn skill_arrays_are_parallel_and_level_is_positional() {
        for c in cards() {
            let s = &c.skill;
            let rows = s.level.len();
            assert_eq!(s.is_present(), rows > 0, "card {}", c.card_id);
            assert!(
                s.threshold.len() == rows
                    && s.chance.len() == rows
                    && s.value.len() == rows
                    && s.duration.len() == rows,
                "card {} ragged",
                c.card_id
            );
            #[expect(clippy::cast_possible_truncation, reason = "rows <= 16")]
            let expected: Vec<u8> = (1..=rows as u8).collect();
            assert_eq!(s.level, expected, "card {}", c.card_id);
        }
    }

    #[test]
    fn leader_null_patterns_are_structural() {
        let mut identity = 0;
        for c in cards() {
            let l = &c.leader_skill;
            let e = &l.extra;
            let extras = [
                e.leader_extra_attribute.is_some(),
                e.leader_extra_target.is_some(),
                e.leader_extra_value.is_some(),
            ];
            assert!(
                extras == [true; 3] || extras == [false; 3],
                "card {} has a partial leader extra",
                c.card_id
            );
            if l.leader_attribute.is_none() {
                assert!(
                    l.leader_value.is_none()
                        && l.leader_secondary_attribute.is_none()
                        && extras == [false; 3],
                    "card {} has no leader attribute but carries leader data",
                    c.card_id
                );
                identity += 1;
            } else {
                assert!(l.leader_value.is_some(), "card {} has no leader value", c.card_id);
            }
        }
        assert_eq!(identity, 321, "the identity leader belongs to the N cards alone");
    }

    #[test]
    fn parses_all_accessory_ids() {
        let mut ids: Vec<u16> = accessories().into_keys().collect();
        ids.sort_unstable();
        assert_eq!(ids, (1..=549).collect::<Vec<u16>>());
    }

    #[test]
    fn accessory_tables_align() {
        for (id, a) in &accessories() {
            let rows = a.stats.len();
            assert!(rows == 14 || rows == 16, "accessory {id} has {rows} rows");
            let s = &a.skill;
            assert!(
                s.trigger.chances.len() == rows
                    && s.trigger.values.len() == rows
                    && s.effect.durations.len() == rows
                    && s.effect.values.len() == rows,
                "accessory {id} ragged"
            );
        }
    }

    #[test]
    fn the_trigger_half_is_flat_past_base_level_and_the_payload_is_not() {
        let accs = accessories();
        for (id, a) in &accs {
            let s = &a.skill;
            assert!(a.stats[BASE_ROWS..].iter().all(|r| *r == a.stats[LAST_BASE]), "{id} stats");
            let chances = &s.trigger.chances;
            assert!(chances[BASE_ROWS..].iter().all(|c| *c == chances[LAST_BASE]), "{id} chance");
            let thresholds = &s.trigger.values;
            assert!(thresholds.iter().all(|v| *v == thresholds[0]), "{id} threshold varies");
        }
        let moved = accs
            .values()
            .filter(|a| {
                let v = &a.skill.effect.values;
                v[BASE_ROWS..].iter().any(|x| *x != v[LAST_BASE])
            })
            .count();
        assert_eq!(moved, 347, "the payload half has to keep climbing past row 8");
    }

    #[test]
    fn character_and_card_id_match() {
        let accs = accessories();
        for (id, a) in &accs {
            assert_eq!(
                a.character().is_some(),
                a.card_id().is_some(),
                "accessory {id} carries one half of the pairing"
            );
        }
        assert_eq!(accs.values().filter(|a| a.card_id().is_some()).count(), 484);
    }

    #[test]
    fn only_spark_carries_a_trigger_threshold() {
        let accs = accessories();
        for (id, a) in &accs {
            let s = &a.skill;
            let spark = s.effect.effect == "Spark";
            assert_eq!(
                s.trigger.values.iter().any(|v| *v != 0),
                spark,
                "accessory {id} has a threshold for a non-Spark."
            );
            assert!(!spark || matches!(s.trigger.values[0], 5 | 7 | 10), "accessory {id} tier");
        }
        assert_eq!(accs.values().filter(|a| a.skill.effect.effect == "Spark").count(), 23);
    }

    /// The redundancy is the whole reason `target` does not reach the domain
    /// type, so it is checked against the file rather than assumed.
    #[test]
    fn parses_every_sis_with_dense_ids_and_a_redundant_target() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/sis.json");
        let sis = parse_sis(&std::fs::read(path).expect("sis.json")).expect("schema");
        let ids: Vec<u16> = sis.iter().map(|s| s.id).collect();
        assert_eq!(ids, (1..=546).collect::<Vec<u16>>());
        for s in &sis {
            assert!(matches!(s.target.as_str(), "all" | "self"), "sis {} target", s.id);
            assert_eq!(s.target == "all", s.effect == "all percent boost", "sis {}", s.id);
        }
    }

    #[test]
    fn parses_every_chart_with_a_unique_identity() {
        let songs = songs();
        assert_eq!(songs.len(), 1912);

        let mut pairs: Vec<(&str, &str)> = Vec::with_capacity(songs.len());
        let mut per_title: HashMap<&str, (&str, &str)> = HashMap::new();
        for (key, s) in &songs {
            pairs.push((&s.title, &s.difficulty));
            let carried = (s.group.as_str(), s.attribute.as_str());
            let first = per_title.entry(&s.title).or_insert(carried);
            assert_eq!(*first, carried, "{key} disagrees with another chart of its song");
        }
        assert_eq!(per_title.len(), 473);
        pairs.sort_unstable();
        let unique = pairs.len();
        pairs.dedup();
        assert_eq!(pairs.len(), unique, "(title, difficulty) is the chart identity");
    }

    #[test]
    fn null_columns_are_all_or_nothing() {
        for c in cards() {
            let s = &c.skill;
            for (name, col) in [
                ("threshold", &s.threshold),
                ("value", &s.value),
                ("duration", &s.duration),
            ] {
                let nulls = col.iter().filter(|v| v.is_none()).count();
                assert!(
                    nulls == 0 || nulls == col.len(),
                    "card {} has a mixed {name} column",
                    c.card_id
                );
            }
        }
    }
}
