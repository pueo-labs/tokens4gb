use super::super::fixtures::{GAME, Game, WALK, has_rgbds, rules};
use super::super::shelf::report::{Exit, Level};
use super::*;

#[test]
fn sources_become_one_checked_image() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    let report = game.good("build", &[]);
    assert!(report.findings.is_empty(), "{}", report.to_text());
    let image = game.project.read("build/game.gb").unwrap();
    let header = rom::inspect(&image).unwrap();
    assert_eq!(header.title, "SMALL");
    assert_eq!(
        (header.board, header.save, header.has_logo),
        (0x1b, 0x2000, false)
    );
    assert!(game.read("build/game.sym").contains("c0a0 wScore"));
    // The same inputs give the same bytes.
    game.good("build", &[]);
    assert!(game.project.read("build/game.gb").unwrap() == image);
    assert!(!game.has("build/game-cartridge.gb"));
}

#[test]
fn the_logo_is_only_in_a_file_of_its_own() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    game.good("build", &["--cartridge"]);
    let whole = game.project.read("build/game-cartridge.gb").unwrap();
    assert!(rom::inspect(&whole).unwrap().has_logo);
    let plain = game.project.read("build/game.gb").unwrap();
    assert!(!rom::inspect(&plain).unwrap().has_logo);
    let differ = |range: std::ops::Range<usize>| plain[range.clone()] != whole[range];
    assert!(!differ(0..0x104) && !differ(0x134..0x14e) && !differ(0x150..0x8000));
    // An old one does not stay beside a newer game.
    game.good("build", &[]);
    assert!(!game.has("build/game-cartridge.gb"));
}

#[test]
fn every_board_gets_its_codes() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    for (board, size, code, save) in [
        ("board rom", 0x8000, 0, 0),
        ("board mbc5 rom 32K", 0x8000, 0x19, 0),
        ("board mbc5 rom 128K save 32K", 0x20000, 0x1b, 0x8000),
        ("board mbc5 rom 1M save 128K", 0x100000, 0x1b, 0x20000),
    ] {
        let text = GAME.replace("board mbc5 rom 32K save 8K", board);
        game.write("game.t4", &text);
        game.good("build", &[]);
        let image = game.project.read("build/game.gb").unwrap();
        let header = rom::inspect(&image).unwrap();
        assert_eq!(
            (image.len(), header.board, header.save),
            (size, code, save),
            "{board}"
        );
    }
}

/// Each of these leaves the image as it was.
#[test]
fn a_mistake_is_shown_with_its_place_and_changes_nothing() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    game.good("build", &[]);
    let image = game.project.read("build/game.gb").unwrap();
    let [setup, frame] = WALK;
    for (wrong, says, fix) in [
        ("    ld a, [wScor]", "wScor", "Did you mean wScore?"),
        ("    lda 3", "lda", "Nothing in your files"),
        ("    ldh a, [$44]", "$FF00", "ldh [$FF40]"),
        ("    INCLUDE \"no.inc\"", "no.inc", "folder of game.t4"),
        ("    jr far\n    ds 200\nfar:", "jr", "Use jp"),
        ("    ds 16384", "", "memory is full"),
        ("    FAIL \"stop here\"", "stop here", ""),
    ] {
        game.source(&format!("{wrong}\n{setup}"), frame);
        let report = game.t4("build", &[]);
        assert_eq!(report.exit(), Exit::Broke, "{wrong}");
        let text = report.to_text();
        assert!(text.contains(says) && text.contains(fix), "{wrong}: {text}");
        assert!(
            report.findings[0].file.is_some() || wrong.contains("16384"),
            "{text}"
        );
        assert!(text.contains("still the old one"), "{text}");
        assert!(game.project.read("build/game.gb").unwrap() == image);
    }
    // A warning is told, and is no reason to stop.
    game.source(&format!("    WARN \"careful\"\n{setup}"), frame);
    let report = game.good("build", &[]);
    assert_eq!(report.findings[0].level, Level::Warning);
}

#[test]
fn a_bank_is_full_at_its_last_byte_and_not_before() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    let [setup, frame] = WALK;
    let fill = |bytes: usize| {
        let more = format!("{frame}\nPUSHS\nSECTION \"more\", ROMX\n    ds {bytes}\nPOPS\n");
        game.source(setup, &more);
        game.t4("build", &[])
    };
    assert_eq!(fill(0x4000).exit(), Exit::Passed);
    let report = fill(0x4001);
    assert_eq!(report.exit(), Exit::Broke);
    assert!(
        report.to_text().contains("memory is full"),
        "{}",
        report.to_text()
    );
}

