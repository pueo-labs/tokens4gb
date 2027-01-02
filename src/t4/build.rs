//! `cargo t4 build`: pictures and sources to one checked cartridge image, with
//! the assembler RGBDS. The image is written whole or not at all.

pub mod problems;
pub mod record;
pub mod rom;
#[cfg(test)]
mod tests;
pub mod tool;

use super::Verb;
use super::art;
use super::run::game::{self, FILE, Game, Place, Stop, advice};
use super::run::names;
use super::shelf::json::{Value, object};
use super::shelf::paths::Scratch;
use super::shelf::report::{Evidence, Exit, Finding, Level, Report};
use std::collections::BTreeMap;
use tool::{Failure, Said};

pub const VERB: Verb = Verb {
    name: "build",
    about: "Make the cartridge image from your pictures and sources",
    run: Some(run),
};

const USE: &str = "write: cargo t4 build [--cartridge] [--project FOLDER]";
/// How to get the assembler.
pub const INSTALL: &str = "Install RGBDS: on Arch with pacman -S rgbds, on a Mac with brew install rgbds, on others from https://rgbds.gbdev.io/install";
const HEADER: std::ops::Range<usize> = 0x104..0x150;
/// Lines a source may print with PRINTLN before we cut it short.
const PRINTED: usize = 40;

fn run(args: &[String]) -> Report {
    try_run(args.to_vec()).unwrap_or_else(|report| *report)
}

fn stop(exit: Exit, problem: impl Into<String>) -> Stop {
    game::stopped("build", exit, problem)
}

fn try_run(mut args: Vec<String>) -> Result<Report, Stop> {
    let place = game::place(&mut args).map_err(|problem| stop(Exit::Usage, problem))?;
    let cartridge = game::flag(&mut args, "--cartridge");
    if !args.is_empty() {
        return Err(stop(Exit::Usage, USE));
    }
    let game = Game::open("build", &place.project)?;
    let mut report = Report::new("build");
    let build = Build {
        main: main_file(&place, &game)?,
        place: &place,
        game: &game,
        scratch: Scratch::new().map_err(|problem| stop(Exit::Broke, problem))?,
    };
    if !art::convert_all(&place, &game, &mut report) {
        report
            .text
            .push("No image was made, because of the pictures.".into());
        return Ok(report);
    }
    // The pictures are fine, so only what is wrong with them is worth a line.
    report.text.clear();
    if let Some(made) = build.assemble(&mut report)? {
        build.keep(&mut report, made, cartridge)?;
    } else {
        let image = &game.image;
        let old = place.project.path(image).is_ok_and(|path| path.exists());
        report.text.push(match old {
            true => format!("No image was made. {image} is still the old one."),
            false => "No image was made.".into(),
        });
    }
    Ok(report)
}

/// The source that includes all others.
fn main_file(place: &Place, game: &Game) -> Result<String, Stop> {
    let there = |name: &str| place.project.path(name).is_ok_and(|path| path.is_file());
    let Some(main) = &game.main else {
        let found = ["main.asm", "src/main.asm"]
            .into_iter()
            .find(|name| there(name));
        return Err(stop(
            Exit::Usage,
            format!(
                "{FILE} does not say which source to build. Write this line in it: main {}",
                found.unwrap_or("main.asm")
            ),
        ));
    };
    let problem = match place.project.path(main) {
        Err(problem) => problem,
        Ok(_) if main.starts_with('-') => format!("{main} cannot start with -"),
        Ok(path) if !path.is_file() => format!("there is no file {main}"),
        Ok(_) => return Ok(main.clone()),
    };
    Err(stop(Exit::Broke, format!("main in {FILE}: {problem}")))
}

struct Build<'a> {
    place: &'a Place,
    game: &'a Game,
    main: String,
    scratch: Scratch,
}

/// What came out of the assembler, before any of it is kept.
struct Made {
    image: Vec<u8>,
    labels: Vec<u8>,
    map: Vec<u8>,
    inputs: BTreeMap<String, Vec<u8>>,
}

/// A bank of memory, and how much of it is used.
#[derive(Debug, PartialEq, Eq)]
struct Room {
    name: String,
    used: usize,
    free: usize,
}

