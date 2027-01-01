//! In essence this takes the data from `cards.json` that does not exist as an
//! integer, and defines it as an integer.
//!
//! So it takes the floats and represents them as integers, which we can do
//! since we have a fixed number of decimal places.

use rkyv::{Archive, Deserialize, Serialize};

use crate::archive::portable;

/// Hundredths. Used for Skill `value`s, whose meaning changes depending on the
/// effect.
///
/// A skill's value is actually really annoying to represent because of how its
/// meaning changes depending on the type of skill it's attached to so I'll mark
/// this as a TBD that might change in the future.
///
/// Max is a flat score for a Scorer (`14_824_000` = 148240.00).
pub type Centi = u32;

/// Milliseconds. Used for Skill `duration`s; max observed `43_000`.
pub type Ms = u16;

/// Thousandths. Used for the SIS `value` column, which [`Centi`] cannot carry:
/// the four `all percent boost` values (`0.015`, `0.018`, `0.024`, `0.042`)
/// have a third decimal place where every column of `cards.json` stops at two.
///
/// So a percent effect is already the fractional part of its multiplier and a
/// flat one is `value / 1000`, which is exact on all nine of them.
///
/// Max is `1_400_000` (Wink 1400.00).
pub type Milli = u32;

/// Percent as written on the card: `93` means 93%, i.e. 0.93. Activation
/// chance (max 93) and leader values (max 15).
///
/// Note that this is a storage type for rates that came out of cards.json, all of
/// which are 0..=100. However, It is deliberately too narrow for a rate as the simulator will
/// need to handle because Skill Rate Up + Amplify shenanigans can technicaly get a skill activation chance
/// to exceed 255% (I think... I actually need to check this edge case. Mark it as a TODO).
/// Update: Actually the cap is 379%. I thought SRU was additive but it's multiplicitive (:
pub type Pct = u8;

/// You may be thinking, "what's the different between a percentage and a rate?"
/// Most of the time they're exactly the same thing, but Rate is what actually needs
/// to be used during the gameplay loop because of Skill Rate Up
/// An SRU can get the skill rate way over 255%, breaking u8 and then
/// everything would explode..
pub type Rate = u16;
pub const RATE_UNIT: Rate = 10_000;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Attribute {
    Smile = 0,
    Pure = 1,
    Cool = 2,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Rarity {
    N = 0,
    R = 1,
    SR = 2,
    SSR = 3,
    UR = 4,
}

/// Even pre-idolized cards technically have unidolized stat values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Form {
    Unidolized = 0,
    Idolized = 1,
}

/// One of 109 potential character values including all N girls and the 7 collab sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(transparent)]
pub struct CharacterId(pub u8);

/// The roster fits in a `u128`, so every group, year group and leader-extra
/// target, including ship card targets.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[repr(transparent)]
pub struct CharacterSet(pub u128);

impl CharacterSet {
    #[inline]
    #[must_use]
    pub const fn contains(self, c: CharacterId) -> bool {
        ((self.0 >> c.0) & 1) == 1
    }
}

/// Character and the the card's character almost always perfectly match.
/// Except there were 10 Liella cards released very late in the game's life where the previously
/// 1st-year Liella members were now 2nd-years. These 10 cards get special handling.
/// So this includes every name that a card could potentially count as. So the two variants
/// of `Shibuya Kanon` both count as the same character for Liella group membership and accessory
/// equipment, but are different for SIS equipment or leadership resolution or anything that might
/// look at the year.
#[derive(Clone, PartialEq, Eq, Debug, Default, Archive, Serialize, Deserialize)]
#[rkyv(compare(PartialEq))]
pub struct Roster {
    names: Vec<Box<str>>,
    /// Character each name belongs to
    bases: Vec<CharacterId>,
    /// Variants of the base characters, if any.
    variants: CharacterSet,
}

