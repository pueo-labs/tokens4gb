//! The starter game, as `cargo t4 new` gives it to a beginner: it builds, its
//! routes pass, and its save survives whatever can happen to it.

use super::fixtures::{Game, has_all};
use super::run::core::{Core, SECOND, STRICT, phases};
use super::run::names::labels;
use super::run::play::Machine;
use super::shelf::paths::Scratch;
use super::shelf::report::Exit;
use super::shelf::route::Fill;

fn starter() -> Option<Game> {
    if !has_all() {
        return None;
    }
    let game = Game::empty();
    let folder = game.folder().join("crumpet");
    let report = super::answer(&["new".into(), folder.display().to_string()]);
    assert_eq!(report.exit(), Exit::Passed, "{}", report.to_text());
    let game = Game::at(game, "crumpet");
    game.good("build", &[]);
    Some(game)
}

/// The game with the power on, and its places by name.
struct Player {
    core: Core,
    labels: Vec<(String, u16)>,
    /// What the core reads while it runs.
    _folder: Scratch,
}

impl Player {
    fn new(game: &Game, fill: Fill, save: Option<&[u8]>) -> Self {
        let folder = Scratch::new().unwrap();
        let image = game.folder().join("build/crumpet.gb");
        let core = Core::start(STRICT, &image, folder.path(), fill, phases(STRICT)[0], save);
        let Ok(core) = core else {
            panic!("the game does not start")
        };
        Self {
            core,
            labels: labels(&game.read("build/crumpet.sym")).unwrap(),
            _folder: folder,
        }
    }

    fn play(&mut self, button: &str, frames: usize) {
        let inputs: Vec<String> = [button]
            .iter()
            .filter(|b| !b.is_empty())
            .map(|b| b.to_string())
            .collect();
        (0..frames).for_each(|_| self.core.step(&inputs).unwrap());
    }

    fn read(&self, name: &str) -> i64 {
        let (_, address) = self.labels.iter().find(|(own, _)| own == name).unwrap();
        let place = super::run::names::Place::Memory {
            address: *address,
            bytes: 1,
        };
        self.core.read(place).unwrap()
    }

    fn word(&self, name: &str) -> i64 {
        let (_, address) = self.labels.iter().find(|(own, _)| own == name).unwrap();
        let place = super::run::names::Place::Memory {
            address: *address,
            bytes: 2,
        };
        self.core.read(place).unwrap()
    }
}

#[test]
fn its_routes_pass_and_the_same_files_give_the_same_image() {
    let Some(game) = starter() else { return };
    let report = game.good("test", &[]);
    assert!(
        report.to_text().contains("3 of 3 routes passed"),
        "{}",
        report.to_text()
    );
    assert!(report.findings.is_empty(), "{}", report.to_text());
    let first = game.project.read("build/crumpet.gb").unwrap();
    std::fs::remove_dir_all(game.folder().join("build")).unwrap();
    game.good("build", &[]);
    assert!(game.project.read("build/crumpet.gb").unwrap() == first);
}

/// The title plays by itself for a minute and a half: the music goes round more
/// than twice, and toast of every kind has been there.
#[test]
fn it_is_never_late() {
    let Some(game) = starter() else { return };
    let mut player = Player::new(&game, Fill::Random(2), None);
    player.play("", 5400);
    assert_eq!(player.read("wLate"), 0);
    assert_eq!(player.read("wState"), 0);
    // START begins a round within a few pictures, and B leads back at its end.
    player.play("start", 4);
    player.play("", 6);
    assert_eq!(player.read("wState"), 1);
    player.play("", 900);
    assert_eq!(player.read("wState"), 3);
    player.play("b", 4);
    player.play("", 8);
    assert_eq!(player.read("wState"), 0);
}

const SIZE: usize = 7;

/// One copy of the best score, as `save.asm` writes it.
fn copy(turn: u8, best: u16) -> [u8; SIZE] {
    let [low, high] = best.to_le_bytes();
    let sum = turn.wrapping_add(low).wrapping_add(high);
    [b'C', b'r', turn, low, high, sum, !sum]
}

