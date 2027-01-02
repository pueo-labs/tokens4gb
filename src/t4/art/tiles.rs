//! Tiles: squares of 8 by 8 pixels, the same ones only once.

use super::item::SIDE;
use std::collections::HashMap;

/// One tile, as numbers from 0 to 3, row by row.
pub type Tile = [u8; 64];

/// The 16 bytes of a tile. Each row is two bytes, the low bits first.
pub fn encode(tile: &Tile) -> [u8; 16] {
    std::array::from_fn(|i| {
        let row = &tile[i / 2 * SIDE..][..SIDE];
        row.iter()
            .fold(0, |byte, pixel| byte << 1 | pixel >> (i % 2) & 1)
    })
}

/// Read a tile back from its bytes.
pub fn decode(bytes: &[u8]) -> Tile {
    std::array::from_fn(|i| {
        let bit = 7 - i % SIDE;
        let plane = |plane: usize| bytes[i / SIDE * 2 + plane] >> bit & 1;
        plane(0) | plane(1) << 1
    })
}

/// The tile whose corner is at `x`, `y`.
pub fn cut(pixels: &[u8], width: usize, x: usize, y: usize) -> Tile {
    std::array::from_fn(|i| pixels[(y + i / SIDE) * width + x + i % SIDE])
}

/// A picture as different tiles, and which one each square shows.
pub struct Squares {
    pub tiles: Vec<Tile>,
    pub squares: Vec<usize>,
}

pub fn squares(pixels: &[u8], width: usize) -> Squares {
    let height = pixels.len() / width;
    let mut known: HashMap<Tile, usize> = HashMap::new();
    let mut tiles = Vec::new();
    let mut squares = Vec::new();
    for y in (0..height).step_by(SIDE) {
        for x in (0..width).step_by(SIDE) {
            let tile = cut(pixels, width, x, y);
            squares.push(*known.entry(tile).or_insert_with(|| {
                tiles.push(tile);
                tiles.len() - 1
            }));
        }
    }
    Squares { tiles, squares }
}

/// How different two tiles look. Patches of 2 by 2 count more than single dots,
/// so that two mixtures of the same brightness are close.
fn distance(a: &Tile, b: &Tile) -> u32 {
    let mut dots = 0;
    let mut patches = [0i32; 16];
    for i in 0..64 {
        let off = i32::from(a[i]) - i32::from(b[i]);
        dots += off * off;
        patches[i / 16 * 4 + i % 8 / 2] += off;
    }
    let patches: i32 = patches.iter().map(|off| off * off).sum();
    (dots + patches * 2) as u32
}

impl Squares {
    /// Use the nearest tile instead of a rare one until `most` are left.
    pub fn lessen(&mut self, most: usize) {
        let most = most.max(1);
        let count = self.tiles.len();
        if count <= most {
            return;
        }
        let mut uses = vec![0u32; count];
        self.squares.iter().for_each(|&tile| uses[tile] += 1);
        let mut alive = vec![true; count];
        let mut becomes: Vec<usize> = (0..count).collect();
        let tiles = &self.tiles;
        // For each tile the cheapest other one to give way to.
        let near = |tile: usize, uses: &[u32], alive: &[bool]| {
            let others = (0..count).filter(|&other| other != tile && alive[other]);
            let costs =
                others.map(|other| (distance(&tiles[tile], &tiles[other]) * uses[tile], other));
            costs.min().unwrap_or((u32::MAX, tile))
        };
        let mut best: Vec<(u32, usize)> = (0..count).map(|i| near(i, &uses, &alive)).collect();
        for _ in most..count {
            let living = (0..count).filter(|&tile| alive[tile]);
            let Some(gone) = living.min_by_key(|&tile| (best[tile].0, tile)) else {
                break;
            };
            let heir = best[gone].1;
            alive[gone] = false;
            uses[heir] += uses[gone];
            for target in &mut becomes {
                if *target == gone {
                    *target = heir;
                }
            }
            for tile in 0..count {
                if alive[tile] && (tile == heir || best[tile].1 == gone) {
                    best[tile] = near(tile, &uses, &alive);
                }
            }
        }
        let mut places = vec![0; count];
        let mut kept = Vec::new();
        for (tile, pixels) in self.tiles.iter().enumerate().filter(|(i, _)| alive[*i]) {
            places[tile] = kept.len();
            kept.push(*pixels);
        }
        self.squares
            .iter_mut()
            .for_each(|square| *square = places[becomes[*square]]);
        self.tiles = kept;
    }

    /// The picture these tiles show.
    pub fn pixels(&self, across: usize) -> Vec<u8> {
        let width = across * SIDE;
        let mut out = vec![0; self.squares.len() * 64];
        for (at, &tile) in self.squares.iter().enumerate() {
            for (i, pixel) in self.tiles[tile].iter().enumerate() {
                let x = at % across * SIDE + i % SIDE;
                out[(at / across * SIDE + i / SIDE) * width + x] = *pixel;
            }
        }
        out
    }
}
