//! `cargo t4 new`: a small finished game in a new folder, to change into your
//! own. The folder also learns where this kit is, so that `cargo t4` works in it.

use super::Verb;
use super::doctor::kit_folder;
use super::shelf::json::Value;
use super::shelf::paths::Project;
use super::shelf::report::{Exit, Report};
use std::path::{Path, PathBuf};

pub const VERB: Verb = Verb {
    name: "new",
    about: "Start a small finished game to change",
    run: Some(run),
};

const USE: &str = "write: cargo t4 new FOLDER, such as cargo t4 new ../my-game";
const STARTER: &str = "starters/crumpet";
/// Tells cargo where the kit is.
const LINK: &str = ".cargo/config.toml";
const LINK_HEAD: &str = "# Written by cargo t4, so that it works in this folder.";
/// What a starter has on the disk that is not part of it.
const SKIP: [&str; 2] = ["build", ".cargo"];

fn stop(exit: Exit, problem: impl Into<String>) -> Report {
    Report::stopped("new", exit, problem)
}

fn run(args: &[String]) -> Report {
    match args {
        [folder] if !folder.starts_with('-') && !folder.is_empty() => {
            try_new(Path::new(folder)).unwrap_or_else(|(exit, problem)| stop(exit, problem))
        }
        _ => stop(Exit::Usage, USE),
    }
}

fn try_new(folder: &Path) -> Result<Report, (Exit, String)> {
    let broke = |problem: String| (Exit::Broke, problem);
    let shown = folder.display();
    match std::fs::read_dir(folder).map(|mut entries| entries.next().is_none()) {
        Ok(true) => {}
        Ok(false) => {
            return Err(broke(format!(
                "{shown} is not empty, and nothing in it was changed. Name a folder that is not there yet"
            )));
        }
        Err(_) if folder.exists() => return Err(broke(format!("{shown} is not a folder"))),
        Err(_) => {}
    }
    let fault = |problem: String| (Exit::Fault, problem);
    let starter = Project::open(&kit_folder().join(STARTER)).map_err(fault)?;
    let mut names = Vec::new();
    walk(starter.root(), Path::new(""), &mut names)
        .map_err(|e| fault(format!("cannot read {STARTER}: {e}")))?;
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for name in names {
        let bytes = starter.read(&name).map_err(fault)?;
        files.push((name, bytes));
    }
    let link = link_text(&kit_folder()).map_err(fault)?;
    files.push((LINK.into(), link.into_bytes()));
    std::fs::create_dir_all(folder).map_err(|e| broke(format!("cannot make {shown}: {e}")))?;
    let project = Project::open(folder).map_err(broke)?;
    let whole: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    project.write_all(&whole).map_err(broke)?;

    let mut report = Report::new("new");
    report.text = vec![
        format!("{shown} holds Crumpet, a small finished game that is now yours."),
        "  Next      go there, build it and play the first route:".into(),
        format!(
            "                cd {}",
            super::shelf::lines::quoted(&shown.to_string())
        ),
        "                cargo t4 build".into(),
        "                cargo t4 run tests/first-toast.route".into(),
        "  Change    src/rules.inc holds its numbers, and art its pictures.".into(),
        "  Play      open build/crumpet.gb in any Game Boy emulator.".into(),
    ];
    let names = files.into_iter().map(|(name, _)| Value::from(name));
    report
        .facts
        .push(("files".into(), Value::List(names.collect())));
    Ok(report)
}

/// The files below `folder`, by their names from there, in order.
fn walk(root: &Path, folder: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(root.join(folder))?.collect::<Result<_, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let kind = entry.file_type()?;
        if kind.is_dir() && !SKIP.contains(&name.as_str()) {
            walk(root, &folder.join(name), out)?;
        } else if kind.is_file() {
            let parts = folder.iter().map(|part| part.to_string_lossy());
            let parts: Vec<String> = parts.map(Into::into).chain([name]).collect();
            out.push(parts.join("/"));
        }
    }
    Ok(())
}

