//! Small games for the tests. They are built by the real tools, so a test that
//! needs RGBDS or an emulator says so and ends early where it is not installed.
//! With `T4_REQUIRE=rgbds` or `T4_REQUIRE=rgbds,emulators` that is a failure.

use super::build::tool;
use super::run::core::{SECOND, STRICT, is_installed};
use super::shelf::paths::{Project, Scratch};
use super::shelf::png::{self, Image, Pixels};
use super::shelf::report::{Exit, Report};
use std::path::Path;

fn there(what: &str, installed: bool) -> bool {
    let wanted = std::env::var("T4_REQUIRE").unwrap_or_default();
    assert!(
        installed || !wanted.split(',').any(|word| word == what),
        "T4_REQUIRE asks for {what}, and it is not installed"
    );
    if !installed {
        println!("not tested, because {what} is not installed");
    }
    installed
}

pub fn has_rgbds() -> bool {
    there("rgbds", tool::version("rgbasm").is_some())
}

/// RGBDS and both emulators.
pub fn has_all() -> bool {
    let both = [STRICT, SECOND].into_iter().all(is_installed);
    has_rgbds() && there("emulators", both)
}

/// A game that does nothing but what tests ask for. `@SETUP@` runs once with
/// the screen off, and `@FRAME@` in each vertical blank.
const MAIN: &str = r#"
SECTION "memory", WRAM0[$C000]
wSprites: ds 160
wScore:: db
wOther:: db
wClock:: dw
SECTION "start", ROM0[$100]
    nop
    jp Start
    ds $150 - @, 0
Start:
    di
    ld sp, $DFFF
.off:
    ldh a, [$FF44]
    cp 145
    jr nz, .off
    xor a
    ldh [$FF40], a
    ld hl, $8000
    ld bc, $2000
    call Clear
    ld hl, $FE00
    ld bc, 160
    call Clear
    ld hl, $C000
    ld bc, 164
    call Clear
    ; Tile 1 is black.
    ld hl, $8010
    ld b, 16
    ld a, $FF
.black:
    ld [hl+], a
    dec b
    jr nz, .black
    ld a, $E4
    ldh [$FF47], a
    ldh [$FF48], a
@SETUP@
    ld a, $93
    ldh [$FF40], a
Loop:
.line:
    ldh a, [$FF44]
    cp 144
    jr nz, .line
@FRAME@
    ld hl, wClock
    inc [hl]
.next:
    ldh a, [$FF44]
    cp 144
    jr z, .next
    jr Loop
Clear:
    xor a
    ld [hl+], a
    dec bc
    ld a, b
    or c
    jr nz, Clear
    ret
Pad:            ; the directions: right, left, up, down from bit 0
    ld a, $20
    ldh [$FF00], a
    REPT 4
        ldh a, [$FF00]
    ENDR
    cpl
    and 15
    ret
"#;

/// A black square that goes right while RIGHT is held, and a score that counts.
pub const WALK: [&str; 2] = [
    "    ld a, 40\n    ld [$FE00], a\n    ld [$FE01], a\n    ld a, 1\n    ld [$FE02], a",
    "    call Pad\n    and 1\n    jr z, .still\n    ld hl, $FE01\n    inc [hl]\n    ld hl, wScore\n    inc [hl]\n.still:",
];

pub const GAME: &str = "t4 game 1\nname \"Small\"\nmachine gb\nboard mbc5 rom 32K save 8K\nmain main.asm\nvalue score wScore\nvalue other wOther\n";

pub struct Game {
    /// Removed with the game.
    _scratch: Scratch,
    pub project: Project,
}

impl Game {
    pub fn empty() -> Self {
        let scratch = Scratch::new().unwrap();
        let project = Project::open(scratch.path()).unwrap();
        Self {
            _scratch: scratch,
            project,
        }
    }

    /// A small game with these two parts, and no routes.
    pub fn of([setup, frame]: [&str; 2]) -> Self {
        let game = Self::empty();
        game.source(setup, frame);
        game.write("game.t4", GAME);
        game
    }

    /// A project in the folder `name` of another one.
    pub fn at(outer: Self, name: &str) -> Self {
        let project = Project::open(&outer.folder().join(name)).unwrap();
        Self { project, ..outer }
    }

    pub fn source(&self, setup: &str, frame: &str) {
        let main = MAIN.replace("@SETUP@", setup).replace("@FRAME@", frame);
        self.write("main.asm", &main);
    }

    pub fn write(&self, name: &str, text: &str) {
        self.project.write(name, text.as_bytes()).unwrap();
    }

    pub fn read(&self, name: &str) -> String {
        self.project.read_text(name).unwrap()
    }

    pub fn folder(&self) -> &Path {
        self.project.root()
    }

    pub fn has(&self, name: &str) -> bool {
        self.folder().join(name).exists()
    }

    /// Run a verb here, as a person would.
    pub fn t4(&self, verb: &str, words: &[&str]) -> Report {
        let folder = self.folder().display().to_string();
        let all = [&[verb], words, &["--project", &folder]].concat();
        let words: Vec<String> = all.into_iter().map(Into::into).collect();
        super::answer(&words)
    }

    /// Run a verb that has to work.
    pub fn good(&self, verb: &str, words: &[&str]) -> Report {
        let report = self.t4(verb, words);
        let all = report.to_json().to_string();
        assert_eq!(report.exit(), Exit::Passed, "{verb}: {all}");
        report
    }

    /// A picture with one letter for each pixel: a space is clear, and 0 to 3
    /// are the shades.
    pub fn draw(&self, name: &str, rows: &[&str]) {
        self.project.write(name, &picture(rows)).unwrap();
    }
}

pub fn picture(rows: &[&str]) -> Vec<u8> {
    let colors = rows.iter().flat_map(|row| row.chars()).map(|c| match c {
        ' ' => [0; 4],
        c => {
            let grey = [255, 170, 85, 0][c.to_digit(4).unwrap() as usize];
            [grey, grey, grey, 255]
        }
    });
    let image = Image {
        width: rows[0].len(),
        height: rows.len(),
        pixels: Pixels::Direct(colors.collect()),
    };
    png::write(&image).unwrap()
}

/// The rules of all findings in a report, in order.
pub fn rules(report: &Report) -> Vec<&str> {
    let findings = report.findings.iter();
    findings.map(|finding| finding.rule.as_str()).collect()
}