impl Build<'_> {
    fn temporary(&self, name: &str) -> String {
        self.scratch.path().join(name).display().to_string()
    }

    fn tool(&self, name: &str, args: &[&str]) -> Result<Said, Stop> {
        let folder = self.place.project.root();
        tool::run(name, args, folder, &self.scratch).map_err(|failure| match failure {
            Failure::Missing(name) => stop(
                Exit::Missing,
                format!("{name} is not installed, so nothing was built. {INSTALL}"),
            ),
            Failure::Stuck(problem) => stop(Exit::Broke, problem),
            Failure::Broken(problem) => stop(Exit::Missing, problem),
        })
    }

    fn output(&self, name: &str) -> Result<Vec<u8>, Stop> {
        std::fs::read(self.scratch.path().join(name)).map_err(|e| {
            let text = format!("RGBDS said that all is well, and there is no {name}: {e}");
            stop(Exit::Missing, text)
        })
    }

    /// Nothing, with findings, if the sources have a mistake.
    fn assemble(&self, report: &mut Report) -> Result<Option<Made>, Stop> {
        let names = ["game.o", "deps", "game.gb", "game.sym", "game.map"];
        let [object, deps, image, labels, map] = names.map(|name| self.temporary(name));
        let folder = match self.main.rsplit_once('/') {
            Some((folder, _)) => folder,
            None => ".",
        };
        let said = self.tool(
            "rgbasm",
            &[
                "-Wall", "-I", folder, "-M", &deps, "-MT", "game", "-o", &object, &self.main,
            ],
        )?;
        let printed = said.out.lines().count();
        report
            .text
            .extend(said.out.lines().take(PRINTED).map(Into::into));
        if printed > PRINTED {
            let more = printed - PRINTED;
            report
                .text
                .push(format!("and {more} more lines that your source prints"));
        }
        let deps = std::fs::read(&deps).unwrap_or_default();
        let (inputs, outside) = self.inputs(&String::from_utf8_lossy(&deps));
        let known: Vec<String> = inputs
            .values()
            .flat_map(|bytes| {
                let text = String::from_utf8_lossy(bytes);
                problems::words(&text).collect::<Vec<_>>()
            })
            .collect();
        self.problems(report, &said, &known, "rgbasm");
        report.findings.extend(outside);
        if report.exit() != Exit::Passed {
            return Ok(None);
        }
        let said = self.tool(
            "rgblink",
            &[
                "-d", "-p", "0xFF", "-n", &labels, "-m", &map, "-o", &image, &object,
            ],
        )?;
        self.problems(report, &said, &known, "rgblink");
        if report.exit() != Exit::Passed {
            return Ok(None);
        }
        let (mut image_bytes, map) = (self.output("game.gb")?, self.output("game.map")?);
        let rooms = rooms(&String::from_utf8_lossy(&map));
        report
            .findings
            .extend(self.too_much(image_bytes.len(), &rooms));
        if report.exit() != Exit::Passed {
            return Ok(None);
        }
        image_bytes.resize(self.game.board.rom, 0xff);
        // The linker fills what nobody uses with $FF, and a header starts empty.
        let header = &mut image_bytes[HEADER];
        if header.iter().any(|byte| ![0, 0xff].contains(byte)) {
            report.findings.push(Finding {
                rule: "gb.header".into(),
                title: "Your program is in the place of the cartridge header".into(),
                file: Some(self.main.clone()),
                area: Some("$0104 to $014F".into()),
                why: Some("The name, the size and the sums of the cartridge go there, over your bytes.".into()),
                fixes: vec![advice(
                    "Begin the program like this: SECTION \"start\", ROM0[$0100], then nop, then jp Start, then ds $0150 - @, 0",
                )],
                ..Finding::default()
            });
            return Ok(None);
        }
        header.fill(0);
        std::fs::write(&image, &image_bytes)
            .map_err(|e| stop(Exit::Broke, format!("cannot write {image}: {e}")))?;
        let board = &self.game.board;
        let code = match (board.mbc5, board.save) {
            (false, _) => "0x00",
            (true, 0) => "0x19",
            (true, _) => "0x1b",
        };
        let save = match board.save {
            0 => "0",
            0x2000 => "2",
            0x8000 => "3",
            _ => "4",
        };
        let title = title(self.game, &self.place.project);
        let said = self.tool(
            "rgbfix",
            &[
                "-j", "-p", "0xFF", "-f", "hg", "-l", "0x33", "-k", "00", "-m", code, "-r", save,
                "-t", &title, &image,
            ],
        )?;
        self.problems(report, &said, &[], "rgbfix");
        if report.exit() != Exit::Passed {
            return Ok(None);
        }
        let image = self.output("game.gb")?;
        rom::inspect(&image)
            .map_err(|problem| stop(Exit::Fault, format!("the image is wrong: {problem}")))?;
        report.text.extend(describe(&title, board, &rooms));
        report.facts.push(rooms_fact(&rooms));
        Ok(Some(Made {
            image,
            labels: self.output("game.sym")?,
            map,
            inputs,
        }))
    }

    fn problems(&self, report: &mut Report, said: &Said, known: &[String], who: &str) {
        report
            .findings
            .extend(problems::read(&said.problems, known));
        let silent = report.findings.iter().all(|f| f.level != Level::Error);
        if !said.good && silent {
            let words: Vec<&str> = said.problems.lines().take(4).collect();
            let text = format!("{who} failed: {}", words.join(" "));
            report.stop(Exit::Broke, text.trim_end());
        }
    }

    /// Every file that went into the game, and a finding for each from outside
    /// the project: on another computer it would not be there.
    fn inputs(&self, deps: &str) -> (BTreeMap<String, Vec<u8>>, Vec<Finding>) {
        let mut inputs = BTreeMap::new();
        let mut outside = Vec::new();
        for name in deps.lines().filter_map(|line| line.strip_prefix("game: ")) {
            let name = name.strip_prefix("./").unwrap_or(name);
            match self.place.project.read(name) {
                Ok(bytes) => {
                    inputs.insert(name.to_string(), bytes);
                }
                // One that is not there has been reported already.
                Err(_) if !self.place.project.root().join(name).exists() => {}
                Err(problem) => outside.push(Finding {
                    rule: "t4.outside".into(),
                    title: "The game needs a file that does not belong to this project".into(),
                    file: Some(name.into()),
                    found: Some(problem),
                    fixes: vec![advice(
                        "Copy it into the project, and include it by its name from there.",
                    )],
                    ..Finding::default()
                }),
            }
        }
        // What the pictures were made from counts as well.
        for art in &self.game.art {
            if let Ok(bytes) = self.place.project.read(&art.file) {
                inputs.insert(art.file.clone(), bytes);
            }
        }
        (inputs, outside)
    }

    /// More than the board in `game.t4` holds.
    fn too_much(&self, size: usize, rooms: &[Room]) -> Vec<Finding> {
        let board = &self.game.board;
        let used = |name: &str| rooms.iter().find(|room| room.name == name);
        let wrong = |title: &str, found: String, limit: String, line: &str| Finding {
            rule: "gb.board".into(),
            title: title.into(),
            file: Some(FILE.into()),
            found: Some(found),
            limit: Some(limit),
            evidence: Some(Evidence::Calculated),
            fixes: vec![advice(format!("Write in {FILE}: {line}"))],
            ..Finding::default()
        };
        let mut out = Vec::new();
        if size > board.rom {
            let next = size.next_power_of_two() / 1024;
            let save = match board.save {
                0 => String::new(),
                save => format!(" save {}K", save / 1024),
            };
            let next = match next {
                0..1024 => format!("{next}K"),
                _ => format!("{}M", next / 1024),
            };
            out.push(wrong(
                "The game is larger than its cartridge",
                format!("{}K", size / 1024),
                format!("{}K", board.rom / 1024),
                &format!("board mbc5 rom {next}{save}"),
            ));
        }
        let save = used("SRAM").map_or(0, |room| room.used);
        if save > board.save {
            let need = [8, 32, 128].into_iter().find(|need| save <= need * 1024);
            out.push(wrong(
                "The game saves more than its cartridge keeps",
                format!("{save} bytes in SRAM sections"),
                format!("{} bytes", board.save),
                &format!("board mbc5 rom 32K save {}K", need.unwrap_or(128)),
            ));
        }
        out
    }

    fn keep(&self, report: &mut Report, made: Made, cartridge: bool) -> Result<(), Stop> {
        let game = self.game;
        let image = &game.image;
        let base = image.strip_suffix(".gb").unwrap_or(image);
        let labels = game
            .labels
            .clone()
            .unwrap_or_else(|| names::labels_of(image));
        let map = format!("{base}.map");
        let record = record::write(game, &made.image, &made.inputs);
        let whole = format!("{base}-cartridge.gb");
        let mut files: Vec<(&str, &[u8])> = vec![
            (image, &made.image),
            (&labels, &made.labels),
            (&map, &made.map),
            (record::RECORD, record.as_bytes()),
        ];
        let with_logo = match cartridge {
            true => self.with_logo()?,
            false => Vec::new(),
        };
        if cartridge {
            files.push((&whole, &with_logo));
        }
        let project = &self.place.project;
        for (name, _) in &files {
            if made.inputs.contains_key(*name) {
                return Err(stop(
                    Exit::Broke,
                    format!("{name} is one of your sources, and building would replace it"),
                ));
            }
        }
        project
            .write_all(&files)
            .map_err(|problem| stop(Exit::Broke, problem))?;
        if !cartridge {
            // An old one would not be this game any more.
            let old = project.path(&whole).ok().filter(|path| path.is_file());
            if let Some(path) = old {
                let _ = std::fs::remove_file(path);
            }
        }
        report.text.insert(0, format!("{image} is ready"));
        if cartridge {
            report.text.push(format!(
                "  {:<9} {whole}, with the logo that a real Game Boy looks for. It was filled in by your own rgbfix. Keep it to yourself: the logo is not ours to give away.",
                "Cartridge"
            ));
        } else {
            report.not_checked.push(
                "the logo that a real Game Boy looks for. It is empty here, and emulators do not mind. For a real cartridge: cargo t4 build --cartridge".into(),
            );
        }
        report.text.push(format!(
            "  {:<9} cargo t4 run{1}, and cargo t4 test{1}",
            "Next", self.place.suffix
        ));
        report.facts.push(("image".into(), image.clone().into()));
        report.facts.push((
            "inputs".into(),
            made.inputs.into_keys().collect::<Vec<_>>().into(),
        ));
        Ok(())
    }

    fn with_logo(&self) -> Result<Vec<u8>, Stop> {
        let said = self.tool("rgbfix", &["-f", "lhg", &self.temporary("game.gb")])?;
        let image = self.output("game.gb")?;
        let good = rom::inspect(&image).is_ok_and(|header| header.has_logo);
        if said.good && good {
            return Ok(image);
        }
        let text = format!(
            "rgbfix could not fill in the logo. {}",
            said.problems.trim()
        );
        Err(stop(Exit::Missing, text))
    }
}

