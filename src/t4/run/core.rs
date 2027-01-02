//! The emulators that play a game: libretro cores that are installed on this
//! computer. This kit ships none, and has none of its own.
//!
//! SameBoy is the strict one and decides. It drops what a Game Boy drops, such
//! as writes to video memory while a line is drawn. Gambatte gives a second
//! opinion.

use super::super::pocket;
use super::super::shelf::host::{self, Error, Host, Memory, Setup, pad_button};
use super::super::shelf::png::{Image, Pixels};
use super::super::shelf::report::{Evidence, Finding, Level};
use super::super::shelf::route::Fill;
use super::super::shelf::wav::Sound;
use super::game::advice;
use super::names::Place;
use super::play::{self, seconds};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// The pad's buttons.
pub const INPUTS: [&str; 8] = ["a", "b", "select", "start", "up", "down", "left", "right"];
pub const STRICT: &str = "sameboy";
pub const SECOND: &str = "gambatte";
pub const SPRITES_ON_A_LINE: usize = 10;
/// Pictures that a slow screen still shows a trace of.
const RECENT: usize = 4;
/// Samples in a second of the sound we keep.
const RATE: f64 = 48_000.0;

struct Known {
    name: &'static str,
    /// What people call it.
    title: &'static str,
    options: &'static [(&'static str, &'static str)],
    /// The name it looks for when it wants a boot program.
    boot: &'static str,
    /// How it is started, best first.
    phases: &'static [Phase],
}

/// When our frames begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Phase {
    /// Frames before the first one that counts, for the boot program.
    boot_frames: u32,
    /// Whether buttons go down one frame later.
    hold_back: bool,
}

const fn phase(boot_frames: u32, hold_back: bool) -> Phase {
    Phase {
        boot_frames,
        hold_back,
    }
}

const KNOWN: [Known; 2] = [
    Known {
        name: STRICT,
        title: "SameBoy",
        options: &[("sameboy_model", "Game Boy")],
        boot: "dmg_boot.bin",
        phases: &[phase(5, false)],
    },
    Known {
        name: SECOND,
        title: "Gambatte",
        options: &[("gambatte_gb_hwmode", "GB")],
        boot: "gb_bios.bin",
        // Its frames always have the same length. Those of SameBoy end with the
        // picture, so the two drift by a frame or two while a game has the
        // screen off. There is no one way to start that fits every game.
        phases: &[
            phase(3, false),
            phase(4, true),
            phase(4, false),
            phase(3, true),
            phase(5, false),
            phase(5, true),
            phase(2, false),
            phase(2, true),
        ],
    },
];

/// What runs before a game: our own short program, which leaves the registers
/// as a Game Boy leaves them. Both emulators then begin in the same way and at
/// once. It does not check the logo, see [`NO_LOGO_CHECK`].
#[rustfmt::skip]
const BOOT: [u8; 55] = [
    0x31, 0xfe, 0xff,             // ld sp, $fffe
    0xaf,                         // xor a
    0x21, 0xff, 0x9f,             // ld hl, $9fff
    0x32,                         // .clear ld [hl-], a
    0xcb, 0x7c, 0x20, 0xfb,       // bit 7, h / jr nz, .clear
    0x3e, 0x80, 0xe0, 0x26,       // sound on
    0xe0, 0x11, 0x3e, 0xf3, 0xe0, 0x12, 0xe0, 0x25, 0x3e, 0x77, 0xe0, 0x24,
    0x3e, 0xfc, 0xe0, 0x47,       // palette
    0x3e, 0x91, 0xe0, 0x40,       // screen on
    0xf0, 0x44, 0xfe, 0x94, 0x20, 0xfa, // wait for line $94
    0xf0, 0x44, 0xa7, 0x20, 0xfb, // wait for line 0
    0x21, 0xb0, 0x01, 0xe5, 0xf1, // af = $01b0
    0x21, 0x4d, 0x01,             // hl = $014d
];
#[rustfmt::skip]
const BOOT_MORE: [u8; 9] = [
    0x01, 0x13, 0x00,             // bc = $0013
    0x11, 0xd8, 0x00,             // de = $00d8
    0xc3, 0xfc, 0x00,             // jp $00fc
];
/// At $00FC, just before the game: ld a, 1 / ldh [$ff50], a.
const BOOT_END: [u8; 4] = [0x3e, 0x01, 0xe0, 0x50];
/// For the list of what was not checked.
pub const NO_LOGO_CHECK: &str = "the start of a real Game Boy, which looks for a logo that this kit does not hold. Emulators begin without it";

