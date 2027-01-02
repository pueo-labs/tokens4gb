//! `run` and `test` as a maker uses them, on a small game. Each fault a game can
//! have is put in on purpose.

use super::super::fixtures::{GAME, Game, WALK, has_all, rules};
use super::super::shelf::png;
use super::super::shelf::report::{Exit, Report};
use super::core::{HIDDEN, SECOND, STRICT};

const GOOD: &str = "wait 20\nexpect score = 0\ntap right\nexpect score = 4\nshot after\n";

/// A built game with one route, or nothing where the tools are not installed.
fn desk(parts: [&str; 2], route: &str) -> Option<Game> {
    if !has_all() {
        return None;
    }
    let game = Game::of(parts);
    set_route(&game, route);
    game.good("build", &[]);
    Some(game)
}

fn set_route(game: &Game, route: &str) {
    game.write("tests/first.route", &format!("t4 route 1\n{route}"));
}

fn broke(report: &Report, rule: &str) {
    let text = report.to_text();
    assert_eq!(report.exit(), Exit::Broke, "{text}");
    assert!(rules(report).contains(&rule), "{text}");
}

/// The same game with other parts, built again.
fn rebuild(game: &Game, [setup, frame]: [&str; 2]) {
    game.source(setup, frame);
    game.good("build", &[]);
}

