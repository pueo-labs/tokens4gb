//! Plays the exact image that ships, by controller only, in full emulator
//! cores, from a cold start to the last page.
//!
//! This target has its own small harness because a missing core or assembler
//! must be reported as skipped, which the standard one cannot say.
use rom::{
    home::{
        build::{Built, boot_check, build, tool_missing},
        player::{Choice, Plan, Player, Symbols},
        watch::Watch,
    },
    libretro::{Console, core_path, pad},
};
use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    process::Command,
};

enum Outcome {
    Ok,
    Skipped(String),
}
use Outcome::{Ok as Pass, Skipped};

struct Kit {
    plain: Built,
    cart: Built,
    sym: Symbols,
}

const FULL: Plan = Plan {
    tunes: [1, 1, 1, 2, 1, 1],
    hurry: false,
};

impl Kit {
    fn player(&self, core: &str, save: Option<&[u8]>) -> Option<Player<'_>> {
        let c = Console::start(&core_path(core)?, &self.plain.rom, save).unwrap();
        Some(Player::new(c, &self.sym))
    }
    /// The same, with every frame checked as it is shown.
    fn watched(&self, core: &str, save: Option<&[u8]>) -> Option<Player<'_>> {
        let mut p = self.player(core, save)?;
        p.watch = Some(Watch::new());
        Some(p)
    }
    /// Battery RAM holding one good copy with these fields set.
    fn save_with(&self, fields: &[(&str, &[u8])]) -> Vec<u8> {
        let size = self.sym.at("wKeepEnd") - self.sym.at("wKeep");
        let mut c = vec![0; 4 + size];
        c[..4].copy_from_slice(&[b'W', b'H', LAYOUT, 1]);
        for (name, v) in fields {
            c[self.field(name)..][..v.len()].copy_from_slice(v);
        }
        c.extend(sum(&c[3..]));
        let mut save = vec![0xff; 8192];
        save[COPIES[0]..][..c.len()].copy_from_slice(&c);
        save
    }
    /// Save state as the cartridge lays it out: offset of a name in a copy.
    fn field(&self, name: &str) -> usize {
        4 + self.sym.at(name) - self.sym.at("wKeep")
    }
}

/// Layout version and where the two copies are.
const LAYOUT: u8 = 2;
const COPIES: [usize; 2] = [0, 256];

fn sum(b: &[u8]) -> [u8; 2] {
    b.iter().fold([0, 0x5a], |[e, d], b| {
        let (e, over) = e.overflowing_add(*b);
        [e, d.wrapping_add(over as u8).rotate_left(1)]
    })
}

/// The newest good copy in battery RAM, checked by this program's own sums.
fn newest(save: &[u8], size: usize) -> Option<&[u8]> {
    let good =
        |c: &[u8]| c[..3] == [b'W', b'H', LAYOUT] && c[4 + size..][..2] == sum(&c[3..4 + size]);
    let [a, b] = COPIES.map(|at| &save[at..at + 6 + size]);
    match (good(a), good(b)) {
        (true, true) if b[3].wrapping_sub(a[3]) == 1 => Some(b),
        (true, _) => Some(a),
        (_, true) => Some(b),
        _ => None,
    }
}

fn steady(p: &Player) {
    assert_eq!(p.word("wLate"), 0, "walking missed a frame");
    let line = p.byte("wMaxVBlank");
    assert!(
        (144..=153).contains(&line),
        "screen work ended on line {line}"
    );
}

// ---- the image ------------------------------------------------------------