fn boot() -> [u8; 256] {
    let mut out = [0; 256];
    out[..BOOT.len()].copy_from_slice(&BOOT);
    out[BOOT.len()..][..BOOT_MORE.len()].copy_from_slice(&BOOT_MORE);
    out[0xfc..].copy_from_slice(&BOOT_END);
    out
}

/// The ways to start the emulator `name`, best first. A game is right if it
/// passes in one of them.
pub fn phases(name: &str) -> &'static [Phase] {
    let known = KNOWN.iter().find(|known| known.name == name);
    known.map_or(&[], |known| known.phases)
}

/// How people call the emulator `name`.
pub fn title(name: &str) -> &str {
    let known = KNOWN.iter().find(|known| known.name == name);
    known.map_or(name, |known| known.title)
}

pub fn is_installed(name: &str) -> bool {
    find(name).is_some()
}

fn find(name: &str) -> Option<PathBuf> {
    #[cfg(test)]
    if HIDDEN.with_borrow(|hidden| hidden.iter().any(|own| own == name)) {
        return None;
    }
    host::find_core(name)
}

#[cfg(test)]
thread_local! {
    /// Emulators that a test acts as if they were not installed.
    pub static HIDDEN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// How to get an emulator that is not there.
pub fn how_to_install(name: &str) -> String {
    format!(
        "In RetroArch choose Load Core, Download a Core, {}. Or install the package libretro-{name}. If you have the file {name}_libretro already, put its folder in the variable T4_CORES",
        title(name)
    )
}

/// Refuse what a real pad cannot do.
pub fn check_inputs(inputs: &[String]) -> Result<(), String> {
    for (one, other) in [("left", "right"), ("up", "down")] {
        if [one, other]
            .iter()
            .all(|name| inputs.iter().any(|i| i == name))
        {
            return Err(format!("a real pad cannot hold {one} and {other} together"));
        }
    }
    Ok(())
}

/// The picture with the most sprites on one line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Crowd {
    frames: u64,
    worst: usize,
    frame: u64,
    line: usize,
    /// Of the sprites on that line, those beside the screen.
    hidden: usize,
}

/// The fullest line of one picture: sprites on it, the line, and how many of
/// them are to the left or the right of the screen.
fn fullest_line(sprites: &[u8], tall: bool) -> (usize, usize, usize) {
    let height = if tall { 16 } else { 8 };
    let on = |line: usize| {
        sprites.as_chunks::<4>().0.iter().filter(move |sprite| {
            // A sprite with Y 16 begins on line 0.
            let top = usize::from(sprite[0]);
            (top..top + height).contains(&(line + 16))
        })
    };
    let worst = (0..144).max_by_key(|&line| (on(line).count(), std::cmp::Reverse(line)));
    let line = worst.unwrap_or(0);
    let hidden = on(line).filter(|sprite| sprite[1] == 0 || sprite[1] >= 168);
    (on(line).count(), line, hidden.count())
}

pub struct Core {
    host: Host,
    name: &'static str,
    phase: Phase,
    /// Buttons for the next frame, when they are held back.
    held: u16,
    before: Option<Image>,
    sound: Vec<i16>,
    crowd: Crowd,
    /// The last few pictures, for a slow screen.
    recent: VecDeque<Image>,
}

impl Core {
    /// Switch on `image` in the core called `name`. `folder` is private to
    /// this play, and `save` is what an earlier play left on the battery.
    pub fn start(
        name: &str,
        image: &Path,
        folder: &Path,
        fill: Fill,
        phase: Phase,
        save: Option<&[u8]>,
    ) -> Result<Self, Error> {
        let known = KNOWN.iter().find(|known| known.name == name);
        let Some(known) = known else {
            let text = format!("this kit knows the emulators sameboy and gambatte, not {name:?}");
            return Err(Error::Failed(text));
        };
        let Some(core) = find(name) else {
            return Err(Error::Missing(format!(
                "the emulator {} is not installed. {}",
                known.title,
                how_to_install(name)
            )));
        };
        std::fs::write(folder.join(known.boot), boot())
            .map_err(|e| Error::Failed(format!("cannot write to {}: {e}", folder.display())))?;
        let mut host = Host::start(&Setup {
            core: &core,
            image,
            folder,
            options: known.options,
            save,
        })?;
        // A new battery holds anything, just like the rest.
        let battery = host.save().map_or(0, |save| save.len());
        if save.is_none() && battery > 0 {
            host.write_memory(Memory::Save, 0, &fill.bytes(battery))?;
        }
        let noise = fill.bytes(0x2000 + 0x7f + 0xa0);
        let areas = [
            (0xc000, 0..0x1000),
            (0xd000, 0x1000..0x2000),
            (0xff80, 0x2000..0x207f),
            (0xfe00, 0x207f..0x211f),
        ];
        for (address, part) in areas {
            if !host.poke(address, &noise[part]) {
                return Err(Error::Failed(format!(
                    "{} does not let us fill the memory at ${address:04X}. Another version may",
                    host.name()
                )));
            }
        }
        host.step(phase.boot_frames);
        let _ = host.take_sound();
        Ok(Self {
            host,
            name: known.title,
            phase,
            held: 0,
            before: None,
            sound: Vec::new(),
            crowd: Crowd::default(),
            recent: VecDeque::new(),
        })
    }

