#![expect(clippy::little_endian_bytes, reason = "the header is explicitly LE, see `header`")]

//! Framing and mmap access for the rkyv archives
//! And also in-memory access because wasm needs that.
//!
//! There's some custom logic here that adds a header before the body rkyv wrote.
//! The header serves as a guard against files left over from a build whose
//! layout or data has changed.

// Huge thanks to The Rustonomicon's section on PhantomData for this module.
// I never would have pieced this + rkyv's documentation together otherwise.
// https://doc.rust-lang.org/nomicon/phantom-data.html

use core::marker::PhantomData;
use core::num::{NonZeroU8, NonZeroU16};
use core::ops::Deref;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use memmap2::Mmap;
use rkyv::api::high::HighSerializer;
use rkyv::rancor; // only using rancor::Error but don't want to conflict io::Error.
use rkyv::ser::allocator::ArenaHandle;
use rkyv::util::AlignedVec;
use rkyv::{Archive, Serialize};

/// Also the alignment of the body, which is what `AlignedVec` gives.
const HEADER: usize = 16;

/// For some context, each file in `data/` used to have a hard-coded version number that needed to be bumped in the correct
/// location of the codebase everytime their was a data or layout change. But NO MORE! Now there's a hash of each file in `data/`,
/// their loaders and their archived types (see `build.rs`).
pub const VERSION: u32 = match u32::from_str_radix(env!("ARCHIVE_VERSION"), 10) {
    Ok(version) => version,
    Err(_) => panic!("`build.rs` should produce u32"),
};

/// One "kind" of rkyv format. For example, Cards and songs get their own file and their own magic.
/// They used to all have their own `VERSION` but now they share it yay.
pub trait Kind {
    const MAGIC: [u8; 8];
}

/// The conversion to little endian (big endian also would've worked) was done to keep the header size the
/// same regardless of body size.
fn header<T>(body: u32) -> [u8; HEADER]
where
    T: Kind,
{
    let mut h = [0; HEADER];
    h[..8].copy_from_slice(&T::MAGIC);
    h[8..12].copy_from_slice(&VERSION.to_le_bytes());
    h[12..].copy_from_slice(&body.to_le_bytes());
    h
}

/// Serializes `value` into `path` after the `header`.
/// Replaces an old file instead of modifying it since something might have it mapped.
///
/// # Errors
/// Can't write file for whatever reason.
/// Archive doesn't fit u32.
pub fn write<T>(path: &Path, value: &T) -> io::Result<()>
where
    T: Kind + for<'a> Serialize<HighSerializer<AlignedVec, ArenaHandle<'a>, rancor::Error>>,
{
    let body = rkyv::to_bytes::<rancor::Error>(value).map_err(io::Error::other)?;
    let len = u32::try_from(body.len()).map_err(io::Error::other)?;
    // Can't rename across file systems so uses the same folder..
    // pid in case two writters share the same temp file.
    let temp = path.with_added_extension(format!("{}.tmp", std::process::id()));
    let mut file = File::create(&temp)?;
    file.write_all(&header::<T>(len))?;
    file.write_all(&body)?;
    fs::rename(&temp, path)
}

/// Originally this only took a mmap. But in order to get this to work with wasm,
/// it needs to have a non-memmapped option available too.
/// SO, if `B` is `Mmap`, then it uses `open`.
/// If `B` is `AlignedVec`, then it uses `from_bytes`.
pub struct Mapped<T, B = Mmap> {
    map: B,
    kind: PhantomData<fn() -> T>,
}

fn check<T>(bytes: &[u8]) -> io::Result<()>
where
    T: Kind,
{
    let ok = bytes.split_at_checked(HEADER).is_some_and(|(head, body)| {
        u32::try_from(body.len()).is_ok_and(|len| head == header::<T>(len))
    });
    if ok {
        Ok(())
    } else {
        let why = "bad rkyv, try `cargo run -p preprocess`";
        Err(io::Error::new(io::ErrorKind::InvalidData, why))
    }
}

// mmap version
impl<T: Archive + Kind> Mapped<T> {
    /// # Errors
    /// Can't open file for whatever reason
    /// Header is wrong / denied
    ///
    /// # Safety
    /// The file must not be modified while it's mapped. Just kidding, `write` is fine since it makes a new file.
    /// The file must be an archive produced by `write`.
    pub unsafe fn open(path: &Path) -> io::Result<Self> {
        let file = File::open(path)?;
        // SAFETY: the caller guarantees the file is not modified while mapped.
        let map = unsafe { Mmap::map(&file) }?;
        check::<T>(&map)?;
        Ok(Self { map, kind: PhantomData })
    }
}

