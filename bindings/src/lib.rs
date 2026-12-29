//! Needed to access `simulator` and `deck` in a browser.

use core::fmt::Display;

use deck::accessory::{self, Problem as AccessoryProblem};
use deck::card::{self, Choices, Gallery, MAX_GALLERY, Problem, Repair};
use deck::manager::{Entry, EntryId, Loaded, MAX_NAME_CHARS, Manager, Name, Repairs};
use deck::sis::{self, Problem as SisProblem};
use deck::skill_level;
use deck::team::{self, Context, LANES, Problem as TeamProblem, TeamSlot};
use rkyv::rancor;
use rkyv::util::AlignedVec;
use serde::Serialize;
use simulator::accessory::{AccessoryDb, AccessoryId};
use simulator::archive::Mapped;
use simulator::card::{CardDb, CardId};
use simulator::scalar::Attribute;
use simulator::sis::{SisDb, SisId};
use wasm_bindgen::prelude::*;

/// For security purposes.
pub const MAX_DECK_BYTES: usize = MAX_DECK_KB * 1024;
const MAX_DECK_KB: usize = 1024;

#[wasm_bindgen]
#[must_use]
pub fn max_deck_bytes() -> usize {
    MAX_DECK_BYTES
}

#[wasm_bindgen]
#[must_use]
pub fn max_cards() -> usize {
    card::MAX_CARDS
}

#[wasm_bindgen]
#[must_use]
pub fn max_accessories() -> usize {
    accessory::MAX_ACCESSORIES
}

#[wasm_bindgen]
#[must_use]
pub fn max_sis() -> usize {
    sis::MAX_SIS
}

#[wasm_bindgen]
#[must_use]
pub fn max_gallery() -> u32 {
    MAX_GALLERY
}

/// Specifically for accessory skill level.
/// The equivalent version for Cards is `choices`, since cards have significantly more options.
/// I thought about making `choices` for accessories but like, skill level is the only "choice"
/// and I chose the path of least resistance over the path of cleanest abstraction.
#[wasm_bindgen]
#[must_use]
pub fn skill_level_range() -> Vec<u8> {
    vec![skill_level::MIN_LEVEL, skill_level::MAX_LEVEL]
}

/// `cards.rkyv`
#[wasm_bindgen]
pub struct Cards(CardDb);

#[wasm_bindgen]
impl Cards {
    /// # Errors
    /// Invalid card archive
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Self, JsError> {
        // SAFETY: serves files as written by `preprocess`
        // So this being safe is dependent on the other crate being safe.
        let mapped = unsafe { Mapped::<CardDb, AlignedVec>::from_bytes(bytes) }?;
        let db = rkyv::deserialize::<CardDb, rancor::Error>(mapped.root())?;
        Ok(Self(db))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// # Errors
    /// unknown card
    pub fn choices(&self, card_id: f64) -> Result<String, JsError> {
        let choices = whole_u16(card_id).and_then(|id| Choices::of(&self.0, CardId(id)));
        let choices = choices.ok_or_else(|| JsError::new(&Problem::UnknownCard.to_string()))?;
        Ok(serde_json::to_string(&choices)?)
    }
}

#[wasm_bindgen]
pub struct Deck(card::Deck);

#[wasm_bindgen]
impl Deck {
    /// # Errors
    /// Over [`MAX_NAME_CHARS`] characters.
    #[wasm_bindgen(constructor)]
    pub fn new(name: String) -> Result<Self, JsError> {
        let name = Name::new(name)
            .ok_or_else(|| JsError::new(&format!("name over {MAX_NAME_CHARS} characters")))?;
        Ok(Self(card::Deck::new(name, Gallery::default())))
    }

    /// # Errors
    /// Over [`MAX_DECK_BYTES`], invalid deck file, invalid json, invalid gallery.
    /// Invalid idolization/SIS/SL/level cap is not an error - they just get defaulted.
    pub fn parse(cards: &Cards, json: &str) -> Result<LoadedDeck, JsError> {
        if json.len() > MAX_DECK_BYTES {
            return Err(JsError::new("Deck file too big."));
        }
        let loaded = card::Deck::parse(json.as_bytes(), &cards.0)?;
        let report = Report::of(
            &loaded,
            |entry| CardKey { card_id: entry.card_id().0 },
            |repairs| {
                let flags = Repair::ALL.into_iter().filter(|&f| repairs.contains(f));
                flags.map(|f| f.to_string()).collect()
            },
        );
        let report = serde_json::to_string(&report)?;
        Ok(LoadedDeck { deck: loaded.value, report })
    }

