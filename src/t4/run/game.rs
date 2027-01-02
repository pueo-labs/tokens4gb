//! `game.t4`: what a project is made of. This reads the lines that `run`,
//! `test` and `art` need, and leaves the lines of other verbs to them.
//!
//! ```text
//! t4 game 1
//! name "Crumpet"
//! machine gb
//! board mbc5 rom 32K save 8K
//!   keep best
//! main main.asm
//! art meadow art/meadow.png as background
//! value best wBest word
//! route tests/first.route
//! ```
//!
//! Every line may be left out. A folder without this file is a project too:
//! its image is `build/game.gb` and its routes are the files in `tests/`.

use super::super::shelf::lines::{self, Line, Problem};
use super::super::shelf::paths::Project;
use super::super::shelf::report::{Exit, Finding, Fix, Report};
use std::path::Path;

pub const FILE: &str = "game.t4";
const MACHINE: &str = "gb";
const IMAGE: &str = "build/game.gb";

/// Lines that belong to verbs with files of their own.
const OTHERS: [&str; 6] = ["text", "sound", "map", "save", "limit", "credit"];

#[derive(Clone, Debug)]
pub struct Game {
    pub name: Option<String>,
    pub board: Board,
    /// The one source file that includes all others.
    pub main: Option<String>,
    /// Where the background looks for its tiles.
    pub area: Area,
    pub image: String,
    pub labels: Option<String>,
    pub values: Vec<Value>,
    pub routes: Vec<String>,
    pub art: Vec<ArtLine>,
}

/// The cartridge: what switches its banks, and how much it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub mbc5: bool,
    /// In bytes.
    pub rom: usize,
    /// Memory with a battery, in bytes.
    pub save: usize,
    /// Values that have to be the same after the power was off.
    pub keep: Vec<(String, usize)>,
}

/// Which 256 tiles the background and the window can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    /// Tiles 0 to 127 are at $9000, and 128 to 255 at $8800, where sprites can
    /// see them too. This is what most games use.
    Signed,
    /// Tiles 0 to 255 are at $8000, the same ones that sprites use.
    Unsigned,
}

/// A name for a place in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub name: String,
    /// `$C012`, or a label of the program.
    pub at: String,
    pub bytes: u8,
    pub line: usize,
}

/// One `art` line. What the words after `as` mean is up to `art`.
#[derive(Clone, Debug)]
pub struct ArtLine {
    pub name: String,
    pub file: String,
    pub line: Line,
}

/// The project a command works on, and how to write it in the next command.
pub struct Place {
    pub project: Project,
    /// ` --project FOLDER`, or nothing when the project is the current folder.
    pub suffix: String,
}

/// Take `--project FOLDER` out of `args` and open that folder, or this one.
pub fn place(args: &mut Vec<String>) -> Result<Place, String> {
    let folder = option(args, "--project", "a folder")?;
    let project = Project::open(Path::new(folder.as_deref().unwrap_or(".")))?;
    let suffix = folder.map_or(String::new(), |folder| {
        format!(" --project {}", lines::quoted(&folder))
    });
    Ok(Place { project, suffix })
}

/// Take `name VALUE` out of `args`.
pub fn option(args: &mut Vec<String>, name: &str, what: &str) -> Result<Option<String>, String> {
    let Some(at) = args.iter().position(|word| word == name) else {
        return Ok(None);
    };
    if at + 1 >= args.len() || args[at + 1].starts_with("--") {
        return Err(format!("{name} needs {what} after it"));
    }
    args.remove(at);
    let value = args.remove(at);
    if args.iter().any(|word| word == name) {
        return Err(format!("{name} is there twice"));
    }
    Ok(Some(value))
}

/// Take the word `name` out of `args`.
pub fn flag(args: &mut Vec<String>, name: &str) -> bool {
    let before = args.len();
    args.retain(|word| word != name);
    args.len() != before
}

