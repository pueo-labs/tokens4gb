//! Sprites: frames cut into pieces of 8 by 8 or 8 by 16, two palettes of three
//! shades for the whole game, and flips.

use super::super::run::core::SPRITES_ON_A_LINE;
use super::super::run::game::advice;
use super::super::shelf::report::{Evidence, Finding};
use super::item::{Item, SIDE};
use super::shade::{CLEAR, word};
use super::tiles::Tile;
use std::collections::HashMap;

/// Hardware sprites there are at all.
pub const ALL: usize = 40;
/// The three shades of each palette, from light to dark.
pub type Palettes = Vec<[u8; 3]>;
/// Every palette there can be.
const CHOICES: [[u8; 3]; 4] = [[0, 2, 3], [0, 1, 3], [1, 2, 3], [0, 1, 2]];

/// A piece of a frame, still in shades. Tall ones have 128 pixels.
pub struct Cut {
    /// From the top left corner of its frame.
    pub x: i32,
    pub y: i32,
    pixels: Vec<u8>,
    /// Where it is in the whole sheet.
    place: (usize, usize),
}

/// One hardware sprite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub x: i32,
    pub y: i32,
    /// Counted in the tiles of this picture.
    pub tile: usize,
    pub palette: u8,
    pub across: bool,
    pub down: bool,
}

/// The byte that comes after the tile in sprite memory.
pub fn attributes(piece: &Piece) -> u8 {
    piece.palette << 4 | u8::from(piece.across) << 5 | u8::from(piece.down) << 6
}

pub struct Sheet<'a> {
    pub item: &'a Item,
    pub pixels: &'a [u8],
    pub width: usize,
    pub frame: (usize, usize),
    pub tall: bool,
}

impl Sheet<'_> {
    fn high(&self) -> usize {
        if self.tall { 2 * SIDE } else { SIDE }
    }

    /// The pieces of every frame, with as few as possible.
    pub fn cut(&self) -> Vec<Vec<Cut>> {
        let (width, height) = self.frame;
        let across = self.width / width;
        let down = self.pixels.len() / self.width / height;
        let corners = (0..across * down).map(|i| (i % across * width, i / across * height));
        corners.map(|corner| self.cut_frame(corner)).collect()
    }

    fn cut_frame(&self, corner: (usize, usize)) -> Vec<Cut> {
        let (width, height) = self.frame;
        let clear = |x: i32, y: i32| {
            let inside = (0..width as i32).contains(&x) && (0..height as i32).contains(&y);
            !inside || self.shade(corner, x, y) == CLEAR
        };
        // Try every way to lay the grid, and take the one with fewest pieces.
        let high = self.high() as i32;
        let mut best: Option<Vec<(i32, i32)>> = None;
        for top in (1 - high..=0).rev() {
            for left in (1 - SIDE as i32..=0).rev() {
                let rows = (top..height as i32).step_by(high as usize);
                let places =
                    rows.flat_map(|y| (left..width as i32).step_by(SIDE).map(move |x| (x, y)));
                let used: Vec<(i32, i32)> = places
                    .filter(|&(x, y)| {
                        (0..high).any(|dy| (0..SIDE as i32).any(|dx| !clear(x + dx, y + dy)))
                    })
                    .collect();
                if best.as_ref().is_none_or(|best| used.len() < best.len()) {
                    best = Some(used);
                }
            }
        }
        let pieces = best.unwrap_or_default().into_iter().map(|(x, y)| {
            let dots = (0..high).flat_map(|dy| (0..SIDE as i32).map(move |dx| (x + dx, y + dy)));
            let pixels = dots
                .map(|(x, y)| {
                    if clear(x, y) {
                        CLEAR
                    } else {
                        self.shade(corner, x, y)
                    }
                })
                .collect();
            let place = |from: usize, off: i32| from + off.max(0) as usize;
            Cut {
                x,
                y,
                pixels,
                place: (place(corner.0, x), place(corner.1, y)),
            }
        });
        pieces.collect()
    }

    fn shade(&self, corner: (usize, usize), x: i32, y: i32) -> u8 {
        self.pixels[(corner.1 + y as usize) * self.width + corner.0 + x as usize]
    }

    /// More than the console can show of one frame.
    pub fn check(&self, frames: &[Vec<Cut>]) -> Vec<Finding> {
        let mut out = Vec::new();
        let base = |title: String, frame: usize| Finding {
            title,
            file: Some(self.item.file.clone()),
            area: Some(format!("frame {frame}")),
            evidence: Some(Evidence::Calculated),
            ..Finding::default()
        };
        for (number, pieces) in frames.iter().enumerate() {
            let (count, line) = fullest(pieces, self.high());
            if pieces.len() > ALL {
                out.push(Finding {
                    rule: "gb.sprites".into(),
                    found: Some(format!("{} sprites", pieces.len())),
                    limit: Some(format!("{ALL} on the whole screen")),
                    fixes: vec![advice("Draw what stands still as background.")],
                    ..base(
                        "This frame alone needs more sprites than there are".into(),
                        number,
                    )
                });
            } else if count > SPRITES_ON_A_LINE {
                out.push(Finding {
                    rule: "gb.sprite-line".into(),
                    area: Some(format!("frame {number}, line {line}")),
                    found: Some(format!("{count} sprites")),
                    limit: Some(SPRITES_ON_A_LINE.to_string()),
                    why: Some("The eleventh and later sprites are not drawn on that line.".into()),
                    fixes: vec![advice(format!(
                        "Make it at most {} pixels wide there.",
                        SPRITES_ON_A_LINE * SIDE
                    ))],
                    ..base(
                        "This frame alone has too many sprites on a line".into(),
                        number,
                    )
                });
            }
        }
        for cut in frames.iter().flatten() {
            let set = set(&cut.pixels);
            if set.count_ones() > 3 {
                let (x, y) = cut.place;
                out.push(Finding {
                    rule: "gb.sprite-shades".into(),
                    area: Some(format!("8 by {} pixels at {x},{y}", self.high())),
                    found: Some("4 shades in one sprite".into()),
                    limit: Some("3 shades and clear".into()),
                    fixes: vec![
                        advice(format!("Paint {} there with a neighbouring shade.", rarest(cut))),
                        advice(format!(
                            "Or let the tool use three shades for the whole sheet: write reduce under its line in {}.",
                            super::game::FILE
                        )),
                    ],
                    ..base("One sprite has too many shades".into(), 0)
                });
            }
        }
        out.truncate(12);
        out
    }
}

