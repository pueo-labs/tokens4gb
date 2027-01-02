//! `cargo t4 art`: turn pictures into tiles, maps and sprites, say which place
//! breaks which limit of the console, and show what it will look like.
//!
//! All pictures of a game share one video memory and two palettes for sprites,
//! so they are always converted together.

mod emit;
mod howto;
mod item;
mod room;
mod shade;
mod sprite;
#[cfg(test)]
mod tests;
mod tiles;

use super::Verb;
use super::pocket;
use super::run::game::{self, Area, FILE, Game, Place, Stop, advice};
use super::shelf::hash::sha256_hex;
use super::shelf::json::{Value, object};
use super::shelf::lines::quoted;
use super::shelf::png::{self, Image};
use super::shelf::report::{Evidence, Exit, Finding, Report};
use howto::Program;
use item::{Item, Kind, SIDE};
use room::Room;
use sprite::{Cut, Palettes, Sheet};

pub const VERB: Verb = Verb {
    name: "art",
    about: "Turn pictures into backgrounds and sprites, and show the result",
    run: Some(run),
};

const USE: &str = "write: cargo t4 art [NAME or PICTURE.png] [--as background] [--as sprite 16x16] [--reduce [--apply]] [--project FOLDER]";
const ALL: &str = "build/art/all.inc";
/// Frames that one table can hold.
const FRAMES: usize = 128;

fn run(args: &[String]) -> Report {
    try_run(args.to_vec()).unwrap_or_else(|report| *report)
}

fn usage(problem: impl Into<String>) -> Stop {
    game::stopped("art", Exit::Usage, problem)
}

fn try_run(mut args: Vec<String>) -> Result<Report, Stop> {
    let place = game::place(&mut args).map_err(usage)?;
    let reduce = game::flag(&mut args, "--reduce");
    let apply = game::flag(&mut args, "--apply");
    let kind = kind_words(&mut args);
    if args.len() > 1 || args.iter().any(|word| word.starts_with('-')) {
        return Err(usage(USE));
    }
    let name = args.pop();
    if apply && !reduce {
        return Err(usage(
            "--apply writes what --reduce made into your picture, so it needs both: cargo t4 art NAME --reduce --apply. Nothing was changed",
        ));
    }
    let game = Game::open("art", &place.project)?;
    let bare = match &name {
        Some(name) => bare(&game, name, kind)?,
        None if kind.is_some() => return Err(usage(USE)),
        None => None,
    };
    if game.art.is_empty() && bare.is_none() {
        return Err(usage(format!(
            "there is no picture to convert. Name one, such as cargo t4 art art/hill.png, or write this line in {FILE}: art hill art/hill.png as background"
        )));
    }
    if apply && name.is_none() {
        return Err(usage(
            "--apply changes a picture, so name one: cargo t4 art NAME --reduce --apply. Nothing was changed",
        ));
    }
    let mut report = Report::new("art");
    let mut book = match bare {
        Some(item) => Book::new(&place, &game, vec![item]),
        None => {
            let items = items(&game)?;
            let mut book = Book::new(&place, &game, items);
            book.only = name.map(|name| {
                let own = |item: &&Item| item.name == name || item.file == name;
                let item = book.items.iter().find(own);
                item.map_or(name.clone(), |item| item.name.clone())
            });
            book
        }
    };
    for item in &mut book.items {
        let chosen = book.only.as_ref().is_none_or(|only| *only == item.name);
        item.reduce |= reduce && chosen;
    }
    book.apply = apply;
    book.convert(&mut report);
    report.not_checked.push(
        "how it looks on a real screen. pocket.png is a guess at the first Game Boy, by daylight"
            .into(),
    );
    Ok(report)
}

/// Convert every picture of a game, for `build`. False if one cannot be.
pub fn convert_all(place: &Place, game: &Game, report: &mut Report) -> bool {
    if game.art.is_empty() {
        return true;
    }
    match items(game) {
        Ok(items) => Book::new(place, game, items).convert(report),
        Err(stop) => {
            report.findings.extend(stop.findings);
            false
        }
    }
}

