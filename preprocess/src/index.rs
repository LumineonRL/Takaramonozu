//! I don't like this but I need a way to get the card data into the frontend and I'm very much figuring out
//! the frontend as I go.
//! The problem I'm running into is that there's currently two card data files. There's `cards.rkyv` which
//! the simulator is using and memmaping, but I can't use those with wasm.
//! and there's `cards.json` which is a very big `.json` file which is bigger than I'd like to put in a
//! wasm app. Also the data there isn't processed.
//! So I guess I'm just making another copy of the processed data in a format a wasm frontend could read.
//! For now at least. I'm just trying to get the frontend moving but maybe there will be another solution.

use serde::Serialize;
use simulator::accessory::AccessoryDb;
use simulator::archive::Kind;
use simulator::card::CardDb;
use simulator::scalar::Roster;
use simulator::sis::SisDb;
use simulator::skill::SkillRows;

use crate::load::convert;

#[derive(Serialize)]
pub struct CardIndex<'a> {
    pub version: u32,
    pub cards: Vec<Row<'a>>,
}

#[derive(Serialize)]
pub struct Row<'a> {
    pub card_id: u16,
    pub name: &'a str,
    pub rarity: &'static str,
    pub attribute: &'static str,
    pub character: &'a str,
    pub promo: bool,
    pub effect: Option<&'static str>,
    pub trigger: Option<&'static str>,
}

/// # Panics
/// Invalid character
#[must_use]
#[expect(clippy::expect_used, reason = "characters are valid")]
pub fn cards(db: &CardDb) -> CardIndex<'_> {
    let cards = db
        .cards
        .iter()
        .zip(&db.meta)
        .map(|(card, meta)| {
            let skill = card.skill.and_then(|id| db.skills.def(id));
            Row {
                card_id: meta.card_id.0,
                name: &meta.display_name,
                rarity: convert::rarity_name(meta.rarity),
                attribute: convert::attribute_name(card.attribute),
                character: db.roster.name(db.roster.base(card.character)).expect("names"),
                promo: meta.is_promo && !meta.is_preidolized_non_promo,
                effect: skill.map(|s| convert::effect_name(s.effect)),
                trigger: skill.map(|s| convert::trigger_name(s.trigger_type)),
            }
        })
        .collect();
    CardIndex { version: CardDb::VERSION, cards }
}

#[derive(Serialize)]
pub struct AccessoryIndex<'a> {
    pub version: u32,
    pub accessories: Vec<AccessoryRow<'a>>,
}

#[derive(Serialize)]
pub struct AccessoryRow<'a> {
    pub acc_id: u16,
    pub name: &'a str,
    pub card_id: Option<u16>,
    pub character: Option<&'a str>,
}

/// # Panics
/// Invalid character
#[must_use]
#[expect(clippy::expect_used, reason = "characters are valid")]
pub fn accessories<'a>(db: &'a AccessoryDb, roster: &'a Roster) -> AccessoryIndex<'a> {
    let accessories = db
        .meta
        .iter()
        .map(|meta| AccessoryRow {
            acc_id: meta.acc_id.0,
            name: &meta.name,
            card_id: meta.card_id.map(|id| id.0),
            character: meta.character.map(|c| roster.name(roster.base(c)).expect("names")),
        })
        .collect();
    AccessoryIndex { version: AccessoryDb::VERSION, accessories }
}

#[derive(Serialize)]
pub struct SisIndex<'a> {
    pub version: u32,
    pub sis: Vec<SisRow<'a>>,
}

#[derive(Serialize)]
pub struct SisRow<'a> {
    pub sis_id: u16,
    pub name: &'a str,
    pub attribute: &'static str,
    pub effect: &'static str,
    pub slots: u8,
}