    /// # Errors
    /// unknown card, full deck
    pub fn add_default(&mut self, cards: &Cards, card_id: f64) -> Result<usize, JsError> {
        let Some(card_id) = whole_u16(card_id) else {
            return Err(JsError::new(&Problem::UnknownCard.to_string()));
        };
        entry(self.0.add_default(&cards.0, CardId(card_id)))
    }

    /// # Errors
    /// unknown card, invalid choice, full deck
    pub fn add(
        &mut self,
        cards: &Cards,
        card_id: f64,
        idolized: bool,
        skill_level: f64,
        sis_slots: f64,
        cap_level: f64,
    ) -> Result<usize, JsError> {
        let (card_id, (skill_level, sis_slots, cap_level)) =
            match (whole_u16(card_id), picks(skill_level, sis_slots, cap_level)) {
                (Some(card_id), Ok(picks)) => (card_id, picks),
                (card_id, picks) => {
                    let unknown = card_id.is_none().then_some(Problem::UnknownCard);
                    let problems: Vec<_> =
                        unknown.into_iter().chain(picks.err().unwrap_or_default()).collect();
                    return Err(JsError::new(&words(&problems)));
                }
            };
        entry(
            self.0
                .add(&cards.0, CardId(card_id), idolized, skill_level, sis_slots, cap_level),
        )
    }

    /// # Errors
    /// invalid entry, invalid choice
    pub fn edit(
        &mut self,
        cards: &Cards,
        entry: f64,
        idolized: bool,
        skill_level: f64,
        sis_slots: f64,
        cap_level: f64,
    ) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        let (skill_level, sis_slots, cap_level) = picks(skill_level, sis_slots, cap_level)
            .map_err(|problems| JsError::new(&words(&problems)))?;
        match self.0.edit(&cards.0, id, idolized, skill_level, sis_slots, cap_level) {
            None => Err(invalid_entry()),
            Some(Ok(_)) => Ok(()),
            Some(Err(problems)) => Err(JsError::new(&words(&problems))),
        }
    }

    /// # Errors
    /// invalid entry
    pub fn remove(&mut self, entry: f64) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.remove(id).map(drop).ok_or_else(invalid_entry)
    }

    #[must_use]
    pub fn name(&self) -> String {
        self.0.name.as_str().to_owned()
    }

    #[must_use]
    pub fn gallery(&self) -> Vec<u32> {
        [Attribute::Smile, Attribute::Pure, Attribute::Cool]
            .map(|a| self.0.gallery.get(a))
            .to_vec()
    }

    /// # Errors
    /// Not in Z intersect [0, `MAX_GALLERY`]
    pub fn set_gallery(&mut self, smile: f64, pure: f64, cool: f64) -> Result<(), JsError> {
        self.0.gallery = gallery([smile, pure, cool])
            .ok_or_else(|| JsError::new(&format!("gallery bonus not in 0..={MAX_GALLERY}")))?;
        Ok(())
    }

    #[must_use]
    pub fn ids(&self) -> Vec<usize> {
        self.0.entries().map(|(id, _)| id.index()).collect()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// # Errors
    /// Honestly no idea. Maybe a serialization issue somehow?
    pub fn to_json(&self) -> Result<String, JsError> {
        Ok(String::from_utf8(self.0.to_json()?)?)
    }
}

/// `accessories.rkyv`
#[wasm_bindgen]
pub struct Accessories(AccessoryDb);