/// A broken line of a project file, as a finding.
pub fn broken_line(problem: Problem) -> Finding {
    Finding {
        rule: "t4.line".into(),
        title: problem.text,
        file: Some(problem.file),
        line: Some(problem.line),
        ..Finding::default()
    }
}

/// A report that holds one finding.
pub fn one_finding(command: &str, finding: Finding) -> Stop {
    let mut report = Report::new(command);
    report.findings.push(finding);
    Box::new(report)
}

/// The answer of a command that cannot go on.
pub type Stop = Box<Report>;

pub fn stopped(command: &str, exit: Exit, message: impl Into<String>) -> Stop {
    Box::new(Report::stopped(command, exit, message))
}

/// A fix that makes no promise about a number.
pub fn advice(text: impl Into<String>) -> Fix {
    Fix {
        text: text.into(),
        evidence: None,
    }
}

impl Game {
    /// Read the project, or explain in a report why that is not possible.
    pub fn open(command: &str, project: &Project) -> Result<Self, Stop> {
        let exists = project
            .path(FILE)
            .map_err(|problem| stopped(command, Exit::Broke, problem))?
            .exists();
        if !exists {
            return Ok(Self::empty());
        }
        let text = project
            .read_text(FILE)
            .map_err(|problem| stopped(command, Exit::Broke, problem))?;
        Self::parse(&text).map_err(|problem| one_finding(command, broken_line(problem)))
    }

    fn empty() -> Self {
        Self {
            name: None,
            board: Board {
                mbc5: false,
                rom: 0x8000,
                save: 0,
                keep: Vec::new(),
            },
            main: None,
            area: Area::Signed,
            image: IMAGE.into(),
            labels: None,
            values: Vec::new(),
            routes: Vec::new(),
            art: Vec::new(),
        }
    }

    pub fn parse(text: &str) -> Result<Self, Problem> {
        let document = lines::parse(FILE, text, "game", 1..=1)?;
        let mut game = Self::empty();
        for line in &document.lines {
            let first = || line.text(0, "a value").map(String::from);
            match line.word() {
                "art" => {
                    let art = art(line)?;
                    if game.art.iter().any(|a| a.name == art.name) {
                        return Err(line.error(format!("there are two arts called {}", art.name)));
                    }
                    game.art.push(art);
                    continue;
                }
                "board" => {
                    game.board = board(line)?;
                    continue;
                }
                word if OTHERS.contains(&word) => continue,
                _ => line.no_children()?,
            }
            match line.word() {
                "name" => {
                    line.count(1..=1, "name \"The name of the game\"")?;
                    game.name = Some(first()?);
                }
                "main" => {
                    line.count(1..=1, "main main.asm")?;
                    game.main = Some(first()?);
                }
                "tiles" => {
                    let form = "tiles $8800, or tiles $8000";
                    line.count(1..=1, form)?;
                    game.area = match first()?.as_str() {
                        "$8800" => Area::Signed,
                        "$8000" => Area::Unsigned,
                        _ => return Err(line.error(format!("write this line as: {form}"))),
                    };
                }
                "machine" => {
                    line.count(1..=1, "machine gb")?;
                    let machine = first()?;
                    if machine != MACHINE {
                        return Err(line.error(format!(
                            "this kit makes {MACHINE} games, and this one is for {machine:?}"
                        )));
                    }
                }
                "image" => {
                    line.count(1..=1, "image build/game.gb")?;
                    game.image = first()?;
                }
                "labels" => {
                    line.count(1..=1, "labels build/game.sym")?;
                    game.labels = Some(first()?);
                }
                "value" => game.values.push(value(line)?),
                "route" => {
                    line.count(1..=1, "route tests/NAME.route")?;
                    game.routes.push(first()?);
                }
                _ => {
                    let mine = [
                        "name", "machine", "board", "main", "tiles", "image", "labels", "value",
                        "route", "art",
                    ];
                    let known: Vec<&str> = mine.into_iter().chain(OTHERS).collect();
                    return Err(line.unknown(&known));
                }
            }
        }
        for (name, line) in &game.board.keep {
            if !game.values.iter().any(|value| value.name == *name) {
                return Err(Problem {
                    file: FILE.into(),
                    line: *line,
                    text: format!(
                        "{name} has no place yet. Add a line such as: value {name} wBest word"
                    ),
                });
            }
        }
        Ok(game)
    }
}