    /// The core's own name and version.
    pub fn version(&self) -> &str {
        self.host.name()
    }

    /// Everything the game played.
    pub fn sound(&mut self) -> Sound {
        let samples = std::mem::take(&mut self.sound);
        let rate = self.host.sample_rate().max(1.0);
        // Some cores make far more samples than anyone can hear.
        let step = (rate / RATE).round().max(1.0) as usize;
        let thin = samples.chunks_exact(2 * step).flat_map(|part| {
            let sum = |side: usize| -> i32 {
                let side = part.iter().skip(side).step_by(2);
                side.map(|&sample| i32::from(sample)).sum()
            };
            [0, 1].map(|side| (sum(side) / step as i32) as i16)
        });
        Sound {
            rate: (rate / step as f64).round() as u32,
            channels: 2,
            samples: thin.collect(),
        }
    }

    /// The end of the play on the screen of the first Game Boy, as a guess.
    pub fn pocket(&self) -> Option<Image> {
        let recent: Vec<Image> = self.recent.iter().map(plain_greys).collect();
        pocket::screen(&recent)
    }

    /// Battery memory.
    pub fn save(&self) -> Option<Vec<u8>> {
        self.host.save()
    }

    /// What was odd over the whole play, as warnings. Only the strict emulator
    /// is asked.
    pub fn oddities(&self, file: Option<&str>, again: &str) -> Vec<Finding> {
        let crowd = self.crowd;
        if crowd.frames == 0 {
            return Vec::new();
        }
        let times = match crowd.frames {
            1 => "once".to_string(),
            n => format!("in {n} frames"),
        };
        let time = seconds(crowd.frame, play::Machine::rate(self));
        let visible = crowd.worst - crowd.hidden;
        let base = Finding {
            level: Level::Warning,
            file: file.map(Into::into),
            frame: Some(crowd.frame),
            area: Some(format!("line {}, {time} in", crowd.line)),
            limit: Some(SPRITES_ON_A_LINE.to_string()),
            evidence: Some(Evidence::Measured(self.name.into())),
            again: Some(format!("{again} --until {}", crowd.frame)),
            ..Finding::default()
        };
        // Without the parked ones the line would be fine.
        if crowd.hidden > 0 && visible <= SPRITES_ON_A_LINE {
            return vec![Finding {
                rule: "gb.sprite-parked".into(),
                title: "Sprites beside the screen take places on a full line".into(),
                found: Some(format!(
                    "{} sprites, {} of them out of sight, {times}",
                    crowd.worst, crowd.hidden
                )),
                why: Some("A sprite that is hidden to the left or the right still counts on its line, so one that should show is missing.".into()),
                fixes: vec![advice("Hide a sprite above the screen instead: set its Y to 0.")],
                ..base
            }];
        }
        vec![Finding {
            rule: "gb.sprite-line".into(),
            title: "Too many sprites on one line".into(),
            found: Some(format!("{} sprites, {times}", crowd.worst)),
            why: Some("The eleventh and later sprites are not drawn on that line.".into()),
            fixes: vec![
                advice(
                    "Move one of them up or down, or draw something that stands still as background.",
                ),
                advice(
                    "Change the order of the sprites every frame. They flicker, and none is lost for good.",
                ),
            ],
            ..base
        }]
    }