#[wasm_bindgen]
impl Accessories {
    /// # Errors
    /// Invalid accessory archive
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Self, JsError> {
        // SAFETY: see `Cards::new`.
        let mapped = unsafe { Mapped::<AccessoryDb, AlignedVec>::from_bytes(bytes) }?;
        let db = rkyv::deserialize::<AccessoryDb, rancor::Error>(mapped.root())?;
        Ok(Self(db))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
pub struct AccessoryInventory(accessory::Accessories);

#[wasm_bindgen]
impl AccessoryInventory {
    /// # Errors
    /// Over [`MAX_NAME_CHARS`] characters.
    #[wasm_bindgen(constructor)]
    pub fn new(name: String) -> Result<Self, JsError> {
        let name = Name::new(name)
            .ok_or_else(|| JsError::new(&format!("name over {MAX_NAME_CHARS} characters")))?;
        Ok(Self(accessory::Accessories::new(name)))
    }

    /// # Errors
    /// unknown accessory, invalid skill level, full inventory
    pub fn add(
        &mut self,
        accessories: &Accessories,
        acc_id: f64,
        skill_level: f64,
    ) -> Result<usize, JsError> {
        let acc_id = whole_u16(acc_id).ok_or(AccessoryProblem::UnknownAccessory);
        let skill_level = whole_u8(skill_level).ok_or(AccessoryProblem::SkillLevel);
        let (Ok(acc_id), Ok(skill_level)) = (acc_id, skill_level) else {
            let problems: Vec<_> =
                [acc_id.err(), skill_level.err()].into_iter().flatten().collect();
            return Err(JsError::new(&words(&problems)));
        };
        entry(self.0.add(&accessories.0, AccessoryId(acc_id), skill_level))
    }

    /// # Errors
    /// invalid entry, invalid skill level
    pub fn edit(
        &mut self,
        accessories: &Accessories,
        entry: f64,
        skill_level: f64,
    ) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        let skill_level = whole_u8(skill_level)
            .ok_or_else(|| JsError::new(&AccessoryProblem::SkillLevel.to_string()))?;
        match self.0.edit(&accessories.0, id, skill_level) {
            None => Err(invalid_entry()),
            Some(Ok(_)) => Ok(()),
            Some(Err(problems)) => Err(JsError::new(&words(&problems))),
        }
    }

    /// # Errors
    /// Over [`MAX_DECK_BYTES`], invalid accessory file, invalid json.
    pub fn parse(accessories: &Accessories, json: &str) -> Result<LoadedAccessories, JsError> {
        if json.len() > MAX_DECK_BYTES {
            return Err(JsError::new("Accessory file too big."));
        }
        let loaded = accessory::Accessories::parse(json.as_bytes(), &accessories.0)?;
        let report =
            Report::of(&loaded, |entry| AccKey { acc_id: entry.acc_id().0 }, |_| Vec::new());
        let report = serde_json::to_string(&report)?;
        Ok(LoadedAccessories { inventory: loaded.value, report })
    }

    /// # Errors
    /// invalid entry
    pub fn remove(&mut self, entry: f64) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.remove(id).map(drop).ok_or_else(invalid_entry)
    }

    #[must_use]
    pub fn name(&self) -> String {
        self.0.name.as_str().to_owned()
    }