fn image_is_a_cartridge(k: &Kit) -> Outcome {
    let (plain, cart) = (&k.plain.rom, &k.cart.rom);
    assert_eq!(plain.len(), 256 * 1024);
    assert_eq!((cart[0x147], cart[0x148], cart[0x149]), (0x1b, 3, 2));
    assert_eq!(cart[0x143] & 0x80, 0, "this is an original Game Boy game");
    let sum = |r: &[u8]| {
        r.iter()
            .enumerate()
            .filter(|(i, _)| !(0x14e..0x150).contains(i))
            .fold(0u16, |a, (_, b)| a.wrapping_add(*b as u16))
    };
    for r in [plain, cart] {
        assert_eq!(sum(r), u16::from_be_bytes([r[0x14e], r[0x14f]]));
    }
    boot_check(cart).unwrap();
    let inspect = |rom: &[u8]| {
        let at = std::env::temp_dir().join(format!("walkhome-{}.gb", std::process::id()));
        std::fs::write(&at, rom).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rom"))
            .arg("inspect")
            .arg(&at)
            .output()
            .unwrap();
        std::fs::remove_file(&at).unwrap();
        assert!(o.status.success());
        String::from_utf8(o.stdout).unwrap()
    };
    assert!(inspect(cart).contains("what a DMG boot ROM compares"));
    assert!(inspect(plain).contains("stock DMG boot unsupported"));
    // Apart from the boot bytes and sums, both builds are the same game.
    for (i, (a, b)) in plain.iter().zip(cart).enumerate() {
        assert!(a == b || (0x104..0x134).contains(&i) || (0x14e..0x150).contains(&i));
    }
    // Known bad: each of these would stop a console at power on.
    assert!(
        boot_check(plain).is_err(),
        "the plain build has no boot bytes"
    );
    for at in [0x104, 0x120, 0x133, 0x134, 0x147, 0x14d] {
        let mut bad = cart.clone();
        bad[at] ^= 1;
        assert!(boot_check(&bad).is_err(), "flip at {at:#x} went unnoticed");
    }
    assert!(boot_check(&cart[..0x14f]).is_err());
    Pass
}

// ---- the picture ----------------------------------------------------------

/// No frame so far had the wrong light or a spoiled object.
fn picture_held(p: &Player, what: &str) -> (u64, u64) {
    let w = p.watch.as_ref().unwrap();
    if let Some(first) = w.bad_shades.first() {
        panic!(
            "{what}: {} frames in the wrong light, {first}",
            w.bad_shades.len()
        );
    }
    if let Some(first) = w.bad_objects.first() {
        panic!(
            "{what}: {} frames with spoiled objects, {first}",
            w.bad_objects.len()
        );
    }
    (w.shades, w.objects)
}

/// Every neighbour and thing that answers, by place, as the walker finds them.
const STOPS: [&[u16]; 6] = [
    &[140, 304, 440, 648],
    &[256, 430, 828],
    &[256, 404, 645, 724],
    &[250, 487, 624, 752],
    &[276, 548, 600, 804, 920],
    &[200, 500],
];
const SEATS: [u16; 5] = [648, 256, 804, 200, 0];

/// Do one thing, then walk the whole place both ways. The light must follow
/// the walker wherever the thing left it.
fn light_holds_after_everything(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut frames = 0;
    for (place, stops) in STOPS.iter().enumerate() {
        for (i, &x) in stops.iter().enumerate() {
            for choice in [Choice::Keep, Choice::LetGo] {
                let at = [place as u8];
                let save = k.save_with(&[
                    ("wUnderway", &[1]),
                    ("wAtPlace", &at),
                    ("wWalks", &[1]),
                    ("wMet", &[3]),
                ]);
                let mut p = k.watched("gambatte", Some(&save)).unwrap();
                p.begin(false);
                if SEATS.contains(&x) && !(place == 1 && i > 0) {
                    p.sit(x, choice);
                } else {
                    p.greet(x, choice);
                }
                p.walk_to(20, true);
                p.walk_to(if place == 5 { 700 } else { 1008 }, true);
                p.walk_to(x, true);
                frames += picture_held(&p, &format!("place {place}, after {x}, {choice:?}")).0;
            }
        }
    }
    println!("    {frames} frames in the right light");
    assert!(frames > 50_000);
    Pass
}