#[test]
fn a_good_route_passes_and_leaves_everything_behind() {
    let Some(game) = desk(WALK, GOOD) else { return };
    let report = game.good("run", &[]);
    let text = report.to_text();
    for part in ["SameBoy", "Gambatte", "2 of 2 checks passed", "score 4"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    for file in [
        "after.png",
        "last.png",
        "pocket.png",
        "sound.wav",
        "battery.sav",
    ] {
        assert!(game.has(&format!("build/run/first/{file}")), "{file}");
    }
    let after = game.project.read("build/run/first/after.png").unwrap();
    let after = png::read(&after).unwrap();
    assert_eq!((after.width, after.height), (160, 144));
    // The square began at 40 - 8 and went 4 to the right.
    assert_eq!(after.color(35, 24), [255; 4]);
    assert_eq!(after.color(36, 24), [0, 0, 0, 255]);
    // The same inputs give the same bytes, also from noise in memory.
    let sound = game.project.read("build/run/first/sound.wav").unwrap();
    game.good("run", &[]);
    assert!(game.project.read("build/run/first/sound.wav").unwrap() == sound);
    let text = game.good("test", &[]).to_text();
    assert!(text.contains("1 of 1 route passed"), "{text}");
    assert!(
        text.contains("SameBoy with zeros passed, SameBoy with noise 4 passed, Gambatte passed")
    );
}

#[test]
fn a_press_left_out_is_noticed() {
    let Some(game) = desk(WALK, &GOOD.replace("tap right\n", "")) else {
        return;
    };
    broke(&game.t4("run", &[]), "route.expect");
    let report = game.t4("test", &[]);
    broke(&report, "route.expect");
    assert_eq!(report.findings[0].line, Some(4));
}

#[test]
fn a_game_that_counts_on_empty_memory_is_caught() {
    // wOther is never set.
    let [setup, frame] = WALK;
    let Some(game) = desk(WALK, "wait 20\nexpect other = 0\n") else {
        return;
    };
    game.good("test", &[]);
    let main = game.read("main.asm").replace("ld bc, 164", "ld bc, 161");
    game.write("main.asm", &main);
    game.good("build", &[]);
    let report = game.t4("test", &[]);
    broke(&report, "route.expect");
    assert!(report.to_text().contains("SameBoy with zeros passed"));
    assert!(report.to_text().contains("SameBoy with noise 4 FAILED"));
    rebuild(&game, [setup, frame]);
    game.good("test", &[]);
}

#[test]
fn a_screen_that_never_shows_anything_is_not_a_pass() {
    let Some(game) = desk(WALK, "wait 200\nexpect score = 0\n") else {
        return;
    };
    let dark = game.read("main.asm").replace("ld a, $93\n", "ld a, $13\n");
    game.write("main.asm", &dark.replace("cp 144", "cp 0"));
    game.good("build", &[]);
    for verb in ["run", "test"] {
        let report = game.t4(verb, &[]);
        assert_eq!(report.exit(), Exit::Broke, "{}", report.to_text());
        assert!(report.to_text().contains("$FF40"), "{}", report.to_text());
    }
}

/// `count` sprites on one line, `parked` of them beside the screen.
fn sprites(count: usize, parked: usize) -> String {
    (0..count)
        .map(|i| {
            let x = if i < parked { 0 } else { 16 + i * 10 };
            let at = 0xfe00 + i * 4;
            format!(
                "    ld a, 60\n    ld [{at}], a\n    ld a, {x}\n    ld [{}], a\n    ld a, 1\n    ld [{}], a\n",
                at + 1,
                at + 2
            )
        })
        .collect()
}

#[test]
fn the_eleventh_sprite_on_a_line_is_reported_and_the_tenth_is_not() {
    let Some(game) = desk([&sprites(10, 0), ""], "wait 20\nexpect score = 0\n") else {
        return;
    };
    assert!(game.good("run", &[]).findings.is_empty());
    rebuild(&game, [&sprites(11, 0), ""]);
    let report = game.good("run", &[]);
    assert_eq!(rules(&report), ["gb.sprite-line"]);
    assert!(
        report.findings[0]
            .found
            .as_deref()
            .unwrap()
            .starts_with("11 sprites")
    );
    assert!(
        report.findings[0]
            .area
            .as_deref()
            .unwrap()
            .starts_with("line 44")
    );
    // Ten that show, and one that only takes a place.
    rebuild(&game, [&sprites(11, 1), ""]);
    let report = game.good("run", &[]);
    assert_eq!(rules(&report), ["gb.sprite-parked"]);
    assert!(report.findings[0].fixes[0].text.contains("Y to 0"));
    rebuild(&game, [&sprites(10, 3), ""]);
    assert!(game.good("run", &[]).findings.is_empty());
}

/// Writes wScore to the battery while A is not looked at, or forgets it.
const SAVES: &str = "    ld a, $0A\n    ld [0], a\n    ld a, [$A000]\n    ld [wScore], a\n    xor a\n    ld [0], a\n";

#[test]
fn a_value_to_keep_has_to_come_back_after_the_power_was_off() {
    let [setup, frame] = WALK;
    let keep = format!(
        "{frame}\n    ld a, $0A\n    ld [0], a\n    ld a, [wScore]\n    ld [$A000], a\n    xor a\n    ld [0], a"
    );
    let setup = format!("{setup}\n{SAVES}");
    // The battery of a new cartridge holds anything, so the route sets a number.
    let route = "wait 20\ntap right\nexpect score > 3\n";
    let Some(game) = desk([&setup, &keep], route) else {
        return;
    };
    let text = GAME.replace("save 8K\n", "save 8K\n  keep score\n");
    game.write("game.t4", &text);
    let report = game.good("test", &[]);
    assert!(
        report.to_text().contains("score 4 still there"),
        "{}",
        report.to_text()
    );
    rebuild(&game, [&setup, frame]);
    for verb in ["run", "test"] {
        let report = game.t4(verb, &[]);
        broke(&report, "gb.save-lost");
        assert_eq!(report.findings[0].line, Some(5));
    }
}

#[test]
fn a_missing_emulator_is_never_a_pass() {
    let Some(game) = desk(WALK, GOOD) else { return };
    let without = |names: &[&str]| {
        HIDDEN.set(names.iter().map(|name| name.to_string()).collect());
        let reports = ["run", "test"].map(|verb| game.t4(verb, &[]));
        HIDDEN.take();
        reports
    };
    // The second one is an opinion, and its absence is told.
    for report in without(&[SECOND]) {
        assert_eq!(report.exit(), Exit::Passed, "{}", report.to_text());
        assert!(
            report
                .not_checked
                .iter()
                .any(|t| t.contains("second opinion"))
        );
    }
    for report in without(&[STRICT])
        .into_iter()
        .chain(without(&[STRICT, SECOND]))
    {
        assert_eq!(report.exit(), Exit::Missing, "{}", report.to_text());
        let all = report.to_json().to_string();
        assert!(
            all.contains("SameBoy") && all.contains("libretro-sameboy"),
            "{all}"
        );
    }
}

#[test]
fn pictures_are_stored_when_asked_and_compared_after() {
    let route = "wait 20\nexpect picture start\ntap right\nexpect picture moved\n";
    let Some(game) = desk(WALK, route) else {
        return;
    };
    broke(&game.t4("test", &[]), "route.no-picture");
    let report = game.good("run", &["--accept"]);
    assert!(
        report.to_text().contains("passes now"),
        "{}",
        report.to_text()
    );
    game.good("test", &[]);
    // Another picture in the same place.
    let start = game.project.read("tests/pictures/start.png").unwrap();
    game.project
        .write("tests/pictures/moved.png", &start)
        .unwrap();
    let report = game.t4("test", &[]);
    broke(&report, "route.picture");
    assert!(game.has("build/test/first/moved-difference.png"));
    // Nothing is stored while something else is wrong.
    set_route(&game, &format!("{route}expect score = 9\n"));
    broke(&game.t4("run", &["--accept"]), "route.expect");
    assert!(game.project.read("tests/pictures/moved.png").unwrap() == start);
}

#[test]
fn first_change_measures_the_answer() {
    let Some(game) = desk(WALK, "wait 20\nfirst-change after right within 3\n") else {
        return;
    };
    let text = game.good("run", &[]).to_text();
    assert!(text.contains("the screen answers right after"), "{text}");
    // LEFT does nothing here, and neither does a game that only moves by itself.
    set_route(&game, "wait 20\nfirst-change after left within 3\n");
    broke(&game.t4("run", &[]), "route.first-change");
    rebuild(&game, [WALK[0], "    ld hl, $FE01\n    inc [hl]"]);
    set_route(&game, "wait 20\nfirst-change after right within 3\n");
    broke(&game.t4("run", &[]), "route.first-change");
}

#[test]
fn an_old_build_does_not_pass() {
    let Some(game) = desk(WALK, GOOD) else { return };
    game.good("test", &[]);
    let main = game.read("main.asm");
    game.write("main.asm", &format!("{main}; a word\n"));
    let report = game.t4("test", &[]);
    broke(&report, "t4.old-build");
    assert_eq!(report.findings[0].file.as_deref(), Some("main.asm"));
    // run plays it, and says so.
    assert_eq!(rules(&game.good("run", &[])), ["t4.old-build"]);
    game.write("main.asm", &main);
    game.good("test", &[]);
    // An image from somewhere else.
    let mut image = game.project.read("build/game.gb").unwrap();
    image[0x7000] ^= 1;
    image[0x14f] = image[0x14f].wrapping_sub(1);
    game.project.write("build/game.gb", &image).unwrap();
    assert_ne!(game.t4("test", &[]).exit(), Exit::Passed);
}

#[test]
fn a_picture_that_changed_makes_the_build_old() {
    if !has_all() {
        return;
    }
    let game = Game::of(WALK);
    set_route(&game, GOOD);
    game.draw("art/dot.png", &["00000000"; 8]);
    let text = format!("{GAME}art dot art/dot.png as background\n");
    game.write("game.t4", &text);
    let [setup, frame] = WALK;
    let include = "PUSHS\nSECTION \"art\", ROM0\nINCLUDE \"build/art/all.inc\"\nPOPS";
    rebuild(&game, [setup, &format!("{frame}\n{include}")]);
    game.good("test", &[]);
    game.draw("art/dot.png", &["00000003"; 8]);
    let report = game.t4("test", &[]);
    broke(&report, "t4.old-build");
    assert_eq!(report.findings[0].file.as_deref(), Some("art/dot.png"));
    // Converting alone is not enough: the image still holds the old one.
    game.good("art", &[]);
    broke(&game.t4("test", &[]), "t4.old-build");
    game.good("build", &[]);
    game.good("test", &[]);
}

#[test]
fn a_crash_is_a_picture_that_stands_still_and_fails_its_route() {
    let Some(game) = desk(WALK, GOOD) else { return };
    rebuild(&game, [WALK[0], &format!("    db $FC\n{}", WALK[1])]);
    broke(&game.t4("test", &[]), "route.expect");
}

#[test]
fn hostile_projects_are_answered() {
    let Some(game) = desk(WALK, GOOD) else { return };
    for (route, rule) in [
        ("press start\n", "t4.line"),
        ("expect scor = 1\n", "t4.line"),
        ("expect late = 0\n", "t4.line"),
        ("expect $0100 = 1\n", "t4.line"),
        ("expect $FFFE = 300\n", "route.expect"),
        ("hold left+right 4\n", "t4.line"),
        ("tap l\n", "t4.line"),
        ("expect picture ../../a\n", "t4.line"),
    ] {
        set_route(&game, route);
        broke(&game.t4("run", &[]), rule);
    }
    set_route(&game, GOOD);
    for words in [
        &["--until", "soon"][..],
        &["--image", "../game.gb"],
        &["--core", "mesen"],
        &["../first.route"],
    ] {
        let exit = game.t4("run", words).exit();
        assert!(exit == Exit::Usage || exit == Exit::Broke, "{words:?}");
    }
    let whole = game.project.read("build/game.gb").unwrap();
    for bytes in [&b""[..], &whole[..0x150], &whole[..0x7fff], &[0xff; 0x8000]] {
        game.project.write("build/game.gb", bytes).unwrap();
        for verb in ["run", "test"] {
            assert_eq!(game.t4(verb, &[]).exit(), Exit::Broke);
        }
    }
    std::fs::remove_file(game.folder().join("build/game.gb")).unwrap();
    let report = game.t4("run", &[]);
    assert_ne!(report.exit(), Exit::Passed);
    assert!(report.to_json().to_string().contains("cargo t4 build"));
}

#[test]
fn without_routes_test_fails() {
    let Some(game) = desk(WALK, GOOD) else { return };
    std::fs::remove_file(game.folder().join("tests/first.route")).unwrap();
    assert_ne!(game.t4("test", &[]).exit(), Exit::Passed);
    assert_eq!(game.t4("run", &[]).exit(), Exit::Passed);
    set_route(&game, "wait 20\n");
    assert_eq!(rules(&game.good("test", &[])), ["test.no-checks"]);
}
