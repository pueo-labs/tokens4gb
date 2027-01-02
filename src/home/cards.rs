//! Title lettering and the postcards.
use super::canvas::{Canvas, noise};
use super::places::moon;

type Stroke = &'static [(i32, i32)];

fn letter(ch: char) -> (i32, &'static [Stroke]) {
    match ch {
        'W' => (15, &[&[(0, 0), (3, 20), (7, 7), (11, 20), (15, 0)]]),
        'A' => (12, &[&[(0, 20), (6, 0), (12, 20)], &[(3, 13), (9, 13)]]),
        'L' => (8, &[&[(0, 0), (0, 20), (8, 20)]]),
        'K' => (10, &[&[(0, 0), (0, 20)], &[(10, 0), (1, 11), (10, 20)]]),
        'H' => (
            10,
            &[
                &[(0, 0), (0, 20)],
                &[(10, 0), (10, 20)],
                &[(0, 10), (10, 10)],
            ],
        ),
        'O' => (
            12,
            &[&[
                (4, 0),
                (8, 0),
                (12, 5),
                (12, 15),
                (8, 20),
                (4, 20),
                (0, 15),
                (0, 5),
                (4, 0),
            ]],
        ),
        'M' => (13, &[&[(0, 20), (1, 0), (6, 13), (12, 0), (13, 20)]]),
        'E' => (
            8,
            &[&[(8, 0), (0, 0), (0, 20), (8, 20)], &[(0, 10), (6, 10)]],
        ),
        _ => (5, &[]),
    }
}

fn brush(c: &mut Canvas, pts: Stroke, x: i32, y: i32, r: i32, col: u8) {
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()) * 2;
        for i in 0..=n {
            let px = x + a.0 + ((b.0 - a.0) * i + n / 2) / n.max(1);
            let py = y + a.1 + ((b.1 - a.1) * i + n / 2) / n.max(1);
            c.rect(px - r, py - r + 1, 2 * r + 1, 2 * r - 1, col);
            c.rect(px - r + 1, py - r, 2 * r - 1, 2 * r + 1, col);
        }
    }
}

/// Small text in the cartridge typeface, one shade, any position.
pub fn text(c: &mut Canvas, x: i32, y: i32, s: &str, col: u8) {
    let font = super::font::tiles();
    for (i, b) in s.bytes().enumerate() {
        let g = &font[(b as usize - 32) * 16..][..16];
        for v in 0..8 {
            for u in 0..8 {
                if g[v * 2] >> (7 - u) & 1 == 1 {
                    c.set(x + i as i32 * 8 + u, y + v as i32, col);
                }
            }
        }
    }
}

pub fn lettering(c: &mut Canvas) {
    text(c, 24, 13, "A Song for the", 0);
    for (word, x0, y) in [("WALK HOME", 13, 30)] {
        for pass in 0..2 {
            let mut x = x0;
            for ch in word.chars() {
                let (w, strokes) = letter(ch);
                for s in strokes {
                    if pass == 0 {
                        brush(c, s, x + 1, y + 2, 3, 3);
                    } else {
                        brush(c, s, x, y, 2, 0);
                    }
                }
                x += w + 5;
            }
        }
    }
}

pub const WIDTH: i32 = 128;
pub const HEIGHT: i32 = 80;

/// Picture surface with a continuous tone brush.
struct Pic(Canvas);