fn items(game: &Game) -> Result<Vec<Item>, Stop> {
    let read = |art| {
        Item::read(art).map_err(|problem| game::one_finding("art", game::broken_line(problem)))
    };
    game.art.iter().map(read).collect()
}

/// Take `--as sprite 16x16 tall` out of the words.
fn kind_words(args: &mut Vec<String>) -> Option<Vec<String>> {
    let at = args.iter().position(|word| word == "--as")?;
    args.remove(at);
    let mut out = Vec::new();
    while args.get(at).is_some_and(|word| !word.starts_with("--")) {
        let word = args.remove(at);
        let done = match out.first().map_or(word.as_str(), String::as_str) {
            "sprite" => out.len() == 1 && args.get(at).is_none_or(|next| next != "tall"),
            "letters" => out.len() == 1,
            _ => true,
        };
        out.push(word);
        if done || out.len() == 3 {
            break;
        }
    }
    Some(out)
}

/// A picture that `game.t4` does not name. Nothing if it does.
fn bare(game: &Game, name: &str, kind: Option<Vec<String>>) -> Result<Option<Item>, Stop> {
    let known = game.art.iter().find(|a| a.name == name || a.file == name);
    if let Some(art) = known {
        if kind.is_some() {
            return Err(usage(format!(
                "{FILE} already says what {} is, so leave out --as",
                art.name
            )));
        }
        return Ok(None);
    }
    if !name.to_lowercase().ends_with(".png") {
        let all: Vec<&str> = game.art.iter().map(|art| art.name.as_str()).collect();
        let all = match all[..] {
            [] => format!("{FILE} names no pictures"),
            _ => format!("There are {}", all.join(", ")),
        };
        return Err(usage(format!(
            "there is no art called {name:?}. {all}. A picture file ends in .png"
        )));
    }
    let words = kind.unwrap_or_else(|| vec!["background".into()]);
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let own = own_name(name);
    if let Some(owner) = game.art.iter().find(|art| art.name == own) {
        return Err(usage(format!(
            "{name} would be written to build/art/{own}, and that belongs to {}. Give it a name of its own in {FILE}: art {own}-2 {} as {}",
            owner.file,
            quoted(name),
            words.join(" ")
        )));
    }
    Item::bare(&own, name, &words).map(Some).map_err(usage)
}

/// A name for the files of `art/My Hill.png`: `my-hill`.
fn own_name(file: &str) -> String {
    let stem = std::path::Path::new(file).file_stem();
    let stem = stem.map_or(String::new(), |stem| stem.to_string_lossy().to_lowercase());
    let simple = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
    let name: String = stem.chars().map(simple).take(32).collect();
    let name = name.trim_matches('-');
    match name.starts_with(|c: char| c.is_ascii_lowercase()) {
        true => name.into(),
        false => format!("art-{name}").trim_end_matches('-').into(),
    }
}

/// Width and height as a PNG says at its start, without unpacking it.
fn size_in(bytes: &[u8]) -> Option<(usize, usize)> {
    let header = bytes.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR")?;
    let number = |at: usize| Some(u32::from_be_bytes(*header.get(at..)?.first_chunk()?) as usize);
    Some((number(0)?, number(4)?)).filter(|&(width, height)| width > 0 && height > 0)
}

/// A picture in shades.
struct Drawn {
    item: Item,
    bytes: Vec<u8>,
    image: Image,
    shades: Vec<u8>,
    notes: Vec<Finding>,
    /// Sprites only: the pieces of each frame.
    frames: Vec<Vec<Cut>>,
}

/// A picture that has its place in video memory.
struct Done<'a> {
    drawn: &'a Drawn,
    written: emit::Written,
    lines: Vec<(&'static str, String)>,
    facts: Value,
}

struct Book<'a> {
    place: &'a Place,
    game: &'a Game,
    items: Vec<Item>,
    /// The one the person asked for. Others are only mentioned.
    only: Option<String>,
    apply: bool,
}