    fn watch_sprites(&mut self) {
        let Some(&[control]) = self.host.peek(0xff40, 1).as_deref() else {
            return;
        };
        let shown = control & 0x82 == 0x82;
        let Some(sprites) = self.host.peek(0xfe00, 160).filter(|_| shown) else {
            return;
        };
        let (count, line, hidden) = fullest_line(&sprites, control & 4 != 0);
        if count > SPRITES_ON_A_LINE {
            self.crowd.frames += 1;
            if count > self.crowd.worst {
                self.crowd = Crowd {
                    frames: self.crowd.frames,
                    worst: count,
                    frame: self.frame(),
                    line,
                    hidden,
                };
            }
        }
    }

    fn frame(&self) -> u64 {
        self.host
            .frames()
            .saturating_sub(u64::from(self.phase.boot_frames))
    }
}

/// The four shades as we store them, from light to dark.
pub const GREYS: [u8; 4] = [255, 170, 85, 0];

/// Each emulator has its own idea of the four greys. We store one.
fn plain_greys(image: &Image) -> Image {
    let pixels = image.colors().into_iter().map(|[_, green, _, _]| {
        let grey = GREYS
            .into_iter()
            .min_by_key(|grey| grey.abs_diff(green))
            .unwrap_or(0);
        [grey, grey, grey, 255]
    });
    Image {
        width: image.width,
        height: image.height,
        pixels: Pixels::Direct(pixels.collect()),
    }
}

impl play::Machine for Core {
    fn name(&self) -> &str {
        self.name
    }

    fn rate(&self) -> f64 {
        self.host.frame_rate()
    }

    fn step(&mut self, inputs: &[String]) -> Result<(), String> {
        let buttons = inputs.iter().filter_map(|name| pad_button(name));
        let buttons = buttons.fold(0, |all, one| all | one);
        let before = std::mem::replace(&mut self.held, buttons);
        let now = if self.phase.hold_back {
            before
        } else {
            buttons
        };
        self.host.pad(0, now);
        self.host.step(1);
        let sound = self.host.take_sound().map_err(|e| e.to_string())?;
        self.sound.extend(sound);
        if !self.loose() {
            self.watch_sprites();
            if self.recent.len() == RECENT {
                self.recent.pop_front();
            }
            self.recent
                .push_back(self.host.picture().map_err(|e| e.to_string())?);
        }
        Ok(())
    }

    fn picture(&mut self) -> Result<Image, String> {
        let picture = self.host.picture().map_err(|e| e.to_string())?;
        Ok(plain_greys(&picture))
    }

    fn changed(&mut self) -> Result<bool, String> {
        let now = Some(self.picture()?);
        let changed = now != self.before;
        self.before = now;
        Ok(changed)
    }

    fn read(&self, place: Place) -> Option<i64> {
        let Place::Memory { address, bytes } = place else {
            return Some(self.frame() as i64);
        };
        let value = self.host.peek(usize::from(address), usize::from(bytes))?;
        Some(
            value
                .iter()
                .rev()
                .fold(0, |sum, &b| sum << 8 | i64::from(b)),
        )
    }

    fn loose(&self) -> bool {
        self.name != title(STRICT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_sprites_as_the_screen_does() {
        // Eleven on line 10, one of them parked beside the screen.
        let mut sprites: Vec<u8> = (0..11).flat_map(|i| [26, i * 10, 0, 0]).collect();
        assert_eq!(fullest_line(&sprites, false), (11, 10, 1));
        // Above the screen nothing counts.
        sprites[0] = 0;
        assert_eq!(fullest_line(&sprites, false), (10, 10, 0));
        // A tall sprite reaches 16 lines down, a small one 8.
        let pair = [16, 20, 0, 0, 30, 20, 0, 0];
        assert_eq!(fullest_line(&pair, false).0, 1);
        assert_eq!(fullest_line(&pair, true), (2, 14, 0));
        // Y 8 is above the screen for a small sprite, and not for a tall one.
        assert_eq!(fullest_line(&[8, 20, 0, 0], false).0, 0);
        assert_eq!(fullest_line(&[8, 20, 0, 0], true).0, 1);
        // Y 159 touches the last line, and 160 does not.
        assert_eq!(fullest_line(&[159, 20, 0, 0], false), (1, 143, 0));
        assert_eq!(fullest_line(&[160, 168, 0, 0], false).0, 0);
    }

    #[test]
    fn the_boot_program_ends_where_a_cartridge_begins() {
        let boot = boot();
        assert_eq!(boot[0xfe..], [0xe0, 0x50]);
        assert!(
            boot[BOOT.len() + BOOT_MORE.len()..0xfc]
                .iter()
                .all(|b| *b == 0)
        );
    }
}