    #[must_use]
    pub fn ids(&self) -> Vec<usize> {
        self.0.entries().map(|(id, _)| id.index()).collect()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// # Errors
    /// As `Deck::to_json`.
    pub fn to_json(&self) -> Result<String, JsError> {
        Ok(String::from_utf8(self.0.to_json()?)?)
    }
}

/// `sis.rkyv`
#[wasm_bindgen]
pub struct Sis(SisDb);

#[wasm_bindgen]
impl Sis {
    /// # Errors
    /// Invalid SIS archive
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Self, JsError> {
        // SAFETY: see `Cards::new`.
        let mapped = unsafe { Mapped::<SisDb, AlignedVec>::from_bytes(bytes) }?;
        let db = rkyv::deserialize::<SisDb, rancor::Error>(mapped.root())?;
        Ok(Self(db))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[wasm_bindgen]
pub struct SisInventory(sis::SisInventory);

#[wasm_bindgen]
impl SisInventory {
    /// # Errors
    /// Over [`MAX_NAME_CHARS`] characters.
    #[wasm_bindgen(constructor)]
    pub fn new(name: String) -> Result<Self, JsError> {
        let name = Name::new(name)
            .ok_or_else(|| JsError::new(&format!("name over {MAX_NAME_CHARS} characters")))?;
        Ok(Self(sis::SisInventory::new(name)))
    }

    /// # Errors
    /// unknown SIS, full inventory
    pub fn add(&mut self, sis: &Sis, sis_id: f64) -> Result<usize, JsError> {
        let sis_id =
            whole_u16(sis_id).ok_or_else(|| JsError::new(&SisProblem::UnknownSis.to_string()))?;
        entry(self.0.add(&sis.0, SisId(sis_id)))
    }

    /// # Errors
    /// Over [`MAX_DECK_BYTES`], invalid SIS file, invalid json.
    pub fn parse(sis: &Sis, json: &str) -> Result<LoadedSis, JsError> {
        if json.len() > MAX_DECK_BYTES {
            return Err(JsError::new("SIS file too big."));
        }
        let loaded = sis::SisInventory::parse(json.as_bytes(), &sis.0)?;
        let report =
            Report::of(&loaded, |entry| SisKey { sis_id: entry.sis_id().0 }, |_| Vec::new());
        let report = serde_json::to_string(&report)?;
        Ok(LoadedSis { inventory: loaded.value, report })
    }

    /// # Errors
    /// invalid entry
    pub fn remove(&mut self, entry: f64) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.remove(id).map(drop).ok_or_else(invalid_entry)
    }

    #[must_use]
    pub fn name(&self) -> String {
        self.0.name.as_str().to_owned()
    }

    #[must_use]
    pub fn ids(&self) -> Vec<usize> {
        self.0.entries().map(|(id, _)| id.index()).collect()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// # Errors
    /// As `Deck::to_json`.
    pub fn to_json(&self) -> Result<String, JsError> {
        Ok(String::from_utf8(self.0.to_json()?)?)
    }
}

#[wasm_bindgen]
#[derive(Default)]
pub struct Team(team::Team);

#[wasm_bindgen]
impl Team {
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// # Errors
    /// `Deck::to_json`.
    pub fn lanes(&self) -> Result<String, JsError> {
        let lanes: [Option<Lane>; LANES] =
            core::array::from_fn(|lane| self.0.slot(lane).map(Lane::from));
        Ok(serde_json::to_string(&lanes)?)
    }

    /// # Errors
    /// invalid lane
    pub fn card_choices(&self, deck: &Deck, lane: f64) -> Result<Vec<usize>, JsError> {
        let lane = lane_index(lane)?;
        let fits = |&(id, _): &(EntryId, _)| self.0.card_fits(lane, id, &deck.0).is_ok();
        Ok(deck.0.entries().filter(fits).map(|(id, _)| id.index()).collect())
    }

    /// # Errors
    /// invalid lane, invalid entry, already in another lane
    pub fn equip_card(&mut self, deck: &Deck, lane: f64, entry: f64) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.place_card(lane_index(lane)?, id, &deck.0).map_err(refused)
    }

    /// # Errors
    /// invalid lane
    pub fn swap(&mut self, a: f64, b: f64) -> Result<(), JsError> {
        self.0.swap(lane_index(a)?, lane_index(b)?).map_err(refused)
    }

    /// # Errors
    /// invalid lane
    pub fn clear(&mut self, lane: f64) -> Result<(), JsError> {
        self.0.clear(lane_index(lane)?).map_err(refused)
    }

    /// Clear lanes with cards deleted from the deck.
    /// `refit` does the same for accs and SIS too, once they've loaded.
    pub fn drop_missing(&mut self, deck: &Deck) {
        self.0.drop_missing(&deck.0);
    }

    /// If a change is made on the front end where say, you have a `team` and there's `card`s on that team, with
    /// `accs` and `sis` equipped to that `card`. Then say an edit was made to that `Deck` and the `card` was removed.
    /// This is for removing whatever becomes invalid (in this case, the `accs` and `sis` on the now removed `card`)
    /// Just an example. Other changes can cause this to happen, like accessory level being decreased, sis capacity changing, etc.
    pub fn refit(
        &mut self,
        deck: &Deck,
        cards: &Cards,
        accessories: &AccessoryInventory,
        acc_db: &Accessories,
        sis: &SisInventory,
        sis_db: &Sis,
    ) {
        self.0.refit(context(deck, cards, accessories, acc_db, sis, sis_db));
    }

    pub fn strip_accessories(&mut self) {
        self.0.strip_accessories();
    }

    pub fn strip_sis(&mut self) {
        self.0.strip_sis();
    }

    /// # Errors
    /// invalid lane
    #[expect(
        clippy::too_many_arguments,
        reason = "can't fit `Context` into js and don't intend to refactor."
    )]
    pub fn accessory_choices(
        &self,
        deck: &Deck,
        cards: &Cards,
        accessories: &AccessoryInventory,
        acc_db: &Accessories,
        sis: &SisInventory,
        sis_db: &Sis,
        lane: f64,
    ) -> Result<Vec<usize>, JsError> {
        let ctx = context(deck, cards, accessories, acc_db, sis, sis_db);
        let choices = self.0.accessory_choices(lane_index(lane)?, ctx);
        Ok(choices.map(EntryId::index).collect())
    }