impl<'a> Book<'a> {
    fn new(place: &'a Place, game: &'a Game, items: Vec<Item>) -> Self {
        Self {
            place,
            game,
            items,
            only: None,
            apply: false,
        }
    }

    fn chosen(&self, item: &Item) -> bool {
        self.only.as_ref().is_none_or(|only| *only == item.name)
    }

    fn again(&self, item: &Item, more: &str) -> String {
        let name = match item.line {
            Some(_) => item.name.clone(),
            None => quoted(&item.file),
        };
        format!("cargo t4 art {name}{more}{}", self.place.suffix)
    }

    /// Convert all of them, and write the files. False if one has an error.
    fn convert(&self, report: &mut Report) -> bool {
        let mut troubles: Vec<(&Item, Vec<Finding>)> = Vec::new();
        let mut drawn = Vec::new();
        for item in &self.items {
            match self.draw(item) {
                Ok(one) => drawn.push(one),
                Err(findings) => troubles.push((item, findings)),
            }
        }
        let palettes = self.palettes(&drawn, &mut troubles);
        let done = self.arrange(&drawn, &palettes, &mut troubles);
        let good = troubles.is_empty();
        for (item, findings) in troubles {
            if !self.chosen(item) {
                report.not_checked.push(format!(
                    "whether {} is right, and how many tiles it needs. It cannot be converted yet: {}",
                    item.name, findings.first().map_or("", |f| f.title.as_str())
                ));
                continue;
            }
            report.text.push(format!("{}: not converted.", item.name));
            self.show_trouble(report, item);
            report.findings.extend(findings.into_iter().map(|finding| {
                let again = finding.again.clone().or_else(|| Some(self.again(item, "")));
                Finding { again, ..finding }
            }));
        }
        // Half a set of pictures would not fit together, so it is all or none.
        if good && let Err(problem) = self.keep(report, &done, &palettes) {
            report.stop(Exit::Broke, problem);
            return false;
        }
        if !good && done.iter().any(|done| self.chosen(&done.drawn.item)) {
            report.text.push(
                "Nothing was written, because all pictures of a game are converted together."
                    .into(),
            );
            if report.exit() == Exit::Passed {
                report.stop(Exit::Broke, "another picture of this game is not right yet");
            }
        }
        good
    }

    fn draw(&self, item: &Item) -> Result<Drawn, Vec<Finding>> {
        let broken = |title: String| {
            vec![Finding {
                rule: "t4.picture".into(),
                title,
                file: Some(item.file.clone()),
                ..Finding::default()
            }]
        };
        let bytes = self.place.project.read(&item.file).map_err(broken)?;
        // A picture of the wrong size is refused before it is unpacked.
        if let Some(size) = size_in(&bytes) {
            check_size(item, size)?;
        }
        let image = png::read(&bytes).map_err(broken)?;
        check_size(item, (image.width, image.height))?;
        let (shades, notes) = match item.reduce {
            true => (shade::reduced(item, &image), Vec::new()),
            false => shade::exact(item, &image)?,
        };
        let mut drawn = Drawn {
            item: item.clone(),
            bytes,
            image,
            shades,
            notes,
            frames: Vec::new(),
        };
        if let Kind::Sprite {
            width,
            height,
            tall,
        } = item.kind
        {
            let sheet = Sheet {
                item,
                pixels: &drawn.shades,
                width: drawn.image.width,
                frame: (width, height),
                tall,
            };
            let frames = sheet.cut();
            let wrong = sheet.check(&frames);
            if !wrong.is_empty() {
                return Err(wrong);
            }
            drawn.frames = frames;
        }
        Ok(drawn)
    }

    fn is_tall(&self) -> bool {
        let tall = |item: &Item| matches!(item.kind, Kind::Sprite { tall: true, .. });
        self.items.iter().any(tall)
    }

