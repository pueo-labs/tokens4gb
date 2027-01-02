//! Looks at every frame of a walk and says when the picture is not the one the
//! cartridge meant to show. Four things are checked, all against something the
//! cartridge did not work out itself or could not have noticed:
//!
//! - The palette of all 144 lines, against the hours painted in `places`, for
//!   the place, the position, the fade and the height of the paper.
//! - Object memory after the screen was drawn, against the list that was
//!   copied into it. The console can spoil object memory while it draws.
//! - Every background point, drawn a second time here from the scroll and the
//!   palette each line was meant to have. A line whose interrupt came too late
//!   has the neighbour's shade for one frame.
//! - The scroll of every line above the water: out and back again within two
//!   frames is a jolt, not a movement.
use super::{places, player::Symbols};
use crate::libretro::Console;

/// Frames a line table may take to catch up. Paper and fades move for a while.
const PATIENCE: u32 = 120;

#[derive(Default)]
pub struct Watch {
    hours: Vec<Vec<Vec<u8>>>,
    shown: Option<Vec<u8>>,
    next: Option<Vec<u8>>,
    unsettled: u32,
    awake: bool,
    before: [Vec<u8>; 3],
    /// Frames whose shading, and whose objects, were compared.
    pub shades: u64,
    pub objects: u64,
    /// Frames whose background was drawn a second time here and compared.
    pub screens: u64,
    /// Frames that were wrong, and the first of each kind in words.
    pub bad_shades: Vec<String>,
    pub bad_objects: Vec<String>,
    pub bad_screens: Vec<String>,
    pub bad_jolts: Vec<String>,
}

fn darker(palette: u8, step: u8) -> u8 {
    (0..4).fold(0, |o, i| {
        o | ((palette >> (i * 2) & 3) + step).min(3) << (i * 2)
    })
}

impl Watch {
    pub fn new() -> Self {
        Self {
            hours: places::all().into_iter().map(|p| p.hours).collect(),
            ..Self::default()
        }
    }

    pub fn look(&mut self, c: &Console, s: &Symbols) {
        self.look_at_shades(c, s);
        self.look_at_objects(c, s);
        self.look_at_screen(c, s);
    }

    fn look_at_shades(&mut self, c: &Console, s: &Symbols) {
        let w = c.work();
        let at = |n: &str| s.at(n) - 0xc000;
        let byte = |n: &str| w[at(n)];
        if byte("wDirtyShade") != 0 || byte("wDirtyPaper") != 0 {
            self.unsettled += 1;
            if self.unsettled > PATIENCE {
                self.bad_shades
                    .push(format!("frame {}: the shading never settles", c.frame));
            }
            return;
        }
        // The count drops as the last table is begun. Judge it a frame later.
        if std::mem::take(&mut self.unsettled) > 0 {
            return;
        }
        // Nothing is meant before the title, and places are changed in the dark.
        self.awake |= byte("wScene") == 6 && byte("wFade") == 0 && byte("wPaperGoal") == 144;
        if byte("wFade") == 3 || !self.awake {
            return;
        }
        let (place, x) = (byte("wScene") as usize, w[at("wX") + 1] as usize);
        let Some(hours) = self.hours.get(place) else {
            return;
        };
        let (fade, paper) = (byte("wFade"), byte("wPaperY"));
        let dark = (fade + byte("wDusk")).min(3);
        let hour = &hours[(x * hours.len() / 4).min(hours.len() - 1)];
        let flat = (byte("wFlat") == 1).then(|| byte("wFlatShade"));
        let want = |y: usize| {
            if y >= paper as usize {
                darker(0xe4, fade)
            } else {
                darker(flat.unwrap_or(hour[y]), dark)
            }
        };
        let wrong = ["wShadeA", "wShadeB"].iter().find_map(|t| {
            let y = (0..144).find(|&y| w[at(t) + y] != want(y))?;
            Some((y, w[at(t) + y], want(y)))
        });
        self.shades += 1;
        if let Some((y, got, want)) = wrong {
            let x = s.at("wX") - 0xc000;
            let x = u16::from_le_bytes([w[x], w[x + 1]]);
            self.bad_shades.push(format!(
                "frame {}: place {place} x {x} line {y}: palette {got:02x}, not {want:02x}",
                c.frame
            ));
        }
    }