impl Pic {
    fn tone(&mut self, x: i32, y: i32, level: f32) {
        let l = level.clamp(0.0, 2.999);
        let b = l as u8;
        self.0.dith(x, y, b, b + 1, ((l - b as f32) * 16.0) as i32);
    }
    /// Vertical wash between two tones.
    fn wash(&mut self, y0: i32, y1: i32, a: f32, b: f32) {
        for y in y0..y1 {
            let t = (y - y0) as f32 / (y1 - y0).max(1) as f32;
            for x in 0..WIDTH {
                self.tone(x, y, a + (b - a) * t);
            }
        }
    }
    /// Lighten toward white around a point.
    fn glow(&mut self, cx: i32, cy: i32, r: i32) {
        for y in cy - r..=cy + r {
            for x in cx - r..=cx + r {
                let d = (((x - cx).pow(2) + (y - cy).pow(2)) as f32).sqrt() / r as f32;
                if d < 1.0 && x >= 0 && y >= 0 && x < WIDTH && y < HEIGHT {
                    let here = self.0.get(x, y) as f32;
                    self.tone(x, y, here * (d * d).max(0.02));
                }
            }
        }
    }
    fn stars(&mut self, seed: i32, n: i32, below: i32) {
        for i in 0..n {
            let (x, y) = (
                (noise(i, 1, seed) % WIDTH as u32) as i32,
                (noise(i, 2, seed) % below as u32) as i32,
            );
            self.0.set(x, y, 0);
            if i % 5 == 0 {
                for (u, v) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    self.0.set(x + u, y + v, 0);
                }
            }
        }
    }
    /// Water from `line` down: the picture above, squeezed, darkened and swaying.
    fn lake(&mut self, line: i32, dark: f32) {
        for y in line..HEIGHT {
            let k = y - line;
            let src = line - 1 - k * 3 / 2;
            let sway = ((k as f32 * 0.9).sin() * (1.0 + k as f32 * 0.09)).round() as i32;
            for x in 0..WIDTH {
                let c = self.0.get((x + sway).clamp(0, WIDTH - 1), src.max(0)) as f32;
                self.tone(x, y, if c < 1.0 { 0.15 + dark * 0.5 } else { c + dark });
            }
            if k % 5 == 2 {
                let x = (noise(k, 3, 8) % 90) as i32;
                self.0.rect(x, y, 18 + k / 2, 1, 1);
            }
        }
    }
    fn hills(&mut self, base: i32, high: i32, seed: f32, c: u8) {
        for x in 0..WIDTH {
            let t = x as f32 / 20.0 + seed;
            let h = (t.sin() * 0.5 + (t * 0.43 + 1.0).sin() * 0.5 + 1.0) * 0.5;
            let top = base - (h * high as f32) as i32;
            self.0.rect(x, top, 1, base - top, c);
        }
    }
    /// A sprite at twice its size, with the corners smoothed.
    fn big(&mut self, x: i32, y: i32, name: &str, flip: bool) {
        // A key shade no sprite uses marks what is clear.
        let mut s = Canvas::new(18, 18, 9);
        super::sprites::stamp(&mut s, 1, 1, name, flip);
        for v in 0..16 {
            for u in 0..16 {
                let at = |i: i32, j: i32| s.px[((v + 1 + j) * 18 + u + 1 + i) as usize];
                let (p, n, e, w, so) = (at(0, 0), at(0, -1), at(1, 0), at(-1, 0), at(0, 1));
                let q = [
                    if w == n && w != so && n != e { n } else { p },
                    if n == e && n != w && e != so { e } else { p },
                    if so == w && so != e && w != n { w } else { p },
                    if e == so && e != n && so != w { so } else { p },
                ];
                for (i, c) in q.iter().enumerate() {
                    if *c != 9 {
                        self.0
                            .set(x + u * 2 + i as i32 % 2, y + v * 2 + i as i32 / 2, *c);
                    }
                }
            }
        }
    }
    fn small(&mut self, x: i32, y: i32, name: &str, flip: bool) {
        super::sprites::stamp(&mut self.0, x, y, name, flip);
    }
    fn planks(&mut self, y: i32, h: i32) {
        self.0.rect(0, y, WIDTH, h, 0);
        self.0.rect(0, y, WIDTH, 1, 3);
        for x in (0..WIDTH).step_by(12) {
            self.0.rect(x, y, 1, h, 3);
        }
        self.0.rect(0, y + h - 2, WIDTH, 2, 3);
    }
    fn grass(&mut self, y: i32, seed: i32) {
        self.0.rect(0, y, WIDTH, HEIGHT - y, 3);
        for x in 0..WIDTH {
            let h = 2 + (noise(x, 1, seed) % 8) as i32;
            let lean = (noise(x, 2, seed) % 3) as i32 - 1;
            self.0.line((x, y), (x + lean, y - h), 3);
        }
    }
    fn reeds(&mut self, x: i32, y: i32, h: i32, c: u8) {
        self.0.thick((x, y), (x + 2, y - h), c);
        self.0.rect(x + 1, y - h - 2, 4, 11, c);
        self.0.rect(x + 2, y - h - 6, 1, 4, c);
        self.0.line((x, y - 4), (x - 7, y - h / 2 - 5), c);
        self.0.line((x + 1, y - 4), (x - 6, y - h / 2 - 5), c);
    }
    fn note(&mut self, x: i32, y: i32, c: u8) {
        self.0.oval(x, y, 3, 2, c);
        self.0.rect(x + 2, y - 12, 2, 12, c);
        self.0.poly(
            &[
                (x + 4, y - 12),
                (x + 10, y - 8),
                (x + 10, y - 4),
                (x + 4, y - 8),
            ],
            c,
        );
    }
    fn bench(&mut self, x: i32, y: i32) {
        self.0.rect(x, y - 24, 52, 5, 3);
        self.0.rect(x + 1, y - 23, 50, 1, 1);
        self.0.rect(x, y - 16, 52, 4, 3);
        self.0.rect(x - 2, y - 9, 56, 4, 3);
        self.0.rect(x - 1, y - 9, 54, 1, 0);
        for p in [3, 46] {
            self.0.rect(x + p, y - 24, 3, 24, 3);
        }
    }
    fn house(&mut self, x: i32, y: i32) {
        self.0.poly(
            &[
                (x - 4, y - 12),
                (x + 6, y - 21),
                (x + 32, y - 21),
                (x + 42, y - 12),
            ],
            3,
        );
        self.0.rect(x, y - 12, 38, 12, 3);
        for w in [4, 27] {
            self.0.rect(x + w, y - 9, 7, 5, 0);
        }
        self.0.rect(x + 16, y - 10, 6, 10, 0);
        self.0.rect(x + 28, y - 26, 4, 6, 3);
    }
}

pub struct Card {
    pub name: &'static str,
    pub art: Canvas,
}

type Paint = fn(&mut Pic);