    /// One pair of palettes and one height for all sprites.
    fn palettes<'b>(
        &'b self,
        drawn: &[Drawn],
        troubles: &mut Vec<(&'b Item, Vec<Finding>)>,
    ) -> Palettes {
        for item in &self.items {
            if let Kind::Sprite {
                width,
                height,
                tall: false,
            } = item.kind
                && self.is_tall()
            {
                let fix = format!(
                    "End the art line of {} in {FILE} with: as sprite {width}x{height} tall",
                    item.name
                );
                troubles.push((
                    item,
                    vec![Finding {
                        rule: "gb.sprite-height".into(),
                        title: "Some sprites of this game are 8 by 8, and some 8 by 16".into(),
                        file: Some(FILE.into()),
                        line: item.line,
                        limit: Some("one height for all sprites".into()),
                        why: Some("Bit 2 of $FF40 says how high every sprite is.".into()),
                        fixes: vec![advice(fix)],
                        ..Finding::default()
                    }],
                ));
            }
        }
        let sheets: Vec<(&Item, &Vec<Vec<Cut>>)> = drawn
            .iter()
            .filter(|one| one.item.is_sprite())
            .map(|one| (&one.item, &one.frames))
            .collect();
        sprite::palettes(&sheets).unwrap_or_else(|finding| {
            let owner = |item: &&Item| Some(&item.file) == finding.file.as_ref();
            if let Some(item) = self.items.iter().find(owner) {
                troubles.push((item, vec![*finding]));
            }
            Palettes::new()
        })
    }

