//! Four-shade drawing surface and tile packer.
use std::collections::HashMap;

#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Small deterministic hash, so every build draws the same picture.
pub fn noise(x: i32, y: i32, seed: i32) -> u32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1)
        ^ (y as u32).wrapping_mul(0x85eb_ca77)
        ^ (seed as u32).wrapping_mul(0xc2b2_ae3d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x2c1b_3c6d);
    n ^= n >> 12;
    n = n.wrapping_mul(0x297a_2d39);
    n ^ (n >> 15)
}

impl Canvas {
    pub fn new(w: i32, h: i32, c: u8) -> Self {
        Self {
            w,
            h,
            px: vec![c; (w * h) as usize],
        }
    }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return 1;
        }
        self.px[(y * self.w + x) as usize]
    }
    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = c;
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, c);
            }
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        self.rect(x, y, w, 1, c);
        self.rect(x, y + h - 1, w, 1, c);
        self.rect(x, y, 1, h, c);
        self.rect(x + w - 1, y, 1, h, c);
    }
    /// Ordered dither between two shades. `level` runs from 0 (all a) to 16 (all b).
    pub fn dith(&mut self, x: i32, y: i32, a: u8, b: u8, level: i32) {
        let t = BAYER[(y & 3) as usize][(x & 3) as usize] as i32;
        self.set(x, y, if t < level { b } else { a });
    }
    pub fn dither(&mut self, r: (i32, i32, i32, i32), a: u8, b: u8, level: i32) {
        for j in r.1..r.1 + r.3 {
            for i in r.0..r.0 + r.2 {
                self.dith(i, j, a, b, level);
            }
        }
    }
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), c: u8) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.set(
                a.0 + (dx * i * 2 + n * dx.signum()) / (2 * n),
                a.1 + (dy * i * 2 + n * dy.signum()) / (2 * n),
                c,
            );
        }
    }
    pub fn thick(&mut self, a: (i32, i32), b: (i32, i32), c: u8) {
        self.line(a, b, c);
        self.line((a.0 + 1, a.1), (b.0 + 1, b.1), c);
    }
    pub fn disc(&mut self, cx: i32, cy: i32, r: i32, c: u8) {
        self.oval(cx, cy, r, r, c);
    }
    pub fn oval(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u8) {
        for y in -ry..=ry {
            for x in -rx..=rx {
                if x * x * ry * ry + y * y * rx * rx <= rx * rx * ry * ry + rx * ry {
                    self.set(cx + x, cy + y, c);
                }
            }
        }
    }
    /// Filled polygon, even-odd rule on pixel centres.
    pub fn poly(&mut self, p: &[(i32, i32)], c: u8) {
        let (lo, hi) = (
            p.iter().map(|q| q.1).min().unwrap(),
            p.iter().map(|q| q.1).max().unwrap(),
        );
        for y in lo..=hi {
            let fy = y as f32 + 0.5;
            let mut xs: Vec<f32> = Vec::new();
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                let (ay, by) = (a.1 as f32, b.1 as f32);
                if (ay <= fy) != (by <= fy) {
                    xs.push(a.0 as f32 + (fy - ay) / (by - ay) * (b.0 - a.0) as f32);
                }
            }
            xs.sort_by(f32::total_cmp);
            for s in xs.as_chunks::<2>().0 {
                for x in s[0].round() as i32..s[1].round() as i32 {
                    self.set(x, y, c);
                }
            }
        }
    }
    /// Paint an ASCII drawing. '.' and ' ' are transparent.
    pub fn art(&mut self, x: i32, y: i32, rows: &[&str]) {
        for (j, r) in rows.iter().enumerate() {
            for (i, ch) in r.bytes().enumerate() {
                if ch.is_ascii_digit() {
                    self.set(x + i as i32, y + j as i32, ch - b'0');
                }
            }
        }
    }
    pub fn flip_x(&self) -> Self {
        let mut o = Self::new(self.w, self.h, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                o.set(self.w - 1 - x, y, self.get(x, y));
            }
        }
        o
    }
    pub fn tile(&self, tx: i32, ty: i32) -> [u8; 16] {
        let mut t = [0; 16];
        for y in 0..8 {
            for x in 0..8 {
                let c = self.px[((ty * 8 + y) * self.w + tx * 8 + x) as usize];
                t[y as usize * 2] |= (c & 1) << (7 - x);
                t[y as usize * 2 + 1] |= (c >> 1) << (7 - x);
            }
        }
        t
    }
    /// Plain PPM of the raw shade indices, for looking at art without an emulator.
    pub fn ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.w, self.h).into_bytes();
        for &c in &self.px {
            out.extend([[245, 170, 90, 20][c as usize]; 3]);
        }
        out
    }
}

/// A shared dictionary of unique 8 by 8 tiles.
#[derive(Default)]
pub struct Tiles {
    pub data: Vec<[u8; 16]>,
    seen: HashMap<[u8; 16], usize>,
}

impl Tiles {
    pub fn add(&mut self, t: [u8; 16]) -> usize {
        *self.seen.entry(t).or_insert_with(|| {
            self.data.push(t);
            self.data.len() - 1
        })
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.data.concat()
    }
}