/// The name on the cartridge: capital letters, 15 at most.
fn title(game: &Game, project: &super::shelf::paths::Project) -> String {
    let folder = project
        .root()
        .file_name()
        .map(|name| name.to_string_lossy());
    let name = match &game.name {
        Some(name) => name.clone(),
        None => folder.map_or("GAME".into(), |name| name.into_owned()),
    };
    let simple = |c: char| c.is_ascii_alphanumeric() || c == ' ';
    let title: String = name
        .to_uppercase()
        .chars()
        .filter(|&c| simple(c))
        .take(15)
        .collect();
    match title.trim() {
        "" => "GAME".into(),
        title => title.into(),
    }
}

/// The summary at the top of an rgblink map.
fn rooms(map: &str) -> Vec<Room> {
    let lines = map.lines().skip_while(|line| *line != "SUMMARY:").skip(1);
    lines
        .take_while(|line| line.starts_with(['\t', ' ']))
        .filter_map(|line| {
            let (name, rest) = line.trim().split_once(": ")?;
            let words: Vec<&str> = rest.split_whitespace().collect();
            let at = |i: usize| words.get(i)?.parse().ok();
            Some(Room {
                name: name.into(),
                used: at(0)?,
                free: at(4)?,
            })
        })
        .collect()
}

fn describe(title: &str, board: &game::Board, rooms: &[Room]) -> Vec<String> {
    let what = |name: &str| match name {
        "ROM0" => "the bank that is always there",
        "ROMX" => "the banks that can be switched",
        "SRAM" => "the save",
        "WRAM0" | "WRAMX" => "working memory",
        "HRAM" => "fast memory",
        "VRAM" => "video memory",
        _ => "other memory",
    };
    let mut out = vec![format!(
        "  {:<9} {title}, {}K{}",
        "Title",
        board.rom / 1024,
        match board.save {
            0 => ", without a save".into(),
            save => format!(", with {}K that the battery keeps", save / 1024),
        }
    )];
    out.extend(rooms.iter().map(|room| {
        format!(
            "  {:<9} {} bytes free of {}, in {}",
            room.name,
            room.free,
            room.free + room.used,
            what(&room.name)
        )
    }));
    out
}

fn rooms_fact(rooms: &[Room]) -> (String, Value) {
    let all = rooms.iter().map(|room| {
        object([
            ("name", room.name.clone().into()),
            ("used", room.used.into()),
            ("free", room.free.into()),
        ])
    });
    ("memory".into(), Value::List(all.collect()))
}
