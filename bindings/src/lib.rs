//! Needed to access `simulator` and `deck` in a browser.

use deck::card::{self, Gallery, Problem};
use deck::manager::Manager as _;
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
    pub fn add_default(&mut self, cards: &Cards, card_id: u16) -> Result<usize, JsError> {
        match self.0.add_default(&cards.0, CardId(card_id)) {
            Ok((id, _)) => Ok(id.index()),
            Err(problems) => Err(JsError::new(&words(&problems))),
        }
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

fn words(problems: &[Problem]) -> String {
    problems.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}
