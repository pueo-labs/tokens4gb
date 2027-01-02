//! Where tiles go in video memory, for all pictures of the game together. Two
//! that each fit alone could otherwise be loaded over each other.
//!
//! Places are counted from $8000 in steps of one tile, 0 to 383. Sprites see
//! the first 256. The background sees 128 to 383, or also the first 256, by
//! what `tiles` in `game.t4` says.

use super::super::run::game::{Area, FILE, advice};
use super::super::shelf::report::{Evidence, Finding};
use super::item::{Item, Kind};
use std::ops::Range;

pub const PLACES: usize = 384;
const SEEN: usize = 256;

/// The address of a place.
pub fn address(place: usize) -> usize {
    0x8000 + place * 16
}

/// The number that shows a place.
pub fn number(area: Area, sprite: bool, place: usize) -> u8 {
    match area {
        Area::Signed if !sprite && place >= SEEN => (place - SEEN) as u8,
        _ => place as u8,
    }
}

/// The place that a number shows.
pub fn place_of(area: Area, sprite: bool, number: u8) -> usize {
    match area {
        Area::Signed if !sprite && number < 128 => usize::from(number) + SEEN,
        _ => number.into(),
    }
}

/// The places a kind of picture can use, best first.
fn reach(area: Area, sprite: bool) -> [Range<usize>; 2] {
    match (area, sprite) {
        // First what sprites cannot see, then what both can.
        (Area::Signed, false) => [256..384, 128..256],
        (Area::Signed, true) | (Area::Unsigned, _) => [0..256, 0..0],
    }
}

#[derive(Default)]
pub struct Room {
    /// Who is in which places.
    taken: Vec<(Item, Vec<usize>)>,
}

impl Room {
    fn free(&self, item: &Item, area: Area) -> Vec<usize> {
        let mut busy = [false; PLACES];
        for (other, places) in &self.taken {
            if other.meets(item) {
                places.iter().for_each(|place| busy[*place] = true);
            }
        }
        reach(area, item.is_sprite())
            .into_iter()
            .flatten()
            .filter(|place| !busy[*place])
            .collect()
    }

    /// How many tiles `item` could have.
    pub fn left(&self, item: &Item, area: Area) -> usize {
        self.free(item, area).len()
    }

    /// Find places for `count` tiles. Those of letters and sprites are one
    /// after the other. Pairs of tall sprites begin with an even number.
    pub fn take(
        &mut self,
        item: &Item,
        area: Area,
        count: usize,
    ) -> Result<Vec<usize>, Box<Finding>> {
        let free = self.free(item, area);
        let sprite = item.is_sprite();
        let in_a_row = |first: usize| {
            let places = first..first + count;
            places
                .clone()
                .all(|place| free.contains(&place))
                .then(|| places.collect::<Vec<_>>())
        };
        let found = match (item.at, &item.kind) {
            (Some(at), _) => {
                // The numbers go on from 127 to 128, and the places may not.
                let numbers = usize::from(at)..usize::from(at) + count;
                let places: Option<Vec<usize>> = numbers
                    .map(|number| {
                        let place = place_of(area, sprite, u8::try_from(number).ok()?);
                        free.contains(&place).then_some(place)
                    })
                    .collect();
                places
            }
            (None, Kind::Background | Kind::Window) => free.get(..count).map(<[_]>::to_vec),
            (None, Kind::Letters(_)) => {
                let one_part = |places: &Vec<usize>| {
                    places.iter().all(|&p| number(area, false, p) >= 128)
                        || places.iter().all(|&p| number(area, false, p) < 128)
                        || area == Area::Unsigned
                };
                free.iter()
                    .filter_map(|&first| in_a_row(first))
                    .find(one_part)
            }
            (None, Kind::Sprite { tall, .. }) => {
                let step = if *tall { 2 } else { 1 };
                free.iter()
                    .filter(|first| **first % step == 0)
                    .find_map(|&first| in_a_row(first))
            }
        };
        match found {
            Some(places) => {
                self.taken.push((item.clone(), places.clone()));
                Ok(places)
            }
            None => Err(Box::new(self.full(item, area, count, free.len()))),
        }
    }

    fn full(&self, item: &Item, area: Area, count: usize, free: usize) -> Finding {
        let others: Vec<String> = self
            .taken
            .iter()
            .filter(|(other, _)| other.meets(item))
            .map(|(other, places)| format!("{} has {}", other.name, places.len()))
            .collect();
        let [first, second] = reach(area, item.is_sprite());
        let all = first.len() + second.len();
        let mut found = format!("{count} tiles, and {free} of {all} are free");
        if !others.is_empty() {
            found += &format!(". {}", others.join(", "));
        }
        let mut fixes = Vec::new();
        if let Some(at) = item.at {
            fixes.push(advice(format!(
                "Take away the line: at {at}. The tool then finds a place by itself."
            )));
        } else if matches!(item.kind, Kind::Background | Kind::Window) {
            fixes.push(advice(format!(
                "Let the tool use similar tiles for each other: cargo t4 art {} --reduce",
                if item.line.is_some() {
                    &item.name
                } else {
                    &item.file
                }
            )));
            fixes.push(advice(
                "Repeat more: draw on the grid of 8 by 8 pixels, so that equal things become equal tiles.",
            ));
        } else {
            fixes.push(advice(
                "Use fewer or smaller frames, or frames that repeat parts.",
            ));
        }
        if !others.is_empty() {
            fixes.push(advice(format!(
                "If not all of them are on the screen at the same time, say when each is loaded, with a line such as scene title, and scene play, under the art lines in {FILE}."
            )));
        }
        Finding {
            rule: "gb.tiles".into(),
            title: format!("There is no room for the tiles of {}", item.name),
            file: Some(item.file.clone()),
            found: Some(found),
            limit: Some(match item.is_sprite() {
                true => "256 tiles for sprites".into(),
                false => "256 tiles for the background and the window".into(),
            }),
            evidence: Some(Evidence::Calculated),
            fixes,
            ..Finding::default()
        }
    }
}
