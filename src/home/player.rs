//! A player made of button presses. It looks at work RAM to decide when to
//! press, and never writes anything: every step is a held pad for one frame.
use crate::libretro::Console;
use std::{collections::HashMap, path::Path};

/// The last seat, at the end of the jetty.
pub const JETTY: u16 = 728;

pub struct Symbols(HashMap<String, (usize, usize)>);

impl Symbols {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(
            text.lines()
                .filter_map(|l| {
                    let (at, name) = l.split_once(' ')?;
                    let (bank, at) = at.split_once(':')?;
                    let bank = usize::from_str_radix(bank, 16).ok()?;
                    let at = usize::from_str_radix(at, 16).ok()?;
                    Some((name.to_string(), (bank, at)))
                })
                .collect(),
        ))
    }
    fn find(&self, name: &str) -> (usize, usize) {
        *self
            .0
            .get(name)
            .unwrap_or_else(|| panic!("no symbol {name}"))
    }
    pub fn at(&self, name: &str) -> usize {
        self.find(name).1
    }
    /// Every name in the same bank as this one, in order of address.
    pub fn beside(&self, name: &str) -> Vec<(usize, &str)> {
        let bank = self.find(name).0;
        let mut v: Vec<_> = self
            .0
            .iter()
            .filter(|(_, at)| at.0 == bank && at.1 >= 0x4000 && at.1 < 0x8000)
            .map(|(n, at)| (at.1, n.as_str()))
            .collect();
        v.sort();
        v
    }
    /// Where a name in cartridge ROM sits in the image file.
    pub fn in_image(&self, name: &str) -> usize {
        let (bank, at) = self.find(name);
        if at < 0x4000 {
            at
        } else {
            bank * 0x4000 + at - 0x4000
        }
    }
}

pub struct Player<'a> {
    pub c: Console,
    pub s: &'a Symbols,
    /// Every button state given so far, as (buttons, frames).
    pub tape: Vec<(u16, u32)>,
    pub shots: Option<std::path::PathBuf>,
    /// Print when a frame is missed.
    pub trace: bool,
    /// Picture every so many frames, 0 for none.
    pub every: u64,
    /// Frames to spend reading before each press of A on words.
    pub reading: u32,
    /// Checks the picture after every frame.
    pub watch: Option<super::watch::Watch>,
    /// Writes down the walk and checks what is said about it.
    pub diary: Option<super::truth::Diary>,
}

impl<'a> Player<'a> {
    pub fn new(c: Console, s: &'a Symbols) -> Self {
        Self {
            c,
            s,
            tape: vec![],
            shots: None,
            trace: false,
            every: 0,
            reading: 0,
            watch: None,
            diary: None,
        }
    }
    pub fn byte(&self, name: &str) -> u8 {
        self.c.work()[self.s.at(name) - 0xc000]
    }
    pub fn word(&self, name: &str) -> u16 {
        let i = self.s.at(name) - 0xc000;
        u16::from_le_bytes([self.c.work()[i], self.c.work()[i + 1]])
    }
    pub fn bytes(&self, name: &str, n: usize) -> Vec<u8> {
        let i = self.s.at(name) - 0xc000;
        self.c.work()[i..i + n].to_vec()
    }
    pub fn hold(&mut self, buttons: u16, frames: u32) {
        for _ in 0..frames {
            let late = self.word("wLate");
            self.c.step(buttons);
            if let Some(w) = &mut self.watch {
                w.look(&self.c, self.s);
            }
            if let Some(d) = &mut self.diary {
                d.look(&self.c, self.s, buttons);
            }
            if self.word("wLate") != late && self.trace {
                println!(
                    "late at frame {} place {} x {} frozen {} paper {} native {:04x} fade {}",
                    self.c.frame,
                    self.byte("wScene"),
                    self.word("wX"),
                    self.byte("wFrozen"),
                    self.byte("wPaperY"),
                    self.word("wNative"),
                    self.byte("wFade")
                );
            }
            if self.every > 0 && self.c.frame.is_multiple_of(self.every) {
                self.shot(&format!("t{:05}", self.c.frame));
            }
            match self.tape.last_mut() {
                Some(t) if t.0 == buttons => t.1 += 1,
                _ => self.tape.push((buttons, 1)),
            }
        }
    }
    pub fn tap(&mut self, buttons: u16) {
        self.hold(buttons, 4);
        self.hold(0, 6);
    }
    /// Wait without pressing until `done`, or fail after `limit` frames.
    pub fn until(&mut self, limit: u32, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..limit {
            if done(self) {
                return;
            }
            self.hold(0, 1);
        }
        self.shot("stuck");
        panic!(
            "waited {limit} frames for {what}, place {} x {}",
            self.byte("wScene"),
            self.word("wX")
        );
    }
    pub fn shot(&mut self, name: &str) {
        if let Some(d) = &self.shots {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join(format!("{name}.ppm")), self.c.ppm()).unwrap();
        }
    }
}

/// What to do with each neighbour on a walk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Keep,
    LetGo,
}

