//! What an `art` line of `game.t4` asks for.

use super::super::run::game::ArtLine;
use super::super::shelf::lines::{Line, Problem};
use super::shade::Rgb;

/// Pixels on the side of a tile.
pub const SIDE: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Background,
    Window,
    /// A sheet of letters, and which ones it holds.
    Letters(Vec<char>),
    Sprite {
        width: usize,
        height: usize,
        tall: bool,
    },
}

#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub file: String,
    /// Its line in `game.t4`, or nothing for a picture named by hand.
    pub line: Option<usize>,
    pub kind: Kind,
    /// Where it is loaded. Without any, it always is.
    pub scenes: Vec<String>,
    /// Colours of the picture and the shade each stands for.
    pub shades: Vec<(Rgb, u8)>,
    pub clear: Option<Rgb>,
    pub reduce: bool,
    pub dither: Option<bool>,
    /// The number its first tile has to have.
    pub at: Option<u8>,
    /// Sprites: the same frames once more, looking the other way.
    pub mirror: bool,
}

const WORDS: [&str; 7] = [
    "scene", "shade", "clear", "reduce", "dither", "at", "mirror",
];

impl Item {
    pub fn read(art: &ArtLine) -> Result<Self, Problem> {
        let line = &art.line;
        let words: Vec<&str> = line.values()[3..].iter().map(String::as_str).collect();
        let mut item = Self::bare(&art.name, &art.file, &words).map_err(|text| line.error(text))?;
        item.line = Some(line.number);
        for child in &line.children {
            child.no_children()?;
            item.more(child)?;
        }
        Ok(item)
    }

    /// A picture without a line of its own. `words` come after `as`.
    pub fn bare(name: &str, file: &str, words: &[&str]) -> Result<Self, String> {
        if !file.to_lowercase().ends_with(".png") {
            return Err(format!("a picture is a .png file, not {file:?}"));
        }
        Ok(Self {
            name: name.into(),
            file: file.into(),
            line: None,
            kind: kind(words)?,
            scenes: Vec::new(),
            shades: Vec::new(),
            clear: None,
            reduce: false,
            dither: None,
            at: None,
            mirror: false,
        })
    }

    fn more(&mut self, line: &Line) -> Result<(), Problem> {
        let form = |text: &str| line.error(format!("write this line as: {text}"));
        match line.word() {
            "scene" => {
                line.count(1..=16, "scene title play")?;
                self.scenes.extend(line.values().iter().cloned());
            }
            "shade" => {
                let text = "shade #F0C040 1, with 0 for the lightest shade and 3 for the darkest";
                line.count(2..=2, text)?;
                let color = color(line.text(0, "a colour")?).ok_or_else(|| form(text))?;
                let shade = line.number::<u8>(1, "a shade")?;
                if shade > 3 {
                    return Err(form(text));
                }
                self.shades.push((color, shade));
            }
            "clear" => {
                let text = "clear #FF00FF";
                line.count(1..=1, text)?;
                let color = color(line.text(0, "a colour")?).ok_or_else(|| form(text))?;
                self.clear = Some(color);
            }
            "reduce" => {
                line.count(0..=0, "reduce")?;
                self.reduce = true;
            }
            "dither" => {
                line.count(1..=1, "dither off")?;
                self.dither = Some(match line.text(0, "on or off")? {
                    "on" => true,
                    "off" => false,
                    _ => return Err(form("dither off, or dither on")),
                });
            }
            "at" => {
                line.count(1..=1, "at 128")?;
                self.at = Some(line.number(0, "a tile from 0 to 255")?);
            }
            "mirror" => {
                line.count(0..=0, "mirror")?;
                if !self.is_sprite() {
                    return Err(line.error("only sprites can be mirrored"));
                }
                self.mirror = true;
            }
            _ => return Err(line.unknown(&WORDS)),
        }
        Ok(())
    }

    pub fn is_sprite(&self) -> bool {
        matches!(self.kind, Kind::Sprite { .. })
    }

    /// Whether both can be in video memory at once.
    pub fn meets(&self, other: &Self) -> bool {
        self.scenes.is_empty()
            || other.scenes.is_empty()
            || self.scenes.iter().any(|scene| other.scenes.contains(scene))
    }

    /// Its name in assembly.
    pub fn label(&self) -> String {
        self.name.replace('-', "_")
    }
}

fn kind(words: &[&str]) -> Result<Kind, String> {
    let wrong = || {
        "after as comes background, window, sprite 16x16, sprite 16x16 tall, or letters \"0123\""
            .to_string()
    };
    match words {
        ["background"] => Ok(Kind::Background),
        ["window"] => Ok(Kind::Window),
        ["letters", letters] => {
            let all: Vec<char> = letters.chars().collect();
            for (i, letter) in all.iter().enumerate() {
                if letter.is_control() || all[..i].contains(letter) {
                    return Err(format!(
                        "the letter {letter:?} is there twice, or cannot be one"
                    ));
                }
            }
            if all.is_empty() || all.len() > 256 {
                return Err("letters needs 1 to 256 letters, in the order of the picture".into());
            }
            Ok(Kind::Letters(all))
        }
        ["sprite", size] | ["sprite", size, "tall"] => {
            let tall = words.len() == 3;
            let (width, height) = size.split_once('x').ok_or_else(wrong)?;
            let side = |text: &str| text.parse::<usize>().map_err(|_| wrong());
            let (width, height) = (side(width)?, side(height)?);
            if ![width, height].iter().all(|side| (1..=160).contains(side)) {
                return Err("a frame is 1 to 160 pixels wide and high".into());
            }
            Ok(Kind::Sprite {
                width,
                height,
                tall,
            })
        }
        _ => Err(wrong()),
    }
}

/// Read `#F0C040`.
pub fn color(text: &str) -> Option<Rgb> {
    let digits = text.strip_prefix('#')?;
    let plain = digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit());
    let number = plain.then(|| u32::from_str_radix(digits, 16).ok())??;
    let [_, r, g, b] = number.to_be_bytes();
    Some([r, g, b])
}