/// Order matches the card numbers in `story.asm`.
const CARDS: [(&str, Paint); 27] = [
    ("bell", |p| {
        p.wash(0, 46, 2.7, 0.9);
        p.stars(3, 16, 30);
        p.hills(46, 12, 0.4, 2);
        p.0.rect(0, 44, WIDTH, 3, 3);
        p.glow(104, 41, 13);
        p.0.rect(102, 39, 4, 5, 3);
        p.0.rect(103, 40, 2, 2, 0);
        p.lake(47, 0.7);
        for r in [14, 23, 32] {
            for a in -9..=9 {
                let t = a as f32 / 14.0;
                let (x, y) = (42.0 + r as f32 * t.cos(), 28.0 + r as f32 * t.sin());
                p.0.rect(x as i32, y as i32, 2, 1, 0);
            }
        }
        p.0.rect(0, 4, 58, 5, 3);
        p.0.rect(1, 5, 56, 1, 2);
        p.0.rect(8, 4, 5, 76, 3);
        p.0.rect(9, 9, 1, 71, 2);
        p.0.rect(31, 9, 4, 5, 3);
        p.0.poly(
            &[(27, 13), (39, 13), (45, 34), (49, 41), (17, 41), (21, 34)],
            3,
        );
        p.0.poly(&[(28, 16), (32, 16), (28, 37), (23, 37)], 0);
        p.0.poly(&[(33, 16), (35, 16), (35, 37), (30, 37)], 2);
        p.0.oval(33, 43, 4, 3, 3);
        p.planks(72, 8);
    }),
    ("stones", |p| {
        p.wash(0, 30, 2.5, 0.7);
        moon(&mut p.0, 100, 13, 8);
        p.stars(9, 10, 20);
        p.hills(31, 9, 2.0, 2);
        p.lake(31, 0.6);
        for (i, x, y) in [
            (0, 22, 70),
            (1, 52, 58),
            (2, 75, 49),
            (3, 92, 43),
            (4, 105, 39),
        ] {
            let r = 17 - i * 3;
            for k in 0..3 {
                let (rx, ry) = (r - k * 5, (r - k * 5) / 4);
                if rx > 2 {
                    for a in 0..80 {
                        let t = a as f32 / 80.0 * std::f32::consts::TAU;
                        let (u, v) = (
                            x as f32 + rx as f32 * t.cos(),
                            y as f32 + ry as f32 * t.sin(),
                        );
                        p.0.set(u as i32, v as i32, if t < 3.2 { 3 } else { 0 });
                    }
                }
            }
        }
        for i in 0..14 {
            let t = i as f32 / 13.0;
            let y = 34.0 - (t * std::f32::consts::PI).sin() * 7.0 + t * 1.0;
            p.0.set((106.0 + t * 12.0) as i32, y as i32, 0);
        }
        p.0.oval(118, 33, 4, 2, 3);
        p.0.rect(116, 32, 3, 1, 1);
    }),
    ("moon", |p| {
        p.wash(0, 44, 2.9, 1.2);
        p.stars(21, 22, 36);
        p.glow(82, 20, 30);
        moon(&mut p.0, 82, 20, 14);
        p.hills(44, 8, 4.0, 3);
        p.lake(44, 0.8);
        // The fish, and what it disturbed.
        p.0.poly(
            &[
                (33, 50),
                (41, 40),
                (48, 39),
                (52, 43),
                (46, 47),
                (40, 54),
                (38, 60),
                (31, 60),
            ],
            3,
        );
        p.0.poly(&[(40, 46), (46, 42), (49, 43), (43, 48)], 0);
        p.0.set(48, 42, 3);
        for (x, y, w) in [(20, 64, 26), (14, 68, 40), (24, 72, 24)] {
            p.0.rect(x, y, w, 1, 0);
        }
        for (x, y) in [(26, 56), (54, 57), (50, 52), (22, 60)] {
            p.0.rect(x, y, 2, 2, 0);
        }
    }),
    ("lights", |p| {
        p.wash(0, 80, 2.9, 1.6);
        p.stars(33, 12, 26);
        for (x, y, r) in [
            (30, 26, 15),
            (92, 18, 12),
            (66, 40, 19),
            (108, 46, 12),
            (14, 52, 10),
        ] {
            p.glow(x, y, r);
            p.0.disc(x, y, r / 6, 0);
        }
        for (x, h) in [
            (4, 52),
            (18, 40),
            (40, 58),
            (84, 50),
            (101, 62),
            (120, 44),
            (52, 34),
        ] {
            p.reeds(x, 74, h, 3);
        }
        p.0.oval(66, 70, 34, 7, 3);
        p.0.oval(64, 67, 30, 5, 2);
        p.big(49, 36, "TURTLE_UP", false);
        p.0.rect(0, 76, WIDTH, 4, 3);
    }),
    ("frogs", |p| {
        p.wash(0, 58, 2.4, 0.8);
        moon(&mut p.0, 64, 20, 15);
        for (x, h) in [(6, 50), (118, 46), (106, 34)] {
            p.reeds(x, 66, h, 3);
        }
        p.0.rect(0, 62, WIDTH, 8, 3);
        p.0.rect(2, 63, 124, 1, 1);
        p.0.rect(0, 66, 120, 1, 2);
        p.big(0, 30, "SPR_FROG", false);
        p.big(31, 30, "SPR_FROG_SING", false);
        p.big(62, 30, "SPR_FROG", false);
        p.big(95, 30, "TURTLE_UP", true);
        for (x, y) in [(38, 18), (74, 24), (92, 14)] {
            p.note(x, y, 3);
        }
        p.wash(70, 80, 1.4, 2.4);
    }),
    ("boat", |p| {
        p.wash(0, 42, 2.9, 1.1);
        p.stars(44, 24, 34);
        p.hills(42, 6, 1.0, 3);
        p.0.poly(&[(60, 6), (38, 40), (60, 40)], 0);
        p.0.poly(&[(62, 6), (62, 40), (84, 40)], 1);
        p.0.line((61, 5), (61, 41), 3);
        p.0.line((60, 6), (37, 41), 3);
        p.0.line((62, 6), (85, 41), 3);
        p.0.poly(
            &[(14, 36), (36, 42), (88, 42), (110, 36), (92, 56), (32, 56)],
            0,
        );
        p.0.poly(&[(61, 42), (88, 42), (110, 36), (92, 56), (61, 56)], 1);
        for w in [
            [(14, 36), (36, 42)],
            [(36, 42), (88, 42)],
            [(88, 42), (110, 36)],
            [(110, 36), (92, 56)],
            [(92, 56), (32, 56)],
            [(32, 56), (14, 36)],
        ] {
            p.0.thick(w[0], w[1], 3);
        }
        for i in 0..4 {
            p.0.rect(40 + i * 4, 46 + i * 2, 16 - i * 2, 1, 2);
        }
        p.lake(56, 0.7);
    }),
    ("train", |p| {
        p.wash(0, 80, 2.9, 2.2);
        p.0.rect(0, 8, WIDTH, 52, 3);
        p.0.rect(0, 10, WIDTH, 2, 2);
        p.0.rect(0, 50, WIDTH, 2, 2);
        for x in [4, 47, 90] {
            p.0.rect(x, 16, 36, 30, 2);
            p.0.rect(x + 2, 18, 32, 26, 0);
            p.0.rect(x + 2, 18, 32, 4, 1);
        }
        // An empty seat, a hand, a lamp.
        p.0.rect(8, 34, 14, 10, 2);
        p.0.rect(8, 30, 5, 14, 2);
        p.0.poly(
            &[
                (61, 44),
                (60, 34),
                (57, 30),
                (59, 28),
                (63, 31),
                (63, 22),
                (66, 22),
                (67, 29),
                (68, 21),
                (71, 21),
                (71, 29),
                (73, 23),
                (76, 24),
                (74, 33),
                (73, 44),
            ],
            3,
        );
        p.0.rect(106, 22, 4, 8, 3);
        p.0.poly(&[(102, 36), (105, 29), (111, 29), (114, 36)], 2);
        for x in [22, 50, 98] {
            p.0.disc(x, 62, 7, 3);
            p.0.disc(x, 62, 3, 1);
        }
        p.0.rect(0, 69, WIDTH, 2, 0);
        p.0.rect(0, 71, WIDTH, 9, 3);
        p.small(28, 54, "TURTLE_UP", false);
    }),
    ("lamp", |p| {
        p.wash(0, 70, 2.9, 2.0);
        p.stars(61, 14, 40);
        p.glow(80, 24, 30);
        for (u, v) in [(44, 8), (40, 24), (46, 42), (118, 10), (122, 26), (114, 44)] {
            p.0.line((80 + (u - 80) * 5 / 8, 24 + (v - 24) * 5 / 8), (u, v), 0);
        }
        p.0.rect(76, 34, 8, 46, 3);
        p.0.rect(78, 40, 1, 40, 2);
        p.0.rect(68, 10, 24, 28, 3);
        p.0.poly(&[(66, 10), (74, 3), (86, 3), (94, 10)], 3);
        p.0.disc(80, 24, 9, 0);
        p.0.disc(80, 24, 5, 1);
        p.0.disc(78, 22, 2, 0);
        p.0.rect(0, 72, WIDTH, 8, 3);
        p.0.rect(0, 71, WIDTH, 1, 0);
        p.big(16, 40, "SPR_MOLE_WAVE", false);
    }),
    ("mitten", |p| {
        p.wash(0, 80, 2.2, 1.2);
        for y in (0..60).step_by(12) {
            p.0.rect(0, y, WIDTH, 1, 3);
        }
        p.0.rect(0, 50, WIDTH, 12, 0);
        p.0.rect(0, 50, WIDTH, 2, 3);
        p.0.rect(0, 56, WIDTH, 1, 1);
        p.0.rect(0, 62, WIDTH, 3, 3);
        p.0.rect(12, 65, 8, 15, 3);
        p.0.rect(106, 65, 8, 15, 3);
        p.0.oval(66, 53, 30, 3, 2);
        // Knitted, and a little squashed.
        p.0.oval(60, 27, 18, 17, 3);
        p.0.oval(60, 27, 16, 15, 1);
        p.0.oval(83, 32, 10, 6, 3);
        p.0.oval(83, 32, 8, 4, 1);
        p.0.rect(70, 27, 8, 9, 1);
        p.0.rect(42, 38, 36, 14, 3);
        p.0.rect(44, 40, 32, 10, 0);
        for x in (46..76).step_by(5) {
            p.0.rect(x, 40, 2, 10, 2);
        }
        for (x, y) in [
            (50, 20),
            (60, 20),
            (70, 22),
            (55, 28),
            (65, 28),
            (50, 34),
            (60, 35),
        ] {
            p.0.line((x - 2, y), (x, y + 2), 3);
            p.0.line((x, y + 2), (x + 2, y), 3);
        }
    }),
    ("apples", |p| {
        p.wash(0, 80, 2.3, 0.8);
        moon(&mut p.0, 22, 18, 9);
        for (x, y, r) in [
            (70, 2, 20),
            (96, 8, 22),
            (122, 4, 22),
            (48, 0, 13),
            (110, 24, 12),
        ] {
            p.0.disc(x, y, r + 2, 3);
        }
        for (x, y, r) in [
            (70, 1, 19),
            (96, 7, 21),
            (122, 3, 21),
            (48, 0, 11),
            (110, 22, 11),
        ] {
            p.0.disc(x, y, r, 2);
        }
        for i in 0..40 {
            let (x, y) = (
                42 + (noise(i, 1, 17) % 84) as i32,
                (noise(i, 2, 17) % 28) as i32,
            );
            if p.0.get(x, y) == 2 && p.0.get(x + 3, y + 1) == 2 {
                p.0.rect(x, y, 3, 1, 3);
                p.0.set(x + 1, y + 1, 1);
            }
        }
        for (x, y) in [(64, 14), (88, 22), (106, 12), (76, 40), (54, 54), (98, 48)] {
            p.0.disc(x, y, 5, 3);
            p.0.disc(x, y, 3, 1);
            p.0.rect(x - 2, y - 2, 2, 2, 0);
            p.0.rect(x, y - 7, 1, 3, 3);
        }
        p.grass(72, 5);
        p.big(10, 42, "TURTLE_UP", false);
        p.0.disc(88, 71, 4, 3);
        p.0.disc(88, 71, 2, 1);
    }),
    ("pair", |p| {
        p.wash(0, 66, 1.6, 0.3);
        for x in (4..WIDTH).step_by(16) {
            p.0.rect(x, 34, 7, 34, 2);
            p.0.poly(&[(x, 34), (x + 3, 29), (x + 7, 34)], 2);
        }
        p.0.rect(0, 42, WIDTH, 3, 2);
        p.grass(68, 12);
        p.big(34, 37, "SPR_HEDGEHOG", false);
        p.0.thick((60, 52), (72, 40), 3);
        p.0.thick((62, 58), (82, 52), 3);
        for (x, y) in [(76, 32), (88, 46)] {
            p.0.oval(x, y, 6, 7, 3);
            p.0.oval(x, y, 4, 5, 1);
            p.0.oval(x + 6, y + 2, 3, 3, 3);
            p.0.oval(x + 5, y + 2, 2, 1, 1);
            p.0.rect(x - 6, y + 6, 12, 5, 3);
            p.0.rect(x - 5, y + 7, 10, 2, 0);
        }
        for (x, y) in [(20, 16), (104, 18)] {
            p.note(x, y, 3);
        }
    }),
    ("swing", |p| {
        p.wash(0, 80, 2.6, 0.7);
        moon(&mut p.0, 104, 14, 8);
        p.stars(71, 14, 30);
        p.hills(66, 14, 5.0, 2);
        p.0.rect(0, 64, WIDTH, 16, 3);
        p.glow(98, 62, 9);
        p.0.rect(95, 60, 6, 4, 3);
        p.0.rect(97, 61, 2, 2, 0);
        p.0.rect(0, 0, 60, 7, 3);
        p.0.rect(0, 0, 14, 80, 3);
        p.0.rect(4, 7, 2, 70, 2);
        for i in 0..9 {
            p.0.disc(i * 9, 2, 6, 3);
            p.0.disc(i * 9, 0, 4, 2);
        }
        p.0.line((30, 7), (72, 46), 3);
        p.0.line((52, 7), (94, 38), 3);
        p.0.poly(&[(68, 46), (98, 36), (99, 40), (70, 50)], 3);
        p.big(68, 12, "TURTLE_SIT", false);
        p.0.line((94, 38), (88, 24), 3);
        for (x, y) in [(44, 50), (50, 56), (38, 44)] {
            p.0.line((x, y), (x + 9, y + 5), 0);
        }
    }),
    ("stars", |p| {
        // All four of the figures that wander, since any of them may be the one.
        p.wash(0, 80, 2.95, 2.3);
        p.stars(81, 30, 66);
        for (fig, (x, y)) in FIGURES
            .iter()
            .zip([(30, 20), (78, 22), (106, 46), (64, 52)])
        {
            let at = |i: usize| (x + fig.0[i].0 * 5 / 9, y + fig.0[i].1 * 5 / 9);
            for (a, b) in fig.1 {
                p.0.line(at(*a), at(*b), 1);
            }
            for i in 0..fig.0.len() {
                let (x, y) = at(i);
                p.0.rect(x - 1, y - 1, 3, 3, 0);
            }
        }
        p.hills(80, 8, 0.0, 3);
        p.0.poly(&[(4, 66), (30, 52), (34, 59), (8, 72)], 3);
        p.0.line((8, 67), (30, 55), 1);
        p.0.thick((16, 66), (8, 80), 3);
        p.0.thick((18, 66), (26, 80), 3);
    }),
    ("mill", |p| {
        p.wash(0, 80, 2.8, 0.9);
        p.stars(91, 20, 40);
        moon(&mut p.0, 24, 18, 9);
        p.0.poly(&[(64, 72), (72, 30), (92, 30), (100, 72)], 3);
        p.0.poly(&[(68, 72), (75, 33), (81, 33), (78, 72)], 2);
        p.0.poly(&[(69, 31), (82, 20), (95, 31)], 3);
        p.0.rect(84, 52, 7, 9, 0);
        p.0.rect(87, 52, 1, 9, 3);
        for a in 0..4 {
            let t = a as f32 * std::f32::consts::FRAC_PI_2 + 0.5;
            let (dx, dy) = (t.cos(), t.sin());
            let at = |u: f32, v: f32| {
                (
                    (82.0 + dx * u - dy * v).round() as i32,
                    (30.0 + dy * u + dx * v).round() as i32,
                )
            };
            p.0.poly(
                &[at(8.0, 0.0), at(37.0, 0.0), at(37.0, 9.0), at(8.0, 9.0)],
                3,
            );
            p.0.poly(
                &[at(10.0, 2.0), at(35.0, 2.0), at(35.0, 7.0), at(10.0, 7.0)],
                0,
            );
            for u in [16.0, 22.0, 28.0] {
                p.0.line(at(u, 1.0), at(u, 8.0), 3);
            }
            p.0.thick(at(0.0, 0.0), at(37.0, 0.0), 3);
        }
        p.0.disc(82, 30, 3, 3);
        p.0.disc(82, 30, 1, 0);
        p.grass(72, 31);
        p.small(22, 57, "TURTLE_SIT", false);
    }),
    ("meteors", |p| {
        p.wash(0, 80, 2.95, 1.7);
        p.stars(101, 34, 56);
        for (x, y, n) in [
            (96, 4, 40),
            (58, 10, 30),
            (120, 26, 34),
            (36, 2, 20),
            (74, 34, 22),
        ] {
            for i in 0..n {
                let (px, py) = (x - i, y + i * 5 / 8);
                let w = 1 + (i * 3 / n);
                p.0.rect(px, py, 1, w, if i < n / 3 { 1 } else { 0 });
            }
            p.0.disc(x - n, y + n * 5 / 8 + 1, 2, 0);
        }
        p.hills(80, 20, 3.4, 3);
        p.grass(74, 41);
        for x in 40..88 {
            for y in 68..73 {
                p.0.set(x, y, if (x + y) / 4 % 2 == 0 { 0 } else { 3 });
            }
        }
        p.small(56, 53, "TURTLE_UP", false);
    }),
    ("door", |p| {
        p.wash(0, 80, 2.9, 2.6);
        for y in (0..66).step_by(8) {
            p.0.rect(0, y, WIDTH, 1, 3);
        }
        p.0.rect(38, 4, 52, 62, 3);
        p.0.rect(42, 8, 44, 58, 0);
        p.0.rect(42, 8, 44, 6, 1);
        // A kettle on the stove, a long way in.
        p.0.rect(68, 40, 16, 3, 2);
        p.0.rect(72, 32, 9, 8, 2);
        p.0.rect(75, 29, 3, 3, 2);
        p.0.line((81, 34), (84, 31), 2);
        p.planks(66, 14);
        p.0.poly(&[(42, 67), (86, 67), (104, 80), (24, 80)], 0);
        for x in [34, 52, 70, 88] {
            p.0.line((64 + (x - 64) / 2, 67), (x, 79), 1);
        }
        p.big(46, 35, "SPR_NAN", false);
        p.big(2, 45, "TURTLE", false);
        for (x, y) in [(18, 20), (106, 20)] {
            p.0.rect(x - 4, y - 5, 9, 13, 3);
            p.0.rect(x - 2, y - 3, 5, 9, 0);
        }
    }),
    ("jetty", |p| {
        p.wash(0, 34, 2.9, 1.0);
        p.stars(111, 18, 26);
        p.glow(64, 16, 24);
        moon(&mut p.0, 64, 16, 10);
        p.hills(34, 7, 2.6, 3);
        p.lake(34, 0.7);
        p.0.poly(&[(60, 42), (69, 42), (100, 80), (28, 80)], 0);
        p.0.line((60, 42), (28, 80), 3);
        p.0.line((69, 42), (100, 80), 3);
        for (i, y) in [43, 45, 48, 52, 57, 63, 71].iter().enumerate() {
            let w = (y - 42) * 32 / 38;
            p.0.rect(60 - w, *y, 9 + 2 * w, 1 + i as i32 / 5, 3);
        }
        for (x, y, h) in [(56, 48, 8), (72, 48, 8), (44, 62, 14), (84, 62, 14)] {
            p.0.rect(x, y - h, 3, h + 3, 3);
            p.0.rect(x, y - h, 1, h, 1);
        }
        p.small(57, 31, "TURTLE", false);
    }),
    ("minute", |p| {
        p.wash(0, 52, 2.8, 1.2);
        p.stars(121, 18, 30);
        p.hills(52, 14, 1.7, 2);
        p.glow(104, 44, 20);
        p.house(85, 52);
        p.lake(52, 0.7);
        p.0.rect(0, 70, 76, 10, 3);
        p.0.rect(0, 69, 76, 1, 0);
        p.bench(12, 69);
        p.big(22, 32, "TURTLE_SIT", false);
    }),
    ("company", |p| {
        p.wash(0, 80, 2.9, 1.9);
        p.stars(131, 16, 30);
        p.glow(88, 26, 34);
        p.0.disc(88, 26, 11, 3);
        p.0.disc(88, 26, 9, 0);
        p.0.rect(84, 23, 2, 5, 3);
        p.0.rect(90, 23, 2, 5, 3);
        for a in 0..8 {
            let t = a as f32 * std::f32::consts::FRAC_PI_4 + 0.2;
            let at = |r: f32| ((88.0 + r * t.cos()) as i32, (26.0 + r * t.sin()) as i32);
            p.0.thick(at(15.0), at(20.0), 0);
        }
        p.planks(70, 10);
        p.big(28, 38, "TURTLE_UP", false);
    }),
    ("corners", |p| {
        p.wash(0, 80, 1.8, 1.8);
        for (i, x) in [8, 36, 64, 92].iter().enumerate() {
            let up = if i % 2 == 0 { 0 } else { 5 };
            p.0.poly(
                &[
                    (*x, 6 + up),
                    (x + 28, 11 - up),
                    (x + 28, 75 - up),
                    (*x, 70 + up),
                ],
                if i % 2 == 0 { 0 } else { 1 },
            );
            p.0.line((*x, 6 + up), (*x, 70 + up), 3);
            p.0.line((*x, 6 + up), (x + 28, 11 - up), 3);
            p.0.line((*x, 70 + up), (x + 28, 75 - up), 3);
        }
        p.0.line((120, 11), (120, 75), 3);
        let route = [
            (18, 58),
            (34, 48),
            (48, 56),
            (62, 40),
            (80, 44),
            (94, 26),
            (110, 22),
        ];
        for w in route.windows(2) {
            for i in (0..8).step_by(2) {
                let at = |k: i32| {
                    (
                        w[0].0 + (w[1].0 - w[0].0) * k / 8,
                        w[0].1 + (w[1].1 - w[0].1) * k / 8,
                    )
                };
                p.0.thick(at(i), at(i + 1), 3);
            }
        }
        for (x, y) in [(34, 48), (62, 40), (94, 26)] {
            p.0.disc(x, y - 6, 6, 3);
            p.0.disc(x, y - 6, 4, 0);
            p.0.line((x - 2, y - 6), (x, y - 4), 3);
            p.0.line((x, y - 4), (x + 3, y - 9), 3);
        }
        p.small(10, 54, "TURTLE", false);
    }),
    ("seats", |p| {
        p.wash(0, 80, 2.8, 1.3);
        p.stars(141, 12, 20);
        for (i, x) in [3, 28, 53, 78, 103].iter().enumerate() {
            let y = 62 - [0, 9, 14, 9, 0][i];
            p.0.rect(x - 1, y, 24, 3, 3);
            p.0.rect(*x, y, 22, 1, 0);
            p.0.rect(x + 2, y + 3, 2, 80 - y, 3);
            p.0.rect(x + 18, y + 3, 2, 80 - y, 3);
            p.small(x + 3, y - 16, "TURTLE_SIT", false);
            moon(&mut p.0, x + 11, y - 30, 4);
            if i < 4 {
                p.0.disc(x + 14 + i as i32, y - 31, 3 - i as i32 / 2, 2);
            }
        }
    }),
    ("same", |p| {
        p.wash(0, 80, 0.3, 0.9);
        for top in [10, 48] {
            for i in 0..5 {
                p.0.rect(6, top + i * 5, 116, 1, 2);
            }
            p.0.rect(6, top, 1, 21, 3);
            p.0.rect(121, top, 1, 21, 3);
            for (i, n) in [4, 2, 0, 1, 3, 2].iter().enumerate() {
                p.note(18 + i as i32 * 18, top + 2 + n * 5, 3);
            }
        }
        moon(&mut p.0, 118, 38, 0);
        p.0.rect(30, 39, 68, 1, 1);
    }),
    ("late", |p| {
        p.wash(0, 62, 2.8, 1.5);
        p.stars(151, 14, 30);
        p.hills(62, 10, 0.8, 2);
        p.glow(104, 52, 20);
        p.house(85, 62);
        p.0.rect(0, 62, WIDTH, 18, 3);
        p.0.rect(0, 62, WIDTH, 1, 0);
        p.big(34, 35, "TURTLE", false);
        for (x, y, n) in [(2, 42, 26), (8, 48, 22), (0, 54, 28), (12, 59, 16)] {
            p.0.rect(x, y, n, 2, 0);
        }
        for (x, y) in [(24, 64), (14, 66), (6, 65)] {
            p.0.oval(x, y, 4, 2, 1);
        }
    }),
    ("whole", |p| {
        p.wash(0, 40, 2.95, 1.6);
        p.stars(161, 26, 32);
        p.hills(40, 6, 3.1, 3);
        for (i, x) in [12, 32, 52, 74, 95, 115].iter().enumerate() {
            let y = 36 + [2, -3, 1, -2, 2, -1][i];
            p.glow(*x, y, 11);
            p.0.rect(x - 4, y - 7, 9, 11, 3);
            p.0.rect(x - 3, y - 6, 7, 9, 0);
            p.0.rect(x - 6, y + 4, 13, 3, 3);
            p.note(x - 2, y - 14 - (i as i32 % 2) * 5, 0);
        }
        p.lake(44, 0.5);
    }),
    ("swan", |p| {
        p.wash(0, 30, 2.9, 1.4);
        p.stars(171, 16, 22);
        p.hills(30, 8, 1.2, 3);
        p.lake(30, 0.5);
        // Calm water round a large white bird, and a cap on the far bridge.
        p.glow(70, 56, 30);
        p.0.oval(74, 58, 28, 12, 3);
        p.0.oval(74, 58, 26, 10, 0);
        p.0.poly(&[(88, 52), (108, 40), (102, 62)], 3);
        p.0.poly(&[(88, 53), (105, 43), (100, 60)], 0);
        p.0.line((66, 56), (92, 60), 1);
        p.0.line((70, 62), (90, 64), 1);
        let neck = [(54, 56), (48, 50), (45, 43), (45, 36), (47, 29), (50, 22)];
        for (fat, shade) in [(5, 3), (3, 0)] {
            for w in neck.windows(2) {
                for t in 0..6 {
                    let mid = |a: i32, b: i32| a + (b - a) * t / 6;
                    p.0.disc(mid(w[0].0, w[1].0), mid(w[0].1, w[1].1), fat, shade);
                }
            }
            p.0.disc(50, 21, fat + 2, shade);
        }
        p.0.disc(50, 21, 5, 0);
        p.0.poly(&[(44, 20), (34, 25), (45, 26)], 3);
        p.0.rect(47, 19, 2, 2, 3);
        for (x, y, n) in [(30, 70, 40), (62, 73, 44), (48, 76, 30), (104, 68, 14)] {
            p.0.rect(x, y, n, 1, 0);
        }
        p.small(108, 14, "SPR_HERON", false);
        p.small(108, -2, "SPR_HERON_TOP", false);
    }),
    ("post", |p| {
        // The back of a card: a stamp, an address in slow writing, a trail.
        p.wash(0, 80, 2.0, 1.6);
        p.0.rect(10, 8, 108, 64, 3);
        p.0.rect(11, 9, 106, 62, 0);
        p.0.rect(64, 14, 1, 52, 2);
        p.0.rect(94, 13, 19, 19, 3);
        p.0.rect(95, 14, 17, 17, 1);
        p.small(95, 13, "SPR_BOAT", false);
        for (x, r) in [(86, 9), (86, 7)] {
            for a in 0..40 {
                let t = a as f32 * std::f32::consts::TAU / 40.0;
                p.0.set(
                    x + (r as f32 * t.cos()) as i32,
                    24 + (r as f32 * t.sin()) as i32,
                    2,
                );
            }
        }
        for (y, n) in [(40, 40), (48, 34), (56, 22)] {
            for x in 0..n {
                let up = ((x as f32 * 0.9).sin() * 1.6) as i32;
                p.0.set(71 + x, y + up, 3);
            }
        }
        for (y, n) in [(18, 42), (26, 36), (34, 44), (42, 28)] {
            for x in 0..n {
                let up = ((x as f32 * 0.7).sin() * 1.8) as i32;
                p.0.set(16 + x, y + up, 3);
            }
        }
        for x in 11..96 {
            let y = 62 + ((x as f32 * 0.09).sin() * 3.0) as i32;
            p.0.rect(x, y, 1, 4, 1);
            p.0.set(x, y, 2);
        }
        p.small(94, 53, "SPR_MOSS", true);
    }),
    ("back", |p| {
        p.wash(0, 54, 2.8, 0.9);
        p.stars(181, 14, 24);
        p.hills(54, 12, 2.2, 2);
        p.glow(100, 44, 22);
        p.house(85, 56);
        p.0.rect(0, 56, WIDTH, 24, 3);
        // A long bright trail from the edge of the card to the step.
        for x in 0..88 {
            let y = 70 + ((x as f32 * 0.08).sin() * 4.0) as i32;
            p.0.rect(x, y, 1, 3, if x % 7 == 3 { 1 } else { 0 });
        }
        p.0.rect(96, 54, 20, 4, 0);
        p.0.rect(92, 58, 28, 4, 1);
        p.big(70, 40, "SPR_MOSS", true);
    }),
];