    /// Give every picture its tiles. Those that say where they belong come
    /// first, then those that are always there, and those that can give way last.
    fn arrange<'b>(
        &'b self,
        drawn: &'b [Drawn],
        palettes: &Palettes,
        troubles: &mut Vec<(&'b Item, Vec<Finding>)>,
    ) -> Vec<Done<'b>> {
        let mut order: Vec<usize> = (0..drawn.len()).collect();
        order.sort_by_key(|&i| {
            let item = &drawn[i].item;
            let gives_way = item.reduce && !item.is_sprite();
            (item.at.is_none(), gives_way, !item.scenes.is_empty(), i)
        });
        let mut room = Room::default();
        let mut done: Vec<(usize, Done)> = Vec::new();
        for i in order {
            match self.give_room(&drawn[i], palettes, &mut room) {
                Ok(one) => done.push((i, one)),
                Err(finding) => {
                    let own = |item: &&Item| item.name == drawn[i].item.name;
                    if let Some(item) = self.items.iter().find(own) {
                        troubles.push((item, vec![*finding]));
                    }
                }
            }
        }
        done.sort_by_key(|(i, _)| *i);
        done.into_iter().map(|(_, one)| one).collect()
    }

    fn give_room<'b>(
        &self,
        drawn: &'b Drawn,
        palettes: &Palettes,
        room: &mut Room,
    ) -> Result<Done<'b>, Box<Finding>> {
        let item = &drawn.item;
        let area = self.game.area;
        let width = drawn.image.width;
        if item.is_sprite() {
            let (
                Kind::Sprite {
                    width: wide, tall, ..
                },
                false,
            ) = (&item.kind, palettes.is_empty())
            else {
                return Ok(Done::nothing(drawn));
            };
            let mirror = item.mirror.then_some(*wide);
            let sprites = sprite::build(&drawn.frames, palettes, mirror);
            let places = room.take(item, area, sprites.tiles.len())?;
            let first = places.first().copied().unwrap_or(0);
            let sheet = (width, drawn.image.height);
            let written = emit::sprites(item, &sprites, palettes, first, sheet);
            let (facts, lines) = describe_sprites(drawn, &sprites, first, *tall);
            return Ok(Done {
                drawn,
                written,
                lines,
                facts,
            });
        }
        let across = width / SIDE;
        let (tiles, squares, count) = if let Kind::Letters(letters) = &item.kind {
            // Letters stay in order, also when two look the same.
            let at = |i: usize| (i % across * SIDE, i / across * SIDE);
            let cut = |i: usize| tiles::cut(&drawn.shades, width, at(i).0, at(i).1);
            let count = letters.len();
            ((0..count).map(cut).collect(), (0..count).collect(), count)
        } else {
            let mut all = tiles::squares(&drawn.shades, width);
            let count = all.tiles.len();
            if item.reduce {
                all.lessen(room.left(item, area));
            }
            (all.tiles, all.squares, count)
        };
        let places = room.take(item, area, tiles.len())?;
        let wide = match item.kind {
            Kind::Letters(_) => 1,
            _ => across,
        };
        let written = emit::squares(item, area, (&tiles, &squares), &places, wide);
        let (facts, lines) = describe_squares(item, area, &tiles, &squares, &places, count);
        Ok(Done {
            drawn,
            written,
            lines,
            facts,
        })
    }

    /// Show what `--reduce` would make of a picture that does not fit.
    fn show_trouble(&self, report: &mut Report, item: &Item) {
        let tried = Item {
            reduce: true,
            ..item.clone()
        };
        let Ok(drawn) = self.draw(&tried) else { return };
        let mut shades = drawn.shades;
        if matches!(item.kind, Kind::Background | Kind::Window) {
            let mut all = tiles::squares(&shades, drawn.image.width);
            all.lessen(256);
            shades = all.pixels(drawn.image.width / SIDE);
        }
        let file = format!("build/art/{}/reduced.png", item.name);
        let picture = emit::picture(&shades, drawn.image.width);
        let Ok(bytes) = png::write(&picture) else {
            return;
        };
        if self.place.project.write(&file, &bytes).is_ok() {
            report.text.push(format!(
                "  {file} shows what the tool can make of it. To get that: {}",
                self.again(item, " --reduce")
            ));
        }
    }

    fn keep(&self, report: &mut Report, done: &[Done], palettes: &Palettes) -> Result<(), String> {
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        let program = Program::read(&self.place.project, self.game);
        let mut facts = Vec::new();
        let mut others = Vec::new();
        for one in done {
            let (drawn, item) = (one.drawn, &one.drawn.item);
            let wanted = match &item.kind {
                // Letters that changed places in the sheet are compared in theirs.
                Kind::Letters(letters) => Some(in_order(drawn, letters.len())),
                _ if item.reduce && !item.is_sprite() => None,
                _ => Some(drawn.shades.clone()),
            };
            if wanted.is_some_and(|wanted| wanted != one.written.shown) {
                report.stop(
                    Exit::Fault,
                    format!("{}: the converted bytes show another picture than they should. That is a fault in this tool. Nothing was written", item.name),
                );
                return Ok(());
            }
            let folder = format!("build/art/{}", item.name);
            let width = match &item.kind {
                Kind::Letters(_) => SIDE,
                _ => drawn.image.width,
            };
            let rebuilt = emit::picture(&one.written.shown, width);
            let small = png::write(&rebuilt)?;
            let mut own = vec![
                (
                    format!("{}.inc", item.name),
                    one.written.text.clone().into_bytes(),
                ),
                ("rebuilt.png".into(), small.clone()),
            ];
            let pixels = rebuilt.width * rebuilt.height;
            if pixels * 16 <= png::MAX_PIXELS {
                own.push((
                    "rebuilt-4x.png".into(),
                    png::write(&emit::enlarge(&rebuilt, 4))?,
                ));
                if let Some(pocket) = pocket::screen(&[rebuilt]) {
                    own.push(("pocket.png".into(), png::write(&pocket)?));
                }
            }
            if item.reduce {
                own.push(("before.png".into(), png::write(&drawn.image)?));
            }
            let own = own.into_iter();
            let own: Vec<(String, Vec<u8>)> = own
                .map(|(name, bytes)| (format!("{folder}/{name}"), bytes))
                .collect();
            facts.push(object([
                ("name", item.name.clone().into()),
                ("source", item.file.clone().into()),
                ("reduced", item.reduce.into()),
                ("fit", one.facts.clone()),
                (
                    "files",
                    own.iter()
                        .map(|(name, _)| name.clone())
                        .collect::<Vec<_>>()
                        .into(),
                ),
            ]));
            if self.chosen(item) {
                self.tell(report, one, &folder, &program);
            } else if own.iter().any(|file| self.is_new(file)) {
                others.push(item.name.clone());
            }
            files.extend(own);
        }
        let in_game: Vec<&Item> = done
            .iter()
            .map(|one| &one.drawn.item)
            .filter(|item| item.line.is_some())
            .collect();
        if !in_game.is_empty() {
            let text = emit::together(&in_game, self.game.area, palettes, self.is_tall());
            files.push((ALL.into(), text.into_bytes()));
        }
        // The old picture is safe on the disk before the new one is written.
        let applied = match self.apply {
            true => self.applied(done)?,
            false => None,
        };
        if let Some((_, backup, old, ..)) = &applied {
            self.place.project.write(backup, old)?;
        }
        self.write(&files)?;
        for one in done {
            let olds = ["reduced.png", "before.png"];
            for old in &olds[..if one.drawn.item.reduce { 1 } else { 2 }] {
                let name = format!("build/art/{}/{old}", one.drawn.item.name);
                if let Ok(path) = self.place.project.path(&name) {
                    let _ = std::fs::remove_file(path);
                }
            }
        }
        if let Some((file, backup, _, new)) = applied {
            self.place.project.write(&file, &new)?;
            report.text.push(format!(
                "Changed {file} to what you see in rebuilt.png. The picture as it was is in {backup}"
            ));
        }
        if !others.is_empty() {
            report.text.push(format!(
                "Written again as well, because all pictures share one memory: {}",
                others.join(", ")
            ));
        }
        report.facts.push(("art".into(), Value::List(facts)));
        Ok(())
    }

    /// For `--apply`: the picture, its copy, what was in it and what comes.
    #[expect(clippy::type_complexity, reason = "four names for one use")]
    fn applied(&self, done: &[Done]) -> Result<Option<(String, String, Vec<u8>, Vec<u8>)>, String> {
        let Some(one) = done.iter().find(|one| self.chosen(&one.drawn.item)) else {
            return Ok(None);
        };
        let item = &one.drawn.item;
        let shown = match item.kind {
            Kind::Letters(_) => &one.drawn.shades,
            _ => &one.written.shown,
        };
        let new = png::write(&emit::picture(shown, one.drawn.image.width))?;
        let old = one.drawn.bytes.clone();
        let backup = format!(
            "build/art/{}/original-{}.png",
            item.name,
            &sha256_hex(&old)[..8]
        );
        Ok(Some((item.file.clone(), backup, old, new)))
    }

    fn is_new(&self, (name, bytes): &(String, Vec<u8>)) -> bool {
        self.place.project.read(name).ok().as_ref() != Some(bytes)
    }

    /// Write what is new. A file that would stay the same keeps its time.
    fn write(&self, files: &[(String, Vec<u8>)]) -> Result<(), String> {
        let new = files.iter().filter(|file| self.is_new(file));
        let new: Vec<(&str, &[u8])> = new
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        self.place.project.write_all(&new)
    }

    fn tell(&self, report: &mut Report, one: &Done, folder: &str, program: &Program) {
        let item = &one.drawn.item;
        let Image { width, height, .. } = one.drawn.image;
        report.text.push(format!(
            "{}: {} fits, {width} by {height} pixels",
            item.name, item.file
        ));
        let lines = one.lines.iter();
        report
            .text
            .extend(lines.map(|(what, text)| format!("  {what:<9} {text}")));
        report.text.push(format!(
            "  {:<9} {folder}/rebuilt-4x.png, and pocket.png for a screen without a light",
            "Look at"
        ));
        report.findings.extend(one.drawn.notes.iter().cloned());
        if item.reduce && !self.apply {
            report.text.push(format!(
                "  {:<9} your picture is unchanged, and the way it was is beside it in before.png. Write reduce under its line in {FILE}, or change the picture with: {}",
                "Keep it", self.again(item, " --reduce --apply")
            ));
        }
        match item.line {
            Some(_) => report.text.extend(program.lines_for(item)),
            None => report.text.push(format!(
                "  {:<9} to use it in the game, write in {FILE}: art {} {} as {}",
                "Next",
                item.name,
                quoted(&item.file),
                kind_text(&item.kind)
            )),
        }
    }
}

