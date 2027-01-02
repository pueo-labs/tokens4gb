use std::{env, fs::File, io::Read, path::Path, process::ExitCode};

const BANK: usize = 16 * 1024;
const MAX_SIZE: usize = 512 * BANK;

#[derive(Debug, PartialEq)]
struct Layout {
    mapper: &'static str,
    banks: usize,
    ram_kib: usize,
    battery: bool,
}

// Strict project profiles, not a general database of commercial cartridges.
fn inspect(rom: &[u8]) -> Result<Layout, &'static str> {
    let header = rom.get(0x134..0x14d).ok_or("truncated cartridge header")?;
    if rom.len() < 0x150 {
        return Err("missing checksum bytes");
    }
    let sum = header
        .iter()
        .fold(0u8, |a, b| a.wrapping_sub(*b).wrapping_sub(1));
    if sum != rom[0x14d] {
        return Err("header checksum mismatch");
    }
    if rom[0x143] & 0xc0 == 0xc0 {
        return Err("requires Game Boy Color");
    }
    let banks = match rom[0x148] {
        n @ 0..=8 => 2usize << n,
        _ => return Err("unsupported ROM size code"),
    };
    if rom.len() != banks * BANK {
        return Err("file size differs from declared bank count");
    }
    let ram_kib = match rom[0x149] {
        0 => 0,
        2 => 8,
        3 => 32,
        4 => 128,
        5 => 64,
        _ => return Err("unsupported cartridge RAM size code"),
    };
    let mapper = match rom[0x147] {
        0 if banks == 2 && ram_kib == 0 => "ROM ONLY",
        0x19 if ram_kib == 0 => "MBC5",
        0x1a | 0x1b if ram_kib > 0 => "MBC5",
        0 | 0x19..=0x1b => return Err("mapper conflicts with declared ROM or RAM"),
        _ => return Err("unsupported mapper"),
    };
    let checksum = rom[..0x14e]
        .iter()
        .chain(&rom[0x150..])
        .fold(0u16, |sum, b| sum.wrapping_add(*b as u16));
    if checksum != u16::from_be_bytes([rom[0x14e], rom[0x14f]]) {
        return Err("global checksum mismatch");
    }
    Ok(Layout {
        mapper,
        banks,
        ram_kib,
        battery: rom[0x147] == 0x1b,
    })
}

fn report(mut reader: impl Read) -> Result<String, String> {
    let mut rom = Vec::new();
    reader
        .by_ref()
        .take((MAX_SIZE + 1) as u64)
        .read_to_end(&mut rom)
        .map_err(|e| e.to_string())?;
    if rom.len() > MAX_SIZE {
        return Err("image exceeds 8 MiB".into());
    }
    let layout = inspect(&rom)?;
    let boot = if rom[0x104..0x134] == [0; 48] {
        "blank logo field, stock DMG boot unsupported"
    } else if rom::home::build::boot_check(&rom).is_ok() {
        "logo and header sum are what a DMG boot ROM compares"
    } else {
        "logo and boot compatibility unchecked"
    };
    Ok(format!(
        "{} | {} x 16 KiB ROM | {} KiB cartridge RAM | battery={}\nfixed file bytes 0x0000..0x3fff | remaining banks 1..{} at 0x4000..{:#x}\nheader and global checksums match\n{boot}",
        layout.mapper,
        layout.banks,
        layout.ram_kib,
        layout.battery,
        layout.banks - 1,
        rom.len() - 1
    ))
}

fn run() -> Result<String, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [cmd, path] if cmd == "inspect" => {
            report(File::open(Path::new(path)).map_err(|e| e.to_string())?)
        }
        [cmd] if cmd == "lowwater" => rom::lowwater::format_cli_report(),
        [cmd, dir] if cmd == "home-art" => {
            rom::home::build::preview(Path::new(dir)).map(|()| "art written".into())
        }
        [cmd, rest @ ..] if cmd == "home" && rest.len() < 2 => {
            let boot = match rest.first() {
                None => false,
                Some(f) if f == "--cartridge" => true,
                Some(_) => return Err("usage: rom home [--cartridge]".into()),
            };
            rom::home::build::build(Path::new("."), Path::new("target/home"), boot)
                .map(|b| b.report)
        }
        _ => Err(
            "usage: rom inspect PATH | rom lowwater | rom home [--cartridge] | rom home-art DIR"
                .into(),
        ),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(s) => {
            println!("{s}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(mapper: u8, rom_code: u8, ram_code: u8) -> Vec<u8> {
        let mut bytes = vec![0; 32768usize << rom_code.min(8)];
        bytes[0x147..=0x149].copy_from_slice(&[mapper, rom_code, ram_code]);
        bytes[0x14d] = (-25i32 - mapper as i32 - rom_code as i32 - ram_code as i32) as u8;
        let total = bytes.iter().map(|&b| b as u32).sum::<u32>() as u16;
        bytes[0x14e..0x150].copy_from_slice(&total.to_be_bytes());
        bytes
    }

    #[test]
    fn fixed_and_banked() {
        let image = fixture(0, 0, 0);
        assert!(
            report(&image[..])
                .unwrap()
                .contains("ROM ONLY | 2 x 16 KiB")
        );
        assert_eq!(inspect(&fixture(0x19, 1, 0)).unwrap().banks, 4);
        for (code, kib) in [(2, 8), (3, 32), (4, 128), (5, 64)] {
            assert_eq!(inspect(&fixture(0x1a, 2, code)).unwrap().ram_kib, kib);
        }
        let big = fixture(0x1b, 8, 4);
        let summary = report(&big[..]).unwrap();
        assert!(summary.contains("battery=true") && summary.contains("1..511 at 0x4000..0x7fffff"));
    }

    #[test]
    fn unsupported_or_inconsistent() {
        for (mapper, rom, ram) in [
            (0, 1, 0),
            (0, 0, 2),
            (0x19, 2, 2),
            (0x1b, 2, 0),
            (0x1a, 2, 1),
            (0x1c, 0, 0),
            (0x19, 255, 0),
        ] {
            assert!(inspect(&fixture(mapper, rom, ram)).is_err());
        }
        let mut cgb = fixture(0, 0, 0);
        cgb[0x143] = 0xc0;
        cgb[0x14d] -= 0xc0;
        assert_eq!(inspect(&cgb), Err("requires Game Boy Color"));
    }

    #[test]
    fn corruption_and_bounds() {
        let mut image = fixture(0, 0, 0);
        for len in 0..=0x150 {
            assert!(inspect(&image[..len]).is_err());
        }
        image[0x200] = 1;
        assert_eq!(inspect(&image), Err("global checksum mismatch"));
        image[0x148] = 255;
        assert_eq!(inspect(&image), Err("header checksum mismatch"));
        assert!(report(std::io::repeat(0)).unwrap_err().contains("8 MiB"));
    }
}
