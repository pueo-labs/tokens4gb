//! Turns the art, the score and the SM83 sources into one MBC5 image.
use super::{
    canvas::{Canvas, Tiles},
    cards, font, music, places, sprites,
};
use std::{fmt::Write, fs, path::Path, process::Command};

pub const BANKS: usize = 16;
/// FNV-1a of the 48 boot bytes the console compares. The bytes themselves are
/// not stored here: they come from the installed rgbfix.
const BOOT_MARK: u64 = 0x0e13_f858_5a99_f41f;

pub struct Built {
    pub rom: Vec<u8>,
    pub report: String,
}

fn words(
    out: &mut String,
    name: &str,
    pages: &[(String, Vec<u8>)],
    dir: &Path,
) -> Result<(), String> {
    for (label, data) in pages {
        let file = format!("{}.bin", label.to_lowercase());
        fs::write(dir.join(&file), data).map_err(|e| format!("{file}: {e}"))?;
        write!(out, "{label}: INCBIN \"{file}\"\n{label}End:\n").unwrap();
    }
    let _ = name;
    Ok(())
}

fn db(name: &str, v: &[u8]) -> String {
    let mut o = format!("{name}:\n");
    for c in v.chunks(32) {
        let l: Vec<String> = c.iter().map(u8::to_string).collect();
        writeln!(o, "    db {}", l.join(",")).unwrap();
    }
    o
}

/// Five strengths of sway, a full wave each.
fn sway() -> Vec<u8> {
    [0.6f32, 1.4, 2.4, 3.6, 5.0]
        .iter()
        .flat_map(|amp| {
            (0..256).map(move |i| {
                let t = i as f32 / 256.0 * std::f32::consts::TAU;
                let v = t.sin() * 0.75 + (t * 3.0 + 1.0).sin() * 0.25;
                (v * amp).round() as i8 as u8
            })
        })
        .collect()
}

/// Each palette byte, one to three steps nearer black.
fn fades() -> Vec<u8> {
    (0..4)
        .flat_map(|step| {
            (0..=255u8).map(move |b| {
                (0..4).fold(0, |o, i| {
                    o | (((b >> (i * 2)) & 3) + step).min(3) << (i * 2)
                })
            })
        })
        .collect()
}

