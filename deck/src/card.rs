//! Every card a user owns, their skill levels, their memory gallery,
//! their level cap (if an idolized UR)

use core::fmt;
use core::num::NonZeroU8;

use serde::de::{Deserializer, Error as _};
use serde::{Deserialize, Serialize};

use simulator::card::{CardDb, CardId, CardIdx};
use simulator::scalar::{Attribute, Form, Rarity};

use crate::level_cap::{self, LevelCaps};
use crate::manager::{Entry, EntryId, Flag, Manager, Name, Repairs, Slots};
use crate::skill_level;

/// This essentially determines the search space I really should make this
/// number smaller but it needs to be at least somewhat realistic
pub const MAX_CARDS: usize = 300;

/// Not 1000% sure that this is the true max, but I summed up every gallery bonus in the game's
/// db, and even made a few generous assumptions. Came out to 5002 smile, 4848 pure, 4994 cool.
/// Absolutely does not seem worth it to make different caps per stat, so 5002 for all of them.
/// Burrito defaults this to [3994, 3834, 3992] (but allows users to enter literally any real number)
/// There's a CODE GEASS entry that gives 1008 smile in the db which explains the difference so maybe
/// that just came really late in the game's life and Burrito never updated the defaults afterwards?
pub const MAX_GALLERY: u32 = 5002;

/// You may be wondering where every non-UR and non-idolized level caps are.
/// Simple - They don't matter :) Only idolized URs can have cap increases.
const fn default_idolized_ur_level_cap() -> u16 {
    level_cap::MIN_LEVEL
}

/// I hate the name `Problem` but suck at naming error variants so shrug.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Problem {
    UnknownCard,
    SkillLevel,
    SisSlots,
    CapLevel,
    Full,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnknownCard => "invalid card_id",
            Self::SkillLevel => "skill level not in 1..=8",
            Self::SisSlots => "sis slots outside of base..=max",
            Self::CapLevel => "cap level outside 100..=500",
            Self::Full => "deck is full",
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Repair {
    Idolized,
    CapLevel,
    SkillLevel,
}

impl Repair {
    pub const ALL: [Self; 3] = [Self::Idolized, Self::CapLevel, Self::SkillLevel];
}

impl fmt::Display for Repair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Idolized => "idolized (card ships pre-idolized)",
            Self::CapLevel => "cap level reset (not an idolized UR)",
            Self::SkillLevel => "skill level reset (card has no skill)",
        })
    }
}

impl Flag for Repair {
    fn bit(self) -> u8 {
        match self {
            Self::Idolized => 1,
            Self::CapLevel => 2,
            Self::SkillLevel => 4,
        }
    }
}

#[expect(clippy::indexing_slicing, reason = "`Form` has two variants.")]
const fn per_form(pair: [u8; 2], form: Form) -> u8 {
    pair[form as usize]
}

/// If you were not around when this mechanic was added and have no idea what it does,
/// it's just a flat, additive base-stat bonus that gets applied to every card you own.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize)]
#[repr(transparent)]
#[serde(transparent)]
pub struct Gallery([u32; 3]);

/// I love needing to roll my own Deserialize traits yayyy
impl<'de> Deserialize<'de> for Gallery {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let values = <[u32; 3]>::deserialize(deserializer)?;
        Self::new(values)
            .ok_or_else(|| D::Error::custom(format!("gallery bonus past {MAX_GALLERY}")))
    }
}

impl Gallery {
    #[must_use]
    pub fn new(values: [u32; 3]) -> Option<Self> {
        values.iter().all(|&v| v <= MAX_GALLERY).then_some(Self(values))
    }

