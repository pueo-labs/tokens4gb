use super::super::build::tool;
use super::super::fixtures::{GAME, Game, has_rgbds, picture, rules};
use super::super::shelf::report::{Exit, Level, Report};
use super::super::shelf::route::Fill;
use super::*;
use crate::t4::shelf::paths::Scratch;
use crate::t4::shelf::png::Pixels;

fn game(lines: &str) -> Game {
    let game = Game::empty();
    game.write("game.t4", &format!("t4 game 1\n{lines}"));
    game
}

fn broke(report: &Report, rule: &str) {
    let text = report.to_text();
    assert_eq!(report.exit(), Exit::Broke, "{text}");
    assert!(rules(report).contains(&rule), "{text}");
}

/// The numbers after `label:` in an include file, up to the next empty line or
/// label.
fn bytes(text: &str, label: &str) -> Vec<String> {
    let lines = text.lines().skip_while(|line| *line != format!("{label}:"));
    lines
        .skip(1)
        .take_while(|line| line.starts_with("    d"))
        .map(|line| line.trim().replace("db ", "").replace("dw ", "word "))
        .collect()
}

/// A picture of `count` different tiles in rows of `across`.
fn many(count: usize, across: usize) -> Vec<u8> {
    let down = count.div_ceil(across);
    let mut colors = vec![[255, 255, 255, 255]; across * down * 64];
    for tile in 1..count {
        let corner = tile / across * 8 * across * 8 + tile % across * 8;
        for bit in 0..10 {
            if tile >> bit & 1 == 1 {
                colors[corner + bit % 5 + bit / 5 * across * 8] = [0, 0, 0, 255];
            }
        }
    }
    png::write(&Image {
        width: across * 8,
        height: down * 8,
        pixels: Pixels::Direct(colors),
    })
    .unwrap()
}

/// Written out by hand from the way the hardware reads a tile: each row is two
/// bytes, first the low bits of the eight pixels and then the high ones.
#[test]
fn a_tile_has_the_bytes_the_hardware_reads() {
    let rows = [
        "01230123", "00000000", "33333333", "11111111", "22222222", "10000000", "00000002",
        "30000003",
    ];
    let game = game("art a a.png as background\n");
    game.draw("a.png", &rows);
    game.good("art", &[]);
    let text = game.read("build/art/a/a.inc");
    let wanted = "$55,$33,$00,$00,$FF,$FF,$FF,$00,$00,$FF,$80,$00,$00,$01,$81,$81";
    assert_eq!(
        bytes(&text, "a_tiles"),
        ["word $9000, 16", wanted, "word 0"]
    );
    assert_eq!(bytes(&text, "a_map"), ["$00"]);
}

#[test]
fn tiles_are_the_ones_rgbgfx_makes() {
    if !has_rgbds() {
        return;
    }
    let mut count = 0;
    for name in ["meadow", "logo", "panel"] {
        let file = format!(
            "{}/starters/crumpet/art/{name}.png",
            env!("CARGO_MANIFEST_DIR")
        );
        let png = std::fs::read(&file).unwrap();
        let game = game(&format!("art {name} {name}.png as background\n"));
        game.project.write(&format!("{name}.png"), &png).unwrap();
        game.good("art", &[]);
        let scratch = Scratch::new().unwrap();
        let out = scratch.path().join("out").display().to_string();
        let colors = "#FFFFFF,#AAAAAA,#555555,#000000";
        let said = tool::run(
            "rgbgfx",
            &["-c", colors, "-o", &out, &file],
            scratch.path(),
            &scratch,
        );
        assert!(said.is_ok_and(|said| said.good));
        let theirs = std::fs::read(out).unwrap();
        // Theirs holds every square. Ours has each tile once, and a map.
        let text = game.read(&format!("build/art/{name}/{name}.inc"));
        let hex = |text: &str| -> Vec<u8> {
            let parts = text.split(',');
            parts
                .map(|part| u8::from_str_radix(&part[1..], 16).unwrap())
                .collect()
        };
        let tiles: Vec<Vec<u8>> = bytes(&text, &format!("{name}_tiles"))
            .iter()
            .filter(|row| !row.starts_with("word"))
            .map(|row| hex(row))
            .collect();
        let map: Vec<u8> = bytes(&text, &format!("{name}_map"))
            .iter()
            .flat_map(|row| hex(row))
            .collect();
        let ours: Vec<u8> = map
            .iter()
            .flat_map(|&n| tiles[usize::from(n)].clone())
            .collect();
        assert!(ours == theirs, "{name}");
        count += 1;
    }
    assert_eq!(count, 3);
}