    /// # Errors
    /// invalid lane, empty lane, invalid entry, in another lane, restricted
    #[expect(
        clippy::too_many_arguments,
        reason = "can't fit `Context` into js and don't intend to refactor."
    )]
    pub fn equip_accessory(
        &mut self,
        deck: &Deck,
        cards: &Cards,
        accessories: &AccessoryInventory,
        acc_db: &Accessories,
        sis: &SisInventory,
        sis_db: &Sis,
        lane: f64,
        entry: f64,
    ) -> Result<(), JsError> {
        let ctx = context(deck, cards, accessories, acc_db, sis, sis_db);
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.equip_accessory(lane_index(lane)?, id, ctx).map_err(refused)
    }

    /// # Errors
    /// invalid lane, empty lane, no accessory
    pub fn unequip_accessory(&mut self, lane: f64) -> Result<(), JsError> {
        self.0.unequip_accessory(lane_index(lane)?).map_err(refused)
    }

    /// # Errors
    /// invalid lane
    #[expect(
        clippy::too_many_arguments,
        reason = "can't fit `Context` into js and don't intend to refactor."
    )]
    pub fn sis_choices(
        &self,
        deck: &Deck,
        cards: &Cards,
        accessories: &AccessoryInventory,
        acc_db: &Accessories,
        sis: &SisInventory,
        sis_db: &Sis,
        lane: f64,
    ) -> Result<Vec<usize>, JsError> {
        let ctx = context(deck, cards, accessories, acc_db, sis, sis_db);
        let choices = self.0.sis_choices(lane_index(lane)?, ctx);
        Ok(choices.map(EntryId::index).collect())
    }

    /// # Errors
    /// invalid lane, empty lane, invalid entry, in use, duplicate, restricted, no room
    #[expect(
        clippy::too_many_arguments,
        reason = "can't fit `Context` into js and don't intend to refactor."
    )]
    pub fn equip_sis(
        &mut self,
        deck: &Deck,
        cards: &Cards,
        accessories: &AccessoryInventory,
        acc_db: &Accessories,
        sis: &SisInventory,
        sis_db: &Sis,
        lane: f64,
        entry: f64,
    ) -> Result<(), JsError> {
        let ctx = context(deck, cards, accessories, acc_db, sis, sis_db);
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.equip_sis(lane_index(lane)?, id, ctx).map_err(refused)
    }

    /// # Errors
    /// invalid lane, empty lane, not on this card
    pub fn unequip_sis(&mut self, lane: f64, entry: f64) -> Result<(), JsError> {
        let id = entry_id(entry).ok_or_else(invalid_entry)?;
        self.0.unequip_sis(lane_index(lane)?, id).map_err(refused)
    }
}

#[derive(Serialize)]
struct Lane {
    card: usize,
    accessory: Option<usize>,
    sis: Vec<usize>,
}

impl From<TeamSlot> for Lane {
    fn from(slot: TeamSlot) -> Self {
        Self {
            card: slot.card().index(),
            accessory: slot.accessory().map(EntryId::index),
            sis: slot.sis().map(EntryId::index).collect(),
        }
    }
}