/// The sizes a cartridge can have, in the words of `game.t4`.
const ROMS: [(&str, usize); 9] = [
    ("32K", 32),
    ("64K", 64),
    ("128K", 128),
    ("256K", 256),
    ("512K", 512),
    ("1M", 1024),
    ("2M", 2048),
    ("4M", 4096),
    ("8M", 8192),
];
const SAVES: [(&str, usize); 3] = [("8K", 8), ("32K", 32), ("128K", 128)];

fn board(line: &Line) -> Result<Board, Problem> {
    let form = "board mbc5 rom 64K save 8K, or board rom for 32K without a save";
    let wrong = || line.error(format!("write this line as: {form}"));
    let words: Vec<&str> = line.values().iter().map(String::as_str).collect();
    let size = |sizes: &[(&str, usize)], word: &str| {
        let found = sizes.iter().find(|(name, _)| *name == word);
        found.map(|(_, size)| size * 1024).ok_or_else(|| {
            let all: Vec<&str> = sizes.iter().map(|(name, _)| *name).collect();
            line.error(format!("a size is one of {}, not {word:?}", all.join(", ")))
        })
    };
    let (mbc5, rom, save) = match words[..] {
        ["rom"] | ["rom", "32K"] => (false, 32 * 1024, 0),
        ["rom", _] => {
            return Err(line.error(
                "a board without a bank switch holds 32K. For more, write: board mbc5 rom 64K",
            ));
        }
        ["mbc5", "rom", rom] => (true, size(&ROMS, rom)?, 0),
        ["mbc5", "rom", rom, "save", save] => (true, size(&ROMS, rom)?, size(&SAVES, save)?),
        _ => return Err(wrong()),
    };
    let mut keep = Vec::new();
    for child in &line.children {
        child.no_children()?;
        if child.word() != "keep" {
            return Err(child.unknown(&["keep"]));
        }
        child.count(1..=1, "keep best")?;
        if save == 0 {
            return Err(child.error("this board has no save memory to keep anything in"));
        }
        keep.push((child.text(0, "a value")?.to_string(), child.number));
    }
    Ok(Board {
        mbc5,
        rom,
        save,
        keep,
    })
}

fn art(line: &Line) -> Result<ArtLine, Problem> {
    let form = "art NAME art/PICTURE.png as background, as window, as sprite 16x16, or as letters \"0123\"";
    if line.values().len() < 4 || line.values()[2] != "as" {
        return Err(line.error(format!("write this line as: {form}")));
    }
    let name = line.values()[0].clone();
    check_art_name(&name).map_err(|text| line.error(text))?;
    Ok(ArtLine {
        name,
        file: line.values()[1].clone(),
        line: line.clone(),
    })
}

/// Art names become labels in assembly and folders on disk.
pub fn check_art_name(name: &str) -> Result<(), String> {
    let simple = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if name.len() <= 40
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.chars().all(simple)
    {
        return Ok(());
    }
    Err(format!(
        "art names start with a letter and use a to z, 0 to 9 and -, not {name:?}"
    ))
}

fn value(line: &Line) -> Result<Value, Problem> {
    let form = "value NAME wLabel, or value NAME $C012 word";
    line.count(2..=3, form)?;
    let at = line.text(1, "a label or an address")?;
    let digit = at.starts_with(|c: char| c.is_ascii_digit());
    if digit || at.is_empty() || (at.starts_with('$') && address_of(at).is_none()) {
        return Err(line.error(format!("an address looks like $C012, not {at:?}")));
    }
    let bytes = match line.values().get(2).map(String::as_str) {
        None => 1,
        Some("word") => 2,
        Some(_) => return Err(line.error(format!("write this line as: {form}"))),
    };
    Ok(Value {
        name: line.text(0, "a name")?.into(),
        at: at.into(),
        bytes,
        line: line.number,
    })
}