    #[inline]
    #[must_use]
    #[expect(clippy::indexing_slicing, reason = "`There are 3 attributes.")]
    pub const fn get(self, a: Attribute) -> u32 {
        self.0[a as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct DeckEntry {
    #[serde(with = "crate::key::card")]
    card_id: CardId,
    idolized: bool,
    #[serde(default = "skill_level::default")]
    skill_level: u8,
    sis_slots: u8,
    /// Technically I'm giving *everything* a level of 100 here even like, SRs
    /// that cap at 60/80, but again... the level does not matter, only
    /// base stats + idolization status.
    #[serde(default = "default_idolized_ur_level_cap")]
    cap_level: u16,
    #[serde(skip)]
    hp: Option<NonZeroU8>,
    /// Row number of `cards.rkyv` for this card so the lookup can jump straight to it
    /// instead of needing to search it based on the id.
    #[serde(skip)]
    at: u16,
}

impl DeckEntry {
    pub(crate) const fn new(
        card_id: CardId,
        idolized: bool,
        skill_level: u8,
        sis_slots: u8,
        cap_level: u16,
    ) -> Self {
        Self {
            card_id,
            idolized,
            skill_level,
            sis_slots,
            cap_level,
            hp: None,
            at: 0,
        }
    }

    #[must_use]
    pub const fn card_id(self) -> CardId {
        self.card_id
    }

    #[must_use]
    pub const fn form(self) -> Form {
        if self.idolized {
            Form::Idolized
        } else {
            Form::Unidolized
        }
    }

    #[must_use]
    pub const fn skill_level(self) -> u8 {
        self.skill_level
    }

    #[must_use]
    pub const fn sis_slots(self) -> u8 {
        self.sis_slots
    }

    #[must_use]
    pub const fn cap_level(self) -> u16 {
        self.cap_level
    }

    #[must_use]
    pub const fn hp(self) -> Option<NonZeroU8> {
        self.hp
    }

    /// Looks up where the card is in the card file so compilation can jump straight
    /// there instead of searching for it.
    #[must_use]
    pub fn index(self, cards: &CardDb) -> Option<CardIdx> {
        cards.index_with_hint(self.card_id, CardIdx(self.at))
    }
}

impl Entry for DeckEntry {
    type Db = CardDb;
    type Problem = Problem;

    const CAPACITY: usize = MAX_CARDS;
    const FULL: Problem = Problem::Full;

    fn vet(mut self, db: &CardDb) -> Result<(Self, Repairs), Vec<Problem>> {
        let Some(at) = db.index(self.card_id) else {
            return Err(vec![Problem::UnknownCard]);
        };
        let i = usize::from(at.0);
        let Some((card, meta)) = db.cards.get(i).zip(db.meta.get(i)) else {
            return Err(vec![Problem::UnknownCard]);
        };
        self.at = at.0;
        let mut repairs = Repairs::default();
        let mut problems = Vec::new();

        if !self.idolized && meta.is_promo {
            self.idolized = true;
            repairs.insert(Repair::Idolized);
        }

        let skilled = card.skill.is_some();
        if !skilled && self.skill_level != skill_level::MIN_LEVEL {
            self.skill_level = skill_level::MIN_LEVEL;
            repairs.insert(Repair::SkillLevel);
        }
        if skilled && !skill_level::in_range(self.skill_level) {
            problems.push(Problem::SkillLevel);
        }

        let expandable = meta.rarity == Rarity::UR && self.idolized;
        if !expandable && self.cap_level != level_cap::MIN_LEVEL {
            self.cap_level = level_cap::MIN_LEVEL;
            repairs.insert(Repair::CapLevel);
        }
        if expandable && !level_cap::in_table(self.cap_level) {
            problems.push(Problem::CapLevel);
        }

        let form = self.form();
        self.hp = NonZeroU8::new(per_form(meta.hp, form));
        let slots = per_form(meta.sis_base, form)..=per_form(meta.sis_max, form);
        if !slots.contains(&self.sis_slots) {
            problems.push(Problem::SisSlots);
        }

        if problems.is_empty() {
            Ok((self, repairs))
        } else {
            Err(problems)
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub struct Choices {
    pub unidolized: bool,
    pub skill_level: [u8; 2],
    pub sis_slots: [[u8; 2]; 2],
    pub cap_level: Option<[u16; 2]>,
    pub default: Picks,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub struct Picks {
    pub idolized: bool,
    pub skill_level: u8,
    pub sis_slots: u8,
    pub cap_level: u16,
}

impl Choices {
    #[must_use]
    pub fn of(cards: &CardDb, card_id: CardId) -> Option<Self> {
        let i = usize::from(cards.index(card_id)?.0);
        let (card, meta) = cards.cards.get(i).zip(cards.meta.get(i))?;
        let skill_max = if card.skill.is_some() {
            skill_level::MAX_LEVEL
        } else {
            skill_level::MIN_LEVEL
        };
        let slots = |form| [per_form(meta.sis_base, form), per_form(meta.sis_max, form)];
        let form = if meta.is_promo {
            Form::Idolized
        } else {
            Form::Unidolized
        };
        Some(Self {
            unidolized: !meta.is_promo,
            skill_level: [skill_level::MIN_LEVEL, skill_max],
            sis_slots: [slots(Form::Unidolized), slots(Form::Idolized)],
            cap_level: (meta.rarity == Rarity::UR)
                .then_some([level_cap::MIN_LEVEL, level_cap::MAX_LEVEL]),
            default: Picks {
                idolized: meta.is_promo,
                skill_level: skill_level::default(),
                sis_slots: per_form(meta.sis_base, form),
                cap_level: default_idolized_ur_level_cap(),
            },
        })
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Deck {
    pub name: Name,
    #[serde(default)]
    pub gallery: Gallery,
    entries: Slots<DeckEntry>,
}

impl Manager for Deck {
    type Entry = DeckEntry;

    fn slots(&self) -> &Slots<DeckEntry> {
        &self.entries
    }

    fn slots_mut(&mut self) -> &mut Slots<DeckEntry> {
        &mut self.entries
    }
}

impl Deck {
    #[must_use]
    pub const fn new(name: Name, gallery: Gallery) -> Self {
        Self { name, gallery, entries: Slots::empty() }
    }

    /// # Errors
    /// A rule break or an already full deck.
    pub fn add(
        &mut self,
        cards: &CardDb,
        card_id: CardId,
        idolized: bool,
        skill_level: u8,
        sis_slots: u8,
        cap_level: u16,
    ) -> Result<(EntryId, Repairs), Vec<Problem>> {
        let entry = DeckEntry::new(card_id, idolized, skill_level, sis_slots, cap_level);
        self.entries.add(cards, entry)
    }

    pub fn edit(
        &mut self,
        cards: &CardDb,
        id: EntryId,
        idolized: bool,
        skill_level: u8,
        sis_slots: u8,
        cap_level: u16,
    ) -> Option<Result<Repairs, Vec<Problem>>> {
        let card_id = self.get(id)?.card_id;
        let entry = DeckEntry::new(card_id, idolized, skill_level, sis_slots, cap_level);
        self.entries.replace(cards, id, entry)
    }

    /// I need default values for the frontend to use when a card is selected.
    /// Unidolized assuming it can be unidolized,
    /// default max level (this just means idolized URs are 100, not 500). Yes, I wrote "it's x, not y", Deal with it.
    /// base SIS
    /// sl 1
    ///
    /// # Errors
    /// An unknown card or an already full deck.
    pub fn add_default(
        &mut self,
        cards: &CardDb,
        card_id: CardId,
    ) -> Result<(EntryId, Repairs), Vec<Problem>> {
        let Some(d) = Choices::of(cards, card_id).map(|c| c.default) else {
            return Err(vec![Problem::UnknownCard]);
        };
        self.add(cards, card_id, d.idolized, d.skill_level, d.sis_slots, d.cap_level)
    }

    #[must_use]
    pub fn base_stats(&self, id: EntryId, cards: &CardDb, caps: &LevelCaps) -> Option<[u32; 3]> {
        let entry = self.get(id)?;
        self.entry_stats(entry, entry.index(cards)?, cards, caps)
    }

    #[must_use]
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "It's a u32 even the highest stat UR at level 500 with max gallery
        only hits like 26k."
    )]
    pub fn entry_stats(
        &self,
        entry: DeckEntry,
        i: CardIdx,
        cards: &CardDb,
        caps: &LevelCaps,
    ) -> Option<[u32; 3]> {
        let i = usize::from(i.0);
        let (card, meta) = (cards.cards.get(i)?, cards.meta.get(i)?);
        let expandable = meta.rarity == Rarity::UR && entry.form() == Form::Idolized;
        let bonus = if expandable {
            caps.bonus(entry.cap_level(), meta)?
        } else {
            0
        };

        let base = card.stats(entry.form());
        let stat = |a: Attribute| u32::from(base.get(a)) + bonus + self.gallery.get(a);
        Some([stat(Attribute::Smile), stat(Attribute::Pure), stat(Attribute::Cool)])
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{Deck, DeckEntry, Gallery, MAX_CARDS, MAX_GALLERY, Problem, Repair};
    use crate::level_cap::{self, tests::corpus, tests::meta};
    use crate::manager::{EntryId, MAX_NAME_CHARS, Manager, Name, Repaired, Repairs};
    use crate::skill_level;
    use core::num::NonZeroU8;
    use simulator::card::{Card, CardDb, CardId, LeaderId, LeaderSkill, LeaderTargets};
    use simulator::scalar::{Attribute, CharacterId, Form, Rarity, Roster, Stats};
    use simulator::skill::{SkillArena, SkillEffect, Targets, Trigger, TriggerType};

    fn entry(card_id: u16) -> DeckEntry {
        DeckEntry::new(CardId(card_id), true, 8, 8, 500)
    }

    /// Card 1 is a Scorer, card 2 has no skill, card 3 does not exist, and card 4 is a Healer.
    pub(crate) fn cards() -> CardDb {
        let mut skills = SkillArena::default();
        let mut trigger = Trigger::default();
        (trigger.threshold, trigger.chance) = (10, 30);
        let icons = TriggerType::RhythmIcons;
        let scorer = skills.push(SkillEffect::Scorer, icons, None, &[trigger; 8], &[(100_000, 0)]);
        let healer = skills.push(SkillEffect::Healer, icons, None, &[trigger; 8], &[(400, 0)]);
        let card = Card {
            stats: [Stats([1, 2, 3]), Stats([1021, 2, 315])],
            skill: None,
            leader: LeaderId(0),
            character: CharacterId(0),
            attribute: Attribute::Smile,
        };
        CardDb {
            cards: vec![
                Card { skill: Some(scorer), ..card },
                card,
                Card { skill: Some(healer), ..card },
            ],
            meta: vec![meta(1, false), meta(2, true), meta(4, false)],
            skills,
            skill_targets: Targets::default(),
            leaders: vec![LeaderSkill {
                attribute: Attribute::Smile,
                secondary: None,
                value: 0,
                extra: None,
            }],
            leader_targets: LeaderTargets::default(),
            roster: Roster::build(["Sonoda Umi"]),
        }
    }

    fn deck() -> Deck {
        Deck::new(Name::new("test").unwrap(), Gallery::default())
    }

    #[test]
    fn check_the_gallery_capt() {
        assert_eq!(
            Gallery::new([MAX_GALLERY; 3]).map(|g| g.get(Attribute::Cool)),
            Some(MAX_GALLERY)
        );
        assert_eq!(Gallery::new([0, MAX_GALLERY + 1, 0]), None);
    }

    #[test]
    fn check_an_id_is_reused_lowest_hole_first() {
        let mut d = deck();
        let ids: Vec<EntryId> = (0..3).map(|i| d.slots_mut().insert(entry(i)).unwrap()).collect();
        assert_eq!(d.remove(ids[2]), Some(entry(2)));
        assert_eq!(d.remove(ids[0]), Some(entry(0)));
        assert_eq!(d.len(), 1);

        assert_eq!(d.slots_mut().insert(entry(10)), Some(ids[0]));
        assert_eq!(d.slots_mut().insert(entry(11)), Some(ids[2]));
        assert_eq!(d.len(), 3);
        assert_eq!(d.get(ids[0]).map(DeckEntry::card_id), Some(CardId(10)));
    }

    #[test]
    fn check_edit() {
        let (db, mut d) = (cards(), deck());
        let (a, _) = d.add_default(&db, CardId(1)).unwrap();
        let (b, _) = d.add_default(&db, CardId(4)).unwrap();

        assert_eq!(d.edit(&db, a, true, 8, 4, 100), Some(Ok(Repairs::default())));
        let fields = |e: DeckEntry| (e.card_id(), e.form(), e.skill_level(), e.sis_slots());
        assert_eq!(d.get(a).map(fields), Some((CardId(1), Form::Idolized, 8, 4)));
        assert_eq!(d.get(b).map(DeckEntry::card_id), Some(CardId(4)));
        assert_eq!(d.len(), 2);
    }

    #[test]
    fn check_rejected_edit_doesnt_change_entry() {
        let (db, mut d) = (cards(), deck());
        let (a, _) = d.add_default(&db, CardId(1)).unwrap();
        let before = d.get(a);

        assert_eq!(
            d.edit(&db, a, true, 9, 99, 100),
            Some(Err(vec![Problem::SkillLevel, Problem::SisSlots]))
        );
        assert_eq!(d.get(a), before);
    }

    #[test]
    fn check_edit_needs_entry() {
        let (db, mut d) = (cards(), deck());
        let (a, _) = d.add_default(&db, CardId(1)).unwrap();
        d.remove(a);
        assert_eq!(d.edit(&db, a, false, 1, 4, 100), None);
        assert_eq!(d.edit(&db, EntryId::from_index(5), false, 1, 4, 100), None);
        assert!(d.is_empty());
    }

    #[test]
    fn check_a_removed_id_doesnt_shift() {
        let mut d = deck();
        let a = d.slots_mut().insert(entry(1)).unwrap();
        let b = d.slots_mut().insert(entry(2)).unwrap();
        d.remove(a);

        assert_eq!(d.get(a), None);
        assert_eq!(d.get(b).map(DeckEntry::card_id), Some(CardId(2)));
        assert_eq!(d.remove(a), None);
        assert_eq!(d.entries().count(), 1);
    }

    #[test]
    fn check_the_cap_counts_live_entries() {
        let mut d = deck();
        for i in 0..MAX_CARDS {
            assert!(d.slots_mut().insert(entry(u16::try_from(i).unwrap())).is_some());
        }
        assert!(d.is_full());
        assert_eq!(d.slots_mut().insert(entry(0)), None);

        d.remove(EntryId::from_index(7));
        assert!(!d.is_full());
        assert_eq!(d.slots_mut().insert(entry(999)), Some(EntryId::from_index(7)));
    }

    #[test]
    fn check_a_removal_round_trip() {
        let (db, mut d) = (cards(), deck());
        d.gallery = Gallery::new([1, 2, 3]).unwrap();
        let a = d.slots_mut().insert(entry(1)).unwrap();
        let b = d.slots_mut().insert(entry(2)).unwrap();
        d.remove(a);

        let json = d.to_json().unwrap();
        assert!(!String::from_utf8(json.clone()).unwrap().contains("null"));

        let back = Deck::parse(&json, &db).unwrap();
        assert_eq!(back.value.gallery, d.gallery);
        assert_eq!(back.value.len(), 1);
        assert_ne!(b, a);
        assert_eq!(back.value.get(a).map(DeckEntry::card_id), Some(CardId(2)));
        assert_eq!(back.value.get(b), None);
    }

    #[test]
    fn check_load_vets() {
        let (db, mut d) = (cards(), deck());
        d.slots_mut().insert(entry(1)).unwrap();
        d.slots_mut().insert(DeckEntry::new(CardId(3), true, 8, 8, 500)).unwrap();
        d.slots_mut()
            .insert(DeckEntry::new(CardId(2), false, 5, 8, level_cap::MAX_LEVEL))
            .unwrap();

        let loaded = Deck::parse(&d.to_json().unwrap(), &db).unwrap();
        assert_eq!(loaded.rejected.len(), 1);
        let bad = &loaded.rejected[0];
        assert_eq!((bad.row, bad.entry.card_id()), (1, CardId(3)));
        assert_eq!(bad.problems, vec![Problem::UnknownCard]);

        // The survivor behind the dropped row moved up into its id.
        assert_eq!(loaded.value.len(), 2);
        let id = EntryId::from_index(1);
        assert_eq!(loaded.value.get(id).map(DeckEntry::card_id), Some(CardId(2)));
        assert_eq!(
            loaded.repaired,
            vec![Repaired {
                row: 2,
                id,
                repairs: {
                    let mut r = Repairs::default();
                    r.insert(Repair::Idolized);
                    r.insert(Repair::SkillLevel);
                    r
                }
            }]
        );
    }

    #[test]
    fn check_gallery_cap_rejection() {
        let json = format!(r#"{{"name":"d","gallery":[0,{},0],"entries":[]}}"#, MAX_GALLERY + 1);
        match Deck::parse(json.as_bytes(), &cards()) {
            Err(e) => assert_eq!(e.kind(), std::io::ErrorKind::InvalidData),
            Ok(_) => panic!(
                "`parse` accepted a gallery serde should not have built you absolute buffoon"
            ),
        }
    }

    #[test]
    fn check_name_cap_characters() {
        assert!(Name::new("ü".repeat(MAX_NAME_CHARS)).is_some());
        assert!(Name::new("😀".repeat(MAX_NAME_CHARS)).is_some());
        assert!(Name::new("a".repeat(MAX_NAME_CHARS + 1)).is_none());
        assert!(Name::new("").is_some());
    }

    #[test]
    fn check_name_cap_rejection() {
        let long = "a".repeat(MAX_NAME_CHARS + 1);
        let json = format!(r#"{{"name":"{long}","entries":[]}}"#);
        let err = Deck::parse(json.as_bytes(), &cards()).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    }

    #[test]
    fn check_base_plus_gallert() {
        let (db, caps) = (cards(), corpus());
        let mut d = deck();
        d.gallery = Gallery::new([1000, 0, 0]).unwrap();

        let a = d.slots_mut().insert(entry(1)).unwrap();
        assert_eq!(d.base_stats(a, &db, &caps), Some([14_471, 12_452, 12_765]));
        let b = d.slots_mut().insert(entry(2)).unwrap();
        assert_eq!(d.base_stats(b, &db, &caps), Some([10421, 8402, 8715]));
    }

    #[test]
    fn check_only_idolized_urs_get_bonus() {
        let (mut db, caps) = (cards(), corpus());
        let mut d = deck();

        let un = d.slots_mut().insert(DeckEntry::new(CardId(1), false, 8, 8, 500)).unwrap();
        assert_eq!(d.base_stats(un, &db, &caps), Some([1, 2, 3]));

        let ur = d.slots_mut().insert(entry(1)).unwrap();
        db.meta[0].rarity = Rarity::SSR;
        assert_eq!(d.base_stats(ur, &db, &caps), Some([1021, 2, 315]));
    }

    #[test]
    fn check_an_unknown_card_breaks() {
        let (db, mut d) = (cards(), deck());
        assert_eq!(d.add(&db, CardId(3), true, 99, 99, 999), Err(vec![Problem::UnknownCard]));
        assert!(d.is_empty());
    }

    #[test]
    fn check_every_bad_field() {
        let (db, mut d) = (cards(), deck());
        let bad =
            d.add(&db, CardId(1), true, skill_level::MAX_LEVEL + 1, 9, level_cap::MAX_LEVEL + 1);
        assert_eq!(bad, Err(vec![Problem::SkillLevel, Problem::CapLevel, Problem::SisSlots]));
        assert!(d.is_empty());
    }

    #[test]
    fn check_the_cap_bounds() {
        let (db, caps, mut d) = (cards(), corpus(), deck());
        let over = d.add(&db, CardId(1), true, 8, 8, level_cap::MAX_LEVEL + 1);
        assert_eq!(over, Err(vec![Problem::CapLevel]));

        let (id, repairs) = d.add(&db, CardId(1), true, 8, 8, level_cap::MAX_LEVEL).unwrap();
        assert_eq!(repairs, Repairs::default());
        assert!(d.base_stats(id, &db, &caps).is_some());
    }

    #[test]
    fn check_a_pre_idolized_skillless_card_is_repaired() {
        let (db, mut d) = (cards(), deck());
        let (id, repairs) = d.add(&db, CardId(2), false, 5, 8, level_cap::MAX_LEVEL).unwrap();

        assert!(repairs.contains(Repair::Idolized));
        assert!(repairs.contains(Repair::SkillLevel));
        assert!(!repairs.contains(Repair::CapLevel));

        let e = d.get(id).unwrap();
        assert_eq!(e.form(), Form::Idolized);
        assert_eq!(e.skill_level(), 1);
        assert_eq!(e.cap_level(), level_cap::MAX_LEVEL);
    }

    #[test]
    fn check_a_cap_is_useless_for_non_urs() {
        let (db, mut d) = (cards(), deck());
        let (id, repairs) = d.add(&db, CardId(1), false, 8, 4, level_cap::MAX_LEVEL).unwrap();

        assert!(repairs.contains(Repair::CapLevel));
        assert!(!repairs.contains(Repair::Idolized));
        assert_eq!(d.get(id).unwrap().cap_level(), level_cap::MIN_LEVEL);
    }

    #[test]
    fn check_a_full_deck_says_so() {
        let (db, mut d) = (cards(), deck());
        for _ in 0..MAX_CARDS {
            d.slots_mut().insert(entry(1)).unwrap();
        }
        assert_eq!(d.add(&db, CardId(1), true, 99, 99, 999), Err(vec![Problem::Full]));
    }

    #[test]
    fn check_hp_derived() {
        // `hp` landed in padding at 8; the index hint is the 2 past it.
        assert_eq!(size_of::<DeckEntry>(), 10);
    }

    #[test]
    fn check_card_entry_index() {
        let (db, mut d) = (cards(), deck());
        let (id, _) = d.add(&db, CardId(2), false, 1, 8, 100).unwrap();
        let entry = d.get(id).unwrap();
        let right = db.index(CardId(2));
        assert_eq!(entry.at, 1, "vet stored it");
        assert_eq!(entry.index(&db), right);
        for at in [0, u16::MAX] {
            assert_eq!(DeckEntry { at, ..entry }.index(&db), right, "{at}");
        }
        assert_eq!(DeckEntry { card_id: CardId(9), ..entry }.index(&db), None);
    }

    #[test]
    fn check_hp_follows_the_idolization() {
        let (db, mut d) = (cards(), deck());

        // Not pre-idolized
        let (un, _) = d.add(&db, CardId(1), false, 8, 4, 100).unwrap();
        let (id, _) = d.add(&db, CardId(1), true, 8, 8, 500).unwrap();
        assert_eq!(d.get(un).and_then(DeckEntry::hp).map(NonZeroU8::get), Some(5));
        assert_eq!(d.get(id).and_then(DeckEntry::hp).map(NonZeroU8::get), Some(6));

        // Pre-idolized
        let (promo, repairs) = d.add(&db, CardId(2), false, 1, 8, 100).unwrap();
        assert!(repairs.contains(Repair::Idolized));
        assert_eq!(d.get(promo).and_then(DeckEntry::hp).map(NonZeroU8::get), Some(6));
    }

    #[test]
    fn check_add_default() {
        let (mut db, mut d) = (cards(), deck());
        // Card 2 pre-idolized, check that it gets set to idolized.
        db.meta[1].sis_base = [2, 3];

        let fields = |e: DeckEntry| (e.form(), e.skill_level(), e.sis_slots(), e.cap_level());
        for (card_id, want) in
            [(1, (Form::Unidolized, 1, 4, 100)), (2, (Form::Idolized, 1, 3, 100))]
        {
            let (id, repairs) = d.add_default(&db, CardId(card_id)).unwrap();
            assert!(repairs.is_empty(), "card {card_id}");
            assert_eq!(d.get(id).map(fields), Some(want), "card {card_id}");
        }

        assert_eq!(d.add_default(&db, CardId(3)), Err(vec![Problem::UnknownCard]));
        assert_eq!(d.len(), 2);
    }

    #[test]
    fn check_defaults() {
        let json = r#"{"name":"d","entries":[{"card_id":66,"idolized":false,"sis_slots":2}]}"#;
        let d: Deck = serde_json::from_str(json).unwrap();

        let e = d.get(EntryId::from_index(0)).unwrap();
        assert_eq!(e.skill_level(), 1);
        assert_eq!(e.cap_level(), 100);
        assert_eq!(e.form(), Form::Unidolized);
        assert_eq!(d.gallery, Gallery::default());
    }
}