pub fn all() -> Vec<Card> {
    CARDS
        .iter()
        .map(|(name, paint)| {
            let mut p = Pic(Canvas::new(WIDTH, HEIGHT, 0));
            paint(&mut p);
            p.0.frame(0, 0, WIDTH, HEIGHT, 3);
            Card { name, art: p.0 }
        })
        .collect()
}

// ---- the telescope's sky --------------------------------------------------

type Figure = (&'static [(i32, i32)], &'static [(usize, usize)]);

const FIGURES: [Figure; 4] = [
    // turtle
    (
        &[
            (-26, 8),
            (-18, -8),
            (0, -16),
            (14, -9),
            (20, 6),
            (32, -4),
            (30, 8),
            (-16, 16),
            (12, 16),
        ],
        &[
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 4),
            (4, 0),
            (4, 5),
            (5, 6),
            (6, 4),
            (0, 7),
            (4, 8),
        ],
    ),
    // heron
    (
        &[
            (-28, -22),
            (-10, -24),
            (-4, -10),
            (4, 0),
            (26, 6),
            (8, 10),
            (6, 28),
        ],
        &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 3), (5, 6)],
    ),
    // kettle
    (
        &[
            (-16, 16),
            (-20, -4),
            (14, -4),
            (18, 16),
            (-32, -8),
            (-12, -22),
            (10, -22),
        ],
        &[
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (1, 4),
            (1, 5),
            (5, 6),
            (6, 2),
        ],
    ),
    // boat
    (
        &[
            (-28, 8),
            (-16, 20),
            (18, 20),
            (28, 8),
            (0, 8),
            (0, -26),
            (20, 2),
        ],
        &[(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 4)],
    ),
];
pub const TARGETS: [(i32, i32); 4] = [(188, 60), (58, 66), (196, 188), (64, 190)];

/// A sky that wraps both ways. Lines are shade 2, which the cartridge hides
/// until the figure is found.
pub fn sky() -> Canvas {
    let mut c = Canvas::new(256, 256, 1);
    for i in 0..150 {
        let (x, y) = (
            (noise(i, 1, 5) % 32) as i32 * 8 + 3,
            (noise(i, 2, 5) % 32) as i32 * 8 + 4,
        );
        c.set(x, y, if i % 4 == 0 { 0 } else { 3 });
    }
    for (fig, at) in FIGURES.iter().zip(TARGETS) {
        let p = |i: usize| (at.0 + fig.0[i].0, at.1 + fig.0[i].1);
        for (a, b) in fig.1 {
            c.line(p(*a), p(*b), 2);
        }
        for i in 0..fig.0.len() {
            let (x, y) = p(i);
            c.rect(x - 1, y - 1, 3, 3, 0);
        }
    }
    c
}
