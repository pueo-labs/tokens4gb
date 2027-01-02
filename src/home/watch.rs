//! Looks at every frame of a walk and says when the picture is not the one the
//! cartridge meant to show. Two things are checked, both against something the
//! cartridge did not work out itself or could not have noticed:
//!
//! - The palette of all 144 lines, against the hours painted in `places`, for
//!   the place, the position, the fade and the height of the paper.
//! - Object memory after the screen was drawn, against the list that was
//!   copied into it. The console can spoil object memory while it draws.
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
    /// Frames whose shading, and whose objects, were compared.
    pub shades: u64,
    pub objects: u64,
    /// Frames that were wrong, and the first of each kind in words.
    pub bad_shades: Vec<String>,
    pub bad_objects: Vec<String>,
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
}