#[test]
fn numbers_have_a_sign_where_the_hardware_wants_one() {
    // 130 tiles: the first 128 are at $9000, and the numbers from 128 on at $8800.
    let game = game("art a a.png as background\nart b b.png as window\n");
    game.project.write("a.png", &many(130, 10)).unwrap();
    game.project.write("b.png", &many(2, 1)).unwrap();
    game.good("art", &[]);
    let text = game.read("build/art/a/a.inc");
    let places: Vec<String> = bytes(&text, "a_tiles")
        .into_iter()
        .filter(|row| row.starts_with("word"))
        .collect();
    assert_eq!(places, ["word $9000, 2048", "word $8800, 32", "word 0"]);
    assert_eq!(
        bytes(&text, "a_map")[12],
        "$78,$79,$7A,$7B,$7C,$7D,$7E,$7F,$80,$81"
    );
    let text = game.read("build/art/b/b.inc");
    assert_eq!(bytes(&text, "b_tiles")[0], "word $8820, 32");
    assert_eq!(bytes(&text, "b_map"), ["$82", "$83"]);
    assert!(
        game.read("build/art/all.inc")
            .contains("DEF ART_LCDC EQU %00000000")
    );
    // The other area has no sign.
    game.write(
        "game.t4",
        "t4 game 1\ntiles $8000\nart a a.png as background\n",
    );
    game.good("art", &[]);
    assert_eq!(
        bytes(&game.read("build/art/a/a.inc"), "a_tiles")[0],
        "word $8000, 2080"
    );
    assert!(
        game.read("build/art/all.inc")
            .contains("DEF ART_LCDC EQU %00010000")
    );
}

const ARROW: [&str; 8] = [
    "3       ", "33      ", "333     ", "3333    ", "33      ", "3       ", "3       ", "3       ",
];

fn turned(rows: &[&str], across: bool, down: bool) -> Vec<String> {
    let mut rows: Vec<String> = rows
        .iter()
        .map(|row| {
            if across {
                row.chars().rev().collect()
            } else {
                row.to_string()
            }
        })
        .collect();
    if down {
        rows.reverse();
    }
    rows
}

fn beside(frames: &[Vec<String>]) -> Vec<String> {
    (0..frames[0].len())
        .map(|y| frames.iter().map(|frame| frame[y].as_str()).collect())
        .collect()
}

