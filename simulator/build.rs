//! Once upon a time every time a file or layout change occured that would affect the .rkyv files, a version number would manually need to be bumped.
//! Now a hash is used instead.

use core::error::Error;
use core::hash::Hasher as _;
use std::fs;
use std::hash::DefaultHasher;
use std::path::{Path, PathBuf};

/// data files (so cards.json, etc), the code that reads each file, and its consumer.
const INPUTS: [&str; 3] = ["../data", "../preprocess/src", "src"];

/// TODO potentially get rid of this maybe by just refactoring the `data` folder so everything that needs to go into `rkyv` is in
/// the same folder and this exclusion list isn't needed.
const SKIP: [&str; 5] = [
    "../data/decks",
    "../data/user_data",
    "../preprocess/src/index.rs",
    "src/play",
    "src/play.rs",
];

fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if SKIP.iter().any(|skip| path == Path::new(skip)) {
            continue;
        }
        if path.is_dir() {
            collect(&path, files)?;
            continue;
        }
        if path.extension().is_some_and(|ext| ext == "json" || ext == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut files = Vec::new();
    for dir in INPUTS {
        println!("cargo::rerun-if-changed={dir}");
        collect(Path::new(dir), &mut files)?;
    }
    files.sort_unstable();

    let mut hasher = DefaultHasher::new();
    for file in &files {
        if file.extension().is_some_and(|ext| ext == "rs") {
            // In case it's just a comment change to the file that doesn't affect the data itself.
            // y rebuild when nothing change
            let text = fs::read_to_string(file)?;
            for line in text.lines().map(str::trim).filter(|line| !line.starts_with("//")) {
                hasher.write(line.as_bytes());
                hasher.write(b"\n");
            }
        } else {
            hasher.write(&fs::read(file)?);
        }
    }

    println!("cargo::rerun-if-changed=../Cargo.toml");
    let workspace = fs::read_to_string("../Cargo.toml")?;
    let rkyv = workspace.lines().find(|line| line.starts_with("rkyv ")).ok_or("rkyv not pinned")?;
    hasher.write(rkyv.as_bytes());

    #[expect(clippy::cast_possible_truncation, reason = "half a hash is still a hash :taps temple:")]
    let version = hasher.finish() as u32;
    println!("cargo::rustc-env=ARCHIVE_VERSION={version}");
    Ok(())
}