const fn context<'a>(
    deck: &'a Deck,
    cards: &'a Cards,
    accessories: &'a AccessoryInventory,
    acc_db: &'a Accessories,
    sis: &'a SisInventory,
    sis_db: &'a Sis,
) -> Context<'a> {
    Context {
        deck: &deck.0,
        accessories: &accessories.0,
        inventory: &sis.0,
        cards: &cards.0,
        acc_db: &acc_db.0,
        sis_db: &sis_db.0,
    }
}

#[wasm_bindgen]
pub struct LoadedDeck {
    deck: card::Deck,
    report: String,
}

#[wasm_bindgen]
impl LoadedDeck {
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn report(&self) -> String {
        self.report.clone()
    }

    #[must_use]
    pub fn into_deck(self) -> Deck {
        Deck(self.deck)
    }
}

#[wasm_bindgen]
pub struct LoadedAccessories {
    inventory: accessory::Accessories,
    report: String,
}

#[wasm_bindgen]
impl LoadedAccessories {
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn report(&self) -> String {
        self.report.clone()
    }

    #[must_use]
    pub fn into_inventory(self) -> AccessoryInventory {
        AccessoryInventory(self.inventory)
    }
}

#[wasm_bindgen]
pub struct LoadedSis {
    inventory: sis::SisInventory,
    report: String,
}

#[wasm_bindgen]
impl LoadedSis {
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn report(&self) -> String {
        self.report.clone()
    }

    #[must_use]
    pub fn into_inventory(self) -> SisInventory {
        SisInventory(self.inventory)
    }
}

#[derive(Serialize)]
struct Report<K> {
    repaired: Vec<RepairedRow<K>>,
    rejected: Vec<RejectedRow<K>>,
}

#[derive(Serialize)]
struct RepairedRow<K> {
    row: usize,
    id: usize,
    #[serde(flatten)]
    key: K,
    repairs: Vec<String>,
}

#[derive(Serialize)]
struct RejectedRow<K> {
    row: usize,
    #[serde(flatten)]
    key: K,
    problems: Vec<String>,
}

#[derive(Serialize)]
struct CardKey {
    card_id: u16,
}

#[derive(Serialize)]
struct AccKey {
    acc_id: u16,
}

#[derive(Serialize)]
struct SisKey {
    sis_id: u16,
}

impl<K> Report<K> {
    fn of<M>(
        loaded: &Loaded<M>,
        key: impl Fn(M::Entry) -> K,
        words: impl Fn(Repairs) -> Vec<String>,
    ) -> Self
    where
        M: Manager,
        <M::Entry as Entry>::Problem: Display,
    {
        let repaired = loaded.repaired.iter().filter_map(|r| {
            Some(RepairedRow {
                row: r.row,
                id: r.id.index(),
                key: key(loaded.value.get(r.id)?),
                repairs: words(r.repairs),
            })
        });
        let rejected = loaded.rejected.iter().map(|r| RejectedRow {
            row: r.row,
            key: key(r.entry),
            problems: r.problems.iter().map(ToString::to_string).collect(),
        });
        Self { repaired: repaired.collect(), rejected: rejected.collect() }
    }
}

fn entry<P>(added: Result<(EntryId, Repairs), Vec<P>>) -> Result<usize, JsError>
where
    P: Display,
{
    match added {
        Ok((id, _)) => Ok(id.index()),
        Err(problems) => Err(JsError::new(&words(&problems))),
    }
}

/// The selected SL, SIS slots, and level cap.
fn picks(skill_level: f64, sis_slots: f64, cap_level: f64) -> Result<(u8, u8, u16), Vec<Problem>> {
    let skill_level = whole_u8(skill_level).ok_or(Problem::SkillLevel);
    let sis_slots = whole_u8(sis_slots).ok_or(Problem::SisSlots);
    let cap_level = whole_u16(cap_level).ok_or(Problem::CapLevel);
    if let (Ok(skill_level), Ok(sis_slots), Ok(cap_level)) = (skill_level, sis_slots, cap_level) {
        return Ok((skill_level, sis_slots, cap_level));
    }
    Err([skill_level.err(), sis_slots.err(), cap_level.err()]
        .into_iter()
        .flatten()
        .collect())
}