/// The fourth byte of a sprite: $20 turns it left to right, $40 upside down,
/// and $10 is the second palette.
#[test]
fn flips_have_the_bytes_the_hardware_reads() {
    let game = game("art a a.png as sprite 8x8\n  mirror\n");
    let sheet = beside(&[
        turned(&ARROW, false, false),
        turned(&ARROW, true, false),
        turned(&ARROW, false, true),
        turned(&ARROW, true, true),
    ]);
    game.draw(
        "a.png",
        &sheet.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    game.good("art", &[]);
    let text = game.read("build/art/a/a.inc");
    let tile = "$80,$80,$C0,$C0,$E0,$E0,$F0,$F0,$C0,$C0,$80,$80,$80,$80,$80,$80";
    assert_eq!(bytes(&text, "a_tiles"), ["word $8000, 16", tile, "word 0"]);
    // Black alone is the third shade of the palette white, dark grey, black.
    assert!(
        game.read("build/art/all.inc")
            .contains("DEF ART_OBP0 EQU %11100000")
    );
    for (frame, piece) in [
        "$10, $08, $00, $00",
        "$10, $08, $00, $20",
        "$10, $08, $00, $40",
        "$10, $08, $00, $60",
        // The mirror of each.
        "$10, $08, $00, $20",
        "$10, $08, $00, $00",
        "$10, $08, $00, $60",
        "$10, $08, $00, $40",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(
            bytes(&text, &format!("a_frame{frame}")),
            ["1", piece],
            "{frame}"
        );
    }
    assert!(text.contains("DEF A_MIRROR EQU 4"));
}

#[test]
fn tall_sprites_turn_as_a_whole() {
    let game = game("art a a.png as sprite 8x16 tall\n");
    let mut long: Vec<&str> = ARROW.to_vec();
    long.extend(["33333333"; 8]);
    let sheet = beside(&[turned(&long, false, false), turned(&long, true, true)]);
    game.draw(
        "a.png",
        &sheet.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    game.good("art", &[]);
    let text = game.read("build/art/a/a.inc");
    assert_eq!(bytes(&text, "a_tiles")[0], "word $8000, 32");
    assert_eq!(bytes(&text, "a_frame1"), ["1", "$10, $08, $00, $60"]);
    assert!(
        game.read("build/art/all.inc")
            .contains("DEF ART_LCDC EQU %00000100")
    );
}

#[test]
fn a_frame_is_cut_into_as_few_sprites_as_possible() {
    // Eight pixels wide, and not on the grid.
    let game = game("art a a.png as sprite 16x16\n  mirror\n");
    let empty = " ".repeat(16);
    let row = "     33333333   ";
    let mut rows = vec![empty.as_str(); 5];
    rows.extend([row; 8]);
    rows.extend([empty.as_str(); 3]);
    game.draw("a.png", &rows);
    game.good("art", &[]);
    let text = game.read("build/art/a/a.inc");
    assert_eq!(bytes(&text, "a_frame0"), ["1", "$15, $0D, $00, $00"]);
    // Seen in a mirror it is 3 pixels from the left.
    assert_eq!(bytes(&text, "a_frame1"), ["1", "$15, $0B, $00, $20"]);
}

fn sheet(row: &str) -> [String; 8] {
    std::array::from_fn(|y| {
        if y == 0 {
            row.into()
        } else {
            " ".repeat(row.len())
        }
    })
}

fn draw(game: &Game, name: &str, row: &str) {
    let rows = sheet(row);
    game.draw(name, &rows.each_ref().map(String::as_str));
}

#[test]
fn two_palettes_serve_all_sprites_and_a_third_is_refused() {
    let game = game("art a a.png as sprite 8x8\nart b b.png as sprite 8x8\n");
    draw(&game, "a.png", "0023    ");
    draw(&game, "b.png", "0013    ");
    game.good("art", &[]);
    let all = game.read("build/art/all.inc");
    assert!(all.contains("DEF ART_OBP0 EQU %11100000"), "{all}");
    assert!(all.contains("DEF ART_OBP1 EQU %11010000"), "{all}");
    let b = game.read("build/art/b/b.inc");
    assert_eq!(bytes(&b, "b_frame0"), ["1", "$10, $08, $01, $10"]);
    // Index 1, 1, 2, 3 of the palette white, light grey, black.
    assert!(bytes(&b, "b_tiles")[1].starts_with("$D0,$30,"));
    draw(&game, "b.png", "0013            1123    ");
    let report = game.t4("art", &[]);
    broke(&report, "gb.sprite-palettes");
    assert!(report.to_text().contains("b.png"), "{}", report.to_text());
    draw(&game, "b.png", "0123    ");
    let report = game.t4("art", &[]);
    broke(&report, "gb.sprite-shades");
    assert!(
        report.findings[0]
            .area
            .as_deref()
            .unwrap()
            .contains("at 0,0")
    );
}

#[test]
fn a_fifth_shade_is_refused_with_lines_that_work() {
    let game = game("art a a.png as background\n");
    let mut colors: Vec<[u8; 4]> = vec![[255, 255, 255, 255]; 64];
    for (at, color) in [[10, 10, 60], [90, 80, 20], [180, 160, 90], [230, 40, 40]]
        .into_iter()
        .enumerate()
    {
        colors[20 + at] = [color[0], color[1], color[2], 255];
    }
    let write = |colors: &[[u8; 4]]| {
        let image = Image {
            width: 8,
            height: 8,
            pixels: Pixels::Direct(colors.to_vec()),
        };
        game.project
            .write("a.png", &png::write(&image).unwrap())
            .unwrap();
    };
    write(&colors);
    let report = game.t4("art", &[]);
    broke(&report, "gb.shades");
    assert!(
        report.findings[0]
            .area
            .as_deref()
            .unwrap()
            .contains("at 4,2")
    );
    let text = &report.findings[0].fixes[0].text;
    let lines: Vec<&str> = text.lines().skip(1).map(str::trim).collect();
    assert_eq!(lines.len(), 4);
    game.write(
        "game.t4",
        &format!(
            "t4 game 1\nart a a.png as background\n  {}\n",
            lines.join("\n  ")
        ),
    );
    game.good("art", &[]);
    // Without the red there are four, and their order is clear.
    game.write("game.t4", "t4 game 1\nart a a.png as background\n");
    colors[23] = [255, 255, 255, 255];
    write(&colors);
    let report = game.good("art", &[]);
    assert_eq!(report.findings[0].level, Level::Note);
    let shown = png::read(&game.project.read("build/art/a/rebuilt.png").unwrap()).unwrap();
    assert_eq!(
        [4, 5, 6, 7].map(|x| shown.color(x, 2)[0]),
        [0, 85, 170, 255]
    );
}

/// A red heart on a white, light grey and black toast. Dark grey is nearest to
/// red, and would be a fourth shade in one sprite.
#[test]
fn the_shade_it_offers_for_a_sprite_works() {
    let game = game("art a a.png as sprite 16x8\n");
    let mut colors = vec![[0, 0, 0, 0]; 32 * 8];
    for (at, grey) in [255, 170, 0].into_iter().enumerate() {
        colors[at] = [grey, grey, grey, 255];
    }
    colors[3] = [192, 32, 32, 255];
    colors[20] = [85, 85, 85, 255];
    let image = Image {
        width: 32,
        height: 8,
        pixels: Pixels::Direct(colors),
    };
    game.project
        .write("a.png", &png::write(&image).unwrap())
        .unwrap();
    let report = game.t4("art", &[]);
    broke(&report, "gb.shades");
    let fix = &report.findings[0].fixes[0].text;
    let line = fix.lines().nth(1).unwrap().trim();
    assert_eq!(line, "shade #C02020 3");
    game.write("game.t4", &format!("{}  {line}\n", game.read("game.t4")));
    game.good("art", &[]);
}

#[test]
fn greys_of_other_programs_are_the_same_greys() {
    let game = game("art a a.png as background\n");
    let greys = [248, 168, 88, 8].map(|grey| [grey, grey, grey, 255]);
    let image = Image {
        width: 8,
        height: 8,
        pixels: Pixels::Direct((0..64).map(|i| greys[i % 4]).collect()),
    };
    game.project
        .write("a.png", &png::write(&image).unwrap())
        .unwrap();
    assert!(game.good("art", &[]).findings.is_empty());
    let shown = png::read(&game.project.read("build/art/a/rebuilt.png").unwrap()).unwrap();
    assert_eq!(
        [0, 1, 2, 3].map(|x| shown.color(x, 0)[0]),
        [255, 170, 85, 0]
    );
}

#[test]
fn the_256th_tile_fits_and_the_next_does_not() {
    let game = game("art a a.png as background\n");
    game.project.write("a.png", &many(256, 16)).unwrap();
    game.good("art", &[]);
    game.project.write("a.png", &many(257, 32)).unwrap();
    let before = game.read("build/art/a/a.inc");
    let report = game.t4("art", &[]);
    broke(&report, "gb.tiles");
    assert!(
        report
            .to_text()
            .contains("257 tiles, and 256 of 256 are free"),
        "{}",
        report.to_text()
    );
    assert_eq!(game.read("build/art/a/a.inc"), before);
    // What the finding offers works.
    let report = game.good("art", &["a", "--reduce"]);
    assert!(
        report.to_text().contains("gave way"),
        "{}",
        report.to_text()
    );
}

#[test]
fn pictures_share_one_memory_unless_they_have_scenes() {
    let game = game("art a a.png as background\nart b b.png as background\n");
    game.project.write("a.png", &many(200, 20)).unwrap();
    game.project.write("b.png", &many(100, 20)).unwrap();
    let report = game.t4("art", &[]);
    broke(&report, "gb.tiles");
    let text = report.to_text();
    assert!(
        text.contains("a has 200") && text.contains("scene title"),
        "{text}"
    );
    assert!(!game.has("build/art/all.inc"));
    let scenes = "t4 game 1\nart a a.png as background\n  scene title\nart b b.png as background\n  scene play\nart c c.png as letters \"ab\"\n";
    game.write("game.t4", scenes);
    game.project.write("c.png", &many(2, 2)).unwrap();
    game.good("art", &[]);
    // Letters are always there, so neither scene may use their places.
    let first = |name: &str| {
        bytes(
            &game.read(&format!("build/art/{name}/{name}.inc")),
            &format!("{name}_tiles"),
        )[0]
        .clone()
    };
    assert_eq!(first("c"), "word $9000, 32");
    assert_eq!(first("a"), "word $9020, 2016");
    assert_eq!(first("b"), "word $9020, 1600");
    // Sprites and the background share the middle of video memory.
    game.write(
        "game.t4",
        "t4 game 1\nart a a.png as background\nart s s.png as sprite 8x8\n",
    );
    game.project.write("a.png", &many(256, 16)).unwrap();
    let rows: Vec<String> = (0..128 * 8)
        .map(|y| {
            let (tile, row) = (y / 8, y % 8);
            (0..8)
                .map(|x| {
                    if row == 0 && (x == 7 || tile >> x & 1 == 1) || row == 1 && x == 0 {
                        '3'
                    } else {
                        ' '
                    }
                })
                .collect()
        })
        .collect();
    let all: Vec<&str> = rows.iter().map(String::as_str).collect();
    game.draw("s.png", &all);
    let report = game.t4("art", &[]);
    assert_eq!(report.exit(), Exit::Passed, "{}", report.to_text());
    game.write("game.t4", "t4 game 1\nart a a.png as background\nart s s.png as sprite 8x8\nart t t.png as sprite 8x8\n");
    draw(&game, "t.png", "33333333");
    broke(&game.t4("art", &[]), "gb.tiles");
}

#[test]
fn a_pinned_tile_stays_where_it_is_or_says_why_not() {
    let game = game("art z z.png as background\nart a a.png as letters \"ab\"\n  at 64\n");
    game.project.write("z.png", &many(100, 10)).unwrap();
    game.project.write("a.png", &many(2, 2)).unwrap();
    game.good("art", &[]);
    assert_eq!(
        bytes(&game.read("build/art/a/a.inc"), "a_tiles")[0],
        "word $9400, 32"
    );
    let text = game.read("build/art/z/z.inc");
    let places: Vec<String> = bytes(&text, "z_tiles")
        .into_iter()
        .filter(|row| row.starts_with("word"))
        .collect();
    assert_eq!(places, ["word $9000, 1024", "word $9420, 576", "word 0"]);
    game.write("game.t4", "t4 game 1\nart a a.png as letters \"ab\"\n  at 64\nart b a.png as letters \"cd\"\n  at 65\n");
    let report = game.t4("art", &[]);
    broke(&report, "gb.tiles");
    assert!(
        report.to_text().contains("Take away the line: at 65"),
        "{}",
        report.to_text()
    );
    game.write(
        "game.t4",
        "t4 game 1\nart a a.png as letters \"ab\"\n  at 255\n",
    );
    broke(&game.t4("art", &[]), "gb.tiles");
}

#[test]
fn letters_keep_their_order_and_name_their_tiles() {
    let game = game("art font font.png as letters \" a\\\"\\\\{\"\n");
    // The second and the third look the same, and are two letters.
    game.draw(
        "font.png",
        &["000000003333333333333333111111112222222200000000"; 8],
    );
    game.good("art", &[]);
    let text = game.read("build/art/font/font.inc");
    for line in [
        "CHARMAP \" \", $00",
        "CHARMAP \"a\", $01",
        "CHARMAP \"\\\"\", $02",
        "CHARMAP \"\\\\\", $03",
        "CHARMAP \"\\{\", $04",
    ] {
        assert!(text.contains(line), "{line}: {text}");
    }
    if !has_rgbds() {
        return;
    }
    // The assembler reads them as they are meant.
    game.write(
        "game.t4",
        &format!("{}\nmain main.asm\n", game.read("game.t4")),
    );
    game.write(
        "main.asm",
        "SECTION \"a\", ROM0[$3000]\nINCLUDE \"build/art/all.inc\"\nSECTION \"b\", ROM0[$200]\nSETCHARMAP font_letters\n    db \"{\\\\\\\"a \"\n".replace("\"{", "\"\\{").as_str(),
    );
    game.good("build", &[]);
    let image = game.project.read("build/game.gb").unwrap();
    assert_eq!(image[0x200..0x205], [4, 3, 2, 1, 0]);
}

#[test]
fn wrong_sizes_are_told_before_a_picture_is_unpacked() {
    for (line, size, says) in [
        ("as background", (12, 8), "Make it 16 by 8"),
        ("as background", (264, 8), "larger than one map"),
        ("as window", (168, 8), "larger than the screen"),
        ("as sprite 16x16", (24, 16), "Make it 32 by 16"),
        ("as letters \"abc\"", (16, 8), "another number of letters"),
        ("as letters \"abc\"", (20, 8), "whole square"),
    ] {
        let game = game(&format!("art a a.png {line}\n"));
        let image = Image {
            width: size.0,
            height: size.1,
            pixels: Pixels::Direct(vec![[255; 4]; size.0 * size.1]),
        };
        // Only the first bytes are there, and they are enough.
        let bytes = png::write(&image).unwrap();
        game.project.write("a.png", &bytes[..40]).unwrap();
        let report = game.t4("art", &[]);
        broke(&report, "gb.size");
        assert!(
            report.to_text().contains(says),
            "{line}: {}",
            report.to_text()
        );
    }
}

#[test]
fn a_frame_may_be_ten_sprites_wide() {
    let game = game("art a a.png as sprite 80x8\n");
    draw(&game, "a.png", &"3".repeat(80));
    game.good("art", &[]);
    game.write("game.t4", "t4 game 1\nart a a.png as sprite 88x8\n");
    draw(&game, "a.png", &"3".repeat(88));
    broke(&game.t4("art", &[]), "gb.sprite-line");
    game.write("game.t4", "t4 game 1\nart a a.png as sprite 72x40\n");
    let row = "3".repeat(72);
    game.draw("a.png", &vec![row.as_str(); 40]);
    broke(&game.t4("art", &[]), "gb.sprites");
}

#[test]
fn all_sprites_have_one_height() {
    let game = game("art a a.png as sprite 8x8\nart b b.png as sprite 8x16 tall\n");
    draw(&game, "a.png", "3       ");
    game.draw("b.png", &["3       "; 16]);
    let report = game.t4("art", &[]);
    broke(&report, "gb.sprite-height");
    assert!(report.to_text().contains("as sprite 8x8 tall"));
    game.write(
        "game.t4",
        "t4 game 1\nart a a.png as sprite 8x8 tall\nart b b.png as sprite 8x16 tall\n",
    );
    game.good("art", &[]);
}

/// A soft round picture in many colours.
fn painting(side: usize) -> Vec<u8> {
    let half = side as i32 / 2;
    let colors = (0..side * side).map(|i| {
        let (x, y) = ((i % side) as i32 - half, (i / side) as i32 - half);
        let far = (x * x + y * y).isqrt() * 255 / side as i32;
        [
            255 - far as u8,
            200 - (far / 2) as u8,
            90 + (far / 3) as u8,
            255,
        ]
    });
    png::write(&Image {
        width: side,
        height: side,
        pixels: Pixels::Direct(colors.collect()),
    })
    .unwrap()
}

#[test]
fn a_painting_is_reduced_when_asked_and_changed_only_with_apply() {
    let game = game("art a a.png as background\nart f f.png as letters \"ab\"\n");
    let old = painting(256);
    game.project.write("a.png", &old).unwrap();
    game.project.write("f.png", &many(2, 2)).unwrap();
    broke(&game.t4("art", &["a"]), "gb.shades");
    assert!(game.has("build/art/a/reduced.png"));
    // Nothing is changed by a wrong word, also not before it is read.
    for words in [
        &["a", "--apply"][..],
        &["--reduce", "--apply"],
        &["a", "--reduce", "--apply", "x"],
    ] {
        assert_eq!(game.t4("art", words).exit(), Exit::Usage, "{words:?}");
    }
    let report = game.good("art", &["a", "--reduce"]);
    assert!(
        report.to_text().contains("254 different"),
        "{}",
        report.to_text()
    );
    assert!(game.project.read("a.png").unwrap() == old);
    assert!(!game.has("build/art/a/reduced.png"));
    let shown = game.project.read("build/art/a/rebuilt.png").unwrap();
    game.good("art", &["a", "--reduce", "--apply"]);
    assert!(game.project.read("a.png").unwrap() == shown);
    let copies: Vec<String> = std::fs::read_dir(game.folder().join("build/art/a"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("original-"))
        .collect();
    let name = crate::t4::shelf::hash::sha256_hex(&old);
    assert_eq!(copies, [format!("original-{}.png", &name[..8])]);
    let copy = game
        .project
        .read(&format!("build/art/a/{}", copies[0]))
        .unwrap();
    assert!(copy == old);
    // From now on it fits by itself.
    assert!(game.good("art", &[]).findings.is_empty());
}

#[cfg(unix)]
#[test]
fn links_stay_links_and_lead_nowhere_outside() {
    let game = game("art a a.png as background\n");
    game.project.write("real.png", &painting(64)).unwrap();
    std::os::unix::fs::symlink("real.png", game.folder().join("a.png")).unwrap();
    game.good("art", &["a", "--reduce", "--apply"]);
    let link = std::fs::symlink_metadata(game.folder().join("a.png")).unwrap();
    assert!(link.is_symlink());
    assert!(game.good("art", &[]).findings.is_empty());
    let other = Game::empty();
    other.project.write("x.png", &painting(8)).unwrap();
    std::fs::remove_file(game.folder().join("a.png")).unwrap();
    std::os::unix::fs::symlink(other.folder().join("x.png"), game.folder().join("a.png")).unwrap();
    broke(&game.t4("art", &[]), "t4.picture");
}

#[test]
fn a_picture_without_a_line_is_converted_alone() {
    let game = game("art a a.png as background\n");
    game.draw("a.png", &["00000000"; 8]);
    game.draw("My Kite.png", &["3       "; 8]);
    game.good("art", &["My Kite.png", "--as", "sprite", "8x8"]);
    assert!(game.has("build/art/my-kite/my-kite.inc"));
    assert!(!game.has("build/art/all.inc"));
    let report = game.good("art", &["My Kite.png", "--as", "sprite", "8x8"]);
    assert!(
        report
            .to_text()
            .contains("art my-kite \"My Kite.png\" as sprite 8x8")
    );
    game.draw("other/a.png", &["00000000"; 8]);
    for words in [
        &["other/a.png"][..],
        &["a", "--as", "window"],
        &["b"],
        &["--as", "window"],
        &["a", "b"],
        &["-x"],
    ] {
        assert_eq!(game.t4("art", words).exit(), Exit::Usage, "{words:?}");
    }
}

/// The names of the others in a report: one picture can move another's tiles.
#[test]
fn a_changed_picture_writes_those_that_had_to_move() {
    let game = game("art a a.png as background\nart b b.png as background\n");
    game.project.write("a.png", &many(5, 5)).unwrap();
    game.project.write("b.png", &many(5, 5)).unwrap();
    game.good("art", &[]);
    let time = |name: &str| {
        std::fs::metadata(game.folder().join(name))
            .unwrap()
            .modified()
            .unwrap()
    };
    let before = time("build/art/a/a.inc");
    game.project.write("a.png", &many(6, 6)).unwrap();
    let report = game.good("art", &["a"]);
    assert!(
        report
            .to_text()
            .contains("Written again as well, because all pictures share one memory: b")
    );
    assert_eq!(
        bytes(&game.read("build/art/b/b.inc"), "b_tiles")[0],
        "word $9060, 80"
    );
    // What stays the same keeps its time.
    assert_ne!(time("build/art/a/a.inc"), before);
    let (a, all) = (time("build/art/a/a.inc"), time("build/art/all.inc"));
    game.good("art", &[]);
    assert_eq!(
        (time("build/art/a/a.inc"), time("build/art/all.inc")),
        (a, all)
    );
    // One that is broken stops all, and the one asked for says why.
    game.write("b.png", "no picture");
    let report = game.t4("art", &["a"]);
    assert_eq!(report.exit(), Exit::Broke);
    assert!(
        report.to_text().contains("whether b is right"),
        "{}",
        report.to_text()
    );
}

#[test]
fn lines_to_paste_make_the_picture_appear() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(["", ""]);
    game.write(
        "game.t4",
        &format!("{GAME}art hill hill.png as background\nart kite kite.png as sprite 8x8\n"),
    );
    game.draw("hill.png", &["00112233"; 8]);
    game.draw("kite.png", &ARROW);
    let text = game.good("art", &[]).to_text();
    for line in [
        "INCLUDE \"build/art/all.inc\"",
        "ld hl, hill_tiles",
        "ld bc, HILL_HEIGHT << 8 | HILL_WIDTH",
        "ld hl, kite_frames",
        "call ArtSprite",
    ] {
        assert!(text.contains(line), "{line}: {text}");
    }
    let program =
        "    ld hl, hill_tiles\n    call ArtLoad\n    ld hl, kite_tiles\n    call ArtLoad\n";
    let include = "PUSHS\nSECTION \"art\", ROM0\nINCLUDE \"build/art/all.inc\"\nPOPS\n";
    game.source(program, include);
    game.good("build", &[]);
    // Once the program uses them, there is nothing to say.
    assert!(!game.good("art", &[]).to_text().contains("Next"));
}

#[test]
fn mistakes_in_a_line_name_it() {
    for (lines, says) in [
        ("art a a.png as sprite 0x8", "1 to 160 pixels"),
        ("art a a.png as sprite 8", "after as comes"),
        ("art a a.gif as background", ".png file"),
        ("art a a.png as letters \"aa\"", "is there twice"),
        ("art a a.png as letters \"\"", "1 to 256"),
        ("art a a.png as background\n  mirror", "only sprites"),
        (
            "art a a.png as background\n  shade #000000 4",
            "write this line as",
        ),
        (
            "art a a.png as background\n  shade black 3",
            "write this line as",
        ),
        (
            "art a a.png as background\n  clear #12",
            "write this line as",
        ),
        (
            "art a a.png as background\n  dither maybe",
            "write this line as",
        ),
        ("art a a.png as background\n  at 256", "at"),
        ("art a a.png as background\n  paint", "unknown word"),
    ] {
        let game = game(&format!("{lines}\n"));
        let report = game.t4("art", &[]);
        broke(&report, "t4.line");
        assert!(
            report.to_text().contains(says),
            "{lines}: {}",
            report.to_text()
        );
    }
}

#[test]
fn damaged_pictures_never_break_the_tool() {
    let whole = picture(&["00112233"; 8]);
    let game = game("art a a.png as background\n");
    let noise = Fill::Random(5).bytes(4000);
    for i in 0..1500 {
        let mut bytes = whole.clone();
        let at = usize::from(noise[i]) * 256 + usize::from(noise[i + 1]);
        let at = at % bytes.len();
        match i % 3 {
            0 => bytes[at] ^= 1 << (i % 8),
            1 => bytes.truncate(at),
            _ => bytes[at] = noise[i + 2],
        }
        game.project.write("a.png", &bytes).unwrap();
        let exit = game.t4("art", &[]).exit();
        assert!(exit <= Exit::Broke, "{i}: {exit:?}");
    }
}