/// What cargo reads to know the word `t4`.
fn link_text(kit: &Path) -> Result<String, String> {
    let kit: PathBuf = kit
        .canonicalize()
        .map_err(|e| format!("cannot find this kit: {e}"))?;
    let manifest = kit.join("Cargo.toml");
    let manifest = manifest
        .to_str()
        .ok_or("the path of this kit is not plain text, so cargo cannot be told about it")?;
    // The long form of a path on Windows is not one that cargo takes.
    let manifest = manifest.strip_prefix(r"\\?\").unwrap_or(manifest);
    // A string in JSON is one in TOML too.
    let quoted = Value::from(manifest).to_string();
    Ok(format!(
        "{LINK_HEAD}\n# If the kit moves, or on another computer, write in the kit:\n#   cargo t4 doctor --link THIS_FOLDER\n[alias]\nt4 = [\"run\", \"--manifest-path\", {quoted}, \"--locked\", \"--release\", \"--quiet\", \"--bin\", \"t4\", \"--\"]\n"
    ))
}

/// Tell a game that is there already where this kit is.
pub fn link(folder: &Path) -> Report {
    let mut report = Report::new("doctor");
    if let Err(problem) = try_link(folder) {
        report.stop(Exit::Broke, problem);
        return report;
    }
    report.text.push(format!(
        "cargo t4 works in {} now. {LINK} there says where this kit is.",
        folder.display()
    ));
    report
}

fn try_link(folder: &Path) -> Result<(), String> {
    let project = Project::open(folder)?;
    if !project.path(super::run::game::FILE)?.is_file() {
        return Err(format!(
            "{} has no game.t4, so it is not a game",
            folder.display()
        ));
    }
    let text = link_text(&kit_folder())?;
    let there = project.path(LINK)?.exists();
    if there && !project.read_text(LINK)?.starts_with(LINK_HEAD) {
        let line = text.lines().last().unwrap_or_default();
        return Err(format!(
            "{LINK} holds other things, and was not changed. Write under [alias] in it:\n  {line}"
        ));
    }
    project.write(LINK, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::t4::shelf::paths::Scratch;

    fn new(folder: &Path) -> Report {
        run(&[folder.display().to_string()])
    }

    #[test]
    fn a_new_game_is_the_starter_and_a_link_to_the_kit() {
        let scratch = Scratch::new().unwrap();
        let folder = scratch.path().join("my games/first");
        let report = new(&folder);
        assert_eq!(report.exit(), Exit::Passed, "{}", report.to_text());
        let mut names = Vec::new();
        walk(&folder, Path::new(""), &mut names).unwrap();
        for name in &names {
            let own = std::fs::read(folder.join(name)).unwrap();
            let kit = std::fs::read(kit_folder().join(STARTER).join(name)).unwrap();
            assert!(own == kit, "{name}");
        }
        for name in ["game.t4", "src/main.asm", "art/meadow.png", ".gitignore"] {
            assert!(names.iter().any(|own| own == name), "{name}");
        }
        let link = std::fs::read_to_string(folder.join(LINK)).unwrap();
        assert!(link.contains("--manifest-path") && link.starts_with(LINK_HEAD));
        // Again in the same place would replace what is there.
        std::fs::write(folder.join("game.t4"), "mine").unwrap();
        assert_eq!(new(&folder).exit(), Exit::Broke);
        assert_eq!(std::fs::read(folder.join("game.t4")).unwrap(), b"mine");
        // A kit that moved.
        std::fs::write(folder.join(LINK), format!("{LINK_HEAD}\nold")).unwrap();
        assert_eq!(super::link(&folder).exit(), Exit::Passed);
        assert_eq!(std::fs::read_to_string(folder.join(LINK)).unwrap(), link);
        std::fs::write(folder.join(LINK), "[net]\n").unwrap();
        assert_eq!(super::link(&folder).exit(), Exit::Broke);
        assert_eq!(std::fs::read(folder.join(LINK)).unwrap(), b"[net]\n");
    }

    #[test]
    fn refuses_what_is_not_a_place_for_a_game() {
        let scratch = Scratch::new().unwrap();
        let file = scratch.path().join("file");
        std::fs::write(&file, "x").unwrap();
        assert_eq!(new(&file).exit(), Exit::Broke);
        assert_eq!(new(&file.join("below")).exit(), Exit::Broke);
        assert_eq!(super::link(scratch.path()).exit(), Exit::Broke);
        assert_eq!(run(&[]).exit(), Exit::Usage);
        assert_eq!(run(&["--help".into()]).exit(), Exit::Usage);
        // An empty folder is fine.
        let empty = scratch.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        assert_eq!(new(&empty).exit(), Exit::Passed);
    }
}
