//! The six places of the walk and the title lake, drawn in code.
//!
//! A place is 144 lines of bands. Each tile row scrolls at its own rate, the
//! path band is a wide level, and the last four rows are either foreground or
//! water. Water has no picture of its own: the cartridge mirrors the lines
//! above it while the beam is drawing.
use super::canvas::{Canvas, Tiles, noise};

pub const WATERLINE: i32 = 112;
pub const ROWS: usize = 18;

/// Scroll rates, as understood by the cartridge.
pub const FIXED: u8 = 0;
pub const MAIN: u8 = 1;
pub const HALF: u8 = 2;
pub const QUARTER: u8 = 3;
pub const EIGHTH: u8 = 4;
pub const FRONT: u8 = 5;

#[derive(Clone)]
pub struct Place {
    pub name: &'static str,
    /// Rate for each of the 18 rows.
    pub rates: [u8; ROWS],
    pub main_top: i32,
    pub water: bool,
    pub width: i32,
    pub back: Canvas,
    pub main: Canvas,
    /// Standing line for every four pixels of path.
    pub ground: Vec<u8>,
    /// Palette for every line, one page per hour.
    pub hours: Vec<Vec<u8>>,
    /// Extra strips stored with the place's tiles (the train).
    pub strip: Option<Canvas>,
    /// Animated block: sail frames for the mill.
    pub sails: Vec<Canvas>,
}

/// Level between shades on a line, turned into a shade by alternating lines.
fn shade(level: f32, y: i32) -> u8 {
    let t = [0.2, 0.7, 0.45, 0.95][(y & 3) as usize];
    (level + 1.0 - t).floor().clamp(0.0, 3.0) as u8
}

fn ramp(points: &[(i32, f32)], y: i32) -> f32 {
    let mut last = points[0];
    for &p in points {
        if y < p.0 {
            let t = (y - last.0) as f32 / (p.0 - last.0).max(1) as f32;
            return last.1 + (p.1 - last.1) * t.clamp(0.0, 1.0);
        }
        last = p;
    }
    last.1
}

/// Which line above the waterline each water line shows.
pub fn mirror(k: i32) -> i32 {
    WATERLINE - 1 - (k as f32 + 0.0708 * (k * k) as f32).round() as i32
}

/// One hour of light. `air` colours the sky and mist, `mid` the middle shade.
fn hour(air: &[(i32, f32)], mid: &[(i32, f32)], water: bool) -> Vec<u8> {
    let pack = |a: u8, m: u8, hi: u8| 0xc0 | (m << 4) | (a << 2) | hi;
    (0..144)
        .map(|y| {
            if water && y >= WATERLINE {
                let k = y - WATERLINE;
                let m = mirror(k);
                let deep = 0.55 + 0.45 * k as f32 / 31.0;
                let a = shade(ramp(air, m) + deep, y);
                let d = shade(ramp(mid, m) + 0.5, y).max(a);
                pack(a, d, (y % 3 == 0) as u8)
            } else {
                let a = shade(ramp(air, y), y);
                let m = shade(ramp(mid, y), y).max(a);
                pack(a, m, 0)
            }
        })
        .collect()
}

fn rates(list: &[(usize, u8)]) -> [u8; ROWS] {
    let mut r = [0; ROWS];
    for (i, v) in r.iter_mut().enumerate() {
        *v = list.iter().rev().find(|b| b.0 <= i).unwrap().1;
    }
    r
}

// ---- shared scenery -------------------------------------------------------

fn star(c: &mut Canvas, x: i32, y: i32, big: bool) {
    // Same spot in every tile, so a whole sky costs two tiles.
    let (x, y) = (x & !7 | 3, y & !7 | 4);
    c.set(x, y, 0);
    if big {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            c.set(x + dx, y + dy, 0);
        }
    }
}

pub fn moon(c: &mut Canvas, x: i32, y: i32, r: i32) {
    c.disc(x, y, r, 0);
    // Two quiet seas, so it is a face and not a hole.
    c.rect(x - r / 2, y - r / 3, r / 3, r / 4, 1);
    c.rect(x + r / 5, y + r / 5, r / 4, r / 5, 1);
    c.set(x, y - r / 2, 1);
}

/// Rolling hills repeating every `span` pixels.
fn hills(c: &mut Canvas, (top, bottom): (i32, i32), high: i32, seed: i32, span: i32) {
    for x in 0..256 {
        let t = (x % span) as f32 / span as f32 * std::f32::consts::TAU;
        let s = seed as f32;
        let y = (t + s).sin() * 0.5 + (t * 2.0 + s * 1.7).sin() * 0.3 + (t * 3.0 + s).cos() * 0.2;
        let y = top + ((1.0 - y) * 0.5 * high as f32).round() as i32;
        for j in y..bottom {
            c.set(x, j, 2);
        }
        if y < bottom {
            c.set(x, y, if (x / 2) % 3 == 0 { 2 } else { 3 });
        }
    }
}

/// A far line of trees repeating every 64 pixels. Nothing is taller than
/// `high` + 2.
fn treeline(c: &mut Canvas, base: i32, high: i32, col: u8, seed: i32) {
    for i in 0..256 / 8 {
        let k = i % 8;
        let h = high * (5 + (noise(k, 1, seed) % 6) as i32) / 10;
        let x = i * 8 + 4;
        if noise(k, 2, seed).is_multiple_of(3) {
            c.poly(&[(x - 4, base), (x, base - h - 2), (x + 4, base)], col);
        } else {
            c.oval(x, base - h / 2, 5, h / 2, col);
        }
        // Wrap the edge tree round the seam.
        if i == 0 {
            c.oval(256, base - h / 2, 4, h / 2, col);
        }
        if i == 31 {
            c.oval(0, base - h / 2, 1, h / 2, col);
        }
    }
    c.rect(0, base - high / 4, 256, high / 4, col);
}

fn lamp(m: &mut Canvas, x: i32, foot: i32) {
    m.rect(x + 3, foot - 30, 2, 30, 3);
    m.rect(x + 3, foot - 32, 10, 2, 3);
    m.rect(x + 11, foot - 30, 1, 2, 3);
    m.rect(x + 8, foot - 28, 7, 2, 3);
    m.rect(x + 8, foot - 26, 7, 6, 0);
    m.frame(x + 8, foot - 27, 7, 8, 3);
    m.set(x + 11, foot - 23, 2);
}

fn bench(m: &mut Canvas, x: i32, foot: i32) {
    m.rect(x, foot - 15, 32, 3, 3);
    m.rect(x + 1, foot - 14, 30, 1, 2);
    m.rect(x, foot - 8, 32, 3, 3);
    m.rect(x + 1, foot - 8, 30, 1, 0);
    for p in [2, 28] {
        m.rect(x + p, foot - 15, 2, 15, 3);
    }
}

