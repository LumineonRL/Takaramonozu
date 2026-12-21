//! `cargo run -p preprocess` - converts the .json data into .rkyv

use std::path::{Path, PathBuf};

use preprocess::Failed;
use simulator::archive;

fn root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
}

#[expect(clippy::print_stdout, reason = "the output of a CLI")]
fn report(path: &Path, what: &str, n: usize) -> Result<(), Failed> {
    let bytes = std::fs::metadata(path)?.len();
    // TIL canonicalize was a thing.
    println!("{n} {what}, {bytes} bytes -> {}", path.canonicalize()?.display());
    Ok(())
}

fn main() -> Result<(), Failed> {
    let root = root();
    let data = root.join("data");
    let out = root.join("archive");
    std::fs::create_dir_all(&out)?;

    let cards = preprocess::cards(&data)?;
    let path = out.join("cards.rkyv");
    archive::write(&path, &cards)?;
    report(&path, "cards", cards.len())?;

    let index_path = out.join("cards-index.json");
    std::fs::write(&index_path, serde_json::to_vec(&preprocess::index::cards(&cards))?)?;
    report(&index_path, "cards indexed", cards.len())?;

    let accessories = preprocess::accessories(&data, &cards)?;
    let acc_path = out.join("accessories.rkyv");
    archive::write(&acc_path, &accessories)?;
    report(&acc_path, "accessories", accessories.len())?;

    let acc_index_path = out.join("accessories-index.json");
    let acc_index = preprocess::index::accessories(&accessories, &cards.roster);
    std::fs::write(&acc_index_path, serde_json::to_vec(&acc_index)?)?;
    report(&acc_index_path, "accessories indexed", accessories.len())?;

    let sis = preprocess::sis(&data, &cards.roster)?;
    let sis_path = out.join("sis.rkyv");
    archive::write(&sis_path, &sis)?;
    report(&sis_path, "SIS", sis.len())?;

    let sis_index_path = out.join("sis-index.json");
    std::fs::write(&sis_index_path, serde_json::to_vec(&preprocess::index::sis(&sis))?)?;
    report(&sis_index_path, "SIS indexed", sis.len())?;

    let songs = preprocess::songs(&data, &cards.roster)?;
    let song_path = out.join("songs.rkyv");
    archive::write(&song_path, &songs)?;
    report(&song_path, "charts", songs.len())
}