fn best_after(game: &Game, save: &[u8]) -> i64 {
    let mut player = Player::new(game, Fill::Random(9), Some(save));
    player.play("", 30);
    player.word("wBest")
}

/// The power goes after each single byte of a save. Then the best score is the
/// old one or the new one, and never anything else.
#[test]
fn a_power_cut_while_it_saves_loses_nothing() {
    let Some(game) = starter() else { return };
    for (turn, place) in [(1u8, SIZE), (7, 0), (255, SIZE), (127, 0)] {
        // The older copy is at `place`, and the newer one beside it.
        let mut save = vec![0x5a; 0x2000];
        let newer = SIZE - place;
        save[newer..][..SIZE].copy_from_slice(&copy(turn, 300));
        save[place..][..SIZE].copy_from_slice(&copy(turn.wrapping_sub(1), 20));
        assert_eq!(best_after(&game, &save), 300);
        // The order in which save.asm writes its bytes: the mark last.
        let new = copy(turn.wrapping_add(1), 1000);
        let order = [(0, 0)].into_iter().chain((1..SIZE).map(|i| (i, new[i])));
        let order: Vec<(usize, u8)> = order.chain([(0, new[0])]).collect();
        for (cut, (at, byte)) in order.iter().enumerate() {
            save[place + at] = *byte;
            let whole = cut == order.len() - 1;
            let wanted = if whole { 1000 } else { 300 };
            assert_eq!(best_after(&game, &save), wanted, "turn {turn}, cut {cut}");
        }
    }
}

/// Play a round that ends with one toast on the table, and the score it gave.
fn one_toast(game: &Game, save: &[u8]) -> (Player, i64) {
    let mut player = Player::new(game, Fill::Zeros, Some(save));
    player.play("", 60);
    player.play("start", 4);
    // One toast to the table, and then none.
    while player.read("wCarried") == 0 {
        player.play("", 1);
    }
    player.play("right", 55);
    let score = player.word("wScore");
    assert!(score > 0);
    for _ in 0..2000 {
        player.play("", 1);
        if player.read("wNewBest") == 1 {
            break;
        }
    }
    player.play("", 2);
    (player, score)
}

/// The game itself stops for ever after each byte that it saves, as if the
/// power went there. Then it is switched on again.
#[test]
fn the_real_save_can_stop_after_every_byte() {
    let Some(game) = starter() else { return };
    let source = game.read("src/save.asm");
    let (before, save) = source.split_once("SaveBest:").unwrap();
    let whole = game.project.read("build/crumpet.gb").unwrap();
    let stores = save.matches("    ld [hl").count();
    assert_eq!(stores, 8);
    // The older copy would be a great surprise.
    let mut old = vec![0x5a; 0x2000];
    old[..SIZE].copy_from_slice(&copy(4, 0));
    old[SIZE..][..SIZE].copy_from_slice(&copy(3, 500));
    for cut in 1..=stores {
        let mut count = 0;
        let lines = save.lines().map(|line| {
            let store = line.starts_with("    ld [hl");
            count += usize::from(store);
            let stop = if store && count == cut {
                "\n    jr @"
            } else {
                ""
            };
            format!("{line}{stop}\n")
        });
        let text: String = lines.collect();
        game.write("src/save.asm", &format!("{before}SaveBest:{text}"));
        game.good("build", &[]);
        let (player, score) = one_toast(&game, &old);
        let left = player.core.save().unwrap();
        drop(player);
        game.project.write("build/crumpet.gb", &whole).unwrap();
        let wanted = if cut == stores { score } else { 0 };
        assert_eq!(best_after(&game, &left), wanted, "after byte {cut}");
    }
}

/// The bytes above are the ones the game itself writes.
#[test]
fn the_game_writes_the_older_copy_only() {
    let Some(game) = starter() else { return };
    let mut save = vec![0xff; 0x2000];
    save[..SIZE].copy_from_slice(&copy(4, 0));
    let (player, score) = one_toast(&game, &save);
    assert_eq!(player.word("wBest"), score);
    let after = player.core.save().unwrap();
    assert_eq!(after[..SIZE], copy(4, 0));
    assert_eq!(after[SIZE..2 * SIZE], copy(5, score as u16));
    assert!(after[2 * SIZE..].iter().all(|byte| *byte == 0xff));
    drop(player);
    assert_eq!(best_after(&game, &after), score);
}

