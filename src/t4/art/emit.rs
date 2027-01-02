//! Writing what the cartridge needs, and reading it back. The rebuilt picture
//! is made from the written bytes alone, so it shows what the game will show.

use super::super::run::core::GREYS;
use super::super::run::game::Area;
use super::super::shelf::png::{Color, Image, Pixels};
use super::item::{Item, Kind, SIDE};
use super::room::{PLACES, address, number, place_of};
use super::shade::CLEAR;
use super::sprite::{Palettes, Sprites, attributes, register};
use super::tiles::{Tile, decode, encode};
use std::fmt::Write;

const ROUTINES: &str = include_str!("routines.inc");

/// The include file of one picture, and what its bytes show.
pub struct Written {
    pub text: String,
    /// Shades, or [`CLEAR`].
    pub shown: Vec<u8>,
}

/// Video memory, filled by the same lists that the game loads.
struct Video(Vec<u8>);

impl Video {
    fn tile(&self, place: usize) -> Tile {
        decode(&self.0[place * 16..][..16])
    }
}

fn bytes(text: &mut String, label: &str, all: &[u8], across: usize) {
    let _ = writeln!(text, "{label}:");
    for row in all.chunks(across) {
        let row: Vec<String> = row.iter().map(|byte| format!("${byte:02X}")).collect();
        let _ = writeln!(text, "    db {}", row.join(","));
    }
}

fn heading(item: &Item, what: &str) -> String {
    format!(
        "; {}: {what}\n; Made from {} by cargo t4 art. Change the picture, not this file.\n\n",
        item.name, item.file
    )
}

/// The list of tiles that `ArtLoad` reads: an address, a length and the bytes,
/// for each row of places without a gap.
fn load(text: &mut String, item: &Item, tiles: &[Tile], places: &[usize]) -> Video {
    let name = item.label();
    let mut video = vec![0; PLACES * 16];
    let _ = writeln!(
        text,
        "; For ArtLoad: {} bytes of tiles, and where they go\n{name}_tiles:",
        tiles.len() * 16
    );
    let mut first = 0;
    while first < places.len() {
        let in_a_row = (first + 1..places.len()).find(|&i| places[i] != places[i - 1] + 1);
        let end = in_a_row.unwrap_or(places.len());
        let _ = writeln!(
            text,
            "    dw ${:04X}, {}",
            address(places[first]),
            (end - first) * 16
        );
        for i in first..end {
            let all = encode(&tiles[i]);
            video[places[i] * 16..][..16].copy_from_slice(&all);
            let all: Vec<String> = all.iter().map(|byte| format!("${byte:02X}")).collect();
            let _ = writeln!(text, "    db {}", all.join(","));
        }
        first = end;
    }
    text.push_str("    dw 0\n");
    Video(video)
}

/// A background, a window or letters. `squares` names a tile for each square.
pub fn squares(
    item: &Item,
    area: Area,
    (tiles, squares): (&[Tile], &[usize]),
    places: &[usize],
    across: usize,
) -> Written {
    let name = item.label();
    let upper = name.to_uppercase();
    let down = squares.len() / across;
    let map: Vec<u8> = squares
        .iter()
        .map(|&tile| number(area, false, places[tile]))
        .collect();
    let mut text;
    if let Kind::Letters(letters) = &item.kind {
        text = heading(item, &format!("{} letters", letters.len()));
        let _ = writeln!(
            text,
            "; Write SETCHARMAP {name}_letters, and db \"{}\" gives the right tiles.\nPUSHC\nNEWCHARMAP {name}_letters",
            letters
                .iter()
                .take(4)
                .map(|c| escape(*c))
                .collect::<String>()
        );
        for (letter, number) in letters.iter().zip(&map) {
            let _ = writeln!(text, "    CHARMAP \"{}\", ${number:02X}", escape(*letter));
        }
        text.push_str("POPC\n\n");
    } else {
        let what = match item.kind {
            Kind::Window => "a window",
            _ => "a background",
        };
        text = heading(item, &format!("{what} of {across} by {down} tiles"));
        let _ = writeln!(
            text,
            "DEF {upper}_WIDTH EQU {across}\nDEF {upper}_HEIGHT EQU {down}\n"
        );
    }
    let video = load(&mut text, item, tiles, places);
    if !matches!(item.kind, Kind::Letters(_)) {
        text.push_str("\n; For ArtMap: the number of each tile, row by row\n");
        bytes(&mut text, &format!("{name}_map"), &map, across);
    }

    // From here on, only the bytes count.
    let width = across * SIDE;
    let mut shown = vec![0; squares.len() * 64];
    for (at, &number) in map.iter().enumerate() {
        let tile = video.tile(place_of(area, false, number));
        for (i, shade) in tile.into_iter().enumerate() {
            let x = at % across * SIDE + i % SIDE;
            shown[(at / across * SIDE + i / SIDE) * width + x] = shade;
        }
    }
    Written { text, shown }
}

/// A letter between quotes in a source for RGBDS.
fn escape(letter: char) -> String {
    match letter {
        '"' | '\\' | '{' | '}' => format!("\\{letter}"),
        _ => letter.into(),
    }
}