/// Reeds in clumps of eight pixels, drawn from a small set of stems.
fn reeds(m: &mut Canvas, x: i32, foot: i32, high: i32, kind: i32, col: u8) {
    for s in 0..4 {
        let h = high - (noise(kind, s, 5) % 9) as i32;
        let sx = x + s * 2 + (noise(kind, s, 6) % 2) as i32;
        let lean = (noise(kind, s, 7) % 3) as i32 - 1;
        m.line((sx, foot), (sx + lean, foot - h), col);
        if s % 2 == kind % 2 && h > 14 {
            m.rect(sx + lean, foot - h - 1, 2, 5, 3);
        }
    }
}

/// Mist lies in the reeds as high as a turtle, so that one stands clear of them.
/// Every other stem shows through it, and paler.
fn mist(m: &mut Canvas, xs: std::ops::Range<i32>, ground: i32) {
    for x in xs {
        for y in ground - 16..ground {
            let c = m.get(x, y);
            let thick = y > ground - 15 || (x + y) % 2 == 0;
            if c > 1 && thick {
                m.set(x, y, if c == 3 && x % 4 < 2 { 2 } else { 1 });
            }
        }
    }
}

fn round_tree(m: &mut Canvas, x: i32, foot: i32, fruit: bool) {
    m.rect(x + 20, foot - 18, 7, 18, 3);
    m.rect(x + 22, foot - 18, 2, 18, 2);
    m.poly(
        &[
            (x + 16, foot),
            (x + 20, foot - 6),
            (x + 27, foot - 6),
            (x + 31, foot),
        ],
        3,
    );
    for (dx, dy, r) in [(12, 26, 9), (24, 33, 11), (36, 26, 9), (24, 24, 11)] {
        m.disc(x + dx, foot - dy, r + 1, 3);
    }
    for (dx, dy, r) in [(12, 27, 8), (24, 34, 10), (36, 27, 8), (24, 25, 9)] {
        m.disc(x + dx, foot - dy, r, 2);
    }
    // Light from the west, in leaf-sized strokes.
    for i in 0..26 {
        let (u, v) = ((noise(i, 1, 9) % 34) as i32, (noise(i, 2, 9) % 24) as i32);
        let (px, py) = (x + 6 + u, foot - 42 + v);
        if m.get(px, py) == 2 && m.get(px + 2, py + 1) == 2 {
            let c = if u < 16 { 1 } else { 3 };
            m.rect(px, py, 2, 1, c);
            m.set(px + 1, py + 1, c);
        }
    }
    if fruit {
        for (dx, dy) in [(9, 24), (19, 35), (30, 28), (38, 23), (23, 22)] {
            m.disc(x + dx, foot - dy, 2, 3);
            m.rect(x + dx - 1, foot - dy - 1, 2, 2, 0);
        }
    }
}

fn ground_from(width: i32, f: impl Fn(i32) -> i32) -> Vec<u8> {
    (0..256)
        .map(|i| f((i * 4 + 2).min(width - 1)) as u8)
        .collect()
}

/// Four-pixel steps, so the slopes share tiles. The cartridge eases the walker over them.
fn slope(x: i32, from: i32, to: i32, a: i32, b: i32) -> i32 {
    if x < from {
        a
    } else if x >= to {
        b
    } else {
        let steps = (b - a).abs() / 4;
        let k = (x - from) * (steps + 1) / (to - from);
        a + k * 4 * (b - a).signum()
    }
}

fn earth(m: &mut Canvas, x: i32, y: i32, top: i32, bottom: i32) {
    // y is the standing line in screen lines. m starts at screen line `top`.
    let s = y - top;
    m.set(x, s, 3);
    for j in s + 1..bottom - top {
        let d = j - s;
        m.dith(
            x,
            j,
            if d < 4 { 0 } else { 2 },
            if d < 4 { 1 } else { 3 },
            (d * 3).min(14),
        );
    }
    if noise(x & 15, 0, 21).is_multiple_of(5) {
        m.set(x, s - 1, 3);
        if x & 1 == 0 {
            m.set(x, s - 2, 3);
        }
    }
}

