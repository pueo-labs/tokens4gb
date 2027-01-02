//! From the colours of a picture to the four shades of the screen.

use super::super::run::core::GREYS;
use super::super::run::game::{FILE, advice};
use super::super::shelf::png::Image;
use super::super::shelf::report::{Evidence, Finding, Level};
use super::item::{Item, Kind};
use std::collections::{BTreeMap, BTreeSet};

pub type Rgb = [u8; 3];
/// Stands for a clear pixel, where the shades are 0 to 3.
pub const CLEAR: u8 = 4;
/// How far a channel may be from one of the four greys and still be it. Paint
/// programs round differently.
const NEAR: u8 = 8;

/// Shades, or [`CLEAR`], for every pixel, and remarks.
pub type Shades = (Vec<u8>, Vec<Finding>);

pub fn color_text([r, g, b]: Rgb) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

/// How bright a colour looks, from 0 to 255.
fn light([r, g, b]: Rgb) -> u32 {
    (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114 + 500) / 1000
}

fn grey(color: Rgb) -> Option<u8> {
    let near = |grey: u8| color.iter().all(|channel| channel.abs_diff(grey) <= NEAR);
    GREYS.into_iter().position(near).map(|shade| shade as u8)
}

/// Every opaque colour, with how often it is there and where first.
struct Used {
    count: usize,
    at: usize,
}

/// The colours of `image`, and its clear pixels as `None`. A sprite sheet
/// without any clear pixel is drawn on one colour, that of its first pixel.
fn pixels(item: &Item, image: &Image) -> (Vec<Option<Rgb>>, Option<Rgb>) {
    let plain = |[r, g, b, a]: [u8; 4]| (a >= 128).then_some([r, g, b]);
    let mut all: Vec<Option<Rgb>> = image.colors().into_iter().map(plain).collect();
    // A sheet of one colour alone is not empty, it is one large shape.
    let none_clear = all.iter().all(Option::is_some) && all.iter().any(|color| *color != all[0]);
    let guess = item.is_sprite() && none_clear && item.clear.is_none();
    let clear = if guess { all[0] } else { item.clear };
    for pixel in &mut all {
        if *pixel == clear {
            *pixel = None;
        }
    }
    (all, clear.filter(|_| guess))
}

/// Find the shade of every pixel, or say why that is not possible.
pub fn exact(item: &Item, image: &Image) -> Result<Shades, Vec<Finding>> {
    let (pixels, guessed) = pixels(item, image);
    let mut notes = Vec::new();
    let base = |title: String| Finding {
        rule: "gb.shades".into(),
        title,
        file: Some(item.file.clone()),
        evidence: Some(Evidence::Calculated),
        ..Finding::default()
    };
    if let Some(clear) = guessed {
        let clear = color_text(clear);
        notes.push(Finding {
            level: Level::Note,
            rule: "gb.clear".into(),
            why: Some("That is the colour of the top left pixel.".into()),
            fixes: vec![advice(under(item, &[format!("clear {clear}")]))],
            ..base(format!("Nothing is clear here, so {clear} counts as clear"))
        });
    }
    let mut used: BTreeMap<Rgb, Used> = BTreeMap::new();
    for (at, color) in pixels.iter().enumerate() {
        if let Some(color) = color {
            used.entry(*color).or_insert(Used { count: 0, at }).count += 1;
        }
    }
    let said: BTreeMap<Rgb, u8> = item.shades.iter().copied().collect();
    let known = |color: &Rgb| said.get(color).copied().or_else(|| grey(*color));
    let strange: Vec<Rgb> = used
        .keys()
        .filter(|c| known(c).is_none())
        .copied()
        .collect();
    let mut table: BTreeMap<Rgb, u8> = used
        .keys()
        .filter_map(|color| Some((*color, known(color)?)))
        .collect();
    if !strange.is_empty() {
        let mut left: Vec<Rgb> = used.keys().copied().collect();
        left.retain(|color| !said.contains_key(color));
        if left.len() + said.values().collect::<BTreeSet<_>>().len() > 4 {
            let choices = choices(item, image, &pixels, table, &strange);
            return Err(vec![too_many(item, image, &used, &choices, base)]);
        }
        let taken: Vec<u8> = said.values().copied().collect();
        let chosen = order(&left, &taken);
        let lines: Vec<String> = chosen
            .iter()
            .map(|(color, shade)| format!("shade {} {shade}", color_text(*color)))
            .collect();
        notes.push(Finding {
            level: Level::Note,
            found: Some(
                chosen
                    .iter()
                    .map(|(color, shade)| format!("{} is {}", color_text(*color), word(*shade)))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            fixes: vec![advice(under(item, &lines))],
            ..base("The colours became shades by how bright they are".into())
        });
        table.extend(chosen);
    }
    let shades = pixels.iter().map(|color| match color {
        Some(color) => table[color],
        None if item.is_sprite() => CLEAR,
        None => 0,
    });
    Ok((shades.collect(), notes))
}

pub fn word(shade: u8) -> &'static str {
    ["white", "light grey", "dark grey", "black", "clear"][usize::from(shade.min(4))]
}

