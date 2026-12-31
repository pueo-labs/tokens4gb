//! Replay the assembled, local, logo-free development build on a DMG core.
use gameboy_core::{
    Button::{self, *},
    CGBColor, Color, Gameboy, PixelMapper, RTC,
};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

mod living;
mod lock;
mod lowwater;
mod second;
#[cfg(test)]
mod showcase;
mod trail;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn target_path(name: &str) -> PathBuf {
    repo_root().join("target").join(name)
}

struct Clock;
impl RTC for Clock {
    fn get_current_time(&self) -> u64 {
        0
    }
}
struct Screen([u8; 160 * 144], u8);
impl PixelMapper for Screen {
    fn map_pixel(&mut self, i: usize, color: Color) {
        self.0[i] = color as u8;
        self.1 += u8::from(i == self.0.len() - 1);
    }
    fn cgb_map_pixel(&mut self, _: usize, _: CGBColor) {
        panic!("unexpected CGB frame");
    }
}

struct Walk {
    gb: Gameboy,
    screen: Screen,
    tiles: Vec<u8>,
}
impl Walk {
    fn new() -> Self {
        Self::load("walk")
    }
    fn load(name: &str) -> Self {
        let mut rom = Vec::new();
        fs::File::open(target_path(&format!("{name}.gb")))
            .unwrap()
            .take(32769)
            .read_to_end(&mut rom)
            .unwrap();
        let symbols = fs::read_to_string(target_path(&format!("{name}.sym"))).unwrap();
        Self::from_rom_and_symbols(rom, &symbols)
    }
    fn from_rom_and_symbols(rom: Vec<u8>, symbols: &str) -> Self {
        assert_eq!(rom.len(), 32768);
        assert_eq!(
            &rom[0x104..0x134],
            &[0; 48],
            "this replay requires a deliberately blank logo"
        );
        assert_eq!(&rom[0x147..0x14a], &[0, 0, 0]);
        let address = |label: &str| {
            let raw = symbols
                .lines()
                .find_map(|s| s.strip_suffix(label)?.strip_prefix("00:"))
                .unwrap();
            usize::from_str_radix(raw, 16).unwrap()
        };
        let tiles = rom[address(" Tiles")..address(" TilesEnd")].to_owned();
        let gb = Gameboy::from_rom(rom, Box::new(Clock)).unwrap();
        Self {
            gb,
            screen: Screen([0; 160 * 144], 0),
            tiles,
        }
    }
    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            // gameboy_core can report AudioBufferFull instead of a coincident
            // VBlank. The last pixel is drawn twice, first by the background
            // and then by the Window. Stop after both, before the next poll.
            self.screen.1 = 0;
            assert!(
                (0..200_000).any(|_| {
                    self.gb.emulate(&mut self.screen);
                    self.screen.1 == 2
                }),
                "no complete LCD frame"
            );
        }
    }
    fn hold(&mut self, key: Button, frames: usize) {
        self.gb.press_button(key);
        self.frames(frames);
        self.gb.release_button(key);
        self.frames(1);
    }
    fn walk(&mut self, key: Button, steps: usize) {
        for _ in 0..steps {
            self.hold(key, 1);
        }
    }
    // Compare the rendered pixels with the expected 2bpp tile from the
    // linked image. Transparent sprite pixels leave the scene underneath.
    fn tile(&self, x: usize, y: usize, index: usize, sprite: bool) {
        let mut opaque = 0;
        for row in 0..8 {
            let i = index * 16 + row * 2;
            for col in 0..8 {
                let bit = 7 - col;
                let shade = ((self.tiles[i] >> bit) & 1) + ((self.tiles[i + 1] >> bit) & 1) * 2;
                if sprite && shade == 0 {
                    continue;
                }
                opaque += 1;
                assert_eq!(
                    self.screen.0[(y + row) * 160 + x + col],
                    shade,
                    "tile {index} at {x},{y} offset {col},{row}"
                );
            }
        }
        assert!(opaque > 0);
    }
    fn card(&self, a: &str, b: &str) {
        for (row, text) in [a, b].iter().enumerate() {
            for (i, ch) in format!("{text:<18}").bytes().enumerate() {
                self.tile(8 + i * 8, 120 + row * 8, ch as usize, false);
            }
        }
    }
    fn capture(&self, name: &str) {
        let colors = [
            [236, 242, 201],
            [162, 193, 154],
            [78, 120, 116],
            [26, 43, 62],
        ];
        let mut ppm = b"P6\n160 144\n255\n".to_vec();
        for shade in self.screen.0 {
            ppm.extend(colors[shade as usize]);
        }
        fs::write(target_path(&format!("{name}.ppm")), ppm).unwrap();
    }
}
fn main() {
    trail::compare();
    second::controls();
    living::verify();
    lock::verify();
    lowwater::verify();
    let mut w = Walk::new();
    w.gb.press_button(Right);
    w.frames(16);
    w.gb.release_button(Right);
    w.frames(2);
    w.card("WALK HOME", "WAIT BY THE REEDS");
    w.tile(16, 72, 18, true);
    w.capture("bridge");
    w.walk(Down, 1);
    w.walk(A, 1);
    w.tile(16, 72, 18, true);
    w.walk(Right, 15);
    w.card("A  SIT AT SHELTER", "B  LEAVE");
    w.hold(A, 3);
    w.tile(136, 72, 19, true);
    w.card("MOON ON WATER", "A LONG WAY HOME");
    w.capture("alone");
    // Cancel takes priority even when A remains held on entry.
    w.gb.press_button(A);
    w.hold(B, 1);
    w.frames(2);
    w.gb.release_button(A);
    w.card("A  SIT AT SHELTER", "B  LEAVE");
    w.walk(Left, 5);
    w.walk(A, 1);
    w.tile(96, 64, 25, false);
    w.card("THE BELL SWAYS", "EAST TO SHELTER");
    w.walk(Right, 5);
    w.walk(A, 1);
    w.card("THE BELL SWAYED", "THE LAKE ANSWERED");
    w.gb.press_button(Right);
    w.hold(Start, 2);
    w.frames(12);
    w.gb.release_button(Right);
    w.frames(2);
    w.tile(96, 64, 14, false);
    w.tile(16, 72, 18, true);
    w.walk(Right, 2);
    w.walk(Down, 3);
    w.walk(Right, 3);
    w.card("A LIGHT IN REEDS", "STAY A MOMENT");
    w.frames(24);
    w.walk(Left, 1);
    w.walk(Right, 1);
    w.frames(24);
    w.card("A LIGHT IN REEDS", "STAY A MOMENT");
    w.frames(8);
    w.tile(50, 89, 20, true);
    w.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
    w.capture("reeds");
    w.walk(Right, 3);
    w.walk(Up, 3);
    w.hold(Right, 64);
    w.walk(A, 1);
    w.card("YOU WAITED FOR ME", "WE CAME HOME");
    w.tile(130, 65, 20, true);
    w.capture("together");
    w.walk(Left, 1);
    w.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
    w.walk(Start, 1);
    w.card("WALK HOME", "WAIT BY THE REEDS");
    println!("PASS: DMG skip-boot, bridge, bell, wait, cancel, reset and three authored cards");
}