/// Object memory in the strict core, frame by frame. This console spoils it
/// when a 16-bit register is counted inside $FE00 to $FEFF at a bad moment.
fn objects_are_never_spoiled(k: &Kit) -> Outcome {
    let scan = |rom: &[u8]| -> Option<(u64, usize)> {
        let core = core_path("sameboy")?;
        let (mut seen, mut bad) = (0, 0);
        // The middle of two places, where the camera passes 256 to 511.
        for (place, x) in [(3u8, 487u16), (5, 500)] {
            let save = k.save_with(&[
                ("wUnderway", &[1]),
                ("wAtPlace", &[place]),
                ("wWalks", &[1]),
                ("wMet", &[3]),
            ]);
            let mut p = Player::new(Console::start(&core, rom, Some(&save)).unwrap(), &k.sym);
            p.watch = Some(Watch::new());
            p.begin(false);
            p.walk_to(x, true);
            p.hold(0, 300);
            p.walk_to(300, true);
            let w = p.watch.as_ref().unwrap();
            seen += w.objects;
            bad += w.bad_objects.len();
        }
        Some((seen, bad))
    };
    let Some((seen, bad)) = scan(&k.plain.rom) else {
        return Skipped("no sameboy core".into());
    };
    assert!(seen > 1500, "only {seen} frames compared");
    assert_eq!(bad, 0, "of {seen} frames");
    // Known bad: count DE once while the camera is there, as the game once did.
    let mut rom = k.plain.rom.clone();
    let at = k.sym.in_image("ToScreen");
    // ld a,[wCam]; ld e,a; ld a,l; sub e; ld l,a; ld a,[wCam+1]; ld e,a; ld a,h; sbc e; ld h,a
    let (lo, hi) = (rom[at + 1..at + 3].to_vec(), rom[at + 8..at + 10].to_vec());
    let old = [
        &[0xfa],
        &lo[..],
        &[0x2f, 0x5f, 0xfa],
        &hi[..],
        &[0x2f, 0x57, 0x13, 0x19],
    ]
    .concat();
    rom[at..at + old.len()].copy_from_slice(&old);
    rom[at + old.len()..at + 14].fill(0);
    let (_, bad) = scan(&rom).unwrap();
    assert!(bad > 50, "the old camera sum spoiled only {bad} frames");
    Pass
}

// ---- whole walks ----------------------------------------------------------

fn whole_walk(k: &Kit, core: &str) -> Outcome {
    let Some(mut p) = k.watched(core, None) else {
        return Skipped(format!("no {core} core"));
    };
    p.begin(true);
    p.walk_home(&FULL);
    steady(&p);
    let (shades, objects) = picture_held(&p, core);
    assert!(shades > 20_000 && (core != "sameboy" || objects > 20_000));
    assert_eq!(p.bytes("wKept", 6), FULL.tunes, "the tunes kept on the way");
    assert_eq!(
        p.bytes("wCards", 3)[..2],
        [255, 255],
        "every card in six places"
    );
    assert_eq!(p.byte("wWalks"), 1);
    assert_eq!(p.byte("wSaveState"), 2, "the save was read back");
    let size = k.sym.at("wKeepEnd") - k.sym.at("wKeep");
    let save = p.c.save();
    assert_eq!(save.len(), 8192);
    let c = newest(&save, size).expect("a good copy in battery RAM");
    assert_eq!(c[k.field("wWalks")], 1);
    assert_eq!(c[k.field("wSongs")..][..6], FULL.tunes);
    // Known bad: a flipped bit anywhere in both copies is noticed.
    for at in [0, 2, 4, 40, size, size + 5] {
        let mut bad = save.clone();
        bad[at] ^= 4;
        bad[256 + at] ^= 4;
        assert!(newest(&bad, size).is_none(), "flip at {at} went unnoticed");
    }
    Pass
}
fn whole_walk_sameboy(k: &Kit) -> Outcome {
    whole_walk(k, "sameboy")
}
fn whole_walk_gambatte(k: &Kit) -> Outcome {
    whole_walk(k, "gambatte")
}

/// The same buttons, with nobody watching the screen, reach the same place.
fn buttons_alone_repeat_the_walk(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    p.begin(true);
    p.visit(&FULL);
    p.go_on(false);
    let (tape, x, cards) = (p.tape.clone(), p.word("wX"), p.bytes("wCards", 3));
    let save = p.c.save();
    drop(p);
    let run = |tape: &[(u16, u32)]| {
        let mut q = k.player("gambatte", None).unwrap();
        for &(b, n) in tape {
            q.hold(b, n);
        }
        (
            q.byte("wScene"),
            q.word("wX"),
            q.bytes("wCards", 3),
            q.c.save()[..512].to_vec(),
        )
    };
    assert_eq!(run(&tape), (1, x, cards, save[..512].to_vec()));
    // Known bad: the same tape with one button never pressed goes elsewhere.
    let bad: Vec<_> = tape.iter().map(|&(b, n)| (b & !pad::A, n)).collect();
    assert_ne!(run(&bad).0, 1, "a tape without A must not start a walk");
    Pass
}