impl Roster {
    /// # Panics
    /// Past 128 names, which is what a `CharacterSet` bitmask holds.
    /// There are 114 unique names.
    /// But idk what if someone wants to mod / extend the sim with new characters
    /// one day? Or what if custom characters become a thing on private servers
    /// one day?
    #[must_use]
    pub fn build<'a>(names: impl IntoIterator<Item = &'a str>) -> Self {
        Self::with_variants(names, [])
    }

    /// Pairs a variant's name with its character.
    ///
    /// # Panics
    /// More than 128 names
    /// A variant that's also a character
    /// A variant that belongs to more than one character.
    #[must_use]
    #[expect(clippy::cast_possible_truncation, reason = "len checked above")]
    pub fn with_variants<'a>(
        characters: impl IntoIterator<Item = &'a str>,
        variants: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Self {
        let characters: Vec<&str> = characters.into_iter().collect();
        let variants: Vec<(&str, &str)> = variants.into_iter().collect();
        let mut names: Vec<Box<str>> = characters
            .iter()
            .chain(variants.iter().map(|(v, _)| v))
            .map(|&n| Box::from(n))
            .collect();
        names.sort_unstable();
        names.dedup();
        assert!(names.len() <= 128, "{} characters don't fit a CharacterSet", names.len());
        let bases = Vec::from_fn(names.len(), |i| CharacterId(i as u8));
        let mut roster = Self { bases, names, variants: CharacterSet::default() };
        for (variant, character) in variants {
            assert!(!characters.contains(&variant), "{variant} can't be both a variant and a char");
            assert!(characters.contains(&character), "{variant} belongs to {character}");
            if let (Some(v), Some(c)) = (roster.id(variant), roster.id(character))
                && let Some(base) = roster.bases.get_mut(usize::from(v.0))
            {
                assert!(*base == v || *base == c, "{variant} belongs to two characters");
                *base = c;
                roster.variants.0 |= 1 << v.0;
            }
        }
        roster
    }

    /// Set with every variant of a character folded into said character.
    #[inline]
    #[must_use]
    pub fn characters(&self, set: CharacterSet) -> CharacterSet {
        let mut variants = set.0 & self.variants.0;
        let mut bits = set.0 ^ variants;
        while let Some(i) = variants.lowest_one() {
            variants ^= variants.isolate_lowest_one();
            if let Some(base) = self.bases.get(i as usize) {
                bits |= 1 << base.0;
            }
        }
        CharacterSet(bits)
    }

    #[must_use]
    pub fn base(&self, id: CharacterId) -> CharacterId {
        self.bases.get(usize::from(id.0)).copied().unwrap_or(id)
    }

    /// Character's name and all of its variant.
    /// This is what something like an accessory would check since it doesn't care about
    /// the variant, it just cares that its the same character.
    /// Likewise, not something used by year-group SIS and leader skills.
    #[must_use]
    pub fn family(&self, id: CharacterId) -> CharacterSet {
        let base = self.base(id);
        let mut bits = 0_u128;
        for (i, &b) in (0_u32..).zip(&self.bases) {
            if b == base {
                bits |= 1 << i;
            }
        }
        CharacterSet(bits)
    }

    #[must_use]
    #[expect(clippy::cast_possible_truncation, reason = "len checked at build")]
    pub fn id(&self, name: &str) -> Option<CharacterId> {
        let i = self.names.binary_search_by(|n| (**n).cmp(name)).ok()?;
        Some(CharacterId(i as u8))
    }

    #[must_use]
    pub fn name(&self, id: CharacterId) -> Option<&str> {
        self.names.get(id.0 as usize).map(Box::as_ref)
    }

    #[must_use]
    pub fn all(&self) -> CharacterSet {
        let mut bits = 0_u128;
        for i in 0..self.names.len() {
            bits |= 1 << i;
        }
        CharacterSet(bits)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.names.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
}

/// Smile/Pure/Cool indexed by [`Attribute`], so selecting the song attribute is
/// an index rather than a branch.
///
/// Max base stat is 8940, but later on the mutable per-trial copy needs to be wider,
//  since runtime boosts like appeal boost and the Gallery can push well past `u16`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[repr(transparent)]
pub struct Stats(pub [u16; 3]);

impl Stats {
    #[inline]
    #[must_use]
    #[expect(clippy::indexing_slicing, reason = "`Attribute` has exactly these 3 possibilities")]
    pub const fn get(self, a: Attribute) -> u16 {
        self.0[a as usize]
    }
}

// SAFETY: enums are repr(u8). structs are repr(transparent)
portable!(unsafe { Attribute, Rarity, CharacterId { 0 }, CharacterSet { 0 }, Stats { 0 } });

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_variants() {
        let roster =
            Roster::with_variants(["Kanon", "Keke", "Kanon"], [("Kanon (2nd year)", "Kanon")]);
        let id = |n| roster.id(n).expect("in roster");
        let (kanon, second, keke) = (id("Kanon"), id("Kanon (2nd year)"), id("Keke"));
        assert_eq!(roster.len(), 3);
        assert_eq!(roster.base(second), kanon);
        assert_eq!(roster.base(kanon), kanon);
        let both = CharacterSet((1 << kanon.0) | (1 << second.0));
        assert_eq!(roster.family(kanon), both);
        assert_eq!(roster.family(second), both);
        assert_eq!(roster.family(keke), CharacterSet(1 << keke.0));
        assert_eq!(roster.all(), CharacterSet(0b111));
        assert_eq!(roster.characters(both), CharacterSet(1 << kanon.0));
        let plain = CharacterSet((1 << kanon.0) | (1 << keke.0));
        assert_eq!(roster.characters(plain), plain);
        assert_eq!(roster.characters(CharacterSet((1 << second.0) | (1 << keke.0))), plain);
    }

    #[test]
    #[should_panic(expected = "both a variant and a char")]
    fn check_a_variant_cannot_be_a_character() {
        drop(Roster::with_variants(["Kanon", "Keke"], [("Keke", "Kanon")]));
    }

    #[test]
    #[should_panic(expected = "belongs to two characters")]
    fn check_a_variant_has_one_character() {
        drop(Roster::with_variants(["Kanon", "Keke"], [("X", "Kanon"), ("X", "Keke")]));
    }
}