/// The bank nearest the eye: pale ground, then blades in front of it that lean
/// with the wind. It repeats every 32 pixels to stay inside the tile budget.
fn grass_front(c: &mut Canvas, seed: i32, wind: i32, flowers: bool) {
    for x in 0..256 {
        for y in 112..144 {
            // Soil under the path lightens into the grass beyond it.
            let t = if y < 120 { 12 - (y - 112) * 2 } else { 0 };
            c.dith(x, y, 2, 3, t);
        }
    }
    for i in 0..256 / 2 {
        let k = i % 16;
        let x = i * 2;
        let h = 7 + (noise(k, 3, seed) % if seed == 4 { 11 } else { 15 }) as i32;
        let lean = wind + (noise(k, 4, seed) % 3) as i32 - 1;
        let bend = h / 2;
        c.line((x, 143), (x, 143 - bend), 3);
        c.line((x + 1, 143), (x, 143 - bend), 3);
        c.line((x, 143 - bend), (x + lean, 143 - h), 3);
        if h > 19 {
            // A seed head on the tallest.
            c.rect(x + lean, 140 - h, 2, 4, 3);
        }
    }
    c.rect(0, 139, 256, 5, 3);
    if flowers {
        for x in (10..256).step_by(32) {
            c.line((x, 143), (x, 125), 3);
            for (u, v) in [
                (-2, 0),
                (2, 0),
                (0, -2),
                (0, 2),
                (-1, 0),
                (1, 0),
                (0, -1),
                (0, 1),
                (-1, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
            ] {
                c.set(x + u, 123 + v, 0);
            }
            c.set(x, 123, 3);
        }
    }
}

/// A snow evening. Every edge that faces the sky has its share, the ground is
/// white under a few blades, and nothing is in flower.
fn white(
    c: &mut Canvas,
    m: &mut Canvas,
    from: i32,
    ground: impl Fn(i32) -> i32,
    soil: std::ops::Range<i32>,
    bank: bool,
) {
    let was = m.clone();
    // How fast an edge may fall and still carry snow. The halt is short of tiles.
    let soft = if from == 0 { 2 } else { 9 };
    let open = |x: i32, y: i32| y < 0 || was.get(x, y) < 2;
    for x in 0..m.w {
        let g = ground(x);
        for y in from..g {
            // Posts and blades are too thin to hold any.
            let run = |d: i32| {
                (1..6)
                    .take_while(|i| {
                        (-1 - i / soft..2 + i / soft)
                            .any(|u| was.get(x + d * i, y + u) > 1 && open(x + d * i, y + u - 1))
                    })
                    .count()
            };
            if was.get(x, y) > 1 && open(x, y - 1) && run(1) + run(-1) >= 8 {
                m.set(x, y, 0);
                if y > from {
                    m.set(x, y - 1, 0);
                }
                // Broad things carry more.
                if from == 0 && run(1) + run(-1) == 10 && was.get(x, y + 1) > 1 && y + 1 < g {
                    m.set(x, y + 1, 0);
                }
            }
        }
        // Earth, not planks: those are pale on top already.
        if soil.contains(&x) && (from == 0 || !(168..424).contains(&x)) {
            let deep = 6 + (noise(x / 4 % 4, 0, 61) % 2) as i32;
            for y in g + 1..m.h {
                m.set(
                    x,
                    y,
                    if bank && y - g > deep && (x + y) % 4 == 0 {
                        1
                    } else {
                        0
                    },
                );
            }
        }
    }
    if bank {
        for x in 0..256 {
            for y in 112..144 {
                let blade = c.get(x, y) == 3 && y > 121 && x / 8 % 4 == 1 && y < 139;
                let hollow = (y - 126) * 2 + noise(x / 8 % 4, 1, 62) as i32 % 4 > (x + y) % 32;
                let v = if blade {
                    3
                } else if hollow && (x + y * 2) % 4 == 0 {
                    1
                } else {
                    0
                };
                c.set(x, y, v);
            }
        }
    }
}

// ---- the places -----------------------------------------------------------

fn ferry(snow: bool) -> Place {
    let top = 64;
    let w = 1024;
    let mut c = Canvas::new(256, 144, 1);
    moon(&mut c, 118, 20, 10);
    for (x, y, b) in [
        (20, 8, true),
        (52, 22, false),
        (84, 6, false),
        (146, 30, false),
        (32, 31, false),
    ] {
        star(&mut c, x, y, b);
    }
    hills(&mut c, (40, 56), 14, 2, 128);
    c.rect(0, 56, 256, 8, 2);
    // Inside one scroll row, or the crowns slide off the trunks.
    treeline(&mut c, 64, 6, 3, 3);
    c.rect(0, 60, 256, 3, 3);
    c.rect(0, 63, 256, 1, 1);
    let ground = |x: i32| {
        if x < 500 {
            slope(x, 128, 224, 104, 96)
        } else {
            slope(x, 800, 896, 96, 104)
        }
    };
    let mut m = Canvas::new(w, 48, 1);
    // Broken light on the far water.
    for i in 0..w / 64 {
        for (dx, y, n) in [(8, 12, 16), (40, 20, 8)]
            .into_iter()
            .take(if snow { 0 } else { 2 })
        {
            m.rect(i * 64 + dx, y, n, 1, 0);
        }
    }
    // The ferry, tied up for the night.
    m.poly(&[(0, 30), (88, 30), (76, 42), (0, 42)], 3);
    m.poly(&[(0, 32), (84, 32), (80, 35), (0, 35)], 0);
    m.rect(8, 12, 48, 18, 3);
    m.rect(9, 13, 46, 16, 2);
    for x in [13, 27, 41] {
        m.rect(x, 16, 9, 8, 3);
        m.rect(x + 1, 17, 7, 6, 0);
    }
    m.rect(4, 9, 56, 3, 3);
    m.rect(44, 1, 8, 8, 3);
    m.rect(45, 3, 6, 2, 0);
    m.rect(70, 4, 2, 26, 3);
    m.line((71, 4), (58, 12), 3);
    // Deck, rails and piles.
    for x in 72..960 {
        let g = ground(x) - top;
        m.set(x, g, 3);
        m.set(x, g + 1, 0);
        m.set(x, g + 2, if x % 8 == 7 { 3 } else { 0 });
        m.set(x, g + 3, if x % 8 == 7 { 3 } else { 2 });
        m.set(x, g + 4, 3);
        if (128..888).contains(&x) {
            m.set(x, g - 12, 3);
            m.set(x, g - 7, 2);
        }
    }
    for x in (128..896).step_by(32) {
        let g = ground(x + 3) - top;
        m.rect(x + 2, g - 14, 3, 14, 3);
        m.rect(x + 1, g - 15, 5, 2, 3);
        m.set(x + 2, g - 15, 0);
    }
    for x in (96..960).step_by(64) {
        let g = ground(x + 3) - top;
        m.rect(x + 1, g + 5, 4, 48 - g, 3);
        m.rect(x + 2, g + 5, 1, 48 - g, 2);
    }
    for x in [184, 568, 696] {
        lamp(&mut m, x, ground(x + 4) - top);
    }
    // A bucket of flat stones.
    let g = ground(304) - top;
    m.rect(298, g - 9, 12, 9, 3);
    m.rect(299, g - 8, 3, 7, 1);
    m.rect(303, g - 8, 5, 7, 2);
    m.rect(299, g - 11, 4, 2, 2);
    m.rect(304, g - 12, 5, 3, 3);
    // The bell in its frame.
    let g = ground(440) - top;
    m.rect(424, g - 29, 3, 29, 3);
    m.rect(453, g - 29, 3, 29, 3);
    m.rect(421, g - 30, 38, 3, 3);
    m.rect(439, g - 27, 2, 3, 3);
    m.poly(
        &[(437, g - 25), (443, g - 25), (446, g - 14), (434, g - 14)],
        3,
    );
    m.poly(
        &[(438, g - 23), (441, g - 23), (441, g - 15), (437, g - 15)],
        0,
    );
    m.rect(432, g - 14, 16, 2, 3);
    m.rect(439, g - 12, 2, 2, 3);
    bench(&mut m, 632, ground(648) - top);
    // East bank.
    for x in 904..w {
        earth(&mut m, x, 104, top, 112);
    }
    for i in 0..12 {
        reeds(
            &mut m,
            920 + i * 8,
            40,
            22,
            i % 4,
            if i % 2 == 0 { 2 } else { 3 },
        );
    }
    mist(&mut m, 912..w, 40);
    if snow {
        white(&mut c, &mut m, 0, |x| ground(x) - top, 904..w, false);
    }
    Place {
        name: "THE FERRY BRIDGE",
        rates: rates(&[(0, FIXED), (5, QUARTER), (7, HALF), (8, MAIN), (14, FIXED)]),
        main_top: 8,
        water: true,
        width: w,
        back: c,
        main: m,
        ground: ground_from(w, ground),
        hours: vec![
            hour(
                &[(0, 1.6), (30, 1.0), (54, 0.2), (64, 0.1), (112, 0.5)],
                &[(0, 1.5), (64, 1.8), (112, 2.0)],
                true,
            ),
            hour(
                &[(0, 2.0), (30, 1.4), (54, 0.6), (64, 0.4), (112, 0.7)],
                &[(0, 2.0), (112, 2.0)],
                true,
            ),
            hour(
                &[(0, 2.3), (30, 1.8), (54, 1.0), (64, 0.7), (112, 0.9)],
                &[(0, 2.3), (112, 2.0)],
                true,
            ),
        ],
        strip: None,
        sails: vec![],
    }
}

fn marsh(snow: bool) -> Place {
    let top = 72;
    let w = 1024;
    let mut c = Canvas::new(256, 144, 1);
    moon(&mut c, 40, 16, 8);
    for (x, y, b) in [
        (84, 9, true),
        (110, 20, false),
        (136, 5, false),
        (150, 25, false),
        (68, 27, false),
    ] {
        star(&mut c, x, y, b);
    }
    hills(&mut c, (32, 48), 12, 5, 128);
    // A middle bank of reeds, paler with distance.
    c.rect(0, 46, 256, 2, 2);
    c.rect(0, 64, 256, 8, 2);
    for i in 0..32 {
        reeds(&mut c, i * 8, 68, 17, i % 4, 2);
    }
    for i in 0..8 {
        c.rect(i * 32 + 4, 69, 18, 1, 1);
        c.rect(i * 32 + 12, 71, 16, 1, 1);
    }
    let ground = |_x: i32| 104;
    let mut m = Canvas::new(w, 40, 1);
    let gaps = [(216, 300), (380, 492), (560, 640), (770, 880), (928, 992)];
    for i in 0..w / 32 {
        let x = i * 32;
        if gaps.iter().any(|g| x >= g.0 && x + 32 <= g.1) {
            m.rect(x, 5, 16, 1, 0);
            m.rect(x + 16, 20, 8, 1, 0);
        }
    }
    for i in 0..w / 8 {
        let x = i * 8;
        let open = gaps.iter().any(|g| x >= g.0 && x < g.1);
        let k = (noise(i, 0, 31) % 4) as i32;
        if !open && k != 0 {
            reeds(&mut m, x, 38, 22 + k, k, if k % 2 == 0 { 3 } else { 2 });
        } else if open && i % 3 == 0 {
            m.oval(x + 4, 37, 4, 1, 3);
        }
    }
    mist(&mut m, 0..w, 32);
    // The resting stone.
    m.oval(256, 34, 20, 6, 3);
    m.oval(255, 32, 17, 4, 2);
    m.oval(250, 31, 9, 2, 0);
    // The frogs' log.
    m.poly(&[(404, 27), (460, 27), (464, 34), (400, 34)], 3);
    m.rect(405, 28, 54, 3, 2);
    m.oval(461, 30, 3, 3, 3);
    m.oval(461, 30, 1, 1, 0);
    // A willow.
    let x = 600;
    m.poly(&[(x - 5, 36), (x - 2, 6), (x + 5, 6), (x + 9, 36)], 3);
    m.rect(x, 8, 2, 27, 2);
    m.rect(x - 30, 0, 64, 5, 3);
    for i in 0..16 {
        let sx = x - 30 + i * 4;
        let n = 12 + (noise(i % 4, 1, 77) % 14) as i32;
        m.line((sx, 3), (sx - 1, n), 3);
        m.line((sx + 1, 3), (sx + 1, n - 4), 2);
    }
    // A rowing boat that settled years ago.
    m.poly(&[(800, 20), (856, 27), (850, 38), (806, 38)], 3);
    m.poly(&[(804, 23), (852, 29), (849, 31), (805, 27)], 0);
    m.line((812, 24), (809, 37), 2);
    m.line((830, 28), (829, 37), 2);
    // Two arms on one post: station road, orchard lane.
    let x = 960;
    m.rect(x - 1, 4, 3, 28, 3);
    m.poly(
        &[
            (x - 2, 8),
            (x + 17, 8),
            (x + 21, 11),
            (x + 17, 15),
            (x - 2, 15),
        ],
        3,
    );
    m.rect(x, 10, 16, 4, 0);
    m.poly(
        &[
            (x + 2, 17),
            (x - 17, 17),
            (x - 21, 20),
            (x - 17, 24),
            (x + 2, 24),
        ],
        3,
    );
    m.rect(x - 16, 19, 16, 4, 0);
    for d in [3, 7, 11] {
        m.rect(x + d, 11, 2, 2, 3);
        m.rect(x - 15 + d, 20, 2, 2, 3);
    }
    // Boardwalk.
    for x in 0..w {
        let g = ground(x) - top;
        m.set(x, g, 3);
        m.set(x, g + 1, if x % 8 == 7 { 3 } else { 0 });
        m.set(x, g + 2, if x % 8 == 7 { 3 } else { 1 });
        m.set(x, g + 3, 3);
        if x % 32 < 3 {
            for y in g + 4..40 {
                m.set(x, y, 3);
            }
        }
    }
    if snow {
        white(&mut c, &mut m, 0, |x| ground(x) - top, 0..0, false);
    }
    Place {
        name: "THE REEDS",
        rates: rates(&[(0, FIXED), (4, QUARTER), (6, HALF), (9, MAIN), (14, FIXED)]),
        main_top: 9,
        water: true,
        width: w,
        back: c,
        main: m,
        ground: ground_from(w, ground),
        hours: vec![
            hour(
                &[(0, 2.4), (30, 1.8), (48, 1.0), (72, 0.7), (112, 0.9)],
                &[(0, 2.4), (72, 2.0), (112, 2.0)],
                true,
            ),
            hour(
                &[(0, 2.7), (30, 2.1), (48, 1.4), (72, 0.9), (112, 1.0)],
                &[(0, 2.6), (72, 2.1), (112, 2.0)],
                true,
            ),
            hour(
                &[(0, 2.9), (30, 2.3), (48, 1.7), (72, 1.0), (112, 1.0)],
                &[(0, 2.8), (72, 2.2), (112, 2.0)],
                true,
            ),
        ],
        strip: None,
        sails: vec![],
    }
}

fn halt(snow: bool) -> Place {
    let top = 72;
    let w = 1024;
    let mut c = Canvas::new(256, 144, 1);
    for (x, y, b) in [
        (12, 20, false),
        (37, 7, true),
        (70, 25, false),
        (96, 12, false),
        (128, 22, false),
        (151, 6, false),
    ] {
        star(&mut c, x, y, b);
    }
    hills(&mut c, (39, 48), 7, 8, 64);
    c.rect(0, 48, 256, 24, 2);
    treeline(&mut c, 70, 10, 3, 14);
    c.rect(0, 66, 256, 6, 3);
    grass_front(&mut c, 4, 0, false);
    let ground = |x: i32| {
        if x < 400 {
            slope(x, 136, 168, 104, 96)
        } else {
            slope(x, 424, 456, 96, 104)
        }
    };
    let mut m = Canvas::new(w, 40, 1);
    // Ballast, sleepers and a bright rail.
    for x in 0..w {
        m.set(x, 0, 3);
        m.set(x, 1, 0);
        m.set(x, 2, 3);
        for y in 3..7 {
            let c = if x % 8 < 4 && y < 5 {
                3
            } else {
                2 - (noise(x % 16, y, 3) % 2) as u8
            };
            m.set(x, y, c);
        }
    }
    // Telegraph poles.
    for x in (40..w).step_by(128) {
        m.rect(x, 0, 2, 34, 3);
        m.rect(x - 7, 9, 16, 2, 3);
        for d in [-6, -2, 3, 7] {
            m.rect(x + d, 7, 1, 2, 3);
        }
    }
    for x in 0..w {
        let g = ground(x) - top;
        if (168..424).contains(&x) {
            // Platform edge: brick under a pale coping stone.
            m.set(x, g, 3);
            m.set(x, g + 1, 0);
            m.set(x, g + 2, 0);
            for y in g + 3..40 {
                let row = (y - g) / 3;
                let joint = (y - g) % 3 == 0 || (x + row * 4) % 8 == 0;
                m.set(x, y, if joint { 3 } else { 2 });
            }
        } else {
            earth(&mut m, x, g + top, top, 112);
        }
    }
    // Shelter on the platform.
    let g = 24;
    m.rect(196, 0, 88, 4, 3);
    m.rect(192, 3, 96, 2, 3);
    for x in [200, 276] {
        m.rect(x, 4, 4, g - 4, 3);
    }
    m.rect(204, 5, 72, 19, 2);
    for x in (204..276).step_by(8) {
        m.rect(x, 5, 1, 19, 3);
    }
    // A timetable nobody has changed in years.
    m.rect(212, 9, 18, 11, 3);
    m.rect(213, 10, 16, 9, 0);
    bench(&mut m, 240, g);
    lamp(&mut m, 320, g);
    // Station board.
    m.rect(368, g - 20, 40, 10, 3);
    m.rect(369, g - 19, 38, 8, 0);
    for (i, n) in [6, 4, 7].iter().enumerate() {
        m.rect(372 + i as i32 * 9, g - 16, *n, 2, 3);
    }
    m.rect(376, g - 10, 2, 10, 3);
    m.rect(400, g - 10, 2, 10, 3);
    // Signal box.
    let f = 32;
    m.poly(&[(568, 7), (574, 0), (642, 0), (648, 7)], 3);
    m.rect(576, 7, 64, f - 7, 3);
    m.rect(577, 8, 62, 11, 0);
    for x in (576..640).step_by(8) {
        m.rect(x, 8, 2, 11, 3);
    }
    m.rect(577, 13, 62, 1, 3);
    m.rect(638, 8, 2, 11, 3);
    for y in 20..f {
        for x in 577..639 {
            m.set(x, y, if y % 4 == 0 { 3 } else { 2 });
        }
    }
    m.rect(602, 21, 12, f - 21, 3);
    m.rect(604, 23, 8, 5, 1);
    // The signal lamp beside it.
    lamp(&mut m, 744, f);
    // Crossing gate.
    for x in 840..896 {
        m.set(x, f - 13, 3);
        m.set(x, f - 12, if x / 8 % 2 == 0 { 0 } else { 3 });
        m.set(x, f - 11, if x / 8 % 2 == 0 { 0 } else { 3 });
        m.set(x, f - 10, 3);
    }
    m.rect(835, f - 16, 5, 16, 3);
    m.rect(896, f - 14, 4, 14, 3);
    if snow {
        // The rail is kept clear. The shelter's roof starts above the picture.
        m.rect(192, 0, 96, 3, 0);
        m.rect(574, 0, 68, 2, 0);
        white(&mut c, &mut m, 8, |x| ground(x) - top, 0..w, true);
    }
    Place {
        name: "THE NIGHT HALT",
        rates: rates(&[(0, FIXED), (4, QUARTER), (6, HALF), (9, MAIN), (14, FRONT)]),
        main_top: 9,
        water: false,
        width: w,
        back: c,
        main: m,
        ground: ground_from(w, ground),
        hours: vec![
            hour(
                &[(0, 2.9), (30, 2.2), (47, 1.5), (72, 1.0), (112, 1.0)],
                &[(0, 2.8), (47, 2.2), (112, 2.0)],
                false,
            ),
            hour(
                &[(0, 3.0), (30, 2.4), (47, 1.8), (72, 1.0), (112, 1.1)],
                &[(0, 3.0), (47, 2.4), (112, 2.0)],
                false,
            ),
        ],
        strip: Some(train()),
        sails: vec![],
    }
}

/// The night train, 96 tiles long, with empty track at both ends.
fn train() -> Canvas {
    let mut c = Canvas::new(96 * 8, 24, 1);
    let mut back = Canvas::new(256, 144, 1);
    back.rect(0, 48, 256, 24, 2);
    treeline(&mut back, 70, 10, 3, 14);
    back.rect(0, 66, 256, 6, 3);
    for x in 0..c.w {
        for y in 0..24 {
            c.set(x, y, back.get(x % 64, 48 + y));
        }
    }
    let x0 = 24 * 8;
    // Engine, heading west.
    c.rect(x0 + 2, 7, 34, 11, 3);
    c.rect(x0 + 4, 9, 30, 2, 2);
    c.disc(x0 + 5, 12, 5, 3);
    c.disc(x0 + 4, 12, 3, 0);
    c.rect(x0 + 10, 1, 6, 6, 3);
    c.rect(x0 + 8, 0, 10, 2, 3);
    c.disc(x0 + 23, 6, 4, 3);
    c.rect(x0 + 34, 1, 22, 18, 3);
    c.rect(x0 + 40, 4, 10, 7, 0);
    c.rect(x0, 18, 58, 3, 3);
    for x in [x0 + 12, x0 + 28, x0 + 44] {
        c.disc(x, 19, 4, 3);
        c.disc(x, 19, 2, 2);
        c.set(x, 19, 0);
    }
    // Six carriages with the lamps lit.
    for k in 0..6 {
        let x = x0 + 64 + k * 64;
        c.rect(x - 1, 2, 62, 17, 3);
        c.rect(x, 1, 60, 1, 3);
        c.rect(x, 4, 60, 1, 2);
        c.rect(x, 14, 60, 2, 2);
        c.rect(x - 6, 15, 8, 2, 3);
        for i in 0..4 {
            c.rect(x + 3 + i * 16, 6, 10, 7, 0);
        }
        // Someone is awake in every other carriage.
        if k % 2 == 0 {
            c.disc(x + 24, 9, 2, 2);
            c.rect(x + 21, 11, 7, 2, 2);
        } else {
            c.rect(x + 51, 6, 10, 3, 2);
        }
        for w in [x + 12, x + 44] {
            c.disc(w, 19, 3, 3);
            c.set(w, 19, 1);
        }
    }
    c
}

fn orchard(snow: bool) -> Place {
    let top = 64;
    let w = 1024;
    let mut c = Canvas::new(256, 144, 1);
    for (x, y, b) in [
        (10, 5, false),
        (48, 17, true),
        (90, 8, false),
        (122, 19, false),
        (154, 11, false),
    ] {
        star(&mut c, x, y, b);
    }
    moon(&mut c, 104, 12, 7);
    hills(&mut c, (31, 40), 7, 11, 64);
    c.rect(0, 40, 256, 24, 2);
    // Rows of far fruit trees.
    for i in 0..8 {
        let x = i * 32 + 16;
        c.rect(x - 1, 54, 2, 8, 3);
        c.oval(x, 49, 11, 7, 3);
    }
    c.rect(0, 61, 256, 3, 3);
    grass_front(&mut c, 9, 1, true);
    let ground = |_x: i32| 104;
    let mut m = Canvas::new(w, 48, 1);
    for x in 0..w {
        earth(&mut m, x, 104, top, 112);
    }
    let f = 40;
    // Picket fence between the trees.
    for x in 0..w {
        if (96..640).contains(&x) || x > 856 {
            m.set(x, f - 9, 2);
            m.set(x, f - 4, 2);
            if x % 8 < 3 {
                for y in f - 12..f {
                    m.set(x, y, if x % 8 == 1 { 0 } else { 3 });
                }
                if x % 8 == 1 {
                    m.set(x, f - 13, 3);
                }
            }
        }
    }
    for x in [0, 128, 224, 320, 512, 576, 896, 960] {
        round_tree(&mut m, x, f, !snow);
    }
    // A cottage gate with a letter box.
    m.rect(416, f - 30, 4, 30, 3);
    m.rect(464, f - 30, 4, 30, 3);
    for x in 412..472 {
        let d = (x - 442) as f32 / 30.0;
        let y = f - 30 - ((1.0 - d * d).max(0.0) * 8.0) as i32;
        m.rect(x, y, 1, 4, 3);
        m.rect(x, y + 1, 1, 1, 2);
    }
    m.rect(480, f - 18, 14, 9, 3);
    m.rect(481, f - 16, 12, 2, 0);
    m.rect(486, f - 9, 2, 9, 3);
    // The big tree with the swing.
    let x = 704;
    m.poly(&[(x - 10, f), (x - 5, 10), (x + 7, 10), (x + 13, f)], 3);
    m.rect(x - 1, 12, 3, f - 13, 2);
    m.rect(x - 60, 0, 136, 8, 3);
    for i in 0..17 {
        let cx = x - 58 + i * 8;
        m.disc(cx, 8 + (noise(i % 5, 1, 41) % 4) as i32, 5, 3);
        m.disc(cx, 6 + (noise(i % 5, 1, 41) % 3) as i32, 3, 2);
    }
    m.rect(x + 7, 12, 60, 3, 3);
    if snow {
        white(&mut c, &mut m, 0, |x| ground(x) - top, 0..w, true);
    }
    Place {
        name: "THE ORCHARD",
        rates: rates(&[(0, FIXED), (3, QUARTER), (5, HALF), (8, MAIN), (14, FRONT)]),
        main_top: 8,
        water: false,
        width: w,
        back: c,
        main: m,
        ground: ground_from(w, ground),
        hours: vec![
            hour(
                &[(0, 3.0), (24, 2.4), (40, 1.7), (64, 1.0), (112, 1.0)],
                &[(0, 3.0), (40, 2.5), (64, 2.0), (112, 2.0)],
                false,
            ),
            hour(
                &[(0, 3.0), (24, 2.6), (40, 2.0), (64, 1.1), (112, 1.2)],
                &[(0, 3.0), (40, 2.6), (64, 2.1), (112, 2.0)],
                false,
            ),
        ],
        strip: None,
        sails: vec![],
    }
}

fn sail(frame: i32) -> Canvas {
    let mut s = Canvas::new(48, 48, 1);
    for arm in 0..4 {
        let t = (arm as f32 + frame as f32 / 4.0) * std::f32::consts::FRAC_PI_2 + 0.1;
        let (dx, dy) = (t.cos(), t.sin());
        let at = |a: f32, b: f32| {
            (
                (24.0 + dx * a - dy * b).round() as i32,
                (24.0 + dy * a + dx * b).round() as i32,
            )
        };
        s.poly(
            &[at(6.0, 0.0), at(23.0, 0.0), at(23.0, 6.0), at(6.0, 6.0)],
            3,
        );
        s.poly(
            &[at(8.0, 1.5), at(21.5, 1.5), at(21.5, 4.5), at(8.0, 4.5)],
            0,
        );
        s.line(at(15.0, 1.0), at(15.0, 6.0), 3);
        s.thick(at(0.0, 0.0), at(23.0, 0.0), 3);
    }
    s.disc(24, 24, 3, 3);
    s.disc(24, 24, 1, 0);
    s
}

/// Where the sails sit in the far band, in tiles.
pub const SAIL_AT: (i32, i32) = (17, 2);

fn hill(snow: bool) -> Place {
    let top = 72;
    let w = 1024;
    let mut c = Canvas::new(256, 144, 1);
    for i in 0..26 {
        let (x, y) = (
            (noise(i, 1, 55) % 252) as i32 + 2,
            (noise(i, 2, 55) % 54) as i32 + 2,
        );
        if !(128..192).contains(&x) {
            star(&mut c, x, y, i % 7 == 0);
        }
    }
    // The brow of the hill and its mill.
    for x in 0..256 {
        let d = ((x - 160i32).abs() / 32).min(3);
        let y = 62 + d * 2;
        for j in y..72 {
            c.set(x, j, 2);
        }
        c.set(x, y, 3);
    }
    c.poly(&[(147, 66), (152, 30), (168, 30), (173, 66)], 3);
    c.poly(&[(150, 65), (154, 33), (159, 33), (157, 65)], 2);
    c.poly(&[(150, 31), (160, 22), (170, 31)], 3);
    c.rect(163, 50, 4, 6, 0);
    grass_front(&mut c, 13, 4, false);
    let ground = |x: i32| {
        if x < 560 {
            slope(x, 96, 416, 108, 92)
        } else {
            slope(x, 700, 980, 92, 108)
        }
    };
    let mut m = Canvas::new(w, 40, 1);
    for x in 0..w {
        earth(&mut m, x, ground(x), top, 112);
    }
    // Wind-bent grass along the edge.
    for i in 0..w / 16 {
        let x = i * 16 + 3;
        let g = ground(x) - top;
        m.line((x, g), (x + 3, g - 5), 3);
        m.line((x + 2, g), (x + 6, g - 4), 3);
    }
    // A stake with a ring. The kite itself is an object, so it can leave.
    let g = ground(276) - top;
    m.rect(275, g - 12, 2, 12, 3);
    m.rect(274, g - 13, 4, 2, 3);
    m.line((277, g - 11), (281, g - 8), 3);
    // Telescope on three legs.
    let g = ground(560) - top;
    m.poly(
        &[(545, g - 17), (566, g - 23), (568, g - 18), (547, g - 12)],
        3,
    );
    m.line((549, g - 15), (565, g - 20), 0);
    m.rect(566, g - 24, 4, 8, 3);
    for (a, b) in [(557, 549), (557, 557), (557, 566)] {
        m.thick((a, g - 16), (b, g), 3);
    }
    // A crate of star charts.
    m.rect(604, g - 10, 18, 10, 3);
    m.rect(605, g - 9, 16, 3, 2);
    m.rect(605, g - 5, 16, 4, 2);
    for x in [606, 610, 615] {
        m.rect(x, g - 14, 3, 5, 0);
        m.frame(x - 1, g - 15, 4, 6, 3);
    }
    // A blanket in the grass.
    let g = ground(800) - top;
    for x in 780..828 {
        for y in g - 2..g + 2 {
            m.set(x, y, if (x + y * 2) / 4 % 2 == 0 { 0 } else { 3 });
        }
    }
    // A low stone wall on the way down.
    for x in 888..960 {
        let g = ground(x) - top;
        for y in g - 9..g {
            let row = (y - g + 12) / 3;
            let edge = (y - g + 12) % 3 == 0 || (x + row * 4) % 8 == 0;
            m.set(x, y, if edge { 3 } else { 2 - (row % 2) as u8 });
        }
    }
    if snow {
        white(&mut c, &mut m, 0, |x| ground(x) - top, 0..w, true);
    }
    Place {
        name: "WINDMILL HILL",
        rates: rates(&[(0, EIGHTH), (9, MAIN), (14, FRONT)]),
        main_top: 9,
        water: false,
        width: w,
        back: c,
        main: m,
        ground: ground_from(w, ground),
        hours: vec![
            hour(
                &[(0, 3.0), (34, 2.5), (60, 1.8), (72, 1.2), (112, 1.2)],
                &[(0, 3.0), (60, 2.4), (72, 2.1), (112, 2.0)],
                false,
            ),
            hour(
                &[(0, 3.0), (40, 2.8), (62, 2.0), (72, 1.3), (112, 1.3)],
                &[(0, 3.0), (60, 2.5), (72, 2.2), (112, 2.1)],
                false,
            ),
        ],
        strip: None,
        sails: (0..4).map(sail).collect(),
    }
}

fn house(snow: bool) -> Place {
    let top = 64;
    let w = 768;
    let mut c = Canvas::new(256, 144, 1);
    moon(&mut c, 34, 20, 10);
    for (x, y, b) in [
        (8, 7, false),
        (66, 9, true),
        (90, 27, false),
        (112, 6, false),
        (134, 20, true),
        (152, 32, false),
    ] {
        star(&mut c, x, y, b);
    }
    hills(&mut c, (40, 56), 14, 4, 128);
    c.rect(0, 56, 256, 7, 2);
    treeline(&mut c, 64, 6, 3, 6);
    c.rect(0, 60, 256, 3, 3);
    c.rect(0, 63, 256, 1, 1);
    let ground = |_: i32| 104;
    let mut m = Canvas::new(w, 48, 1);
    for i in 0..w / 64 {
        for (dx, y, n) in [(8, 12, 16), (40, 20, 8)] {
            m.rect(i * 64 + dx, y, n, 1, 0);
        }
    }
    for x in 0..344 {
        earth(&mut m, x, ground(x), top, 112);
    }
    for x in 344..w {
        let g = ground(x) - top;
        m.set(x, g, 3);
        m.set(x, g + 1, 0);
        m.set(x, g + 2, if x % 8 == 7 { 3 } else { 0 });
        m.set(x, g + 3, if x % 8 == 7 { 3 } else { 2 });
        m.set(x, g + 4, 3);
        if x % 64 < 4 {
            m.rect(x, g + 5, 1, 8, 3);
        }
    }
    for x in [24, 104] {
        round_tree(&mut m, x, 40, false);
    }
    bench(&mut m, 184, 40);
    for x in [272, 648] {
        lamp(&mut m, x, ground(x + 4) - top);
    }
    // The lake house: stilts, porch, two lit windows, a chimney.
    let f = 40;
    let x = 424;
    m.rect(x + 104, 0, 8, 8, 3);
    m.poly(&[(x - 8, 16), (x + 16, 1), (x + 136, 1), (x + 160, 16)], 3);
    for i in 0..18 {
        m.line((x + 10 + i * 8, 5), (x + 6 + i * 8, 13), 2);
    }
    m.rect(x, 16, 152, f - 16, 3);
    for y in 17..f {
        for i in x + 1..x + 151 {
            m.set(i, y, if y % 4 == 0 { 3 } else { 2 });
        }
    }
    for wx in [x + 16, x + 112] {
        m.rect(wx, 19, 24, 13, 3);
        m.rect(wx + 2, 21, 20, 9, 0);
        m.rect(wx + 11, 21, 2, 9, 3);
        m.rect(wx + 2, 25, 20, 1, 3);
    }
    m.rect(x + 64, 18, 24, f - 18, 3);
    m.rect(x + 66, 20, 20, f - 20, 0);
    m.rect(x + 68, 22, 16, f - 22, 1);
    m.rect(x + 82, 29, 2, 2, 3);
    // Flower tubs by the door.
    for tx in [x + 50, x + 92] {
        m.rect(tx, f - 6, 10, 6, 3);
        m.rect(tx + 1, f - 5, 8, 1, 1);
        for d in [1, 4, 7].into_iter().filter(|_| !snow) {
            m.rect(tx + d, f - 10, 2, 2, 0);
            m.rect(tx + d, f - 8, 1, 2, 3);
        }
    }
    // End of the jetty.
    for px in [704, 744] {
        m.rect(px, f - 12, 4, 12, 3);
        m.rect(px - 1, f - 13, 6, 2, 3);
    }
    if snow {
        white(&mut c, &mut m, 0, |x| ground(x) - top, 0..344, false);
    }
    Place {
        name: "THE LAKE HOUSE",
        rates: rates(&[(0, FIXED), (5, QUARTER), (7, HALF), (8, MAIN), (14, FIXED)]),
        main_top: 8,
        water: true,
        width: w,
        back: c,
        main: m,
        ground: ground_from(w, ground),
        hours: vec![
            hour(
                &[(0, 3.0), (30, 2.5), (54, 1.9), (64, 1.0), (112, 1.1)],
                &[(0, 3.0), (64, 2.1), (112, 2.0)],
                true,
            ),
            hour(
                &[(0, 3.0), (30, 2.6), (54, 2.0), (64, 1.1), (112, 1.2)],
                &[(0, 3.0), (64, 2.2), (112, 2.0)],
                true,
            ),
        ],
        strip: None,
        sails: vec![],
    }
}

/// Hand-built letters for the title, drawn as strokes so the lake can carry them.
fn title() -> Place {
    let mut c = Canvas::new(256, 144, 1);
    for (x, y, b) in [
        (9, 6, true),
        (30, 60, false),
        (150, 9, false),
        (141, 62, true),
        (80, 4, false),
        (4, 44, false),
    ] {
        star(&mut c, x, y, b);
    }
    super::cards::lettering(&mut c);
    hills(&mut c, (72, 88), 14, 2, 128);
    c.rect(0, 88, 256, 8, 2);
    treeline(&mut c, 94, 8, 3, 3);
    c.rect(0, 94, 256, 1, 2);
    c.rect(0, 95, 256, 1, 1);
    for (dx, y, n) in [(8, 99, 14), (52, 97, 10), (90, 101, 16), (130, 98, 12)] {
        c.rect(dx, y, n, 1, 0);
    }
    for x in 0..256 {
        c.set(x, 105, 3);
        c.set(x, 106, 0);
        c.set(x, 107, if x % 8 == 7 { 3 } else { 0 });
        c.set(x, 108, if x % 8 == 7 { 3 } else { 2 });
        c.set(x, 109, 3);
        if x % 32 < 3 {
            c.rect(x, 110, 1, 2, 3);
        }
    }
    Place {
        name: "TITLE",
        rates: [FIXED; ROWS],
        main_top: 13,
        water: true,
        width: 256,
        back: c,
        main: Canvas::new(256, 8, 1),
        ground: vec![105; 256],
        hours: vec![hour(
            &[(0, 2.4), (40, 1.8), (76, 0.9), (96, 0.5), (112, 0.7)],
            &[(0, 2.4), (96, 2.0), (112, 2.0)],
            true,
        )],
        strip: None,
        sails: vec![],
    }
}

/// The places in their order, the title, and the places again under snow.
pub fn all() -> Vec<Place> {
    let walk = |snow| {
        vec![
            ferry(snow),
            marsh(snow),
            halt(snow),
            orchard(snow),
            hill(snow),
            house(snow),
        ]
    };
    [walk(false), vec![title()], walk(true)].concat()
}

pub struct Packed {
    pub tiles: Vec<u8>,
    pub count: usize,
    /// 32 by 18 background rows, path rows left blank.
    pub map: Vec<u8>,
    /// Path level, one column after another.
    pub columns: Vec<u8>,
    pub rows: usize,
    pub strip: Vec<u8>,
    /// Sail frames: 36 tiles each.
    pub sails: Vec<u8>,
    pub sail_base: usize,
}

/// Tile ids 0..=127 live at $9000 and 224..=255 at $8E00. 128..=223 is the font.
fn id(i: usize) -> u8 {
    if i < 128 { i as u8 } else { (i + 96) as u8 }
}

pub fn pack(p: &Place) -> Result<Packed, String> {
    let mut t = Tiles::default();
    t.add(Canvas::new(8, 8, 1).tile(0, 0));
    let sail_base = t.data.len();
    let mut sails = Vec::new();
    let mut map = vec![0u8; 32 * ROWS];
    if !p.sails.is_empty() {
        // Two blocks of slots: the page on show and the page being drawn.
        for k in 0..72u8 {
            t.data.push([k; 16]);
        }
        for s in &p.sails {
            let mut whole = p.back.clone();
            for y in 0..48 {
                for x in 0..48 {
                    if s.get(x, y) != 1 {
                        whole.set(SAIL_AT.0 * 8 + x, SAIL_AT.1 * 8 + y, s.get(x, y));
                    }
                }
            }
            for y in 0..6 {
                for x in 0..6 {
                    sails.extend(whole.tile(SAIL_AT.0 + x, SAIL_AT.1 + y));
                }
            }
        }
    }
    let end = if p.water { 14 } else { ROWS };
    let main_rows = 14 - p.main_top as usize;
    let titled = p.name == "TITLE";
    for (r, row) in map.chunks_mut(32).enumerate().take(end) {
        if !titled && r >= p.main_top as usize && r < 14 {
            continue;
        }
        for (x, m) in row.iter_mut().enumerate() {
            let (sx, sy) = (x as i32 - SAIL_AT.0, r as i32 - SAIL_AT.1);
            *m = if !p.sails.is_empty() && (0..6).contains(&sx) && (0..6).contains(&sy) {
                (sail_base as i32 + sy * 6 + sx) as u8
            } else {
                id(t.add(p.back.tile(x as i32, r as i32)))
            };
        }
    }
    let scenery = t.data.len();
    let mut columns = Vec::new();
    for x in 0..p.width / 8 {
        for y in 0..main_rows as i32 {
            columns.push(id(t.add(p.main.tile(x, y))));
        }
    }
    let path = t.data.len();
    let mut strip = Vec::new();
    if let Some(s) = &p.strip {
        for x in 0..s.w / 8 {
            for y in 0..3 {
                strip.push(id(t.add(s.tile(x, y))));
            }
        }
    }
    let count = t.data.len();
    if count > 160 {
        return Err(format!(
            "{} needs {count} tiles, 160 fit: {scenery} scenery, {} path, {} strip",
            p.name,
            path - scenery,
            count - path
        ));
    }
    Ok(Packed {
        tiles: t.bytes(),
        count,
        map,
        columns,
        rows: main_rows,
        strip,
        sails,
        sail_base,
    })
}

/// What the screen will look like at a camera position, for review without an emulator.
pub fn preview(p: &Place, cam: i32, hour: usize) -> Canvas {
    let mut idx = Canvas::new(160, 144, 1);
    let titled = p.name == "TITLE";
    for y in 0..144 {
        let src = if p.water && y >= WATERLINE {
            mirror(y - WATERLINE)
        } else {
            y
        };
        let row = (src / 8) as usize;
        let s = match p.rates[row] {
            MAIN => cam,
            HALF => cam / 2,
            QUARTER => cam / 4,
            EIGHTH => cam / 8,
            FRONT => cam * 3 / 2,
            _ => 0,
        };
        for x in 0..160 {
            let c = if !titled && src >= p.main_top * 8 && src < WATERLINE {
                p.main.get(x + s, src - p.main_top * 8)
            } else {
                let (u, v) = ((x + s) & 255, src);
                let (sx, sy) = (u - SAIL_AT.0 * 8, v - SAIL_AT.1 * 8);
                let over = p
                    .sails
                    .first()
                    .filter(|f| sx >= 0 && sy >= 0 && sx < f.w && sy < f.h);
                match over.map(|f| f.get(sx, sy)) {
                    Some(c) if c != 1 => c,
                    _ => p.back.get(u, v),
                }
            };
            let bgp = p.hours[hour][y as usize];
            idx.set(x, y, (bgp >> (c * 2)) & 3);
        }
    }
    idx
}
