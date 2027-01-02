//! The lines a program needs to show a picture that it does not use yet.

use super::super::run::game::Game;
use super::super::shelf::paths::Project;
use super::ALL;
use super::item::{Item, Kind};
use std::collections::BTreeSet;

/// Files of the program that are read.
const MOST: usize = 200;

/// A game can say where its pictures are drawn, as the starter does. It draws
/// them with its own routine, which takes what `ArtSprite` takes.
const DRAW_HERE: &str = "; Draw more pictures below this line.";
const OWN_ROUTINE: &str = "DrawFrame";

/// The sources of the project, as far as they include each other by name.
#[derive(Default)]
pub struct Program {
    files: Vec<(String, String)>,
}

impl Program {
    pub fn read(project: &Project, game: &Game) -> Self {
        let mut out = Self::default();
        let Some(main) = &game.main else { return out };
        let folder = main.rsplit_once('/').map_or("", |(folder, _)| folder);
        let mut waiting = vec![main.clone()];
        let mut seen = BTreeSet::new();
        while let Some(name) = waiting.pop() {
            if name.starts_with("build/") || seen.len() >= MOST || !seen.insert(name.clone()) {
                continue;
            }
            let Ok(text) = project.read_text(&name) else {
                continue;
            };
            for line in text.lines() {
                let code = line.split(';').next().unwrap_or_default().trim();
                let Some((word, rest)) = code.split_once(char::is_whitespace) else {
                    continue;
                };
                if word.eq_ignore_ascii_case("include")
                    && let Some(file) = rest.trim().strip_prefix('"')
                    && let Some((file, _)) = file.split_once('"')
                {
                    let beside = format!("{folder}/{file}");
                    let there = project.path(file).is_ok_and(|path| path.is_file());
                    waiting.push(if there { file.into() } else { beside });
                }
            }
            out.files.push((name, text));
        }
        out
    }

    /// The first file with all of `words` on one line, and that line.
    fn line(&self, words: &[&str]) -> Option<(&str, &str)> {
        self.files.iter().find_map(|(name, text)| {
            let line = text.lines().find(|line| {
                let code = line.split(';').next().unwrap_or_default();
                words.iter().all(|word| code.contains(word))
            })?;
            Some((name.as_str(), line.trim()))
        })
    }

    /// What to add for this picture, or nothing if the program uses it.
    pub fn lines_for(&self, item: &Item) -> Vec<String> {
        let name = item.label();
        let upper = name.to_uppercase();
        let tiles = format!("{name}_tiles");
        let Some((main, _)) = self.files.first() else {
            return Vec::new();
        };
        if self.line(&[&tiles]).is_some() {
            return Vec::new();
        }
        let mut out = vec![format!(
            "  {:<9} your program does not use it yet. Add these lines.",
            "Next"
        )];
        let mut block = |place: String, lines: &[String]| {
            out.push(format!("            {place}"));
            out.extend(lines.iter().map(|line| format!("                {line}")));
        };
        let below = |line: Option<(&str, &str)>, other: String| match line {
            Some((file, line)) => format!("In {file}, below the first {line}"),
            None => other,
        };
        if self.line(&["INCLUDE", ALL]).is_none() {
            block(
                format!("In {main}, in a SECTION of ROM0"),
                &[format!("INCLUDE \"{ALL}\"")],
            );
        }
        let mut loads = vec![format!("ld hl, {tiles}"), "call ArtLoad".into()];
        if matches!(item.kind, Kind::Background | Kind::Window) {
            let (map, more) = match item.kind {
                Kind::Window => ("$9C00", " ; the map of the window"),
                _ => ("$9800", ""),
            };
            loads.extend([
                format!("ld hl, {name}_map"),
                format!("ld de, {map}{more}"),
                format!("ld bc, {upper}_HEIGHT << 8 | {upper}_WIDTH"),
                "call ArtMap".into(),
            ]);
        }
        let known = self.line(&["call", "ArtLoad"]);
        block(
            below(
                known,
                "Where the game loads its tiles, while the screen is off".into(),
            ),
            &loads,
        );
        if self.line(&["ART_LCDC"]).is_none() {
            let (register, value) = match item.is_sprite() {
                true => ("$FF48", "ART_OBP0"),
                false => ("$FF47", "ART_BGP"),
            };
            let bits = match item.kind {
                Kind::Window => "%11100001",
                _ if item.is_sprite() => "%10000011",
                _ => "%10000001",
            };
            block(
                "After that, to switch the screen on".into(),
                &[
                    format!("ld a, {value}"),
                    format!("ldh [{register}], a"),
                    format!("ld a, {bits} | ART_LCDC"),
                    "ldh [$FF40], a".into(),
                ],
            );
        }
        match &item.kind {
            Kind::Letters(letters) => {
                let some: String = letters.iter().take(4).collect();
                block(
                    "Where your words are".into(),
                    &[format!("SETCHARMAP {name}_letters"), format!("db {some:?}")],
                );
            }
            Kind::Sprite { .. } => {
                let here = self
                    .files
                    .iter()
                    .find(|(_, text)| text.lines().any(|line| line.trim() == DRAW_HERE));
                let own = here.filter(|_| self.line(&[&format!("{OWN_ROUTINE}:")]).is_some());
                let (place, routine) = match own {
                    Some((file, _)) => (format!("In {file}, below {DRAW_HERE}"), OWN_ROUTINE),
                    None => (
                        below(
                            self.line(&["call", "ArtSprite"]),
                            "Once for each picture on the screen, with de in your list of sprites"
                                .into(),
                        ),
                        "ArtSprite",
                    ),
                };
                block(
                    place,
                    &[
                        "ld b, 80            ; pixels from the left".into(),
                        "ld c, 72            ; pixels from the top".into(),
                        "ld a, 0             ; which frame".into(),
                        format!("ld hl, {name}_frames"),
                        format!("call {routine}"),
                    ],
                );
            }
            _ => {}
        }
        out
    }
}