/// Frames of sprites. `sheet` is the size of the picture.
pub fn sprites(
    item: &Item,
    sprites: &Sprites,
    palettes: &Palettes,
    first: usize,
    sheet: (usize, usize),
) -> Written {
    let Kind::Sprite {
        width,
        height,
        tall,
    } = item.kind
    else {
        return Written {
            text: String::new(),
            shown: Vec::new(),
        };
    };
    let name = item.label();
    let upper = name.to_uppercase();
    let count = sprites.frames.len();
    let mut text = heading(
        item,
        &format!("{count} frames of {width} by {height} pixels"),
    );
    let _ = writeln!(text, "DEF {upper}_FRAMES EQU {count}");
    if item.mirror {
        let _ = writeln!(
            text,
            "; From this frame on, they are the same ones looking the other way.\nDEF {upper}_MIRROR EQU {}",
            count / 2
        );
    }
    text.push('\n');
    let places: Vec<usize> = (first..first + sprites.tiles.len()).collect();
    let video = load(&mut text, item, &sprites.tiles, &places);
    let _ = writeln!(
        text,
        "\n; For ArtSprite: where each frame is\n{name}_frames:"
    );
    for i in 0..count {
        let _ = writeln!(text, "    dw {name}_frame{i}");
    }
    text.push_str(
        "\n; Each frame: how many sprites, then for each down, right, tile and attributes\n",
    );
    let layouts: Vec<Vec<[u8; 4]>> = sprites
        .frames
        .iter()
        .map(|pieces| {
            let layout = pieces.iter().map(|piece| {
                let (down, right) = ((piece.y + 16) as u8, (piece.x + 8) as u8);
                [down, right, (first + piece.tile) as u8, attributes(piece)]
            });
            layout.collect()
        })
        .collect();
    for (i, layout) in layouts.iter().enumerate() {
        let _ = writeln!(text, "{name}_frame{i}:\n    db {}", layout.len());
        for [down, right, tile, more] in layout {
            let _ = writeln!(
                text,
                "    db ${down:02X}, ${right:02X}, ${tile:02X}, ${more:02X}"
            );
        }
    }

    // From here on, only the bytes count.
    let registers: Vec<u8> = palettes.iter().map(register).collect();
    let mut shown = vec![CLEAR; sheet.0 * sheet.1];
    let rows = if tall { 2 } else { 1 };
    for (number, layout) in layouts.iter().enumerate() {
        let columns = sheet.0 / width;
        let corner = (number % columns * width, number / columns * height);
        if corner.1 >= sheet.1 {
            break;
        }
        // The first sprite of the list is in front.
        for &[down, right, tile, more] in layout.iter().rev() {
            let palette = registers[usize::from(more >> 4 & 1)];
            for i in 0..64 * rows {
                let (x, y) = (i % SIDE, i / SIDE);
                let across = if more & 0x20 != 0 { 7 - x } else { x };
                let row = if more & 0x40 != 0 {
                    rows * 8 - 1 - y
                } else {
                    y
                };
                let pixels = video.tile(usize::from(tile) + row / SIDE);
                let index = pixels[row % SIDE * SIDE + across];
                let px = i32::from(right) - 8 + x as i32;
                let py = i32::from(down) - 16 + y as i32;
                let inside = (0..width as i32).contains(&px) && (0..height as i32).contains(&py);
                if index != 0 && inside {
                    let at = (corner.1 + py as usize) * sheet.0 + corner.0 + px as usize;
                    shown[at] = palette >> (index * 2) & 3;
                }
            }
        }
    }
    Written { text, shown }
}

/// The file a game includes to have all its pictures.
pub fn together(items: &[&Item], area: Area, palettes: &Palettes, tall: bool) -> String {
    let register = |i: usize| palettes.get(i).map_or(0b1110_0100, register);
    let areas = match area {
        Area::Signed => "the background has tiles 0 to 127 at $9000 and 128 to 255 at $8800",
        Area::Unsigned => "the background has tiles 0 to 255 at $8000, like the sprites",
    };
    let lcdc = u8::from(area == Area::Unsigned) << 4 | u8::from(tall) << 2;
    let mut text = format!(
        "; All pictures of this game. Made by cargo t4 art, so change nothing here.\n; Include this file once, in a SECTION of ROM0.\n\n; For $FF47, $FF48 and $FF49: which index has which shade\nDEF ART_BGP EQU %{:08b}\nDEF ART_OBP0 EQU %{:08b}\nDEF ART_OBP1 EQU %{:08b}\n\n; Add this to what you write to $FF40. With it, {areas},\n; and sprites are {} pixels high.\nDEF ART_LCDC EQU %{lcdc:08b}\n\n{ROUTINES}",
        0b1110_0100,
        register(0),
        register(1),
        if tall { 16 } else { 8 }
    );
    text.push('\n');
    for item in items {
        let _ = writeln!(text, "INCLUDE \"build/art/{0}/{0}.inc\"", item.name);
    }
    text
}

/// Shades as a picture. Clear stays clear.
pub fn picture(shades: &[u8], width: usize) -> Image {
    let color = |shade: &u8| match GREYS.get(usize::from(*shade)) {
        Some(&grey) => [grey, grey, grey, 255],
        None => [0; 4],
    };
    Image {
        width,
        height: shades.len() / width,
        pixels: Pixels::Direct(shades.iter().map(color).collect()),
    }
}

/// The same picture with every pixel `times` as large. Clear becomes a light
/// blue, which no shade is.
pub fn enlarge(image: &Image, times: usize) -> Image {
    let colors = image.colors();
    let mut out = Vec::with_capacity(colors.len() * times * times);
    for row in colors.chunks_exact(image.width) {
        let solid = |c: Color| if c[3] == 0 { [160, 200, 230, 255] } else { c };
        let wide: Vec<Color> = row
            .iter()
            .flat_map(|&c| std::iter::repeat_n(solid(c), times))
            .collect();
        (0..times).for_each(|_| out.extend_from_slice(&wide));
    }
    Image {
        width: image.width * times,
        height: image.height * times,
        pixels: Pixels::Direct(out),
    }
}
