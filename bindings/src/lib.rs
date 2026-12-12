//! Needed to access `simulator` and `deck` in a browser.

use deck::card::{self, Choices, Gallery, Problem};
use deck::manager::{EntryId, Manager as _, Repairs};
use rkyv::rancor;
use rkyv::util::AlignedVec;
use simulator::archive::Mapped;
use simulator::card::{CardDb, CardId};
use wasm_bindgen::prelude::*;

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
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new(name: String) -> Self {
        Self(card::Deck::new(name, Gallery::default()))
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
        let card_id = whole_u16(card_id).ok_or(Problem::UnknownCard);
        let skill_level = whole_u8(skill_level).ok_or(Problem::SkillLevel);
        let sis_slots = whole_u8(sis_slots).ok_or(Problem::SisSlots);
        let cap_level = whole_u16(cap_level).ok_or(Problem::CapLevel);
        let (Ok(card_id), Ok(skill_level), Ok(sis_slots), Ok(cap_level)) =
            (card_id, skill_level, sis_slots, cap_level)
        else {
            let problems = [card_id.err(), skill_level.err(), sis_slots.err(), cap_level.err()];
            return Err(JsError::new(&words(&problems.into_iter().flatten().collect::<Vec<_>>())));
        };
        entry(
            self.0
                .add(&cards.0, CardId(card_id), idolized, skill_level, sis_slots, cap_level),
        )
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

fn entry(added: Result<(EntryId, Repairs), Vec<Problem>>) -> Result<usize, JsError> {
    match added {
        Ok((id, _)) => Ok(id.index()),
        Err(problems) => Err(JsError::new(&words(&problems))),
    }
}

fn words(problems: &[Problem]) -> String {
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
    use super::{whole_u8, whole_u16};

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
}