/// Read `$C012`.
pub fn address_of(text: &str) -> Option<u16> {
    let digits = text.strip_prefix('$')?;
    let plain = (1..=4).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_hexdigit());
    plain.then(|| u16::from_str_radix(digits, 16).ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(body: &str) -> Result<Game, Problem> {
        Game::parse(&format!("t4 game 1\n{body}"))
    }

    #[test]
    fn reads_its_own_lines_and_leaves_the_rest() {
        let game = read(
            "name \"Crumpet\"
machine gb
board mbc5 rom 64K save 8K
  keep best
main src/main.asm
tiles $8000
image out/crumpet.gb
value best wBest word
value x $C012
route tests/a.route
art kite art/kite.png as sprite 16x16
  ticks 8
limit frame 90%
",
        )
        .unwrap();
        assert_eq!(game.image, "out/crumpet.gb");
        assert_eq!(game.name.as_deref(), Some("Crumpet"));
        assert_eq!((game.board.rom, game.board.save), (65536, 8192));
        assert_eq!(game.board.keep, [("best".to_string(), 5)]);
        assert_eq!(game.area, Area::Unsigned);
        assert_eq!(
            (game.values[0].at.as_str(), game.values[0].bytes),
            ("wBest", 2)
        );
        assert_eq!(game.values[1].at, "$C012");
        assert_eq!(game.routes, ["tests/a.route"]);
        assert_eq!(game.art[0].line.children.len(), 1);
    }

    #[test]
    fn mistakes_name_the_line() {
        for (body, says) in [
            ("machine nes", "this kit makes gb games"),
            ("colour red", "unknown word"),
            ("value a 12", "looks like $C012"),
            ("value a $12345", "looks like $C012"),
            ("value a $+12", "looks like $C012"),
            ("value a $12 long", "word"),
            ("board mbc3 rom 32K", "write this line as"),
            ("board mbc5 rom 48K", "a size is one of 32K, 64K"),
            ("board mbc5 rom 32K save 2K", "a size is one of 8K"),
            ("board rom 64K", "board mbc5 rom 64K"),
            ("board rom\n  keep best", "no save memory"),
            (
                "board mbc5 rom 32K save 8K\n  keep best",
                "has no place yet",
            ),
            ("board mbc5 rom 32K save 8K\n  kept best", "unknown word"),
            ("tiles $9000", "tiles $8800"),
            ("art Kite a.png as sprite 8x8", "art names"),
            ("art kite a.png sprite 8x8", "write this line as"),
            (
                "art a a.png as background\nart a b.png as background",
                "two arts",
            ),
            ("image a b", "write this line as"),
            ("image a\n  more", "takes no indented lines"),
        ] {
            let problem = read(body).unwrap_err();
            assert!(problem.text.contains(says), "{body}: {problem}");
        }
    }

    #[test]
    fn options_are_taken_out_of_the_words() {
        let mut args: Vec<String> = ["a", "--core", "gambatte", "b", "--accept"]
            .map(String::from)
            .to_vec();
        assert_eq!(
            option(&mut args, "--core", "a name").unwrap().as_deref(),
            Some("gambatte")
        );
        assert!(flag(&mut args, "--accept") && !flag(&mut args, "--accept"));
        assert_eq!(args, ["a", "b"]);
        for wrong in [&["--core"][..], &["--core", "--accept"]] {
            let mut args: Vec<String> = wrong.iter().map(|word| word.to_string()).collect();
            assert!(option(&mut args, "--core", "a name").is_err());
        }
    }
}
