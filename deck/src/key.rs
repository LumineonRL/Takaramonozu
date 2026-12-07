//! For newtyping the external keys to card, accessory, and SIS so call sites
//! can make it explicit which id should be called.

macro_rules! key {
    ($name:ident: $ty:path) => {
        pub mod $name {
            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            /// # Errors
            /// Whatever the serializer returns for a `u16`.
            pub fn serialize<S>(id: &$ty, s: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                id.0.serialize(s)
            }

            /// # Errors
            /// Anything not `u16`.
            pub fn deserialize<'de, D>(d: D) -> Result<$ty, D::Error>
            where
                D: Deserializer<'de>,
            {
                u16::deserialize(d).map($ty)
            }
        }
    };
}

key!(card: simulator::card::CardId);
key!(accessory: simulator::accessory::AccessoryId);
key!(sis: simulator::sis::SisId);