/// Write generated data and its include files. Returns a size report.
fn generate(dir: &Path) -> Result<String, String> {
    let (mut defs, mut data, mut report) = (String::new(), String::new(), String::new());
    let sheet = sprites::sheet();
    for (n, v) in &sheet.defs {
        writeln!(defs, "DEF {n} EQU {v}").unwrap();
    }
    writeln!(
        defs,
        "DEF TILE_SPACE EQU 128\nDEF TILE_RULE EQU 223\nDEF TILE_CURSOR EQU 222\nDEF TILE_MORE EQU 220\n\
         DEF CARD_COUNT EQU 27\nDEF SAIL_TILE EQU 1\nDEF SAIL_COLUMN EQU {}\nDEF SAIL_ROW EQU {}",
        places::SAIL_AT.0,
        places::SAIL_AT.1
    )
    .unwrap();
    let score = music::assembly()?;
    data += &score;

    // Objects and type
    data += "SECTION \"Sprites\", ROMX\n";
    words(
        &mut data,
        "",
        &[("SpriteTiles".into(), sheet.common.clone())],
        dir,
    )?;
    data += "LocalTable: dw LocalTiles0, LocalTiles1, LocalTiles2, LocalTiles3, LocalTiles4, LocalTiles5\n";
    let room = 128 * 16 - sheet.common.len();
    for (i, p) in sheet.places.iter().enumerate() {
        let mut p = p.clone();
        p.resize(room, 0);
        words(&mut data, "", &[(format!("LocalTiles{i}"), p)], dir)?;
    }
    data += "SECTION \"Type\", ROMX\n";
    words(&mut data, "", &[("FontData".into(), font::tiles())], dir)?;
    writeln!(report, "objects: {} shared tiles", sheet.common.len() / 16).unwrap();

    // Places
    let mut table = String::from("SECTION \"Place table\", ROMX\nPlaceTable:\n");
    for (i, p) in places::all().iter().enumerate() {
        let k = places::pack(p)?;
        let snow = if i > 6 { ", snow" } else { "" };
        writeln!(report, "{}{snow}: {} of 160 tiles", p.name, k.count).unwrap();
        let mut tiles = k.tiles.clone();
        tiles.resize(160 * 16, 0);
        write!(
            data,
            "SECTION \"Place {i}\", ROMX\nPlaceRates{i}:\n{}",
            db("", &p.rates).replacen(":\n", "", 1)
        )
        .unwrap();
        let mut parts = vec![
            (format!("PlaceTiles{i}"), tiles),
            (format!("PlaceMap{i}"), k.map),
            (format!("PlaceColumns{i}"), k.columns),
            (format!("PlaceGround{i}"), p.ground.clone()),
            (format!("PlaceHours{i}"), p.hours.concat()),
        ];
        let strip = match i {
            2 => "TrainStrip",
            9 => "SnowStrip",
            _ => "0",
        };
        if !k.strip.is_empty() {
            parts.push((strip.into(), k.strip));
        }
        if !k.sails.is_empty() {
            parts.push((format!("PlaceSails{i}"), k.sails.clone()));
        }
        words(&mut data, "", &parts, dir)?;
        let columns = if i == 6 { 0 } else { p.width / 8 };
        let sails = if k.sails.is_empty() {
            "0".into()
        } else {
            format!("PlaceSails{i}")
        };
        write!(
            table,
            "    db BANK(PlaceTiles{i})\n    dw PlaceTiles{i}, PlaceMap{i}, PlaceColumns{i}, PlaceGround{i}, PlaceHours{i}\n    \
             db {}, {columns}, {}, {}, {}\n    dw {sails}, PlaceRates{i}, {strip}\n    ds 2\n",
            p.hours.len(),
            p.main_top,
            k.rows,
            p.water as u8
        )
        .unwrap();
    }
    data += &table;

    // Postcards
    let list = cards::all();
    data += "SECTION \"Card table\", ROMX\nCardTable:\n";
    for i in 0..list.len() {
        writeln!(data, "    db BANK(Card{i})\n    dw Card{i}").unwrap();
    }
    for (i, c) in list.iter().enumerate() {
        let (tiles, map) = picture(&c.art, 16, 10);
        writeln!(data, "SECTION \"Card {i}\", ROMX").unwrap();
        words(
            &mut data,
            "",
            &[(format!("Card{i}"), [tiles, map].concat())],
            dir,
        )?;
    }
    let (tiles, map) = picture(&cards::sky(), 32, 32);
    data += "SECTION \"Sky\", ROMX\n";
    words(
        &mut data,
        "",
        &[("SkyTiles".into(), tiles), ("SkyMap".into(), map)],
        dir,
    )?;
    data += "SECTION \"Sky targets\", ROM0\nSkyTargets:\n";
    for (x, y) in cards::TARGETS {
        writeln!(data, "    db {x}, {y}").unwrap();
    }

    // Tables the interrupt side needs in fixed memory
    data += "SECTION \"Sway\", ROM0, ALIGN[8]\n";
    data += &db("SwayTables", &sway());
    data += "SECTION \"Fades\", ROM0, ALIGN[8]\n";
    data += &db("FadeTables", &fades());
    data += "SECTION \"Sine\", ROM0, ALIGN[8]\n";
    let sine: Vec<u8> = (0..256)
        .map(|i| ((i as f32 / 256.0 * std::f32::consts::TAU).sin() * 64.0).round() as i8 as u8)
        .collect();
    data += &db("SineTable", &sine);
    data += "SECTION \"Mirror\", ROM0\n";
    for k in 0..32 {
        writeln!(defs, "DEF MIRROR_{k} EQU {}", places::mirror(k)).unwrap();
    }
    let rows: Vec<u8> = (0..32)
        .map(|k| (places::mirror(k) - places::WATERLINE - k) as u8)
        .collect();
    data += &db("MirrorRows", &rows);
    // For things rather than lines: how far below the waterline to look for
    // something whose foot is so many lines above it.
    let depth: Vec<u8> = (0..=places::WATERLINE)
        .map(|d| {
            (0..32)
                .find(|&k| places::mirror(k) < places::WATERLINE - d)
                .unwrap_or(40) as u8
        })
        .collect();
    data += &db("MirrorDepth", &depth);
    fs::write(dir.join("assets.inc"), defs).map_err(|e| e.to_string())?;
    fs::write(dir.join("data.inc"), data).map_err(|e| e.to_string())?;
    Ok(report)
}

/// 160 unique tiles at most, then the map in cartridge tile numbers.
fn picture(c: &Canvas, w: i32, h: i32) -> (Vec<u8>, Vec<u8>) {
    let mut t = Tiles::default();
    let mut map = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let i = t.add(c.tile(x, y));
            assert!(i < 160, "picture needs more than 160 tiles");
            map.push(if i < 128 { i } else { i + 96 } as u8);
        }
    }
    let mut tiles = t.bytes();
    tiles.resize(160 * 16, 0);
    (tiles, map)
}