// ---- memory ---------------------------------------------------------------

const LINE_SAME_REEDS: u8 = 10;
const LINE_OTHER_REEDS: u8 = 11;

fn said(p: &Player, line: u8) -> bool {
    p.bytes("wSaid", 8)[line as usize / 8] >> (line % 8) & 1 == 1
}

fn wick_remembers_the_last_walk(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    p.begin(true);
    p.walk_home(&FULL);
    assert!(!said(&p, LINE_SAME_REEDS) && !said(&p, LINE_OTHER_REEDS));
    let save = p.c.save();
    drop(p);
    // Power off, power on. `tune` is what the walker keeps among the reeds.
    let second = |save: Option<&[u8]>, tune: u8| {
        let mut p = k.player("gambatte", save).unwrap();
        p.begin(true);
        p.go_on(false);
        let plan = Plan {
            tunes: [0, tune, 0, 0, 0, 0],
            hurry: false,
        };
        p.visit(&plan);
        p.walk_to(900, false);
        p.hold(0, 700);
        (said(&p, LINE_SAME_REEDS), said(&p, LINE_OTHER_REEDS))
    };
    assert_eq!(second(Some(&save), 1), (true, false), "the same tune again");
    assert_eq!(second(Some(&save), 2), (false, true), "a different tune");
    // Known bad: with the battery out there is nothing to remember.
    assert_eq!(second(None, 1), (false, false), "memory without a battery");
    Pass
}

fn power_cut_keeps_the_walk(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    p.begin(true);
    p.greet(440, Choice::Keep);
    p.go_on(false);
    let save = p.c.save();
    drop(p);
    let size = k.sym.at("wKeepEnd") - k.sym.at("wKeep");
    let resume = |save: &[u8]| {
        let mut p = k.player("gambatte", Some(save)).unwrap();
        p.begin(false);
        (p.byte("wScene"), p.byte("wKept"), p.byte("wSaveState"))
    };
    // What the cartridge thinks of its save before anything is pressed.
    let told = |save: &[u8]| {
        let mut p = k.player("gambatte", Some(save)).unwrap();
        p.hold(0, 400);
        p.byte("wSaveState")
    };
    assert_eq!(told(&save), 1, "a good save");
    assert_eq!(
        told(&[0xff; 8192]),
        0,
        "a new cartridge is not a damaged one"
    );
    assert_eq!(
        resume(&save),
        (1, 1, 2),
        "walk on from the reeds with the tune"
    );
    // One copy torn: the other one carries the walk, one save older.
    let newer = if newest(&save, size).unwrap().as_ptr() == save.as_ptr() {
        0
    } else {
        256
    };
    let mut torn = save.clone();
    torn[newer + 20] ^= 0x10;
    assert_eq!(resume(&torn).1, 1, "the older copy has the tune too");
    // Power gone part way: the cartridge spoils the first byte, writes upward
    // and sets the first byte last. Stop it at many places.
    for cut in [1, 2, 4, 5, 30, 90, size, size + 5, size + 6] {
        let mut half = save.clone();
        half[newer] = 0;
        half[newer + cut..newer + 256].fill(0xff);
        assert_eq!(resume(&half).1, 1, "a write cut at byte {cut}");
    }
    // Known bad: both torn. It starts clean, and does not pretend.
    torn[(256 - newer) + 20] ^= 0x10;
    assert_eq!(told(&torn), 4, "damage is noticed, and the player is told");
    assert_eq!(resume(&torn), (0, 0, 2), "a fresh first walk");
    Pass
}

// ---- the companion --------------------------------------------------------

