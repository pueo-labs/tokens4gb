//! Compare three actual DMG images. The probe prints nine diagnostic tiles
//! in the sky. The playable builds contain no diagnostic display.
use super::{
    Button::{self, *},
    Walk,
    trail::{FRAMES, Point},
};

impl Walk {
    pub(super) fn frame(&mut self, key: Option<Button>) {
        if let Some(k) = key {
            self.gb.press_button(k);
        }
        self.frames(1);
        if let Some(k) = key {
            self.gb.release_button(k);
        }
    }

    pub(super) fn glyph(&self, slot: usize) -> u8 {
        (0..26)
            .find(|letter| {
                let base = (usize::from(*letter) + 65) * 16;
                (0..8).all(|y| {
                    (0..8).all(|x| {
                        let i = base + 2 * y;
                        let bit = 7 - x;
                        self.screen.0[y * 160 + 8 * slot + x]
                            == (self.tiles[i] >> bit & 1) + 2 * (self.tiles[i + 1] >> bit & 1)
                    })
                })
            })
            .expect("missing probe tile")
    }
    fn mode(&self) -> u8 {
        self.glyph(3)
    }
    fn moves(&self) -> u8 {
        self.glyph(4) + 16 * self.glyph(5)
    }
}

fn offset(key: Option<Button>, live: &mut Walk, probe: &mut Walk) -> u8 {
    live.frame(key);
    probe.frame(key);
    assert!(
        live.screen.0[8 * 160..] == probe.screen.0[8 * 160..],
        "probe changed the visible game"
    );
    probe.glyph(0) + 144
}

fn second_input(i: usize, reeds: bool) -> Option<Button> {
    if [6, 10].contains(&i) {
        return Some(Select);
    }
    if !reeds {
        return match i {
            12..=30 if i.is_multiple_of(2) => Some(Right),
            32 | 44 => Some(A),
            34..=42 if i.is_multiple_of(2) => Some(Right),
            _ => None,
        };
    }
    match i {
        12 | 14 | 22 | 24 | 26 | 56 | 58 | 60 => Some(Right),
        16 | 18 | 20 => Some(Down),
        62 | 64 | 66 => Some(Up),
        68..=80 if i.is_multiple_of(2) => Some(Right),
        82 => Some(A),
        _ => None,
    }
}

// The old ring yields to either living sprite. Outside its opaque pixels
// the display must match the build without the trail, even inside the ring.
fn check_overlay(base: &Walk, live: &Walk, old: Point, visible: bool, met: bool) {
    let (x, y) = base.turtle();
    let overlaps = (x, y) == old || met && x.wrapping_sub(old.0) < 2 && y.wrapping_sub(old.1) < 2;
    if !visible || overlaps {
        assert!(base.screen.0 == live.screen.0, "unexpected trail pixels");
        return;
    }
    let px = 8 * usize::from(old.0);
    let py = 8 * usize::from(old.1);
    let mut expected = base.screen.0;
    for row in 0..8 {
        let i = 91 * 16 + 2 * row;
        for col in 0..8 {
            let bit = 7 - col;
            let shade = (live.tiles[i] >> bit & 1) + 2 * (live.tiles[i + 1] >> bit & 1);
            if shade != 0 {
                expected[(py + row) * 160 + px + col] = shade;
            }
        }
    }
    assert!(expected != base.screen.0, "invisible ring");
    assert!(live.screen.0 == expected, "unexpected trail pixels");
}

pub fn compare(name: &str, inputs: &[Option<Button>], raw: &[Point], moves: u8) {
    let mut live = Walk::load("trail");
    let mut probe = Walk::load("probe");
    let mut base = Walk::new();
    for w in [&mut live, &mut probe, &mut base] {
        w.frames(18);
    }
    let mut latest = 144;
    for (i, (&key, &point)) in inputs.iter().zip(raw).enumerate().skip(1) {
        base.frame(key);
        latest = latest.max(offset(key, &mut live, &mut probe));
        assert!(base.screen.0 == live.screen.0, "recording changed game");
        assert_eq!((probe.glyph(1), probe.glyph(2)), point);
        assert_eq!(probe.mode(), 0, "{name} at {i} moves {}", probe.moves());
    }
    assert_eq!(probe.moves(), moves);
    let reeds = name == "straight";
    for (i, &point) in raw.iter().enumerate() {
        let key = if i == 0 {
            Some(Select)
        } else {
            second_input(i, reeds)
        };
        base.frame(if i == 0 { Some(Start) } else { key });
        latest = latest.max(offset(key, &mut live, &mut probe));
        assert_eq!((probe.glyph(1), probe.glyph(2)), point, "{name} at {i}");
        let visible = !(6..10).contains(&i);
        assert_eq!(probe.mode(), if visible { 1 } else { 2 });
        let wait = if reeds {
            i.saturating_sub(25).min(30) as u8
        } else {
            0
        };
        assert_eq!(probe.glyph(6) + 16 * probe.glyph(7), wait);
        assert_eq!(probe.glyph(8), u8::from(wait == 30));
        check_overlay(&base, &live, point, visible, reeds && i >= 55);
        if reeds && i == 54 {
            live.card("A LIGHT IN REEDS", "STAY A MOMENT");
        }
        if reeds && i == 55 {
            live.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
        }
        if name == "reeds" && i == 44 {
            live.capture("previous");
        }
    }
    if reeds {
        live.card("YOU WAITED FOR ME", "WE CAME HOME");
    } else {
        live.card("THE BELL SWAYED", "THE LAKE ANSWERED");
    }
    offset(None, &mut live, &mut probe);
    assert_eq!(probe.mode(), 4);
    assert!(base.screen.0 == live.screen.0);
    println!("{name}: {FRAMES} replay positions, latest post-draw LY {latest}");
}

pub fn controls() {
    let mut w = Walk::load("probe");
    w.frames(18);
    let start = w.screen.0;
    w.walk(Select, 1);
    assert_eq!(w.mode(), 0);
    w.walk(Right, 15);
    w.walk(A, 1);
    w.walk(Select, 1);
    assert_eq!(w.mode(), 1);
    w.frame(Some(Start));
    assert_eq!(w.mode(), 0);
    assert_eq!(w.moves(), 0);
    w.tile(16, 72, 18, true);
    assert!(
        w.screen.0[160 * 8..] == start[160 * 8..],
        "Start left stale pixels"
    );
    w.frame(None);
    for _ in 0..43 {
        w.walk(Right, 1);
        w.walk(Left, 1);
    }
    w.walk(Right, 1);
    assert_eq!(w.moves(), 87);
    assert_eq!(w.mode(), 0);
    w.walk(Right, 1);
    assert_eq!(w.mode(), 3);
    w.walk(Right, 13);
    w.walk(A, 1);
    w.walk(Select, 1);
    w.card("WALK TOO LONG", "START  NEW WALK");
    w.walk(Start, 1);
    w.walk(Right, 15);
    w.walk(A, 1);
    w.frames(FRAMES);
    assert_eq!(w.mode(), 3);
    w.walk(Select, 1);
    w.card("WALK TOO LONG", "START  NEW WALK");
}