    fn look_at_objects(&mut self, c: &Console, s: &Symbols) {
        let (Some(ready), Some(now)) = (c.peek(s.at("hReady"), 1), c.peek(0xfe00, 160)) else {
            return;
        };
        if let Some(shown) = self.next.take() {
            self.shown = Some(shown);
        }
        if ready[0] == 1 {
            let i = s.at("wObjects") - 0xc000;
            self.next = Some(c.work()[i..i + 160].to_vec());
        }
        let Some(shown) = &self.shown else { return };
        self.objects += 1;
        let wrong = shown.iter().zip(&now).position(|(a, b)| a != b);
        if let Some(i) = wrong {
            let (got, want) = (now[i & !3..][..4].to_vec(), shown[i & !3..][..4].to_vec());
            self.bad_objects.push(format!(
                "frame {}: place {} object {}: {got:?}, not {want:?}",
                c.frame,
                c.work()[s.at("wScene") - 0xc000],
                i / 4
            ));
        }
    }

    /// Draw the background again, line by line, from the scroll and palette the
    /// cartridge meant each line to have, and compare it with the screen. A
    /// line whose interrupt came too late shows up here and nowhere else.
    fn look_at_screen(&mut self, c: &Console, s: &Symbols) {
        let (Some(tab), Some(video), Some(objects)) = (
            c.peek(s.at("hTab"), 1),
            c.peek(0x8000, 0x2000),
            c.peek(0xfe00, 160),
        ) else {
            return;
        };
        let w = c.work();
        if !self.awake || w[s.at("wFade") - 0xc000] == 3 {
            self.before = Default::default();
            return;
        }
        let t = tab[0] as usize * 256 - 0xc000;
        // The telescope is moved by hand, and the train by its own engine.
        if w[s.at("wFlat") - 0xc000] == 0 {
            self.before.rotate_right(1);
            self.before[0] = w[t..t + places::WATERLINE as usize].to_vec();
            let [now, one, two] = &self.before;
            let jolt = two.iter().zip(one).zip(now);
            let jolt = jolt.into_iter().position(|((a, b), c)| a == c && a != b);
            if let Some(y) = jolt {
                self.bad_jolts
                    .push(format!("frame {}: line {y} moved and came back", c.frame));
            }
        }
        let seen = c.shades();
        let paper = c.peek(0xff4a, 1).map_or(144, |v| v[0] as usize).min(144);
        let mut covered = vec![false; 160 * 144];
        for o in objects.chunks(4) {
            let (top, left) = (o[0] as i32 - 16, o[1] as i32 - 8);
            for y in top.max(0)..(top + 16).min(144) {
                for x in left.max(0)..(left + 8).min(160) {
                    covered[y as usize * 160 + x as usize] = true;
                }
            }
        }
        self.screens += 1;
        for y in 0..paper {
            let (sx, sy, pal) = (w[t + y], w[t + 256 + y], w[t + 512 + y]);
            let v = (y as u8).wrapping_add(sy) as usize;
            let bad = (0..160).filter(|&x| !covered[y * 160 + x]).filter(|&x| {
                let u = (x as u8).wrapping_add(sx) as usize;
                let tile = video[0x1800 + v / 8 * 32 + u / 8];
                let at = (0x1000 + (tile as i8 as i32) * 16) as usize + v % 8 * 2;
                let bit = 7 - u % 8;
                let ink = (video[at] >> bit & 1) | (video[at + 1] >> bit & 1) << 1;
                pal >> (ink * 2) & 3 != seen[y * 160 + x]
            });
            let bad = bad.count();
            if bad > 0 {
                let x = s.at("wX") - 0xc000;
                self.bad_screens.push(format!(
                    "frame {}: place {} x {} line {y}: {bad} points",
                    c.frame,
                    w[s.at("wScene") - 0xc000],
                    u16::from_le_bytes([w[x], w[x + 1]])
                ));
                return;
            }
        }
    }
}