#[test]
fn a_battery_with_anything_in_it_is_a_new_game() {
    let Some(game) = starter() else { return };
    let mut saves = vec![vec![0; 0x2000], vec![0xff; 0x2000]];
    saves.extend((0..8).map(|seed| Fill::Random(seed).bytes(0x2000)));
    // One wrong bit in each byte of the only copy.
    for at in 0..SIZE {
        let mut save = vec![0; 0x2000];
        save[..SIZE].copy_from_slice(&copy(3, 77));
        save[at] ^= 1 << at;
        saves.push(save);
    }
    for (i, save) in saves.iter().enumerate() {
        assert_eq!(best_after(&game, save), 0, "{i}");
    }
}

/// What `art` says about a new picture, done to the letter.
#[test]
fn a_new_picture_shows_after_its_lines_are_pasted() {
    let Some(game) = starter() else { return };
    game.draw("art/kite.png", &["33333333"; 8]);
    let report = game.good("art", &["art/kite.png", "--as", "sprite", "8x8"]);
    let text = report.to_text();
    let line = text
        .lines()
        .find_map(|line| line.find("art kite art").map(|at| &line[at..]));
    let line = line.expect("the line for game.t4").trim();
    game.write("game.t4", &format!("{}{line}\n", game.read("game.t4")));
    let text = game.good("art", &["kite"]).to_text();
    let mut done = 0;
    let mut lines = text
        .lines()
        .skip_while(|line| !line.contains("does not use it yet"))
        .peekable();
    lines.next();
    while let Some((file, place)) = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("In ")?.split_once(", below "))
    {
        let place = place.trim_start_matches("the first ");
        let mut source = game.read(file);
        let at = source.find(place).unwrap() + place.len();
        let mut block = String::new();
        while let Some(line) = lines.next_if(|line| line.starts_with("                ")) {
            block += &format!("\n{line}");
        }
        source.insert_str(at, &block);
        game.write(file, &source);
        done += 1;
    }
    assert_eq!(done, 2, "{text}");
    game.good("build", &[]);
    game.write("tests/kite.route", "t4 route 1\nwait 60\nshot kite\n");
    game.good("run", &["tests/kite.route"]);
    let shot = game.project.read("build/run/kite/kite.png").unwrap();
    let shot = super::shelf::png::read(&shot).unwrap();
    assert!((0..64).all(|i| shot.color(80 + i % 8, 72 + i / 8)[0] == 0));
}

/// The guide shows a toast with a red heart, and what the tool says to that.
#[test]
fn the_guide_shows_what_the_tool_says() {
    let Some(game) = starter() else { return };
    let png = game.project.read("art/toast.png").unwrap();
    let toast = super::shelf::png::read(&png).unwrap();
    let mut colors = toast.colors();
    for (x, y) in [(3, 2), (4, 2), (5, 2), (3, 3), (4, 3), (5, 3)] {
        colors[y * toast.width + x] = [192, 32, 32, 255];
    }
    let red = super::shelf::png::Image {
        pixels: super::shelf::png::Pixels::Direct(colors),
        ..toast
    };
    let png = super::shelf::png::write(&red).unwrap();
    game.project.write("art/toast.png", &png).unwrap();
    let text = game.t4("art", &["toast"]).to_text();
    let guide = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/make-a-game.md");
    let guide = std::fs::read_to_string(guide).unwrap();
    let shown = guide
        .split("```text\n")
        .find(|part| part.starts_with("gb.shades"));
    let shown = shown.unwrap().split("```").next().unwrap();
    assert!(text.contains(shown), "{text}");
}

#[test]
fn the_second_emulator_plays_it_too() {
    let Some(game) = starter() else { return };
    let report = game.good("run", &["tests/round.route", "--core", SECOND]);
    assert!(
        report.to_text().contains("In Gambatte"),
        "{}",
        report.to_text()
    );
}