/// The most pieces on one line, and that line.
pub fn fullest(pieces: &[Cut], high: usize) -> (usize, i32) {
    let on = |line: i32| {
        let covers = |cut: &&Cut| (cut.y..cut.y + high as i32).contains(&line);
        pieces.iter().filter(covers).count()
    };
    let last = pieces.iter().map(|cut| cut.y + high as i32).max();
    (0..last.unwrap_or(0))
        .map(|line| (on(line), line))
        .max_by_key(|&(count, line)| (count, -line))
        .unwrap_or((0, 0))
}

/// The shades in some pixels, as bits.
fn set(pixels: &[u8]) -> u8 {
    let shades = pixels.iter().filter(|shade| **shade != CLEAR);
    shades.fold(0, |set, shade| set | 1 << shade)
}

fn rarest(cut: &Cut) -> String {
    let count = |shade: &u8| cut.pixels.iter().filter(|own| *own == shade).count();
    let shade = (0..4).min_by_key(count).unwrap_or(1);
    format!("the {} {}", count(&shade), word(shade))
}

fn bits(palette: &[u8; 3]) -> u8 {
    set(palette)
}

/// Two palettes that are enough for every piece of every sheet.
pub fn palettes(all: &[(&Item, &Vec<Vec<Cut>>)]) -> Result<Palettes, Box<Finding>> {
    let mut sets: Vec<(u8, &Item, (usize, usize))> = Vec::new();
    for (item, frames) in all {
        for cut in frames.iter().flatten() {
            let own = set(&cut.pixels);
            if !sets.iter().any(|(set, ..)| *set == own) {
                sets.push((own, item, cut.place));
            }
        }
    }
    let fits = |set: u8, palette: &[u8; 3]| set & !bits(palette) == 0;
    let alone = CHOICES.iter().map(|own| vec![*own]);
    let pairs = (0..4).flat_map(|i| (i + 1..4).map(move |j| vec![CHOICES[i], CHOICES[j]]));
    let choices: Vec<Palettes> = alone.chain(pairs).collect();
    let enough = |palettes: &&Palettes| {
        sets.iter()
            .all(|(set, ..)| palettes.iter().any(|own| fits(*set, own)))
    };
    if let Some(found) = choices.iter().find(enough) {
        return Ok(found.clone());
    }
    // Name the piece that is in the way of the best pair.
    let missed = |palettes: &&Palettes| {
        sets.iter()
            .filter(|(set, ..)| !palettes.iter().any(|own| fits(*set, own)))
            .count()
    };
    let best = choices
        .iter()
        .min_by_key(missed)
        .cloned()
        .unwrap_or_default();
    let odd = sets
        .iter()
        .find(|(set, ..)| !best.iter().any(|own| fits(*set, own)));
    let words = |set: u8| {
        let shades = (0..4).filter(|shade| set >> shade & 1 == 1);
        shades.map(word).collect::<Vec<_>>().join(", ")
    };
    let mut finding = Finding {
        rule: "gb.sprite-palettes".into(),
        title: "The sprites need more than two palettes".into(),
        limit: Some("2 palettes of 3 shades and clear, for all sprites of the game".into()),
        evidence: Some(Evidence::Calculated),
        ..Finding::default()
    };
    if let Some((set, item, (x, y))) = odd {
        finding.file = Some(item.file.clone());
        finding.area = Some(format!("the sprite at {x},{y}"));
        finding.found = Some(format!("it uses {}", words(*set)));
        finding.fixes = best
            .iter()
            .map(|own| advice(format!("Paint it with only {}.", words(bits(own)))))
            .collect();
    }
    Err(Box::new(finding))
}