#[test]
fn a_game_larger_than_its_board_is_refused_with_the_line_that_helps() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    let [setup, frame] = WALK;
    let more = "PUSHS\nSECTION \"more\", ROMX, BANK[2]\n    db 1\nPOPS\n";
    game.source(setup, &format!("{frame}\n{more}"));
    let report = game.t4("build", &[]);
    assert_eq!(rules(&report), ["gb.board"]);
    let line = "board mbc5 rom 64K save 8K";
    assert!(report.findings[0].fixes[0].text.contains(line));
    game.write("game.t4", &GAME.replace("board mbc5 rom 32K save 8K", line));
    game.good("build", &[]);

    let save = "PUSHS\nSECTION \"keep\", SRAM\n    ds 1\nPOPS\n";
    game.source(setup, &format!("{frame}\n{save}"));
    game.write("game.t4", &GAME.replace(" save 8K", ""));
    let report = game.t4("build", &[]);
    assert_eq!(rules(&report), ["gb.board"]);
    let text = &report.findings[0].fixes[0].text;
    let line = text.split(": ").nth(1).unwrap();
    game.write("game.t4", &GAME.replace("board mbc5 rom 32K save 8K", line));
    game.good("build", &[]);
}

#[test]
fn a_program_over_the_header_is_refused() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    let main = game.read("main.asm");
    game.write("main.asm", &main.replace("    ds $150 - @, 0\n", ""));
    let report = game.t4("build", &[]);
    assert_eq!(rules(&report), ["gb.header"], "{}", report.to_text());
    assert!(!game.has("build/game.gb"));
}

#[cfg(unix)]
#[test]
fn files_from_outside_are_refused() {
    if !has_rgbds() {
        return;
    }
    let (game, other) = (Game::of(WALK), Game::empty());
    other.write("secret.inc", "; not yours\n");
    let [setup, frame] = WALK;
    let secret = other.folder().join("secret.inc");
    let secret = secret.display();
    std::os::unix::fs::symlink(other.folder(), game.folder().join("link")).unwrap();
    for name in [format!("{secret}"), "link/secret.inc".into()] {
        game.source(setup, &format!("{frame}\n    INCLUDE \"{name}\""));
        let report = game.t4("build", &[]);
        assert_eq!(report.exit(), Exit::Broke);
        assert_eq!(rules(&report), ["t4.outside"], "{name}");
        assert!(!game.has("build/game.gb"));
    }
}

#[test]
fn says_what_to_build_when_the_project_does_not() {
    let game = Game::empty();
    let report = game.t4("build", &[]);
    assert_eq!(report.exit(), Exit::Usage);
    assert!(report.to_json().to_string().contains("main main.asm"));
    game.write("src/main.asm", "");
    let report = game.t4("build", &[]);
    assert!(report.to_json().to_string().contains("main src/main.asm"));
    for main in ["no.asm", "../main.asm", "-v"] {
        game.write("game.t4", &format!("t4 game 1\nmain {main}\n"));
        assert_eq!(game.t4("build", &[]).exit(), Exit::Broke, "{main}");
    }
    assert_eq!(game.t4("build", &["fast"]).exit(), Exit::Usage);
}

/// A build may not write over what it is made from.
#[test]
fn the_image_is_never_one_of_the_sources() {
    if !has_rgbds() {
        return;
    }
    let game = Game::of(WALK);
    game.write("game.t4", &format!("{GAME}image main.asm\n"));
    let before = game.read("main.asm");
    assert_eq!(game.t4("build", &[]).exit(), Exit::Broke);
    assert_eq!(game.read("main.asm"), before);
}

#[test]
fn reads_what_rgblink_says_about_room() {
    let map = "; x\nSUMMARY:\n\tROM0: 91 bytes used / 16293 free\n\tROMX: 5 bytes used / 32763 free in 2 banks\n\nROM0 bank #0:\n\tEMPTY: 1\n";
    let found = rooms(map);
    assert_eq!(found.len(), 2);
    assert_eq!((found[1].used, found[1].free), (5, 32763));
    assert!(rooms("SUMMARY:\n\tx: y\n\t: / / / /").is_empty());
}