fn entry_id(n: f64) -> Option<EntryId> {
    let i = whole_u16(n).filter(|&i| i < u16::MAX)?;
    Some(EntryId::from_index(usize::from(i)))
}

fn invalid_entry() -> JsError {
    JsError::new("no such entry")
}

fn lane_index(n: f64) -> Result<usize, JsError> {
    whole_u16(n)
        .map(usize::from)
        .filter(|&lane| lane < LANES)
        .ok_or_else(|| refused(TeamProblem::NoLane))
}

fn refused(problem: TeamProblem) -> JsError {
    JsError::new(&problem.to_string())
}

fn gallery(values: [f64; 3]) -> Option<Gallery> {
    let [smile, pure, cool] = values.map(whole_u16);
    Gallery::new([smile?, pure?, cool?].map(u32::from))
}

fn words<P>(problems: &[P]) -> String
where
    P: Display,
{
    problems.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}

/// What do you mean JS doesn't have a u16!? `card_id` is a u16, so if a user
/// for some unintelligable reason, edited their deck json file to have an id
/// that's not a valid u16, JS would smile and go "okay!" even though it's an
/// invalid id. This prevents js from ever receiving the number in the first place.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "js was a mistake.")]
fn whole_u16(n: f64) -> Option<u16> {
    (n.fract() == 0.0 && (0.0..=f64::from(u16::MAX)).contains(&n)).then_some(n as u16)
}

fn whole_u8(n: f64) -> Option<u8> {
    u8::try_from(whole_u16(n)?).ok()
}

#[cfg(test)]
mod tests {
    use super::{
        EntryId, Gallery, MAX_DECK_BYTES, MAX_GALLERY, MAX_NAME_CHARS, card, entry_id, gallery,
        whole_u8, whole_u16,
    };
    use deck::manager::Manager as _;

    #[test]
    fn check_valid_u16_at_boundry() {
        assert_eq!(whole_u16(0.0), Some(0));
        assert_eq!(whole_u16(64.0), Some(64));
        assert_eq!(whole_u16(65_535.0), Some(u16::MAX));
        for bad in [65_536.0, 65_600.0, -1.0, -65_472.0, 64.5, f64::NAN, f64::INFINITY] {
            assert_eq!(whole_u16(bad), None, "{bad}");
        }
    }

    #[test]
    fn check_valid_u8_at_boundary() {
        assert_eq!(whole_u8(255.0), Some(u8::MAX));
        assert_eq!(whole_u8(256.0), None);
        assert_eq!(whole_u8(-1.0), None);
    }

    #[test]
    fn check_entry_id_doesnt_panic() {
        assert_eq!(entry_id(0.0).map(EntryId::index), Some(0));
        assert_eq!(
            entry_id(f64::from(u16::MAX - 1)).map(EntryId::index),
            Some(usize::from(u16::MAX - 1))
        );
        assert!(entry_id(f64::from(u16::MAX)).is_none());
        assert!(entry_id(-1.0).is_none());
    }

    #[test]
    fn check_valid_gallery() {
        let max = f64::from(MAX_GALLERY);
        assert_eq!(gallery([0.0, 1.0, max]), Gallery::new([0, 1, MAX_GALLERY]));
        for bad in [max + 1.0, -1.0, 1.5, f64::NAN, f64::INFINITY, 65_536.0] {
            assert_eq!(gallery([0.0, bad, 0.0]), None, "{bad}");
        }
    }

    #[test]
    fn check_deck_name_length_cap() {
        let widest = r#"{"card_id":65535,"idolized":false,"skill_level":255,"sis_slots":255,"cap_level":65535}"#;
        let name = serde_json::to_string(&"\u{1}".repeat(MAX_NAME_CHARS)).unwrap();
        let entries = vec![widest; card::MAX_CARDS].join(",");
        let json = format!(
            r#"{{"name":{name},"gallery":[{MAX_GALLERY},{MAX_GALLERY},{MAX_GALLERY}],"entries":[{entries}]}}"#
        );
        let deck: card::Deck = serde_json::from_str(&json).unwrap();
        let written = deck.to_json().unwrap();
        assert!(written.len() <= MAX_DECK_BYTES, "{}", written.len());
    }
}