/// How to write `lines` into the project.
fn under(item: &Item, lines: &[String]) -> String {
    let place = match item.line {
        Some(line) => format!("To choose yourself, write under line {line} of {FILE}"),
        None => format!("To choose yourself, give it an art line in {FILE} and write under that"),
    };
    format!("{place}:\n            {}", lines.join("\n            "))
}

/// Up to four colours from light to dark, each with a shade of its own that is
/// as near to it as possible.
fn order(colors: &[Rgb], taken: &[u8]) -> Vec<(Rgb, u8)> {
    let mut colors = colors.to_vec();
    colors.sort_by_key(|color| (std::cmp::Reverse(light(*color)), *color));
    let mut best: Option<(u32, Vec<u8>)> = None;
    for mask in 0u8..16 {
        let shades: Vec<u8> = (0..4).filter(|shade| mask >> shade & 1 == 1).collect();
        if shades.len() != colors.len() || shades.iter().any(|shade| taken.contains(shade)) {
            continue;
        }
        let pairs = colors.iter().zip(&shades);
        let off = pairs.map(|(color, shade)| {
            light(*color)
                .abs_diff(GREYS[usize::from(*shade)].into())
                .pow(2)
        });
        let off = off.sum();
        if best.as_ref().is_none_or(|(least, _)| off < *least) {
            best = Some((off, shades));
        }
    }
    let shades = best.map_or(Vec::new(), |(_, shades)| shades);
    colors.into_iter().zip(shades).collect()
}

/// A shade for each of the `strange` colours. One sprite has three shades at
/// most, so in a frame that has three already it is one of those.
fn choices(
    item: &Item,
    image: &Image,
    pixels: &[Option<Rgb>],
    mut table: BTreeMap<Rgb, u8>,
    strange: &[Rgb],
) -> BTreeMap<Rgb, u8> {
    let mut frames: BTreeMap<usize, BTreeSet<Rgb>> = BTreeMap::new();
    if let Kind::Sprite { width, height, .. } = item.kind {
        for (at, color) in pixels.iter().enumerate() {
            if let Some(color) = color {
                let (x, y) = (at % image.width, at / image.width);
                let frame = y / height * image.width + x / width;
                frames.entry(frame).or_default().insert(*color);
            }
        }
    }
    let mut out = BTreeMap::new();
    for color in strange {
        let mut free: BTreeSet<u8> = (0..4).collect();
        for frame in frames.values().filter(|frame| frame.contains(color)) {
            let there: BTreeSet<u8> = frame.iter().filter_map(|c| table.get(c).copied()).collect();
            if there.len() >= 3 {
                free.retain(|shade| there.contains(shade));
            }
        }
        let light = light(*color);
        let off = |shade: &u8| light.abs_diff(GREYS[usize::from(*shade)].into());
        let shade = free.into_iter().min_by_key(off);
        let shade = shade.unwrap_or_else(|| nearest(light));
        table.insert(*color, shade);
        out.insert(*color, shade);
    }
    out
}