fn select_stops_wick(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    p.begin(true);
    p.go_on(false);
    p.sit(256, Choice::Keep);
    assert_eq!(p.byte("wMet"), 1);
    p.hold(0, 300);
    let before = p.bytes("wTrace", 24);
    assert!(before.iter().any(|b| *b != 0), "Wick acts when it is out");
    p.tap(pad::SELECT);
    assert_eq!(p.byte("wWickHome"), 1);
    let quiet = p.bytes("wTrace", 24);
    p.walk_to(600, false);
    p.hold(0, 900);
    assert_eq!(p.bytes("wTrace", 24), quiet, "no tool runs after Select");
    assert_eq!(p.byte("wWickTool"), 0);
    p.tap(pad::SELECT);
    p.walk_to(700, false);
    p.hold(0, 900);
    assert_ne!(p.bytes("wTrace", 24), quiet, "and it comes back when asked");
    Pass
}

/// Ten thousand frames of nonsense, mostly eastward, from three different hands.
fn mashing_does_no_harm(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    for seed in [7u32, 90, 4321] {
        let mut p = k.player("gambatte", None).unwrap();
        p.begin(true);
        let mut r = seed;
        let end = p.c.frame + 10_000;
        while p.c.frame < end {
            r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            // Any buttons at all, opposite directions included.
            let any = (r >> 16) as u16 & 0x1ff;
            let pad = if r >> 30 == 0 {
                any
            } else {
                any & pad::A | pad::RIGHT
            };
            p.hold(pad, 1 + (r >> 26 & 15));
        }
        let line = p.byte("wMaxVBlank");
        assert!(line <= 153, "hand {seed}: screen work ended on line {line}");
        assert!(p.byte("wScene") <= 6 && p.byte("wSaveState") == 2);
        // It is still the same game: let go, and it can be walked home.
        let save = p.c.save();
        drop(p);
        let mut p = k.player("gambatte", Some(&save)).unwrap();
        p.begin(true);
        let x = p.word("wX");
        p.hold(pad::LEFT, 30);
        p.hold(pad::RIGHT, 90);
        assert!(p.word("wX") > x, "hand {seed}: stuck");
    }
    Pass
}

/// Spoil the rule table in the image and see that the check holds the line.
fn bad_rules_are_refused(k: &Kit) -> Outcome {
    let Some(core) = core_path("gambatte") else {
        return Skipped("no gambatte core".into());
    };
    let play = |call: Option<[u8; 2]>| {
        let mut rom = k.plain.rom.clone();
        if let Some(call) = call {
            // One rule for anywhere, always true: an impossible call.
            let at = k.sym.in_image("CompanionRules");
            rom[at..at + 6].copy_from_slice(&[0xff, 0, 0, call[0], call[1], 0xfe]);
        }
        let mut p = Player::new(Console::start(&core, &rom, None).unwrap(), &k.sym);
        p.begin(true);
        p.go_on(false);
        p.sit(256, Choice::Keep);
        p.hold(pad::LEFT, 20);
        p.hold(0, 600);
        let acted = p.bytes("wTrace", 24).iter().any(|b| *b != 0);
        // The walk goes on regardless.
        let x = p.word("wX");
        p.hold(pad::RIGHT, 30);
        assert!(p.word("wX") > x);
        (p.byte("wRejected"), acted)
    };
    for call in [[9, 0], [255, 255], [1, 99], [6, 8], [3, 0]] {
        let (refused, acted) = play(Some(call));
        assert!(
            refused > 3,
            "call {call:?} was refused only {refused} times"
        );
        assert!(!acted, "call {call:?} did something");
    }
    // Known good: the real rules do act in the same minute.
    assert!(play(None).1);
    Pass
}

/// A walk with no stops has an end too, and the games can really be missed.
fn a_silent_walk_is_allowed(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    p.begin(true);
    // Flick a stone instead of leaning back: no postcard for that.
    p.walk_to(304, false);
    p.hold(pad::A, 3);
    while !p.in_native("SkipStones") {
        p.hold(pad::A, 3);
        p.hold(0, 5);
    }
    p.hold(0, 4);
    p.hold(pad::A, 1);
    p.hold(0, 200);
    assert_eq!(
        p.bytes("wCards", 1),
        [0],
        "a flicked stone must not earn a card"
    );
    p.talk(Choice::LetGo);
    p.hurry_home();
    assert_eq!(p.bytes("wKept", 6), [0; 6]);
    assert_eq!(p.byte("wWalks"), 1);
    steady(&p);
    Pass
}

// ---- sound ----------------------------------------------------------------

struct Heard {
    loud: f64,
    peak: i32,
    pitches: usize,
}