// wasm aka byte version
impl<T: Archive + Kind> Mapped<T, AlignedVec> {
    /// # Errors
    /// Header is wrong / denied
    ///
    /// # Safety
    /// The file must be an archive produced by `write`.
    pub unsafe fn from_bytes(bytes: &[u8]) -> io::Result<Self> {
        check::<T>(bytes)?;
        let mut map = AlignedVec::with_capacity(bytes.len());
        map.extend_from_slice(bytes);
        Ok(Self { map, kind: PhantomData })
    }
}

impl<T: Archive + Kind, B: Deref<Target = [u8]>> Mapped<T, B> {
    const ALIGNED: () =
        assert!(align_of::<T::Archived>() <= HEADER, "body is only aligned to HEADER");

    #[must_use]
    pub fn root(&self) -> &T::Archived {
        let () = Self::ALIGNED;
        #[expect(clippy::indexing_slicing, reason = "`open` rejects a map shorter than HEADER")]
        let body = &self.map[HEADER..];
        // SAFETY: HEADER prevents stale layout.
        // a corrupt body is UB.
        unsafe { rkyv::access_unchecked(body) }
    }
}

/// "Defines" (see what I did there?) what field of a `portable!` type has to be.
///
/// # Safety
/// Every byte gets initialized for every single value.
/// No pointers or cells or anything of that nature.
/// No `usize` so shouldn't be any layout shenannigans.
pub(crate) unsafe trait Defined {}

macro_rules! defined {
    ($($t:ty),+) => {$(
        // SAFETY: int
        unsafe impl Defined for $t {}
    )+};
}

defined!(u8, u16, u32, u128, NonZeroU8, NonZeroU16);

// SAFETY: no padding in arrays
unsafe impl<T: Defined, const N: usize> Defined for [T; N] {}

/// Size of the field that `_get` returns.
pub(crate) const fn field_size<T, F>(_get: fn(&T) -> &F) -> usize
where
    F: Defined,
{
    size_of::<F>()
}

/// Basically says "this type's bytes in the archive are exactly its bytes in memory".
/// Note that types must be `Copy` or else boom.
///
/// # Safety
/// Structs are `repr(C)` or `repr(transparent)` and enums are `repr(u8)`.
macro_rules! portable {
    (@check $t:ident) => {
        const _: fn($t) -> u8 = |fieldless| fieldless as u8;
        const _: () =
            assert!(size_of::<$t>() == 1, concat!("`", stringify!($t), "` not `repr(u8)`"));
    };

    (@check $t:ident { $($field:tt),+ }) => {
        const _: () = {
            let mut end = 0;
            $(
                assert!(
                    core::mem::offset_of!($t, $field) == end,
                    concat!(
                        "`",
                        stringify!($t),
                        "`: padding before `",
                        stringify!($field),
                        "`, or a field is unlisted or out of order"
                    )
                );
                end += $crate::archive::field_size(|t: &$t| &t.$field);
            )+
            assert!(
                end == size_of::<$t>(),
                concat!("`", stringify!($t), "`: padding at the end, or a field is unlisted")
            );
        };
    };

    (unsafe { $($t:ident $({ $($field:tt),+ })?),+ $(,)? }) => {$(
        $crate::archive::portable!(@check $t $({ $($field),+ })?);

        // SAFETY: checked above. and the caller pinky-promises the repr.
        unsafe impl $crate::archive::Defined for $t {}
        // SAFETY: same as above
        unsafe impl rkyv::Portable for $t {}
        // SAFETY: same as above
        unsafe impl rkyv::traits::NoUndef for $t {}

        impl rkyv::Archive for $t {
            type Archived = Self;
            type Resolver = ();

            fn resolve(&self, (): (), out: rkyv::Place<Self>) {
                out.write(*self);
            }
        }

        impl<S: rkyv::rancor::Fallible + ?Sized> rkyv::Serialize<S> for $t {
            fn serialize(&self, _: &mut S) -> Result<(), S::Error> {
                Ok(())
            }
        }

        impl<D: rkyv::rancor::Fallible + ?Sized> rkyv::Deserialize<$t, D> for $t {
            fn deserialize(&self, _: &mut D) -> Result<Self, D::Error> {
                Ok(*self)
            }
        }
    )+};
}

const _: () = assert!(cfg!(target_endian = "little"), "the archive is host-endian");
const _: () = assert!(size_of::<usize>() >= 4, "arena rows need a 32-bit usize");