#[must_use]
pub fn sis(db: &SisDb) -> SisIndex<'_> {
    let sis = db
        .sis
        .iter()
        .zip(&db.meta)
        .map(|(skill, meta)| SisRow {
            sis_id: meta.sis_id.0,
            name: &meta.name,
            attribute: convert::attribute_name(skill.attribute),
            effect: convert::sis_effect_name(skill.effect),
            slots: skill.slots,
        })
        .collect();
    SisIndex { version: SisDb::VERSION, sis }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::load::raw;

    fn data() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../data"))
    }

    #[test]
    fn check_rows() {
        let db = crate::cards(data()).unwrap_or_else(|e| panic!("corpus is valid: {e}"));
        let index = cards(&db);
        assert_eq!(index.version, CardDb::VERSION);
        assert_eq!(index.cards.len(), 3828);

        let mut raw = raw::parse(&std::fs::read(data().join("cards.json")).expect("data file"))
            .expect("schema");
        raw.sort_unstable_by_key(|c| c.card_id);
        for (row, c) in index.cards.iter().zip(&raw) {
            assert_eq!(row.card_id, c.card_id);
            assert_eq!(row.name, c.display_name);
            assert_eq!(row.rarity, c.rarity);
            assert_eq!(row.attribute, c.attribute);
            assert_eq!(row.character, c.character);
            assert_eq!(row.promo, c.is_promo && !c.is_preidolized_non_promo);
            let skill = c.skill.is_present();
            assert_eq!(row.effect, skill.then_some(c.skill.effect.as_str()));
            assert_eq!(row.trigger, skill.then_some(c.skill.activation.as_str()));
        }
    }

    #[test]
    fn check_accessory_rows() {
        let cards = crate::cards(data()).unwrap_or_else(|e| panic!("corpus is valid: {e}"));
        let db =
            crate::accessories(data(), &cards).unwrap_or_else(|e| panic!("corpus is valid: {e}"));
        let index = accessories(&db, &cards.roster);
        assert_eq!(index.version, AccessoryDb::VERSION);
        assert_eq!(index.accessories.len(), 549);

        let raw: std::collections::BTreeMap<u16, serde_json::Value> = serde_json::from_slice(
            &std::fs::read(data().join("accessories.json")).expect("data file"),
        )
        .expect("schema");
        assert!(index.accessories.iter().map(|r| r.acc_id).eq(raw.keys().copied()));
        for (row, a) in index.accessories.iter().zip(raw.values()) {
            assert_eq!(Some(row.name), a["name"].as_str());
            let card_id = a["card_id"].as_str().and_then(|s| s.parse().ok());
            assert_eq!(row.card_id, card_id);
            assert_eq!(row.character, a["character"].as_str().filter(|s| !s.is_empty()));
        }
    }

    #[test]
    fn check_sis_rows() {
        let cards = crate::cards(data()).unwrap_or_else(|e| panic!("corpus is valid: {e}"));
        let db =
            crate::sis(data(), &cards.roster).unwrap_or_else(|e| panic!("corpus is valid: {e}"));
        let index = sis(&db);
        assert_eq!(index.version, SisDb::VERSION);
        let mut raw = raw::parse_sis(&std::fs::read(data().join("sis.json")).expect("data file"))
            .expect("schema");
        raw.sort_unstable_by_key(|s| s.id);
        assert_eq!(index.sis.len(), raw.len());
        for (row, s) in index.sis.iter().zip(&raw) {
            assert_eq!(row.sis_id, s.id);
            assert_eq!(row.name, s.name);
            assert_eq!(row.attribute, s.attribute);
            assert_eq!(row.effect, s.effect);
            assert_eq!(row.slots, s.slots);
        }
    }

    // I don't trust these 10 liella cards to work correctly.
    #[test]
    fn check_character_variants() {
        let db = crate::cards(data()).unwrap_or_else(|e| panic!("corpus is valid: {e}"));
        let index = cards(&db);
        let variants = db.cards.iter().filter(|c| db.roster.base(c.character) != c.character);
        assert_eq!(variants.count(), 10);
        assert!(index.cards.iter().all(|r| db.roster.id(r.character).is_some()));
        assert!(!index.cards.iter().any(|r| r.character.contains("year")));
    }
}