/// What a palette is in $FF48 or $FF49.
pub fn register(palette: &[u8; 3]) -> u8 {
    palette[0] << 2 | palette[1] << 4 | palette[2] << 6
}

/// The pixels seen in a mirror.
fn flip(pixels: &[u8], across: bool, down: bool) -> Vec<u8> {
    let last = pixels.len() / SIDE - 1;
    let from = |i: usize| {
        let (x, y) = (i % SIDE, i / SIDE);
        let (x, y) = (
            if across { 7 - x } else { x },
            if down { last - y } else { y },
        );
        pixels[y * SIDE + x]
    };
    (0..pixels.len()).map(from).collect()
}

/// Different tiles, and for each frame its hardware sprites.
pub struct Sprites {
    pub tiles: Vec<Tile>,
    pub frames: Vec<Vec<Piece>>,
    /// Pieces that show a tile that is there already.
    pub repeats: usize,
}

pub fn build(frames: &[Vec<Cut>], palettes: &Palettes, mirror: Option<usize>) -> Sprites {
    let mut known: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut tiles: Vec<Tile> = Vec::new();
    let mut repeats = 0;
    let mut out: Vec<Vec<Piece>> = Vec::new();
    for frame in frames {
        let mut pieces = Vec::new();
        for cut in frame {
            let own = set(&cut.pixels);
            let palette = palettes.iter().position(|p| own & !bits(p) == 0);
            let palette = palette.unwrap_or(0);
            let index = |shade: &u8| {
                let at = palettes[palette].iter().position(|own| own == shade);
                at.map_or(0, |at| at as u8 + 1)
            };
            let pixels: Vec<u8> = cut.pixels.iter().map(index).collect();
            let ways = [(false, false), (true, false), (false, true), (true, true)];
            let same = ways.into_iter().find_map(|(across, down)| {
                let tile = known.get(&flip(&pixels, across, down))?;
                Some((*tile, across, down))
            });
            repeats += usize::from(same.is_some());
            let (tile, across, down) = same.unwrap_or_else(|| {
                let first = tiles.len();
                tiles.extend(pixels.as_chunks::<64>().0);
                known.insert(pixels, first);
                (first, false, false)
            });
            pieces.push(Piece {
                x: cut.x,
                y: cut.y,
                tile,
                palette: palette as u8,
                across,
                down,
            });
        }
        out.push(pieces);
    }
    if let Some(width) = mirror {
        let turned: Vec<Vec<Piece>> = out
            .iter()
            .map(|pieces| {
                let turn = |piece: &Piece| Piece {
                    x: width as i32 - piece.x - SIDE as i32,
                    across: !piece.across,
                    ..*piece
                };
                pieces.iter().map(turn).collect()
            })
            .collect();
        out.extend(turned);
    }
    Sprites {
        tiles,
        frames: out,
        repeats,
    }
}