/// Work RAM name lengths used below: three positions for the dark swing, sky
/// and so on are read, never written.
impl Player<'_> {
    fn native(&self) -> u16 {
        self.word("wNative")
    }
    pub fn in_native(&self, name: &str) -> bool {
        self.native() as usize == self.s.at(name)
    }
    fn flat(&self) -> bool {
        self.byte("wFlat") == 1
    }

    /// Walk to a path position. `b` held means hurrying.
    pub fn walk_to(&mut self, x: u16, hurry: bool) {
        use crate::libretro::pad;
        let place = self.byte("wScene");
        let b = if hurry { pad::B } else { 0 };
        for _ in 0..6000 {
            if self.byte("wScene") != place || self.byte("wUnderway") == 0 {
                return;
            }
            if self.byte("wFrozen") == 1 {
                self.talk(Choice::Keep);
                continue;
            }
            let now = self.word("wX");
            if now.abs_diff(x) <= 1 {
                self.hold(0, 3);
                return;
            }
            self.hold(b | if now < x { pad::RIGHT } else { pad::LEFT }, 1);
        }
        self.shot("stuck");
        panic!("could not walk to {x} in place {place}");
    }

    /// Leave by the east edge and wait for the next place to appear.
    pub fn go_on(&mut self, hurry: bool) {
        let place = self.byte("wScene");
        self.walk_to(1020, hurry);
        self.until(600, "the next place", |p| p.byte("wScene") != place);
        self.until(600, "the light", |p| p.byte("wFade") == 0);
    }

    /// Press A by a neighbour and see the whole thing through.
    pub fn greet(&mut self, x: u16, choice: Choice) {
        use crate::libretro::pad;
        self.walk_to(x, false);
        self.hold(pad::A, 3);
        self.hold(0, 3);
        assert_eq!(
            self.byte("wFrozen"),
            1,
            "nobody answered at {x} in place {}",
            self.byte("wScene")
        );
        self.talk(choice);
    }

    /// Sit by a seat until something happens there.
    pub fn sit(&mut self, x: u16, choice: Choice) {
        use crate::libretro::pad;
        self.walk_to(x, false);
        self.hold(pad::DOWN, 4);
        for _ in 0..400 {
            self.hold(0, 1);
            if self.byte("wFrozen") == 1 {
                self.talk(choice);
                return;
            }
        }
        self.shot("stuck");
        panic!("nothing happened in the seat at {x}");
    }

    /// Play whatever the story asks for until the walker is free again.
    pub fn talk(&mut self, choice: Choice) {
        use crate::libretro::pad;
        let mut seen_card = 255;
        let mut looked = 0;
        for _ in 0..20000 {
            if self.byte("wFrozen") == 0 || self.byte("wOver") != 0 {
                self.hold(0, 4);
                return;
            }
            if self.in_native("SkipStones") {
                self.hold(0, 4);
                self.hold(pad::A, 50);
                self.hold(0, 1);
                while self.in_native("SkipStones") {
                    self.hold(0, 1);
                }
            } else if self.in_native("FrogChoir") {
                if self.byte("wGamePhase") == 1 {
                    let at = self.byte("wGameAt") as usize;
                    let note = self.bytes("wGame", 8)[at] as usize;
                    self.hold([pad::LEFT, pad::UP, pad::RIGHT][note], 3);
                    self.hold(0, 12);
                } else {
                    self.hold(0, 1);
                }
            } else if self.in_native("SignalBells") {
                if self.byte("wGame") == 0 {
                    self.hold(0, 10);
                    self.hold(pad::A, 4);
                }
                self.hold(0, 1);
            } else if self.in_native("SwingRide") {
                let near = (self.byte("wSwingPhase").wrapping_add(6) & 127) < 6;
                self.hold(if near { pad::A } else { 0 }, 1);
                if near {
                    self.hold(0, 12);
                }
            } else if self.in_native("StarSearch") {
                if self.flat() && self.byte("wFade") == 0 {
                    let (tx, ty) = super::cards::TARGETS[self.byte("wWalks") as usize & 3];
                    let dx = (tx - 80 - self.byte("wRates") as i32) as i8;
                    let dy = (ty - 64 - self.byte("wFlatRow") as i32) as i8;
                    let mut b = 0;
                    if dx.unsigned_abs() > 1 {
                        b |= if dx > 0 { pad::RIGHT } else { pad::LEFT };
                    }
                    if dy.unsigned_abs() > 1 {
                        b |= if dy > 0 { pad::DOWN } else { pad::UP };
                    }
                    self.hold(b, 1);
                    // In the sight for this long: it was found before.
                    looked = if b == 0 { looked + 1 } else { 0 };
                    if looked > 90 {
                        self.tap(pad::A);
                    }
                } else {
                    self.hold(0, 1);
                }
            } else if self.in_native("CountMeteors") {
                // The list of numbers is up when the paper is.
                if self.byte("wPaperY") == 100 {
                    for _ in 0..self.byte("wGame") {
                        self.tap(pad::DOWN);
                    }
                    self.tap(pad::A);
                }
                self.hold(0, 1);
            } else if self.in_native("HushMill") {
                self.hold(0, 4);
                while self.in_native("HushMill") {
                    self.hold(pad::A, 1);
                }
            } else if self.in_native("Finale")
                || self.in_native("WickJoins")
                || self.in_native("TrainStart")
            {
                self.hold(0, 1);
            } else if self.flat() && self.byte("wFade") == 0 && self.native() == 0 {
                let card = self.byte("wCardNow");
                self.hold(0, if card == seen_card { 20 } else { 60 });
                seen_card = card;
                self.hold(
                    if choice == Choice::Keep {
                        pad::A
                    } else {
                        pad::B
                    },
                    4,
                );
                self.hold(0, 10);
            } else {
                // Read, unless the words were the last ones or a game begins.
                let native = self.native();
                for _ in 0..self.reading {
                    self.hold(0, 1);
                    if self.byte("wFrozen") == 0 || self.native() != native || self.flat() {
                        break;
                    }
                }
                if self.byte("wFrozen") == 0 || self.native() != native {
                    continue;
                }
                self.hold(pad::A, 3);
                self.hold(0, 5);
            }
        }
        self.shot("stuck");
        panic!(
            "the talk never ended, native {:04x} place {}",
            self.native(),
            self.byte("wScene")
        );
    }

    /// From a cold start to the first place. `fresh` starts a new walk even if
    /// one is saved.
    pub fn begin(&mut self, fresh: bool) {
        use crate::libretro::pad;
        self.until(900, "the title", |p| {
            p.byte("wScene") == 6 && p.byte("wFade") == 0
        });
        self.hold(0, 30);
        self.hold(pad::START, 4);
        self.hold(0, 40);
        if self.byte("wFrozen") == 1 {
            // The cartridge has bad news about the save first.
            self.talk(Choice::Keep);
            self.hold(0, 40);
        }
        if self.byte("wUnderway") == 1 && fresh {
            self.tap(pad::DOWN);
        }
        self.hold(pad::A, 4);
        self.hold(0, 10);
        // One page may ask whether to begin again, the next is the letter.
        for _ in 0..200 {
            if self.byte("wFrozen") == 1 {
                self.talk(Choice::Keep);
            }
            self.hold(0, 1);
        }
        self.until(900, "the walk", |p| {
            p.byte("wScene") < 6 && p.byte("wFade") == 0
        });
    }
}

