//! What an image was built from. `build` writes down the contents of every
//! file that went into it, and `run` and `test` compare them with the files as
//! they are now. A test that passes an old build says nothing about the new one.

use super::super::run::game::{FILE, Game, advice};
use super::super::shelf::hash::sha256_hex;
use super::super::shelf::lines::Line;
use super::super::shelf::paths::Project;
use super::super::shelf::report::{Evidence, Finding, Level, Report};
use std::collections::BTreeMap;

pub const RECORD: &str = "build/t4-inputs.txt";
const HEAD: &str = "t4 inputs 1, written by cargo t4 build to see whether a file has changed";
/// Stands for the lines of `game.t4` that decide what is built.
const SETTINGS: &str = "settings";
const IMAGE: &str = "image";

/// Everything in `game.t4` that changes the image.
fn settings(game: &Game) -> String {
    let mut all = format!(
        "{:?}\n{:?} {} {}\n{:?}\n{:?}\n{}\n",
        game.name,
        game.board.mbc5,
        game.board.rom,
        game.board.save,
        game.main,
        game.area,
        game.image
    );
    for art in &game.art {
        let lines: Vec<&Line> = std::iter::once(&art.line)
            .chain(&art.line.children)
            .collect();
        for line in lines {
            all += &format!("{:?} {:?}\n", line.word(), line.values());
        }
    }
    sha256_hex(all.as_bytes())
}

/// The record for `image`, made from `inputs`.
pub fn write(game: &Game, image: &[u8], inputs: &BTreeMap<String, Vec<u8>>) -> String {
    let mut out = format!(
        "{HEAD}\n{} {IMAGE}\n{} {SETTINGS}\n",
        sha256_hex(image),
        settings(game)
    );
    for (name, bytes) in inputs {
        out += &format!("{} file {name}\n", sha256_hex(bytes));
    }
    out
}

/// Digests by name. Files are called `file NAME`.
fn read(text: &str) -> Option<BTreeMap<&str, &str>> {
    let mut lines = text.lines();
    (lines.next()? == HEAD).then_some(())?;
    let all = lines
        .map(|line| {
            let (digest, name) = line.split_once(' ')?;
            Some((name, digest))
        })
        .collect::<Option<BTreeMap<_, _>>>()?;
    (all.contains_key(IMAGE) && all.contains_key(SETTINGS)).then_some(all)
}

pub enum Verdict {
    Fresh,
    Old(Box<Finding>),
    NotChecked(String),
}

impl Verdict {
    pub fn tell(self, report: &mut Report) {
        match self {
            Verdict::Fresh => {}
            Verdict::Old(finding) => report.findings.push(*finding),
            Verdict::NotChecked(text) => report.not_checked.push(text),
        }
    }
}

/// Whether the image of `game` was built from the files as they are now.
pub fn look(project: &Project, game: &Game, suffix: &str, level: Level) -> Verdict {
    let image = &game.image;
    let old = |title: String, file: &str, found: String| {
        Verdict::Old(Box::new(Finding {
            rule: "t4.old-build".into(),
            level,
            title,
            file: Some(file.into()),
            found: Some(found),
            evidence: Some(Evidence::Measured("the files".into())),
            why: Some("What is played here is not what you see in your files.".into()),
            fixes: vec![advice(format!("Build it again: cargo t4 build{suffix}"))],
            ..Finding::default()
        }))
    };
    let Ok(bytes) = project.read(image) else {
        return Verdict::NotChecked(format!("whether {image} is a new build"));
    };
    let digest = sha256_hex(&bytes);
    let text = project.read_text(RECORD).unwrap_or_default();
    let record = read(&text).filter(|record| record[IMAGE] == digest);
    let Some(record) = record else {
        if game.main.is_some() {
            return old(
                format!("{image} does not come from cargo t4 build"),
                image,
                format!("{RECORD} does not know this image"),
            );
        }
        return Verdict::NotChecked(format!(
            "whether {image} was built from the files as they are now, because something else than cargo t4 build made it"
        ));
    };
    let mut changed = Vec::new();
    for (name, digest) in &record {
        let Some(name) = name.strip_prefix("file ") else {
            continue;
        };
        match project.read(name) {
            Ok(bytes) if sha256_hex(&bytes) == *digest => {}
            Ok(_) => changed.push((name, "changed since")),
            Err(_) => changed.push((name, "gone, or cannot be read")),
        }
    }
    if record[SETTINGS] != settings(game) {
        changed.push((FILE, "changed since"));
    }
    let Some((name, what)) = changed.first() else {
        return Verdict::Fresh;
    };
    let all = match changed.len() {
        1 => format!("{name} as it is"),
        n => format!("{name} and {} more as they are", n - 1),
    };
    old(
        format!("This game was not built from {all} now"),
        name,
        format!("it is {what}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::t4::shelf::paths::Scratch;

    fn verdict(project: &Project, game: &Game) -> String {
        match look(project, game, "", Level::Error) {
            Verdict::Fresh => "fresh".into(),
            Verdict::Old(finding) => finding.title,
            Verdict::NotChecked(text) => format!("not checked: {text}"),
        }
    }

    #[test]
    fn only_contents_count() {
        let folder = Scratch::new().unwrap();
        let project = Project::open(folder.path()).unwrap();
        let game = Game::parse("t4 game 1\nmain main.asm\n").unwrap();
        let files = [("main.asm", b"one"), ("a b.inc", b"two")];
        project.write("build/game.gb", b"image").unwrap();
        for (name, bytes) in files {
            project.write(name, bytes).unwrap();
        }
        assert!(verdict(&project, &game).contains("does not come from"));
        let inputs = files.map(|(name, bytes)| (name.to_string(), bytes.to_vec()));
        let record = write(&game, b"image", &inputs.into());
        project.write(RECORD, record.as_bytes()).unwrap();
        assert_eq!(verdict(&project, &game), "fresh");
        // The same bytes at another time are the same file.
        project.write("a b.inc", b"two").unwrap();
        assert_eq!(verdict(&project, &game), "fresh");
        project.write("a b.inc", b"tow").unwrap();
        assert!(verdict(&project, &game).contains("a b.inc"));
        std::fs::remove_file(folder.path().join("a b.inc")).unwrap();
        assert!(verdict(&project, &game).contains("a b.inc"));
        project.write("a b.inc", b"two").unwrap();
        // Routes do not go into the image, and the board does.
        let more =
            |line: &str| Game::parse(&format!("t4 game 1\nmain main.asm\n{line}\n")).unwrap();
        assert_eq!(verdict(&project, &more("route tests/a.route")), "fresh");
        assert!(verdict(&project, &more("board mbc5 rom 64K")).contains(FILE));
        assert!(verdict(&project, &more("art a a.png as background")).contains(FILE));
        // Somebody else's image.
        project.write("build/game.gb", b"other").unwrap();
        assert!(verdict(&project, &game).contains("does not come from"));
        let own = Game::parse("t4 game 1\n").unwrap();
        assert!(verdict(&project, &own).starts_with("not checked"));
        for broken in [
            "",
            "PK\u{3}",
            "t4 inputs 2\n",
            HEAD,
            &format!("{HEAD}\nx\n"),
        ] {
            project.write(RECORD, broken.as_bytes()).unwrap();
            assert!(verdict(&project, &game).contains("does not come from"));
        }
    }
}