fn kind_text(kind: &Kind) -> String {
    match kind {
        Kind::Background => "background".into(),
        Kind::Window => "window".into(),
        Kind::Letters(letters) => {
            format!("letters {}", quoted(&letters.iter().collect::<String>()))
        }
        Kind::Sprite {
            width,
            height,
            tall,
        } => format!(
            "sprite {width}x{height}{}",
            if *tall { " tall" } else { "" }
        ),
    }
}

impl<'a> Done<'a> {
    /// Stands for sprites that have no palette yet, which is an error already.
    fn nothing(drawn: &'a Drawn) -> Self {
        Self {
            drawn,
            written: emit::Written {
                text: String::new(),
                shown: Vec::new(),
            },
            lines: Vec::new(),
            facts: Value::Null,
        }
    }
}

/// The first `count` squares of a sheet of letters, one below the other.
fn in_order(drawn: &Drawn, count: usize) -> Vec<u8> {
    let width = drawn.image.width;
    let across = width / SIDE;
    (0..count)
        .flat_map(|i| tiles::cut(&drawn.shades, width, i % across * SIDE, i / across * SIDE))
        .collect()
}

fn check_size(item: &Item, (width, height): (usize, usize)) -> Result<(), Vec<Finding>> {
    let base = Finding {
        rule: "gb.size".into(),
        file: Some(item.file.clone()),
        found: Some(format!("{width} by {height} pixels")),
        evidence: Some(Evidence::Calculated),
        ..Finding::default()
    };
    let up = |value: usize, step: usize| value.next_multiple_of(step);
    let finding = match &item.kind {
        Kind::Sprite {
            width: w,
            height: h,
            ..
        } => {
            let frames = width / w * (height / h) * if item.mirror { 2 } else { 1 };
            if width % w != 0 || height % h != 0 {
                Finding {
                    title: format!("The sheet does not hold whole frames of {w} by {h}"),
                    limit: Some(format!(
                        "a width in steps of {w} and a height in steps of {h}"
                    )),
                    fixes: vec![
                        advice(format!(
                            "Make it {} by {} pixels.",
                            up(width, *w),
                            up(height, *h)
                        )),
                        advice("Or write the real frame size after sprite."),
                    ],
                    ..base
                }
            } else if frames > FRAMES {
                Finding {
                    title: "The sheet has too many frames".into(),
                    found: Some(format!("{frames} frames")),
                    limit: Some(FRAMES.to_string()),
                    fixes: vec![advice("Split the sheet in two.")],
                    ..base
                }
            } else {
                return Ok(());
            }
        }
        Kind::Letters(letters) => {
            let squares = width / SIDE * (height / SIDE);
            if width % SIDE != 0 || height % SIDE != 0 {
                Finding {
                    title: "The letters do not end on a whole square".into(),
                    limit: Some("8 by 8 pixels for each letter".into()),
                    fixes: vec![advice(format!(
                        "Make it {} by {} pixels.",
                        up(width, SIDE),
                        up(height, SIDE)
                    ))],
                    ..base
                }
            } else if squares < letters.len() || width * height > 256 * 256 {
                Finding {
                    title: "The picture has another number of letters than its line".into(),
                    limit: Some(format!("{} squares of 8 by 8", letters.len())),
                    fixes: vec![advice(format!(
                        "Draw one letter in each square, row by row, in the order of the art line in {FILE}."
                    ))],
                    ..base
                }
            } else {
                return Ok(());
            }
        }
        kind => {
            let (most, what) = match kind {
                Kind::Window => ((160, 144), "the screen, which is all a window can cover"),
                _ => ((256, 256), "one map, which is 32 by 32 tiles"),
            };
            if width > most.0 || height > most.1 {
                Finding {
                    title: format!("The picture is larger than {what}"),
                    limit: Some(format!("{} by {}", most.0, most.1)),
                    fixes: vec![advice(
                        "Scale it down or cut it in a paint program. This tool does not choose what to lose.",
                    )],
                    ..base
                }
            } else if width % SIDE != 0 || height % SIDE != 0 {
                Finding {
                    title: "The picture does not end on a whole tile".into(),
                    limit: Some("sides that are multiples of 8".into()),
                    fixes: vec![advice(format!(
                        "Make it {} by {} pixels.",
                        up(width, SIDE),
                        up(height, SIDE)
                    ))],
                    ..base
                }
            } else {
                return Ok(());
            }
        }
    };
    Err(vec![finding])
}