/// A whole walk: which tune to bring from each place, 1 to 3, or 0 for none.
#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub tunes: [u8; 6],
    pub hurry: bool,
}

impl Player<'_> {
    fn pick(plan: &Plan, place: usize, tune: u8) -> Choice {
        if plan.tunes[place] == tune {
            Choice::Keep
        } else {
            Choice::LetGo
        }
    }

    /// See everything in the place the walker is standing in, but do not leave.
    pub fn visit(&mut self, plan: &Plan) {
        use crate::libretro::pad;
        let place = self.byte("wScene") as usize;
        let t = |n| Self::pick(plan, place, n);
        match place {
            0 => {
                self.greet(140, Choice::Keep);
                self.greet(304, t(2));
                self.greet(440, t(1));
                self.sit(648, t(3));
            }
            1 => {
                self.sit(256, t(1));
                self.greet(430, t(2));
                self.greet(828, t(3));
            }
            2 => {
                self.sit(256, t(3));
                // The gate brings the train. Wave at it.
                self.walk_to(480, false);
                self.hold(0, 100);
                self.hold(pad::A, 3);
                self.talk(t(1));
                self.greet(645, Choice::Keep);
                self.greet(724, t(2));
            }
            3 => {
                self.greet(250, t(1));
                self.greet(487, Choice::Keep);
                self.greet(624, t(2));
                self.greet(752, t(3));
            }
            4 => {
                self.greet(276, Choice::Keep);
                self.greet(548, t(1));
                self.greet(600, Choice::Keep);
                self.sit(804, t(3));
                self.greet(920, t(2));
            }
            _ => {
                self.sit(200, t(3));
                self.greet(500, t(1));
            }
        }
    }

    /// Everything, from the place the walker is in to the last page and back
    /// to the title.
    pub fn walk_home(&mut self, plan: &Plan) {
        loop {
            self.visit(plan);
            if self.byte("wScene") == 5 {
                break;
            }
            self.go_on(plan.hurry);
        }
        self.finish(Self::pick(plan, 5, 2));
    }

    /// Down the jetty, sit, through the song, to the title.
    pub fn finish(&mut self, choice: Choice) {
        self.sit(JETTY, choice);
        self.until(2000, "the title", |p| {
            p.byte("wScene") == 6 && p.byte("wFade") == 0
        });
    }

    /// Straight through the places without stopping for anything.
    pub fn hurry_home(&mut self) {
        while self.byte("wScene") != 5 {
            self.go_on(true);
        }
        self.finish(Choice::LetGo);
    }
}
