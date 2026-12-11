//! Needed to access `simulator` and `deck` in a browser.

use rkyv::util::AlignedVec;
use simulator::archive::Mapped;
use simulator::card::CardDb;
use wasm_bindgen::prelude::*;

/// `cards.rkyv`
#[wasm_bindgen]
pub struct Cards(Mapped<CardDb, AlignedVec>);

#[wasm_bindgen]
impl Cards {
    /// # Errors
    /// Invalid card archive
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8]) -> Result<Self, JsError> {
        // SAFETY: serves files as written by `preprocess`
        // So this being safe is dependent on the other crate being safe.
        let mapped = unsafe { Mapped::from_bytes(bytes) }?;
        Ok(Self(mapped))
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.root().cards.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.root().cards.is_empty()
    }
}