// rkyv has features that let you change the endianness or relative-pointer width and theoretically if some other crate came
// along there's nothing to stop it from doing just that without this project being aware (I have no idea how that would happen given how this
// project is setup though).
// Anyway all these fancy looking lines do is ensure endianness and relative-pointer width are what this project expects them to be.
const _: fn(rkyv::Archived<u32>) -> rkyv::rend::u32_le = |n| n;
const _: () = assert!(size_of::<rkyv::vec::ArchivedVec<u8>>() == 8, "rkyv pointers aren't 32-bit");

/// For 64-bit builds aka not wasm why else would you be on 32 bits
#[cfg(target_pointer_width = "64")]
#[inline(always)]
#[expect(clippy::arithmetic_side_effects, reason = "u32 + u32 <= 64-bit usize")]
pub(crate) const fn row_index(base: u32, step: u32) -> usize {
    base as usize + step as usize
}

/// For 32-bit aka wasm.
#[cfg(not(target_pointer_width = "64"))]
#[inline(always)]
pub(crate) const fn row_index(base: u32, step: u32) -> usize {
    base.saturating_add(step) as usize
}

pub(crate) use portable;

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::accessory::{AccessoryArena, AccessoryDb, StatArena};
    use crate::card::{Card, CardDb, CardId, CardMeta, LeaderSkill, LeaderTargets};
    use crate::scalar::{Attribute, CharacterId, Roster, Stats};
    use crate::sis::SisDb;
    use crate::skill::{SkillArena, Targets};
    use crate::song::{ChartArena, SongDb};

    fn built() -> CardDb {
        CardDb {
            cards: vec![Card {
                stats: [Stats([1, 2, 3]), Stats([4, 5, 6])],
                skill: None,
                leader: crate::card::LeaderId(0),
                character: CharacterId(0),
                attribute: Attribute::Smile,
            }],
            meta: vec![CardMeta {
                card_id: CardId(66),
                rarity: crate::scalar::Rarity::UR,
                sis_base: [4, 4],
                sis_max: [4, 8],
                hp: [5, 6],
                display_name: "Initial Honoka".into(),
                is_promo: false,
                is_preidolized_non_promo: false,
            }],
            skills: SkillArena::default(),
            skill_targets: Targets::default(),
            leaders: vec![LeaderSkill {
                attribute: Attribute::Smile,
                secondary: None,
                value: 0,
                extra: None,
            }],
            leader_targets: LeaderTargets::default(),
            roster: Roster::build(["Kousaka Honoka"]),
        }
    }

    fn accessories() -> AccessoryDb {
        AccessoryDb {
            accessories: vec![],
            meta: vec![],
            skills: AccessoryArena::default(),
            stats: StatArena::default(),
            targets: Targets::default(),
        }
    }

    fn sis() -> SisDb {
        SisDb { sis: vec![], meta: vec![], targets: Targets::default() }
    }

    fn songs() -> SongDb {
        SongDb {
            songs: vec![],
            charts: ChartArena::default(),
            groups: Targets::default(),
        }
    }

    /// Magic is what keeps the different kinds off each other's files
    /// pid is what keeps the two concurrent `cargo test` runs off them.
    fn path<T>(name: &str) -> PathBuf
    where
        T: Kind,
    {
        let kind = str::from_utf8(&T::MAGIC).expect("magics are ASCII");
        let pid = std::process::id();
        std::env::temp_dir().join(format!("llsif-{name}-{kind}-{pid}.rkyv"))
    }

    /// Writes a good archive of one kind, corrupts it, and expects `open` and
    /// `from_bytes` to refuse.
    fn refuses<T>(name: &str, value: &T, edit: impl FnOnce(&mut Vec<u8>))
    where
        T: Kind
            + Archive
            + for<'a> Serialize<HighSerializer<AlignedVec, ArenaHandle<'a>, rancor::Error>>,
    {
        let path = path::<T>(name);
        write(&path, value).expect("write");
        let mut bytes = std::fs::read(&path).expect("read back");
        edit(&mut bytes);
        std::fs::write(&path, &bytes).expect("rewrite");

        let kind = str::from_utf8(&T::MAGIC).expect("magics are ASCII");
        // SAFETY: Test owns path.
        match unsafe { Mapped::<T>::open(&path) } {
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::InvalidData, "{kind} {name}"),
            Ok(_) => panic!("`open` accepted a {name} {kind} archive"),
        }
        // SAFETY: would be rejected before something attempts to read it.
        match unsafe { Mapped::<T, AlignedVec>::from_bytes(&bytes) } {
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::InvalidData, "{kind} {name}"),
            Ok(_) => panic!("`from_bytes` accepted a {name} {kind} archive"),
        }
        std::fs::remove_file(&path).expect("cleanup");
    }

    fn rejected(name: &str, edit: impl Fn(&mut Vec<u8>)) {
        refuses(name, &built(), &edit);
        refuses(name, &accessories(), &edit);
        refuses(name, &sis(), &edit);
        refuses(name, &songs(), &edit);
    }

    #[test]
    fn check_the_card_db_survives_the_archive() {
        let db = built();
        let path = path::<CardDb>("round-trip");
        write(&path, &db).expect("write");

        // SAFETY: `write` just produced this file and nothing else touches it.
        let mapped: Mapped<CardDb> = unsafe { Mapped::open(&path) }.expect("open");
        let body = mapped.map.as_ptr() as usize + HEADER;
        assert_eq!(body % 16, 0, "the header misaligned the body");
        // `CardDb` has no `Debug`, so this cannot be `assert_eq!`.
        assert!(mapped.root() == &db, "the archive is not the database it was built from");

        drop(mapped);
        std::fs::remove_file(&path).expect("cleanup");
    }

    #[test]
    fn check_overwrite_doesnt_modify_open_archive() {
        let old = built();
        let mut new = built();
        new.cards[0].stats[0] = Stats([7, 8, 9]);
        let path = path::<CardDb>("rewrite");
        write(&path, &old).expect("write");

        // SAFETY: `write` made the file, rewrite replaces it.
        let before: Mapped<CardDb> = unsafe { Mapped::open(&path) }.expect("open");
        write(&path, &new).expect("rewrite");
        // SAFETY: `write` made the file, nothing changes it.
        let after: Mapped<CardDb> = unsafe { Mapped::open(&path) }.expect("reopen");
        assert!(before.root() == &old, "rewrote open archive");
        assert!(after.root() == &new, "where did the rewrite go");

        drop((before, after));
        std::fs::remove_file(&path).expect("cleanup");
    }

    // For the wasm version
    #[test]
    fn check_card_db_as_bytes() {
        let db = built();
        let path = path::<CardDb>("from-bytes");
        write(&path, &db).expect("write");
        // Since `Vec<u8>` could potentially start anywhere one pad byte might not be enough to make it odd.
        let mut bytes: AlignedVec = AlignedVec::new();
        bytes.push(0);
        bytes.extend_from_slice(&std::fs::read(&path).expect("read back"));
        std::fs::remove_file(&path).expect("cleanup");

        let odd = bytes.get(1..).expect("one pad byte");
        assert_eq!(odd.as_ptr() as usize % 2, 1, "misalignment");
        // SAFETY: `write` just produced these bytes.
        let held: Mapped<CardDb, AlignedVec> = unsafe { Mapped::from_bytes(odd) }.expect("bytes");
        let body = held.map.as_ptr() as usize + HEADER;
        assert_eq!(body % 16, 0, "misalignment");
        assert!(held.root() == &db, "bytes don't match db");
    }

    #[test]
    fn check_reject_bad_version() {
        rejected("wrong-version", |b| b[8] ^= 1); 
    }

    #[test]
    fn check_reject_bad_magic() {
        rejected("foreign-kind", |b| b[0] ^= 1);
    }

    #[test]
    fn check_reject_file_shorter_than_header() {
        rejected("stub", |b| b.truncate(8));
    }

    #[test]
    fn check_reject_headerless_body() {
        rejected("no-body", |b| b.truncate(HEADER));
    }

    #[test]
    fn check_magic_isnt_shared() {
        let mut magics = [CardDb::MAGIC, AccessoryDb::MAGIC, SisDb::MAGIC, SongDb::MAGIC];
        magics.sort_unstable();
        assert!(magics.windows(2).all(|w| w[0] != w[1]), "two kinds one magic");
    }

    #[test]
    fn check_one_kind_doesnt_open_as_another() {
        let path = path::<SisDb>("cross-kind");
        write(&path, &sis()).expect("write");

        // SAFETY: Test owns path.
        match unsafe { Mapped::<AccessoryDb>::open(&path) } {
            Err(e) => assert_eq!(e.kind(), io::ErrorKind::InvalidData),
            Ok(_) => panic!("`open` stupidly accepted a SIS archive as an accessory archive"),
        }
        std::fs::remove_file(&path).expect("cleanup");
    }
}