/// Loudness, peak and the number of different notes that lead at some moment.
fn listen(rate: f64, audio: &[i16]) -> Heard {
    let mono: Vec<f64> = audio
        .as_chunks::<2>()
        .0
        .iter()
        .map(|s| (s[0] as f64 + s[1] as f64) / 2.0)
        .collect();
    let mean = mono.iter().sum::<f64>() / mono.len().max(1) as f64;
    let loud =
        (mono.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / mono.len().max(1) as f64).sqrt();
    let n = (rate / 10.0) as usize;
    let mut seen = std::collections::BTreeSet::new();
    for w in mono.chunks_exact(n) {
        let level = |note: i32| {
            let f = 440.0 * 2f64.powf((note - 69) as f64 / 12.0);
            let c = 2.0 * (std::f64::consts::TAU * f / rate).cos();
            let (mut a, mut b) = (0.0, 0.0);
            for v in w {
                (a, b) = (v - mean + c * a - b, a);
            }
            (a * a + b * b - c * a * b).sqrt() / n as f64
        };
        let best = (55..91)
            .map(|m| (level(m), m))
            .max_by(|x, y| x.0.total_cmp(&y.0))
            .unwrap();
        if best.0 > 20.0 {
            seen.insert(best.1);
        }
    }
    Heard {
        loud,
        peak: audio.iter().map(|v| (*v as i32).abs()).max().unwrap_or(0),
        pitches: seen.len(),
    }
}

fn every_place_has_its_own_music(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    let rate = p.c.rate;
    assert!(rate > 8000.0);
    p.begin(true);
    let mut songs = vec![];
    for place in 0..6 {
        p.hold(0, 60);
        p.c.take_audio();
        p.hold(0, 480);
        let a = p.c.take_audio();
        let h = listen(rate, &a);
        println!(
            "    place {place}: level {:.0}, peak {}, {} notes",
            h.loud, h.peak, h.pitches
        );
        assert!(
            h.loud > 200.0 && h.pitches >= 4,
            "place {place} is too quiet or too plain"
        );
        assert!(h.peak < 32700, "place {place} clips");
        songs.push(p.byte("wSong"));
        if place < 5 {
            p.go_on(true);
        }
    }
    songs.dedup();
    assert_eq!(songs.len(), 6);
    // Known bad: silence and a single held tone are not music.
    let silence = listen(rate, &vec![0; rate as usize * 4]);
    assert!(silence.loud < 1.0 && silence.pitches == 0);
    let tone: Vec<i16> = (0..rate as usize * 2)
        .flat_map(|i| {
            [((i as f64 * 440.0 * std::f64::consts::TAU / rate).sin() * 4000.0) as i16; 2]
        })
        .collect();
    assert_eq!(listen(rate, &tone).pitches, 1);
    Pass
}

// ---- steps that sing --------------------------------------------------------

/// Every note the steps sang over `frames`, as the cartridge chose them.
fn steps(p: &mut Player, buttons: u16, frames: u32) -> Vec<u8> {
    let (sung, list) = (p.s.at("wSung"), p.s.at("wStepList"));
    let mut out = vec![];
    let mut left = p.byte("wToneWait");
    for _ in 0..frames {
        p.hold(buttons, 1);
        // A note has just started when its time left goes up.
        let now = p.byte("wToneWait");
        if now > left && p.word("wTonePtr") as usize == list + 4 {
            out.push(p.c.work()[sung - 0xc000]);
        }
        left = now;
    }
    out
}