/// The numbers that show `places`, such as `0 to 99 and 128 to 130`.
fn numbers_text(area: Area, sprite: bool, places: &[usize]) -> String {
    let all: Vec<u8> = places
        .iter()
        .map(|&place| room::number(area, sprite, place))
        .collect();
    let mut parts: Vec<(u8, u8)> = Vec::new();
    for number in all {
        match parts.last_mut() {
            Some((_, last)) if last.checked_add(1) == Some(number) => *last = number,
            _ => parts.push((number, number)),
        }
    }
    if parts.is_empty() {
        return "none".into();
    }
    let words = parts.into_iter().map(|(first, last)| match first == last {
        true => first.to_string(),
        false => format!("{first} to {last}"),
    });
    words.collect::<Vec<_>>().join(" and ")
}

type Words = (Value, Vec<(&'static str, String)>);

fn describe_squares(
    item: &Item,
    area: Area,
    tiles: &[tiles::Tile],
    squares: &[usize],
    places: &[usize],
    before: usize,
) -> Words {
    let count = tiles.len();
    let numbers = numbers_text(area, false, places);
    let mut lines = vec![(
        "Tiles",
        format!(
            "{count} different in {} squares, {} bytes, with the numbers {numbers}",
            squares.len(),
            count * 16
        ),
    )];
    if item.reduce && before > count {
        lines.push((
            "Reduced",
            format!("{} tiles gave way to similar ones", before - count),
        ));
    }
    let facts = object([
        ("tiles", count.into()),
        ("before", before.into()),
        ("squares", squares.len().into()),
        ("numbers", numbers.into()),
    ]);
    (facts, lines)
}

fn describe_sprites(drawn: &Drawn, sprites: &sprite::Sprites, first: usize, tall: bool) -> Words {
    let high = if tall { 16 } else { 8 };
    let most = drawn.frames.iter().map(Vec::len).max().unwrap_or(0);
    let line = drawn
        .frames
        .iter()
        .map(|frame| sprite::fullest(frame, high).0);
    let line = line.max().unwrap_or(0);
    let count = sprites.tiles.len();
    let places: Vec<usize> = (first..first + count).collect();
    let numbers = numbers_text(Area::Unsigned, true, &places);
    let plural = |n: usize, what: &str| format!("{n} {what}{}", if n == 1 { "" } else { "s" });
    let lines = vec![
        (
            "Frames",
            format!(
                "{}, with up to {}, and up to {line} of 10 on a line",
                plural(sprites.frames.len(), "frame"),
                plural(most, "sprite")
            ),
        ),
        (
            "Tiles",
            format!(
                "{count} different, {} bytes, with the numbers {numbers}. {} repeat one",
                count * 16,
                plural(sprites.repeats, "sprite")
            ),
        ),
    ];
    let facts = object([
        ("tiles", count.into()),
        ("frames", sprites.frames.len().into()),
        ("most_sprites", most.into()),
        ("most_on_a_line", line.into()),
        ("repeats", sprites.repeats.into()),
        ("numbers", numbers.into()),
    ]);
    (facts, lines)
}