fn too_many(
    item: &Item,
    image: &Image,
    used: &BTreeMap<Rgb, Used>,
    strange: &BTreeMap<Rgb, u8>,
    base: impl Fn(String) -> Finding,
) -> Finding {
    let mut rare: Vec<(&Rgb, &Used)> = used
        .iter()
        .filter(|(color, _)| strange.contains_key(*color))
        .collect();
    rare.sort_by_key(|(color, used)| (used.count, **color));
    let (first, place) = rare[0];
    let what = match item.is_sprite() {
        true => "4 shades and clear",
        false => "4 shades",
    };
    let mut finding = base(format!("{} colours, and the screen has {what}", used.len()));
    finding.area = Some(format!(
        "{} first at {},{}",
        color_text(*first),
        place.at % image.width,
        place.at / image.width
    ));
    finding.found = Some(format!("{} colours", used.len()));
    finding.limit = Some(what.into());
    let again = match item.line {
        Some(_) => item.name.clone(),
        None => item.file.clone(),
    };
    if rare.len() <= 12 {
        let lines: Vec<String> = rare
            .iter()
            .map(|(color, _)| format!("shade {} {}", color_text(**color), strange[*color]))
            .collect();
        finding.fixes.push(advice(under(item, &lines)));
    }
    finding.fixes.push(advice(format!(
        "Let the tool choose, and look at what it makes: cargo t4 art {again} --reduce"
    )));
    finding
}

fn nearest(light: u32) -> u8 {
    let off = |shade: &u8| light.abs_diff(GREYS[usize::from(*shade)].into());
    (0..4).min_by_key(off).unwrap_or(0)
}

/// The order in which the dots of a mixed shade appear.
const MIX: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Choose shades for a painting or a photo. Its darkest and lightest parts
/// become black and white, and what is between is mixed from dots.
pub fn reduced(item: &Item, image: &Image) -> Vec<u8> {
    let (pixels, _) = pixels(item, image);
    let lights: Vec<Option<u32>> = pixels.iter().map(|color| color.map(light)).collect();
    let mut sorted: Vec<u32> = lights.iter().flatten().copied().collect();
    sorted.sort_unstable();
    let part = |percent: usize| sorted.get(sorted.len() * percent / 100).copied();
    let low = part(1).unwrap_or(0);
    let high = part(99).unwrap_or(255).max(low + 1);
    let said: BTreeMap<Rgb, u8> = item.shades.iter().copied().collect();
    // A few flat colours look best flat.
    let few = {
        let mut colors: Vec<Rgb> = pixels.iter().flatten().copied().collect();
        colors.sort_unstable();
        colors.dedup();
        colors.len() <= 16
    };
    let dither = item.dither.unwrap_or(!few && !item.is_sprite());
    let steps = if item.is_sprite() { 2 } else { 3 };
    let one = |at: usize, light: u32| {
        // 0 is black here, and `steps` is white, in sixteenths.
        let light = light.clamp(low, high) - low;
        let sixteenths = light * steps * 16 / (high - low);
        let (x, y) = (at % image.width, at / image.width);
        let edge = if dither { MIX[y % 4][x % 4] } else { 8 };
        let bright = (sixteenths / 16 + u32::from(sixteenths % 16 > edge)).min(steps);
        let dark = (steps - bright) as u8;
        // Three shades for a sprite, so that one palette is enough.
        if item.is_sprite() {
            [0, 2, 3][usize::from(dark)]
        } else {
            dark
        }
    };
    let pairs = pixels.iter().zip(&lights).enumerate();
    pairs
        .map(|(at, pair)| match pair {
            (Some(color), Some(light)) => match said.get(color) {
                Some(shade) => *shade,
                None => one(at, *light),
            },
            _ if matches!(item.kind, Kind::Sprite { .. }) => CLEAR,
            _ => 0,
        })
        .collect()
}