fn steps_sing_and_are_remembered(k: &Kit) -> Outcome {
    let Some(mut p) = k.player("gambatte", None) else {
        return Skipped("no gambatte core".into());
    };
    p.begin(true);
    p.walk_to(190, false);
    p.hold(0, 200);
    // Known bad: nobody walks, so nothing may sing.
    assert!(steps(&mut p, 0, 120).is_empty(), "a step note with no step");
    let low = steps(&mut p, pad::RIGHT, 96);
    p.walk_to(190, false);
    p.hold(0, 60);
    assert_eq!(p.bytes("wLifts", 12), [0; 12]);
    let high = steps(&mut p, pad::RIGHT | pad::UP, 96);
    let mean = |v: &[u8]| v.iter().map(|n| *n as f32).sum::<f32>() / v.len() as f32;
    assert!(low.len() >= 4 && high.len() >= 4, "{low:?} {high:?}");
    assert!(mean(&high) > mean(&low) + 5.0, "{low:?} {high:?}");
    let lifts = p.bytes("wLifts", 12);
    assert!(lifts[0] != 0 && lifts[1..] == [0; 11], "{lifts:?}");
    // The busiest walking there is: hurrying and lifting, in every place.
    for place in 1..5 {
        p.go_on(true);
        assert_eq!(p.byte("wScene"), place);
        p.hold(pad::RIGHT | pad::UP | pad::B, 200);
    }
    let lifts = p.bytes("wLifts", 12);
    assert!((0..5).all(|i| lifts[i * 2] != 0), "{lifts:?}");
    steady(&p);
    p.hurry_home();
    assert_eq!(p.bytes("wLastLifts", 12), lifts);
    steady(&p);
    let save = p.c.save();
    drop(p);
    // The next evening, plain steps are answered there, after a power cut too.
    let again = |save: Option<&[u8]>| {
        let mut p = k.player("gambatte", save).unwrap();
        p.begin(true);
        p.walk_to(190, false);
        p.hold(0, 200);
        steps(&mut p, pad::RIGHT, 96).len()
    };
    let (answered, alone) = (again(Some(&save)), again(None));
    assert!(answered >= alone + 3, "{answered} notes against {alone}");
    Pass
}

type Test = (&'static str, fn(&Kit) -> Outcome);
const TESTS: [Test; 14] = [
    ("light_holds_after_everything", light_holds_after_everything),
    ("objects_are_never_spoiled", objects_are_never_spoiled),
    (
        "steps_sing_and_are_remembered",
        steps_sing_and_are_remembered,
    ),
    ("image_is_a_cartridge", image_is_a_cartridge),
    (
        "buttons_alone_repeat_the_walk",
        buttons_alone_repeat_the_walk,
    ),
    ("power_cut_keeps_the_walk", power_cut_keeps_the_walk),
    ("select_stops_wick", select_stops_wick),
    ("mashing_does_no_harm", mashing_does_no_harm),
    ("bad_rules_are_refused", bad_rules_are_refused),
    ("a_silent_walk_is_allowed", a_silent_walk_is_allowed),
    (
        "every_place_has_its_own_music",
        every_place_has_its_own_music,
    ),
    ("wick_remembers_the_last_walk", wick_remembers_the_last_walk),
    ("whole_walk_gambatte", whole_walk_gambatte),
    ("whole_walk_sameboy", whole_walk_sameboy),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--list") {
        TESTS.iter().for_each(|t| println!("{}: test", t.0));
        return;
    }
    let filter: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
    let (mut passed, mut skipped, mut failed) = (0, 0, 0);
    let kit = if tool_missing() {
        None
    } else {
        let at = |d: &str, boot| {
            let dir = Path::new("target")
                .join(d)
                .join(std::process::id().to_string());
            let b = build(Path::new("."), &dir, boot).expect("the game assembles");
            let s = Symbols::load(&dir.join("home.sym")).unwrap();
            std::fs::remove_dir_all(&dir).unwrap();
            (b, s)
        };
        let (plain, sym) = at("home-test", false);
        let (cart, _) = at("home-test-cart", true);
        Some(Kit { plain, cart, sym })
    };
    for (name, test) in TESTS {
        if !filter.is_empty() && !filter.iter().any(|f| name.contains(f.as_str())) {
            continue;
        }
        let Some(kit) = &kit else {
            println!("test {name} ... skipped, no RGBDS on PATH");
            skipped += 1;
            continue;
        };
        match catch_unwind(AssertUnwindSafe(|| test(kit))) {
            Ok(Pass) => {
                println!("test {name} ... ok");
                passed += 1;
            }
            Ok(Skipped(why)) => {
                println!("test {name} ... skipped, {why}");
                skipped += 1;
            }
            Err(_) => {
                println!("test {name} ... FAILED");
                failed += 1;
            }
        }
    }
    println!("home: {passed} passed, {failed} failed, {skipped} skipped");
    if failed > 0 {
        std::process::exit(1);
    }
}
