//! Names for places in memory: the labels the linker writes down, `value`
//! lines in `game.t4`, and `frame`, which every game has.

use super::super::shelf::paths::Project;
use super::super::shelf::report::Finding;
use super::game::{self, Game, address_of};
use std::collections::BTreeMap;

/// What a name in a route means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// One byte, or two with the low one first.
    Memory { address: u16, bytes: u8 },
    /// Frames since the game began.
    Frame,
}

#[derive(Debug, Default)]
pub struct Names {
    known: BTreeMap<String, Place>,
    /// The place in the game that is also called `frame`.
    pub frame: Option<u16>,
}

/// Where the processor finds memory that changes.
const FIRST: u16 = 0x8000;

impl Names {
    /// Collect the names of `game`. Labels are read from the file `game.t4`
    /// names, or from the one beside the image if it is there.
    pub fn load(project: &Project, game: &Game, image: &str) -> Result<Self, Box<Finding>> {
        let broken = |file: &str, line, title: String| {
            Box::new(Finding {
                rule: "t4.line".into(),
                title,
                file: Some(file.into()),
                line,
                ..Finding::default()
            })
        };
        let mut names = Self::default();
        let file = match &game.labels {
            Some(file) => Some(file.clone()),
            None => {
                let file = labels_of(image);
                let there = project
                    .path(&file)
                    .map_err(|problem| broken(&file, None, problem))?;
                there.is_file().then_some(file)
            }
        };
        if let Some(file) = &file {
            let text = project
                .read_text(file)
                .map_err(|problem| broken(file, None, problem))?;
            for (name, address) in
                labels(&text).map_err(|(line, text)| broken(file, Some(line), text))?
            {
                names
                    .known
                    .insert(name, Place::Memory { address, bytes: 1 });
            }
        }
        // The maker's own names win over labels.
        for value in &game.values {
            let address = match names.direct(&value.at) {
                Some(Place::Memory { address, .. }) => address,
                _ => {
                    let mut text = names.unknown(&value.at);
                    if file.is_none() {
                        text += ". There are no labels yet, because the game has not been built";
                    }
                    return Err(broken(game::FILE, Some(value.line), text));
                }
            };
            let place = Place::Memory {
                address,
                bytes: value.bytes,
            };
            names.known.insert(value.name.clone(), place);
        }
        if let Some(Place::Memory { address, .. }) =
            names.known.insert("frame".into(), Place::Frame)
        {
            names.frame = Some(address);
        }
        Ok(names)
    }

    fn direct(&self, name: &str) -> Option<Place> {
        let plain = address_of(name).map(|address| Place::Memory { address, bytes: 1 });
        plain.or_else(|| self.known.get(name).copied())
    }

    fn unknown(&self, name: &str) -> String {
        match nearest(name, self.known.keys().map(String::as_str)) {
            Some(known) => format!("nothing is called {name:?}. Did you mean {known:?}?"),
            None => format!("nothing is called {name:?}"),
        }
    }

    /// What `name` means, or how to give it a meaning.
    pub fn find(&self, name: &str) -> Result<Place, String> {
        let Some(place) = self.direct(name) else {
            return Err(match name {
                "late" => "late is not something a Game Boy emulator can tell. Count late frames in your game, as the starter does in wLate, and write: value late wLate".into(),
                _ => format!(
                    "{}. Use a label of your program, or give it a place in game.t4, such as: value {name} $C012",
                    self.unknown(name)
                ),
            });
        };
        if let Place::Memory { address, bytes } = place
            && (address < FIRST || address.checked_add(u16::from(bytes) - 1).is_none())
        {
            return Err(format!(
                "{name} is at ${address:04X}, which is on the cartridge and never changes. A route can look at $8000 and up"
            ));
        }
        Ok(place)
    }
}

/// The label file beside an image.
pub fn labels_of(image: &str) -> String {
    format!("{}.sym", image.strip_suffix(".gb").unwrap_or(image))
}

/// Read the symbol file of `rgblink -n`: lines such as `00:c012 wScore`.
pub fn labels(text: &str) -> Result<Vec<(String, u16)>, (usize, String)> {
    let mut found = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.split(';').next().unwrap_or_default();
        let words: Vec<&str> = line.split_whitespace().collect();
        let (place, name) = match words[..] {
            [] => continue,
            [place, name] => (place, name),
            _ => return Err((i + 1, NOT_LABELS.into())),
        };
        let address = place
            .split_once(':')
            .and_then(|(_, address)| address_of(&format!("${address}")))
            .ok_or((i + 1, NOT_LABELS.to_string()))?;
        found.push((name.to_string(), address));
    }
    Ok(found)
}

const NOT_LABELS: &str =
    "this is not a label file. cargo t4 build makes one, and so does: rgblink -n FILE";

/// The name that is at most two letters away from `name`.
pub fn nearest<'a>(name: &str, known: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let name = name.to_lowercase();
    known
        .map(|known| (steps(&known.to_lowercase(), &name), known))
        .filter(|(steps, _)| *steps <= 2)
        .min()
        .map(|(_, known)| known)
}

/// How many letters to change, add or remove to get from `a` to `b`.
fn steps(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().take(64).collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().take(64).enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = corner + usize::from(x != *y);
            corner = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(corner + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Names {
        let mut names = Names::default();
        let text = "; File generated by rgblink\n00:c012 wScore\n00:0150 Start\n01:a000 sBest\n";
        for (name, address) in labels(text).unwrap() {
            names
                .known
                .insert(name, Place::Memory { address, bytes: 1 });
        }
        names.known.insert("frame".into(), Place::Frame);
        names
    }

    #[test]
    fn finds_labels_addresses_and_what_every_game_has() {
        let names = names();
        let at = |address| Ok(Place::Memory { address, bytes: 1 });
        assert_eq!(names.find("wScore"), at(0xc012));
        assert_eq!(names.find("sBest"), at(0xa000));
        assert_eq!(names.find("$FF80"), at(0xff80));
        assert_eq!(names.find("frame"), Ok(Place::Frame));
    }

    #[test]
    fn unknown_names_get_a_useful_answer() {
        let names = names();
        for (name, says) in [
            ("wScor", "Did you mean \"wScore\""),
            ("WSCORE", "Did you mean \"wScore\""),
            ("lives", "value lives $C012"),
            ("late", "wLate"),
            ("Start", "never changes"),
            ("$0100", "never changes"),
        ] {
            let problem = names.find(name).unwrap_err();
            assert!(problem.contains(says), "{name}: {problem}");
        }
        for bad in ["PK\u{3}", "00:zz wB", "wB c012", "0:c0123 wB", "c012 wB"] {
            assert!(labels(bad).is_err(), "{bad}");
        }
    }
}