fn run(cmd: &str, args: &[&str]) -> Result<(), String> {
    let o = Command::new(cmd)
        .args(args)
        .output()
        .map_err(|e| format!("{cmd}: {e}. Install RGBDS and put it on PATH"))?;
    if o.status.success() {
        return Ok(());
    }
    Err(format!(
        "{cmd} failed\n{}",
        String::from_utf8_lossy(&o.stderr)
    ))
}

pub fn tool_missing() -> bool {
    Command::new("rgbasm").arg("--version").output().is_err()
}

pub fn fnv(b: &[u8]) -> u64 {
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, &x| {
        (h ^ x as u64).wrapping_mul(0x100_0000_01b3)
    })
}

/// What the console's own start-up checks before it lets a cartridge run.
pub fn boot_check(rom: &[u8]) -> Result<(), &'static str> {
    if rom.len() < 0x150 {
        return Err("too short for a header");
    }
    if fnv(&rom[0x104..0x134]) != BOOT_MARK {
        return Err("boot bytes do not match, the console would stop at its logo");
    }
    let sum = rom[0x134..0x14d]
        .iter()
        .fold(0u8, |a, b| a.wrapping_sub(*b).wrapping_sub(1));
    if sum != rom[0x14d] {
        return Err("header sum is wrong, the console would stop at its logo");
    }
    Ok(())
}

/// Build into `dir`. With `boot`, rgbfix also fills in the boot bytes.
pub fn build(root: &Path, dir: &Path, boot: bool) -> Result<Built, String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut report = generate(dir)?;
    let at = |n: &str| dir.join(n).to_string_lossy().into_owned();
    let include = format!("{}/", dir.display());
    let sources = format!("{}/", root.display());
    let main = root.join("asm/home/main.asm");
    run(
        "rgbasm",
        &[
            "-Wall",
            "-Wno-obsolete",
            "-I",
            &include,
            "-I",
            &sources,
            "-o",
            &at("home.o"),
            &main.to_string_lossy(),
        ],
    )?;
    run(
        "rgblink",
        &[
            "-p",
            "0xff",
            "-m",
            &at("home.map"),
            "-n",
            &at("home.sym"),
            "-o",
            &at("raw.gb"),
            &at("home.o"),
        ],
    )?;
    let name = if boot {
        "walkhome-cart.gb"
    } else {
        "walkhome.gb"
    };
    fs::copy(at("raw.gb"), at(name)).map_err(|e| e.to_string())?;
    run(
        "rgbfix",
        &[
            "-f",
            if boot { "lhg" } else { "hg" },
            "-p",
            "0xff",
            "-m",
            "0x1b",
            "-r",
            "2",
            "-n",
            "0",
            "-l",
            "0x33",
            "-k",
            "HB",
            "-t",
            "WALKHOMESONG",
            &at(name),
        ],
    )?;
    let rom = fs::read(at(name)).map_err(|e| e.to_string())?;
    if boot {
        boot_check(&rom)?;
    }
    let map = fs::read_to_string(at("home.map")).map_err(|e| e.to_string())?;
    for l in map.lines().take(12).filter(|l| l.contains("used")) {
        writeln!(report, "{}", l.trim()).unwrap();
    }
    write!(
        report,
        "{} ({} KiB, MBC5, 8 KiB battery RAM)",
        at(name),
        rom.len() / 1024
    )
    .unwrap();
    Ok(Built { rom, report })
}

/// Render every drawing to PPM without an emulator.
pub fn preview(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let put = |n: &str, c: &Canvas| {
        fs::write(dir.join(format!("{n}.ppm")), c.ppm()).map_err(|e| e.to_string())
    };
    put("sprites", &sprites::contact())?;
    for (i, p) in places::all().iter().enumerate() {
        match places::pack(p) {
            Ok(k) => println!("{}: {} tiles", p.name, k.count),
            Err(e) => println!("{e}"),
        }
        let n = if p.width > 256 {
            (p.width - 160) / 160 + 1
        } else {
            1
        };
        let mut all = Canvas::new(n * 164, 148, 0);
        for k in 0..n {
            let h = (k as usize * p.hours.len() / n as usize).min(p.hours.len() - 1);
            let v = places::preview(p, (k * 160).min(p.width - 160), h);
            for y in 0..144 {
                for x in 0..160 {
                    all.set(k * 164 + x, y, v.get(x, y));
                }
            }
        }
        put(&format!("place{i}"), &all)?;
    }
    let mut sheet = Canvas::new(6 * 132, 5 * 84, 1);
    for (i, c) in cards::all().iter().enumerate() {
        let (ox, oy) = (i as i32 % 6 * 132 + 2, i as i32 / 6 * 84 + 2);
        for y in 0..80 {
            for x in 0..128 {
                sheet.set(ox + x, oy + y, c.art.get(x, y));
            }
        }
    }
    put("cards", &sheet)?;
    put("sky", &cards::sky())
}
