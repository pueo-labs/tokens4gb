//! Checks that the shelf matches its list and stays fit for the other kits.

use super::shelf::paths::Project;
use super::shelf::sources;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).into()
}

const SHELF: &str = "src/t4/shelf";

fn shelf_files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root().join(SHELF))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn every_shelf_file_is_listed_and_unchanged() {
    let kit = Project::open(&root()).unwrap();
    let findings = sources::check(&kit).unwrap();
    assert!(findings.is_empty(), "{findings:#?}");
    let (rows, _) = sources::parse(&kit.read_text(sources::LIST).unwrap());
    for name in shelf_files() {
        let path = format!("{SHELF}/{name}");
        assert!(rows.iter().any(|row| row.path == path), "{path}");
    }
}

/// The other kits copy these files as they are.
#[test]
fn the_shelf_knows_no_machine_and_needs_no_crate() {
    let machines = [
        "nes",
        "snes",
        "famicom",
        "mmc1",
        "mmc5",
        "ca65",
        "6502",
        "65816",
        "amiga",
        "68000",
        "commodore",
        "c64",
        "gba",
        "gameboy",
        "rgbds",
        "sid",
        "paula",
        "nametable",
    ];
    for name in shelf_files() {
        let text = std::fs::read_to_string(root().join(SHELF).join(&name)).unwrap();
        for (number, line) in text.lines().enumerate() {
            let at = format!("{name}:{}: {line}", number + 1);
            if let Some(path) = line.trim_start().strip_prefix("use ") {
                let allowed = ["std::", "super::"].iter().any(|own| path.starts_with(own));
                assert!(allowed, "{at}");
            }
            assert!(!line.contains("crate::"), "{at}");
            let words = line.to_lowercase();
            let mut words = words.split(|c: char| !c.is_ascii_alphanumeric());
            // A finding is shown with a rule name, and those begin with a machine.
            let example = line.contains("Its meaning never changes");
            assert!(
                example || !words.any(|word| machines.contains(&word)),
                "{at}"
            );
        }
    }
}
