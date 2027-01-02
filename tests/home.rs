//! Plays the exact image that ships, by controller only, in full emulator
//! cores, from a cold start to the last page.
//!
//! This target has its own small harness because a missing core or assembler
//! must be reported as skipped, which the standard one cannot say.
use rom::{
    home::{
        build::{Built, boot_check, build, tool_missing},
        player::{Choice, JETTY, Plan, Player, Symbols},
        truth::{
            CLAIMS, Diary, Dice, Night, PLAIN, SEATS as SEATS_OF, fields, made_up, made_up_by_lane,
            made_up_past, told, wick_lines,
        },
        watch::Watch,
    },
    libretro::{Console, core_path, pad},
};
use std::{
    collections::BTreeMap,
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
const LAYOUT: u8 = 6;
const COPIES: [usize; 2] = [0x600, 0xa00];
/// Where the third to the fifth layout had theirs.
const RETIRED: [usize; 2] = [512, 1024];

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
    if let Some(first) = w.bad_screens.first() {
        panic!(
            "{what}: {} frames with a line drawn too late, {first}",
            w.bad_screens.len()
        );
    }
    if let Some(first) = w.bad_jolts.first() {
        panic!("{what}: {} jolts, {first}", w.bad_jolts.len());
    }
    (w.shades, w.objects)
}

/// Every neighbour and thing that answers, by place, as the walker finds them.
const STOPS: [&[u16]; 6] = [
    &[140, 304, 440, 648],
    &[256, 430, 828, 960],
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

/// Every line gets its own scroll and shade in time, and the picture never
/// twitches, whatever the walker and the sound are doing.
fn no_line_is_late(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let scan = |rom: &[u8]| {
        let save = k.save_with(&[("wUnderway", &[1]), ("wAtPlace", &[4]), ("wWalks", &[1])]);
        let c = Console::start(&core_path("gambatte").unwrap(), rom, Some(&save)).unwrap();
        let mut p = Player::new(c, &k.sym);
        p.watch = Some(Watch::new());
        p.begin(false);
        p.walk_to(400, false);
        // Turn round while the camera is still catching up.
        for n in [9, 14, 24, 40] {
            p.hold(pad::LEFT, n);
            p.hold(pad::RIGHT, n + 20);
            p.hold(0, n / 2);
        }
        p.walk_to(520, true);
        let w = p.watch.as_ref().unwrap();
        (w.screens, w.bad_screens.len(), w.bad_jolts.len())
    };
    let (seen, late, jolts) = scan(&k.plain.rom);
    assert!(seen > 500, "only {seen} frames compared");
    assert_eq!((late, jolts), (0, 0), "of {seen} frames");
    // Known bad: hold interrupts off for half a line in every sound, as the
    // game once did.
    let mut rom = k.plain.rom.clone();
    let at = k.sym.in_image("SoundEffect");
    assert_eq!(rom[at..at + 3], [0xe5, 0xd5, 0xc5]);
    let free = 0x3fc0;
    assert!(rom[free..free + 16].iter().all(|b| *b == 0xff));
    rom[free..free + 11].copy_from_slice(&[
        0xf3, 0xe5, 0xd5, 0xc5, 0x06, 14, 0x05, 0x20, 0xfd, 0xfb, 0xc3,
    ]);
    rom[free + 11..free + 13].copy_from_slice(&(at as u16 + 3).to_le_bytes());
    rom[at] = 0xc3;
    rom[at + 1..at + 3].copy_from_slice(&(free as u16).to_le_bytes());
    let (_, late, _) = scan(&rom);
    assert!(late > 3, "only {late} late lines noticed");
    // Known bad: a camera that turns on the spot.
    let mut rom = k.plain.rom.clone();
    let at = k.sym.in_image("CameraTick");
    let rest = (at..at + 80)
        .find(|&i| rom[i..i + 2] == [0xfe, 10])
        .unwrap();
    rom[rest + 1] = 0;
    let (_, _, jolts) = scan(&rom);
    assert!(jolts > 0, "no jolt noticed");
    Pass
}

/// Every place on every kind of evening, run through with a lifted step and
/// back again: the most that is ever on the screen while the camera moves.
fn hurrying_is_never_late(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let run = |rom: &[u8], place: u8, walks: u8| {
        let save = k.save_with(&[
            ("wUnderway", &[1]),
            ("wAtPlace", &[place]),
            ("wWalks", &[walks]),
            ("wMet", &[3]),
            ("wKept", &[1, 2, 3, 1, 1, 0]),
            ("wDeeds", &[3]),
            ("wLastLifts", &[255; 12]),
        ]);
        let c = Console::start(&core_path("gambatte").unwrap(), rom, Some(&save)).unwrap();
        let mut p = Player::new(c, &k.sym);
        p.begin(false);
        p.hold(pad::RIGHT | pad::B | pad::UP, 700);
        p.hold(pad::LEFT | pad::B | pad::UP, 260);
        p.hold(pad::RIGHT, 200);
        p.word("wLate")
    };
    for place in 0..6 {
        for walks in 1..6 {
            let late = run(&k.plain.rom, place, walks);
            assert_eq!(late, 0, "place {place} after {walks} walks");
        }
    }
    // Known bad: nine lines of work for nothing in every frame.
    let mut rom = k.plain.rom.clone();
    let at = k.sym.in_image("WorldTick");
    let free = 0x3fc0;
    assert!(rom[free..free + 16].iter().all(|b| *b == 0xff));
    assert_eq!(rom[at], 0xfa);
    let first = [rom[at], rom[at + 1], rom[at + 2]];
    rom[free..free + 5].copy_from_slice(&[0x06, 255, 0x05, 0x20, 0xfd]);
    rom[free + 5..free + 8].copy_from_slice(&first);
    rom[free + 8] = 0xc3;
    rom[free + 9..free + 11].copy_from_slice(&(at as u16 + 3).to_le_bytes());
    rom[at] = 0xc3;
    rom[at + 1..at + 3].copy_from_slice(&(free as u16).to_le_bytes());
    assert!(run(&rom, 4, 2) > 0, "no late frame noticed");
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
        for copy in COPIES {
            bad[copy + at] ^= 4;
        }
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
            q.c.save()[..1536].to_vec(),
        )
    };
    assert_eq!(run(&tape), (1, x, cards, save[..1536].to_vec()));
    // Known bad: the same tape with one button never pressed goes elsewhere.
    let bad: Vec<_> = tape.iter().map(|&(b, n)| (b & !pad::A, n)).collect();
    assert_ne!(run(&bad).0, 1, "a tape without A must not start a walk");
    Pass
}

// ---- memory ---------------------------------------------------------------

const LINE_SAME_REEDS: u8 = 10;
const LINE_OTHER_REEDS: u8 = 11;

fn said(p: &Player, line: u8) -> bool {
    p.bytes("wWickAge", 104)[line as usize] == p.byte("wEvening")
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
    let first = newest(&save, size).unwrap().as_ptr() == save[COPIES[0]..].as_ptr();
    let (newer, older) = (COPIES[!first as usize], COPIES[first as usize]);
    let mut torn = save.clone();
    torn[newer + 20] ^= 0x10;
    assert_eq!(resume(&torn).1, 1, "the older copy has the tune too");
    // Power gone part way: the cartridge spoils the first byte, writes upward
    // and sets the first byte last. Stop it at many places.
    for cut in [1, 2, 4, 5, 30, 90, 200, size, size + 5, size + 6] {
        let mut half = save.clone();
        half[newer] = 0;
        half[newer + cut..newer + 1024].fill(0xff);
        assert_eq!(resume(&half).1, 1, "a write cut at byte {cut}");
    }
    // Known bad: both torn. It starts clean, and does not pretend.
    torn[older + 20] ^= 0x10;
    assert_eq!(told(&torn), 4, "damage is noticed, and the player is told");
    assert_eq!(resume(&torn), (0, 0, 2), "a fresh first walk");
    Pass
}

/// Save memory from the layout before this one, as cartridges already hold it.
fn old_saves_are_carried_over(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let size = k.sym.at("wWalkOld") - k.sym.at("wKeep");
    let now = k.sym.at("wKeepEnd") - k.sym.at("wKeep");
    let copy = |turn: u8, walks: u8| {
        let mut c = vec![0; 4 + size];
        c[..4].copy_from_slice(&[b'W', b'H', 2, turn]);
        c[k.field("wAlbum")..][..3].copy_from_slice(&[0x11, 0x22, 3]);
        c[k.field("wWalks")] = walks;
        c[k.field("wSongCount")] = 1;
        c[k.field("wSongs")..][..6].copy_from_slice(&FULL.tunes);
        c[k.field("wUnderway")] = 1;
        c[k.field("wAtPlace")] = 3;
        c[k.field("wKept")..][..3].copy_from_slice(&[1, 0, 2]);
        let s = sum(&c[3..]);
        [c, s.to_vec()].concat()
    };
    let save = |a: Option<Vec<u8>>, b: Option<Vec<u8>>| {
        let mut s = vec![0xff; 8192];
        for (at, c) in [(0, a), (256, b)] {
            if let Some(c) = c {
                s[at..at + c.len()].copy_from_slice(&c);
            }
        }
        s
    };
    let told = |save: &[u8]| {
        let mut p = k.player("gambatte", Some(save)).unwrap();
        p.hold(0, 400);
        (p.byte("wSaveState"), p.byte("wWalks"))
    };
    // The newer of two, whichever way round, and across the turn of the count.
    for (a, b, want) in [(7, 8, 5), (8, 7, 4), (255, 0, 5), (0, 255, 4)] {
        let s = save(Some(copy(a, 4)), Some(copy(b, 5)));
        assert_eq!(told(&s), (1, want), "old copies {a} and {b}");
    }
    let old = save(Some(copy(8, 4)), Some(copy(7, 9)));
    let mut p = k.player("gambatte", Some(&old)).unwrap();
    p.begin(false);
    assert_eq!((p.byte("wScene"), p.byte("wWalks")), (3, 4));
    assert_eq!(p.bytes("wKept", 6), [1, 0, 2, 0, 0, 0]);
    assert_eq!(p.bytes("wAlbum", 3), [0x11, 0x22, 3]);
    assert_eq!(p.bytes("wSongs", 6), FULL.tunes);
    assert!(p.bytes("wSongLifts", 97).iter().all(|b| *b == 0));
    // One new copy is written. The old ones stay until there are two.
    let one = p.c.save();
    assert_eq!(one[..512], old[..512], "an old copy went too soon");
    assert!(newest(&one, now).is_some());
    let mut torn = one.clone();
    for at in COPIES {
        torn[at + 30] ^= 1;
    }
    p.go_on(true);
    let two = p.c.save();
    drop(p); // one console at a time
    assert_eq!(told(&torn), (1, 4), "the old copy steps in");
    assert_eq!((two[0], two[256]), (0, 0), "retired");
    assert_eq!(told(&two), (1, 4));
    // Known bad: spoiled old copies are noticed like new ones.
    let mut bad = old.clone();
    bad[40] ^= 1;
    bad[296] ^= 1;
    assert_eq!(told(&bad).0, 4);
    Pass
}

// ---- is it true? -----------------------------------------------------------

/// Presses this and that until the walker is free or the evening is over.
fn fumble(p: &mut Player, dice: &mut Dice) {
    for _ in 0..4000 {
        if p.byte("wFrozen") == 0 || p.byte("wScene") == 6 {
            return;
        }
        let b = match dice.roll(8) {
            0..4 => pad::A,
            4 | 5 => pad::B,
            6 => pad::LEFT,
            _ => pad::DOWN,
        };
        p.hold(b, 3);
        p.hold(0, 2 + dice.roll(20));
    }
    panic!("fumbling for ever in place {}", p.byte("wScene"));
}

fn answer(p: &mut Player, dice: &mut Dice) {
    if p.byte("wFrozen") == 1 {
        match dice.roll(5) {
            0 | 1 => p.talk(Choice::Keep),
            2 => p.talk(Choice::LetGo),
            _ => fumble(p, dice),
        }
    }
}

/// One small thing somebody might do.
fn whim(p: &mut Player, dice: &mut Dice) {
    act(p, dice, 24);
}

/// The lower `kinds`, the more it is about the neighbours.
fn act(p: &mut Player, dice: &mut Dice, kinds: u32) {
    let place = p.byte("wScene") as usize;
    if place > 5 {
        return;
    }
    let held = |p: &mut Player, dice: &mut Dice, b: u16, n: u32| {
        for _ in 0..n {
            if p.byte("wFrozen") == 1 {
                answer(p, dice);
            }
            p.hold(b, 1);
        }
    };
    match dice.roll(kinds) {
        0..11 => {
            let more: &[u16] = [
                &[540, 372, 206][..],
                &[690],
                &[330, 510, 604],
                &[370, 690],
                &[284, 430],
                &[330, 460, 612],
            ][place];
            let n = dice.roll((STOPS[place].len() + more.len()) as u32) as usize;
            let x = *STOPS[place].iter().chain(more).nth(n).unwrap();
            p.walk_to(x, dice.one_in(3));
            for _ in 0..1 + dice.roll(3) {
                p.hold(pad::A, 3);
                p.hold(0, 3);
                answer(p, dice);
            }
        }
        11..16 => {
            let Some(x) = SEATS_OF[place] else { return };
            p.walk_to(x, false);
            p.hold(pad::DOWN, 3);
            let n = 40 + dice.roll(900);
            held(p, dice, 0, n);
        }
        16 => {
            p.hold(pad::DOWN, 3);
            let n = dice.roll(700);
            held(p, dice, 0, n);
        }
        17 => held(p, dice, pad::UP | pad::RIGHT, 300),
        18 => held(p, dice, pad::B | pad::RIGHT, 440),
        19 => held(p, dice, pad::LEFT, 150),
        20 if place > 0 && place < 5 => {
            p.walk_to(14, true);
            held(p, dice, pad::LEFT, 60);
            p.until(900, "the light", |p| p.byte("wFade") == 0);
        }
        21 if dice.one_in(3) => held(p, dice, 0, 2600),
        _ => {
            let n = 100 + dice.roll(600);
            held(p, dice, 0, n);
        }
    }
}

/// The evening to its end, from wherever the walker is.
fn on_home(p: &mut Player, dice: &mut Dice, whims: u32) {
    loop {
        for _ in 0..dice.roll(whims + 1) {
            whim(p, dice);
        }
        if p.byte("wScene") >= 5 {
            break;
        }
        p.go_on(!dice.one_in(3));
    }
    for _ in 0..60 {
        if p.byte("wScene") == 6 {
            break;
        }
        for _ in 0..200 {
            if p.byte("wFrozen") == 1 || p.byte("wScene") == 6 || p.word("wX") >= JETTY {
                break;
            }
            p.hold(pad::RIGHT, 1);
        }
        if p.byte("wFrozen") == 0 && p.word("wX") >= JETTY {
            p.hold(pad::DOWN, 3);
            for _ in 0..300 {
                if p.byte("wFrozen") == 1 {
                    break;
                }
                p.hold(0, 1);
            }
        }
        answer(p, dice);
    }
    p.until(2000, "the title", |p| {
        p.byte("wScene") == 6 && p.byte("wFade") == 0
    });
}

#[derive(Default)]
struct Search {
    loud: bool,
    /// Evenings that begin in this place, or at the title, and no others.
    only: Option<u8>,
    walks: usize,
    frames: u64,
    /// Frames the game did not finish in time.
    late: u32,
    heard: BTreeMap<String, u32>,
    wrong: Vec<String>,
}

impl Search {
    fn take(&mut self, p: &mut Player, what: String) {
        let d = p.diary.take().unwrap();
        self.walks += 1;
        self.frames += p.c.frame;
        let late = p.word("wLate") as u32;
        self.late += late;
        if late > 0 {
            println!("    {what}: {late} late frames");
        }
        for (l, n) in d.heard {
            *self.heard.entry(l).or_default() += n;
        }
        for w in d.wrong {
            let w = format!("{what}: {w}");
            if self.loud {
                println!("    false: {w}");
            }
            self.wrong.push(w);
        }
    }

    /// Evenings with a made-up past, joined at any place on the way.
    fn evenings(&mut self, k: &Kit, rom: &[u8], seeds: std::ops::Range<u64>) {
        for seed in seeds {
            let dice = &mut Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
            let past = made_up_past(dice);
            let mut at = dice.roll(7) as u8;
            if dice.one_in(5) && (1..7).contains(&past.len()) {
                at = 6 - past.len() as u8; // where the snail is
            }
            if let Some(o) = self.only {
                at = o;
            }
            let (tonight, place) = if at == 6 {
                let wick = if past.is_empty() { 0 } else { 3 };
                let n = Night {
                    wick,
                    ..Night::default()
                };
                (n, None)
            } else {
                let mut n = match at {
                    2 if dice.one_in(3) => made_up_by_lane(dice, past.len()),
                    _ => made_up(dice, at as usize, past.len()),
                };
                if let Some(last) = past.last()
                    && dice.one_in(3)
                {
                    n.repeat(last, at as usize);
                }
                told(dice, &past, &mut n, at as usize);
                (n, Some(at))
            };
            let mut f = fields(&past, &tonight, place);
            // What was said lately is made up too, or the first of every handful
            // of lines would be the only one. Other dice, so that these change
            // nothing else.
            let lately = &mut Dice(seed.wrapping_mul(0xd6e8_feb8_6659_fd93) | 1);
            let evening = past.len() as u32 + 1;
            for (name, n) in [("wWickAge", 99), ("wSmallAge", 400)] {
                let ages = (0..n).map(|_| lately.roll(evening) as u8).collect();
                f.push((name, ages));
            }
            let f: Vec<(&str, &[u8])> = f.iter().map(|(n, v)| (*n, &v[..])).collect();
            let core = core_path("gambatte").unwrap();
            let c = Console::start(&core, rom, Some(&k.save_with(&f))).unwrap();
            let mut p = Player::new(c, &k.sym);
            p.trace = self.loud;
            p.diary = Some(Diary::new(past, tonight));
            if self.loud {
                println!("    evening {seed} from {place:?}");
            }
            p.begin(false);
            let (whims, kinds) = if self.only.is_some() {
                (6, 13)
            } else {
                (1, 24)
            };
            for _ in 0..whims + dice.roll(6) {
                act(&mut p, dice, kinds);
            }
            if p.byte("wScene") < 5 && dice.one_in(3) {
                p.go_on(dice.one_in(2));
                whim(&mut p, dice);
                whim(&mut p, dice);
            }
            if p.byte("wScene") == 5 && dice.one_in(2) {
                on_home(&mut p, dice, 1);
            }
            self.take(&mut p, format!("evening {seed}"));
        }
    }

    /// Several whole walks on one cartridge, from new. Here the cartridge has
    /// to have written the past down itself.
    fn lives(&mut self, k: &Kit, seeds: std::ops::Range<u64>, walks: u32) {
        for seed in seeds {
            let dice = &mut Dice(seed.wrapping_mul(0xd6e8_feb8_6659_fd93) | 1);
            let mut p = k.player("gambatte", None).unwrap();
            p.diary = Some(Diary::new(vec![], Night::default()));
            for _ in 0..walks {
                p.begin(true);
                let whims = dice.roll(5);
                on_home(&mut p, dice, whims);
            }
            let past = p.diary.as_ref().unwrap().past.len();
            assert_eq!(past as u32, walks, "evenings in the diary");
            self.walks += past - 1;
            self.take(&mut p, format!("life {seed}"));
        }
    }
}

/// A choice in the cartridge turned into a lie: a jump in a story that is
/// always or never taken, or a rule of Wick's that holds on any evening.
struct Lie {
    name: String,
    at: usize,
    bytes: Vec<u8>,
}

fn lies(k: &Kit) -> Vec<Lie> {
    // The stories fill three banks.
    let mut v = jumps(k, "ScriptLetter");
    v.extend(jumps(k, "PeopleNod"));
    v.extend(jumps(k, "HouseNod"));
    let rom = &k.plain.rom;
    let mut at = k.sym.in_image("CompanionRules");
    while rom[at] != 0xfe {
        // Place, condition, value, tool, argument. Tool 1 speaks.
        // One rule picks its line for itself.
        if rom[at + 3] == 1 && rom[at + 1] != 0 && rom[at + 4] != 0xff {
            v.push(Lie {
                name: format!("Wick line {} always", rom[at + 4]),
                at: at + 1,
                bytes: vec![0],
            });
        }
        at += 5;
    }
    // What the last tester met: a figure is found, and lost again a minute later.
    v.push(Lie {
        name: "Owl forgets what was found".into(),
        at: k.sym.in_image("SkySeen"),
        bytes: vec![0xaf, 0xc9],
    });
    // Words outside the story that nobody has judged.
    v.push(Lie {
        name: "Owl with new words".into(),
        at: k.sym.in_image("SkyFound"),
        bytes: b"Where".to_vec(),
    });
    v
}

/// Every choice in the bank from this name on.
fn jumps(k: &Kit, first: &str) -> Vec<Lie> {
    let names = k.sym.beside(first);
    let base = k.sym.in_image(first) - k.sym.at(first);
    let rom = &k.plain.rom;
    let mut v = vec![];
    for at in k.sym.at(first)..0x7ff0 {
        let b = &rom[base + at..];
        // Operations are below 32 and letters above, so words never match.
        let (to, always, never) = match b[0] {
            4 | 5 | 16 | 17 | 22 | 23 => (2, vec![23, 0], vec![23, 255]),
            25..=27 => (4, vec![25, b[1], b[2], 0], vec![25, b[1], b[2], 255]),
            _ => continue,
        };
        let to = u16::from_le_bytes([b[to], b[to + 1]]) as usize;
        let here = names[..names.partition_point(|n| n.0 <= at)]
            .last()
            .unwrap()
            .1;
        for (_, n) in names
            .iter()
            .filter(|n| n.0 == to && (n.1.starts_with("Script") || n.1.contains("Talk")))
        {
            for (how, bytes) in [("always", &always), ("never", &never)] {
                v.push(Lie {
                    name: format!("{here} {how} {n}"),
                    at: base + at,
                    bytes: bytes.clone(),
                });
            }
        }
    }
    v
}

/// Lines made false on purpose. Each has to be caught within a few evenings.
/// PLANTS=n tries every nth choice in the cartridge instead of these.
fn false_lines_are_caught(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let all = lies(k);
    let every: Option<usize> = std::env::var("PLANTS").ok().map(|n| n.parse().unwrap());
    let picked: Vec<(&Lie, &str, u64)> = if let Some(n) = every {
        all.iter().step_by(n).map(|l| (l, "", 0)).collect()
    } else {
        // Where the tester found them, and a few more: the choice, the words
        // that become false, and the evening to begin the search with.
        [
            ("Wick line 6 always", "You don't stop much", 0),
            ("Wick line 19 always", "A mitten, small", 0),
            ("MoleTalk always MoleTalk.you", "So that was you", 4),
            (
                "MoleTalk.again always MoleTalk.knows",
                "My relief is here",
                74,
            ),
            ("OwlTalk always OwlTalk.again", "", 44),
            ("Owl forgets what was found", "", 0),
            ("Owl with new words", "nobody has judged", 0),
            ("BramTalk always BramTalk.once", "gone again", 11),
            ("PellTalk always PellTalk.again", "", 16),
            (
                "ScriptAgain.rain always ScriptAgain.high",
                "sang high last time",
                66,
            ),
        ]
        .into_iter()
        .map(|(name, words, first)| {
            let l = all.iter().find(|l| l.name == name);
            (
                l.unwrap_or_else(|| panic!("no choice {name}")),
                words,
                first,
            )
        })
        .collect()
    };
    let mut missed = vec![];
    for &(l, words, first) in &picked {
        let mut rom = k.plain.rom.clone();
        rom[l.at..l.at + l.bytes.len()].copy_from_slice(&l.bytes);
        let places: &[u8] = match &l.name {
            n if n.contains("line 6 ") => &[2],
            n if n.contains("line 19 ") => &[3],
            n if n.contains("Pell") => &[0],
            n if n.contains("Mole") => &[2],
            n if n.contains("Bram") => &[3],
            n if n.contains("Owl") => &[4],
            n if n.contains("Nan") || n.contains("Door") => &[5],
            n if n.contains("Letter ") || n.contains("Again") => &[6],
            _ => &[0, 1, 2, 3, 4, 5, 6],
        };
        let mut s = Search::default();
        for seed in first.. {
            if s.walks == 40 || !s.wrong.is_empty() {
                break;
            }
            s.only = Some(places[seed as usize % places.len()]);
            s.evenings(k, &rom, seed..seed + 1);
            s.wrong.retain(|w| w.contains(words));
        }
        match s.wrong.first() {
            Some(w) => println!("    {}: caught after {} walks, {w}", l.name, s.walks),
            None => {
                println!("    {}: not caught in {} walks", l.name, s.walks);
                missed.push(&l.name);
            }
        }
    }
    println!(
        "    {} of {} caught, {} choices in all",
        picked.len() - missed.len(),
        picked.len(),
        all.len()
    );
    // A choice between two true lines is no lie, so the long list may have some.
    assert!(every.is_some() || missed.is_empty(), "missed {missed:?}");
    Pass
}

/// How many to play: TRUTH=evenings,lives,walks,first for a longer search, and a place
/// after that to begin every evening there.
fn nothing_untrue_is_said(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let more = std::env::var("TRUTH").unwrap_or("60,1,3,0".into());
    let n: Vec<u64> = more.split(',').map(|n| n.parse().unwrap()).collect();
    let mut s = Search {
        loud: std::env::var("TRUTH").is_ok(),
        only: n.get(4).map(|n| *n as u8),
        ..Search::default()
    };
    s.evenings(k, &k.plain.rom, n[3]..n[3] + n[0]);
    s.lives(k, n[3]..n[3] + n[1], n[2] as u32);
    let claims = CLAIMS.iter().filter(|c| s.heard.contains_key(c.0));
    println!(
        "    {} walks, {} frames, {} of {} claims and {} of {} other lines heard, {} false, {} late frames",
        s.walks,
        s.frames,
        claims.count(),
        CLAIMS.len(),
        PLAIN.iter().filter(|c| s.heard.contains_key(**c)).count(),
        PLAIN.len(),
        s.wrong.len(),
        s.late
    );
    if std::env::var("TRUTH").is_ok() {
        let quiet = |l: &&str| !s.heard.contains_key(*l);
        let all = CLAIMS.iter().map(|c| c.0).chain(PLAIN.iter().copied());
        all.filter(quiet)
            .for_each(|l| println!("    never heard: {l}"));
    }
    for w in s.wrong.iter().take(40) {
        println!("    false: {w}");
    }
    assert!(s.wrong.is_empty(), "{} false lines", s.wrong.len());
    assert_eq!(s.late, 0, "late frames");
    Pass
}

/// Save memory of the third to the fifth layout is read once more and then left
/// alone until two copies of the newest hold.
fn later_layouts_are_carried_over(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    for (layout, end, size) in [(3, "wWalk3", 253), (4, "wWalk4", 267), (5, "wWalk5", 278)] {
        assert_eq!(k.sym.at(end) - k.sym.at("wKeep"), size);
        layout_is_carried_over(k, layout, end, size);
    }
    Pass
}

fn layout_is_carried_over(k: &Kit, layout: u8, end: &str, size: usize) {
    let now = k.sym.at("wKeepEnd") - k.sym.at("wKeep");
    let copy = |turn: u8, walks: u8| {
        let mut c = vec![0; 4 + size];
        c[..4].copy_from_slice(&[b'W', b'H', layout, turn]);
        c[k.field("wAlbum")..][..3].copy_from_slice(&[0x11, 0x22, 3]);
        c[k.field("wWalks")] = walks;
        c[k.field("wLastKept")..][..6].copy_from_slice(&FULL.tunes);
        c[k.field("wUnderway")] = 1;
        c[k.field("wAtPlace")] = 3;
        c[k.field("wMet")] = 3;
        c[k.field("wDeeds")] = 3;
        let s = sum(&c[3..]);
        [c, s.to_vec()].concat()
    };
    let put = |a: &[u8], b: &[u8]| {
        let mut s = vec![0xff; 8192];
        s[RETIRED[0]..][..a.len()].copy_from_slice(a);
        s[RETIRED[1]..][..b.len()].copy_from_slice(b);
        s
    };
    let told = |save: &[u8]| {
        let mut p = k.player("gambatte", Some(save)).unwrap();
        p.hold(0, 400);
        (p.byte("wSaveState"), p.byte("wWalks"))
    };
    // Turn and place go together: an even turn is the first copy.
    for (a, b, want) in [(8, 7, 4), (8, 9, 5), (0, 255, 4), (254, 255, 5)] {
        assert_eq!(
            told(&put(&copy(a, 4), &copy(b, 5))),
            (1, want),
            "{a} and {b}"
        );
    }
    let old = put(&copy(8, 4), &copy(7, 9));
    let mut p = k.player("gambatte", Some(&old)).unwrap();
    p.begin(false);
    assert_eq!((p.byte("wScene"), p.byte("wWalks")), (3, 4));
    assert_eq!(
        (p.bytes("wLastKept", 6), p.byte("wDeeds")),
        (FULL.tunes.to_vec(), 3)
    );
    let more = k.sym.at("wKeepEnd") - k.sym.at(end);
    // Nothing is known about the rest yet, but which evening it is.
    assert_eq!(p.byte("wEvening"), 1);
    let known = p.bytes(end, more).iter().filter(|b| **b != 0).count();
    assert_eq!(known, 1, "made up out of nothing");
    let one = p.c.save();
    p.go_on(true);
    let two = p.c.save();
    drop(p);
    // The first write touched neither old copy. The second retired them.
    let old_ones = RETIRED[0]..RETIRED[1] + 6 + size;
    assert_eq!(
        one[old_ones.clone()],
        old[old_ones],
        "an old copy was touched"
    );
    assert!(newest(&one, now).is_some() && newest(&two, now).is_some());
    assert_eq!(RETIRED.map(|at| two[at]), [0, 0], "retired");
    assert_eq!((told(&one), told(&two)), ((1, 4), (1, 4)));
    // Cut that first write anywhere: an old copy still carries the walk.
    let b = COPIES[usize::from(one[COPIES[0]] != b'W')];
    for cut in [0, 1, 3, 4, 50, 200, 5 + size, 7 + size, now + 5] {
        let mut half = old.clone();
        half[b] = 0;
        half[b + 1..b + 1 + cut].copy_from_slice(&one[b + 1..b + 1 + cut]);
        assert_eq!(told(&half), (1, 4), "cut at byte {cut}");
    }
    // Known bad: both spoiled is noticed.
    let mut bad = old.clone();
    RETIRED.iter().for_each(|at| bad[at + 40] ^= 1);
    assert_eq!(told(&bad).0, 4);
}

// ---- does it repeat itself? ------------------------------------------------

/// How somebody spends an evening, for `old_lines_rest`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Habit {
    /// Tries everything and hears everybody out.
    Thorough,
    /// Talks to everybody and sits down everywhere, but plays no games.
    Friendly,
    /// Runs, with a word here and there.
    Hurried,
    /// Does whatever comes to mind.
    Wanderer,
}

/// One evening in the life of somebody with this habit, title to title.
fn spend_evening(p: &mut Player, dice: &mut Dice, habit: Habit) {
    p.begin(true);
    if habit == Habit::Wanderer {
        on_home(p, dice, 4);
        return;
    }
    let talkers: [&[u16]; 6] = [
        &[140, 206, 372, 540],
        &[430, 690],
        &[604, 645, 510],
        &[624, 370, 690],
        &[430, 600],
        &[330],
    ];
    let things: [&[u16]; 6] = [
        &[304, 440],
        &[828],
        &[404, 724],
        &[250, 487, 752],
        &[276, 548, 920],
        &[460],
    ];
    loop {
        let place = p.byte("wScene") as usize;
        let mut stops: Vec<(u16, u32)> = vec![];
        match habit {
            Habit::Thorough => {
                stops.extend(talkers[place].iter().map(|x| (*x, 3)));
                stops.extend(things[place].iter().map(|x| (*x, 1)));
            }
            Habit::Friendly => stops.extend(talkers[place].iter().map(|x| (*x, 2))),
            _ if dice.one_in(2) => stops.push((talkers[place][0], 1)),
            _ => {}
        }
        let seat = SEATS_OF[place].filter(|_| habit != Habit::Hurried);
        stops.extend(seat.map(|x| (x, 0)));
        stops.sort();
        let fast = habit == Habit::Hurried;
        for (x, times) in stops {
            p.walk_to(x, fast);
            if p.byte("wScene") as usize != place {
                break;
            }
            if times == 0 {
                p.hold(pad::DOWN, 4);
                for _ in 0..700 {
                    if p.byte("wFrozen") == 1 {
                        p.talk(Choice::Keep);
                    }
                    p.hold(0, 1);
                }
            }
            for _ in 0..times {
                p.hold(pad::A, 3);
                p.hold(0, 3);
                p.talk(if dice.one_in(3) {
                    Choice::LetGo
                } else {
                    Choice::Keep
                });
                p.hold(0, 10);
            }
        }
        if place == 5 {
            break;
        }
        p.go_on(fast);
    }
    on_home(p, dice, 0);
}

/// REPEATS=n plays n evenings as each kind of player and says how often a line
/// comes back within five evenings. Without it, one player and fewer evenings.
fn old_lines_rest(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let more: Option<u32> = std::env::var("REPEATS").ok().map(|n| n.parse().unwrap());
    let all = [
        Habit::Thorough,
        Habit::Friendly,
        Habit::Hurried,
        Habit::Wanderer,
    ];
    let habits = if more.is_some() { &all[..] } else { &all[1..2] };
    let wick = wick_lines();
    let named = [
        "You sailed a whole letter. Bold.",
        "Bram had two warm hands. Your doing.",
        "I won't point. You like to find it.",
        "Bench first? I know how it goes.",
        "I like the quiet parts. That's you looking at things.",
        "The swan looked at me. I went out.",
        "No geese yet. I keep mentioning them.",
        "No cousin yet. I listen at the hole most evenings.",
        "Same again next time? I'll lose it properly.",
    ];
    let mut soon = 0;
    let only = std::env::var("HABIT").unwrap_or_default();
    for habit in habits.iter().filter(|h| format!("{h:?}").contains(&only)) {
        let dice = &mut Dice(0x5eed_0001);
        let mut p = k.player("gambatte", None).unwrap();
        p.diary = Some(Diary::new(vec![], Night::default()));
        let mut evenings: Vec<BTreeMap<String, u32>> = vec![];
        for _ in 0..more.unwrap_or(8) {
            spend_evening(&mut p, dice, *habit);
            evenings.push(std::mem::take(&mut p.diary.as_mut().unwrap().heard));
        }
        let wrong = p.diary.as_ref().unwrap().wrong.clone();
        // Of all lines heard on an evening, those heard in the five before it.
        let back = |keep: &dyn Fn(&str) -> bool| {
            let mut n = (0, 0);
            for (e, now) in evenings.iter().enumerate() {
                for l in now.keys().filter(|l| keep(l)) {
                    n.0 += 1;
                    n.1 += evenings[e.saturating_sub(5)..e]
                        .iter()
                        .any(|b| b.contains_key(l)) as u32;
                }
            }
            n
        };
        let light = |l: &str| wick.iter().any(|w| w == l);
        let (a, b) = (back(&|_| true), back(&light));
        println!(
            "    {habit:?}: {} evenings, {} lines and {} back within five; Wick {} and {}; late {}",
            evenings.len(),
            a.0,
            a.1,
            b.0,
            b.1,
            p.word("wLate")
        );
        for n in named {
            let n = (n, back(&|l| l == n));
            println!("      {} times, {} soon: {}", n.1.0, n.1.1, n.0);
        }
        if more.is_some() {
            let mut often: Vec<(u32, &str)> = vec![];
            for l in evenings.iter().flat_map(|e| e.keys()) {
                let n = back(&|x| x == l).1;
                if n > 0 && !often.iter().any(|o| o.1 == l) {
                    often.push((n, l));
                }
            }
            often.sort_by(|a, b| b.cmp(a));
            often
                .iter()
                .for_each(|o| println!("      back {}: {}", o.0, o.1));
            let mut seen = std::collections::BTreeSet::new();
            for (e, now) in evenings.iter().enumerate() {
                let new: Vec<&String> = now.keys().filter(|l| seen.insert((*l).clone())).collect();
                println!(
                    "      evening {}: {} lines, {} new: {new:?}",
                    e + 1,
                    now.len(),
                    new.len()
                );
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
        soon += b.1;
    }
    assert!(
        more.is_some() || soon == 0,
        "Wick said {soon} lines again too soon"
    );
    Pass
}

// ---- what the world does in answer ------------------------------------------

/// A save in the middle of an evening, ready to walk on from.
fn evening<'a>(k: &'a Kit, place: u8, more: &[(&str, &[u8])]) -> Player<'a> {
    let at = [place];
    let mut f: Vec<(&str, &[u8])> = vec![("wUnderway", &[1]), ("wAtPlace", &at)];
    f.extend(more);
    let mut p = k.watched("gambatte", Some(&k.save_with(&f))).unwrap();
    p.begin(false);
    p
}

fn things_stay_as_they_were_left(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    // The lever brings a train, and brings another when pulled again.
    let mut p = evening(k, 2, &[]);
    p.greet(724, Choice::Keep);
    assert_eq!(p.byte("wTrainOn"), 1, "no train after the lever");
    p.until(2000, "the train to pass", |p| p.byte("wTrainOn") == 0);
    p.greet(724, Choice::Keep);
    assert_eq!(p.byte("wTrainOn"), 1, "no second train");
    picture_held(&p, "trains");
    drop(p);
    // Too late is not too early.
    let bells = |wait: bool| {
        let mut p = evening(k, 2, &[]);
        p.walk_to(724, false);
        for _ in 0..400 {
            if p.in_native("SignalBells") {
                break;
            }
            p.hold(pad::A, 3);
            p.hold(0, 5);
        }
        if !wait {
            p.hold(0, 4);
            p.hold(pad::A, 2);
        }
        p.until(900, "an answer", |p| !p.in_native("SignalBells"));
        p.byte("wResult")
    };
    assert_eq!((bells(false), bells(true)), (1, 2), "early and late");
    // The mill is hushed once and stays so, through the card and a power cut.
    let mut p = evening(k, 4, &[]);
    p.greet(920, Choice::Keep);
    let sails = p.byte("wSailFrame");
    p.walk_to(700, true);
    p.hold(0, 240);
    assert_eq!(p.byte("wSailFrame"), sails, "the sails woke up");
    let save = p.c.save();
    drop(p);
    let mut p = k.player("gambatte", Some(&save)).unwrap();
    p.begin(false);
    let sails = p.byte("wSailFrame");
    p.hold(0, 240);
    assert_eq!(p.byte("wSailFrame"), sails);
    drop(p);
    // Known bad: without the hush they turn.
    let mut p = evening(k, 4, &[]);
    let sails = p.byte("wSailFrame");
    p.hold(0, 30);
    assert_ne!(p.byte("wSailFrame"), sails);
    Pass
}

/// Down the jetty, into the last seat, and on until the song begins.
fn to_the_song(p: &mut Player) {
    p.walk_to(JETTY, true);
    p.hold(pad::DOWN, 3);
    for _ in 0..1000 {
        if p.in_native("Finale") {
            return;
        }
        let b = if p.byte("wFrozen") == 1 { pad::A } else { 0 };
        p.hold(b, 3);
        p.hold(0, 3);
    }
    panic!("no song at the end of the jetty");
}

/// Nan says the song is in the book. Turn the power off while she says it, and
/// it is. Her paper comes up once, with her name on it.
fn the_song_is_kept_before_she_says_so(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut p = evening(k, 5, &[("wKept", &[1, 2, 0, 0, 0, 0]), ("wMet", &[3])]);
    to_the_song(&mut p);
    p.hold(0, 300);
    let words = |p: &Player| p.c.peek(0x9c00, 64).unwrap();
    let read = |v: &[u8]| -> String { v.iter().map(|t| t.wrapping_sub(96) as char).collect() };
    // From nothing to her first letter the sheet only ever rises.
    p.until(600, "the stage to be clear", |p| p.byte("wPaperY") == 144);
    p.hold(pad::START, 1);
    let mut y = 144;
    while words(&p)[33] == 128 || y == 144 {
        p.hold(0, 1);
        let now = p.byte("wPaperY");
        assert!(now <= y, "the paper dropped from {y} to {now}");
        if now < 144 {
            assert_eq!(read(&words(&p)[1..4]), "Nan", "a sheet without a name");
        }
        y = now;
    }
    let end = "Your song is in";
    for _ in 0..4000 {
        if read(&words(&p)[33..48]) == end {
            break;
        }
        p.hold(pad::A, 2);
        p.hold(0, 2);
    }
    assert_eq!(read(&words(&p)[33..48]), end);
    let (save, size) = (p.c.save(), k.sym.at("wKeepEnd") - k.sym.at("wKeep"));
    drop(p);
    let c = newest(&save, size).unwrap();
    assert_eq!((c[k.field("wUnderway")], c[k.field("wWalks")]), (0, 1));
    assert_eq!(c[k.field("wSongs")..][..5], [1, 2, 0, 0, 0]);
    // Company, and home in a hurry: new cards are in the album too.
    assert_ne!(c[k.field("wAlbum") + 2] & 4, 0);
    Pass
}

/// Nothing shuts behind the walker, on either road.
fn every_place_can_be_walked_back_to(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    for (lane, road) in [(0u8, [0, 1, 2, 3, 4, 5]), (0x80, [0, 1, 3, 2, 4, 5])] {
        let more: [(&str, &[u8]); 4] = [
            ("wFlags", &[0, 0, lane]),
            ("wMet", &[3]),
            ("wKept", &[1, 2, 3, 1, 2, 0]),
            ("wCards", &[0x11, 0x22, 0]),
        ];
        let mut p = evening(k, 5, &more);
        for i in (0..5).rev() {
            p.walk_to(14, true);
            p.hold(0, 60); // standing at the edge is not leaving
            assert_eq!(p.byte("wScene"), road[i + 1]);
            p.hold(pad::LEFT, 40);
            p.until(600, "the light", |p| p.byte("wFade") == 0);
            assert_eq!(p.byte("wScene"), road[i], "back from {}", road[i + 1]);
            assert!(p.word("wX") > 900 && p.byte("wFace") == 0x20);
            assert_eq!((p.byte("wFrozen"), p.byte("wTrainOn")), (0, 0));
        }
        // The ferry is where the path begins.
        p.walk_to(14, true);
        p.hold(pad::LEFT, 90);
        assert_eq!(p.byte("wScene"), 0);
        for place in &road[1..] {
            p.go_on(true);
            assert_eq!(p.byte("wScene"), *place, "on again");
        }
        assert_eq!(p.bytes("wKept", 5), [1, 2, 3, 1, 2]);
        assert_eq!(p.bytes("wCards", 2), [0x11, 0x22]);
        picture_held(&p, "there and back");
        assert_eq!(p.word("wLate"), 0);
    }
    Pass
}

/// Left alone, the turtle sits down, dozes off, and the evening changes round
/// it. Any button wakes it and does nothing else.
fn left_alone_it_dozes_off(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut p = evening(k, 0, &[("wWalks", &[5]), ("wMet", &[3])]);
    p.walk_to(360, false);
    p.hold(0, 15 * 60);
    assert_eq!(p.byte("wPose"), 0, "still up after a quarter of a minute");
    p.hold(0, 10 * 60);
    assert_eq!((p.byte("wPose"), p.byte("wSleep")), (3, 2), "sat down");
    p.hold(0, 20 * 60);
    assert_eq!((p.byte("wSleep"), p.byte("wDusk")), (1, 0), "asleep");
    p.hold(0, 25 * 60);
    assert_eq!(p.byte("wDusk"), 1, "the air darkens");
    assert_eq!(p.byte("wWickTool"), 5, "Wick is on the shell");
    // Ten minutes of it. Something new is always on its way.
    let mut quiet = 0;
    let mut worst = 0;
    for _ in 0..600 * 60 {
        p.hold(0, 1);
        let fx = p.bytes("wFx", 120);
        quiet = if fx.iter().step_by(12).any(|t| *t != 0) {
            0
        } else {
            quiet + 1
        };
        worst = worst.max(quiet);
    }
    assert!(worst < 12 * 60, "{worst} frames with nothing in them");
    picture_held(&p, "asleep");
    assert_eq!(p.word("wLate"), 0);
    let x = p.word("wX");
    p.tap(pad::A);
    assert_eq!((p.byte("wSleep"), p.byte("wDusk")), (0, 0), "awake");
    assert_eq!((p.word("wX"), p.byte("wFrozen")), (x, 0));
    p.hold(pad::RIGHT, 30);
    assert!(p.word("wX") > x);
    Pass
}

/// Everybody, on many evenings, asked again and again. Nobody raises a sheet
/// with a name and no words, and once all is said there is no button to press.
fn nobody_is_lost_for_words(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let people = [
        (0, 140, "Pell"),
        (2, 648, "Tamsin"),
        (3, 628, "Bram"),
        (4, 601, "Quill"),
        (5, 512, "Nan"),
    ];
    // Any choice for the card or the question, then as many presses as it takes.
    let ask = |rom: &[u8], place: u8, x: u16, walks: u8, deeds: bool| {
        let all = [0xff; 5];
        let none = [0; 5];
        // What was done before, without anything done tonight.
        let past: &[u8] = if walks > 0 && deeds { &all } else { &none };
        let album = [if deeds { 0xff } else { 0 }; 3];
        let (w, at) = ([walks], [place]);
        let tales = [walks.min(6); 4];
        let more = k.save_with(&[
            ("wUnderway", &[1]),
            ("wAtPlace", &at),
            ("wWalks", &w),
            ("wMet", &[3]),
            ("wAlbum", &album),
            ("wEverFlags", past),
            ("wLastFlags", past),
            ("wTales", if deeds { &tales } else { &[0; 4] }),
        ]);
        let c = Console::start(&core_path("gambatte").unwrap(), rom, Some(&more)).unwrap();
        let mut p = Player::new(c, &k.sym);
        p.begin(false);
        p.walk_to(x, true);
        p.diary = Some(Diary::new(vec![], Night::default()));
        let mut said = 0;
        for _ in 0..9 {
            p.hold(pad::A, 3);
            p.hold(0, 3);
            said += p.byte("wFrozen") as u32;
            p.talk(Choice::Keep);
            p.hold(0, 30);
        }
        let d = p.diary.take().unwrap();
        let blank = d.wrong.iter().filter(|w| w.contains("no words")).count();
        // Somebody is near, and not marked as having said it all.
        let near = p.byte("wPrompt");
        let shown = near > 0 && p.byte("wSpent") >> (near - 1) & 1 == 0;
        (said, blank, shown, d.heard.len())
    };
    let mut asked = 0;
    for (place, x, name) in people {
        for walks in [0, 1, 2, 4, 5, 8, 14, 20] {
            for deeds in [false, true] {
                let (said, blank, prompt, lines) = ask(&k.plain.rom, place, x, walks, deeds);
                let who = format!("{name} on walk {}, deeds {deeds}", walks + 1);
                assert!(said > 0 && lines > 0, "{who} says nothing at all");
                assert_eq!(blank, 0, "{who}: a name with no words");
                assert!(!prompt, "{who}: a button with nothing behind it");
                asked += 1;
            }
        }
    }
    println!("    {asked} people asked nine times each");
    // Known bad: Tamsin raises the sheet first, as they used to.
    let mut rom = k.plain.rom.clone();
    let at = k.sym.in_image("MoleTalk");
    // Two questions and one mark, then the sheet.
    let sheet = at + 10;
    assert_eq!(rom[sheet], 2, "the sheet comes second");
    let hum = rom[at..sheet].to_vec();
    let end = (sheet + 2..).find(|i| rom[*i] == 0).unwrap() + 1;
    let who = rom[sheet..end].to_vec();
    rom[at..at + who.len()].copy_from_slice(&who);
    rom[at + who.len()..end].copy_from_slice(&hum);
    assert!(ask(&rom, 2, 648, 3, true).1 > 0, "the fault was not seen");
    Pass
}

/// Words in a row of the full page that postcards are on.
fn page_row(p: &Player, row: usize) -> String {
    let map = p.c.peek(0x9800 + 32 * row, 20).unwrap();
    let letter = |t: &u8| match t {
        128..220 => (t - 96) as char,
        _ => ' ',
    };
    map.iter().map(letter).collect::<String>().trim().into()
}

/// A second card from one place names both tunes and can play each.
fn the_swap_says_what_is_what(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let kept = |answer: u16| {
        let save: [(&str, &[u8]); 2] = [("wKept", &[2, 0, 0, 0, 0, 0]), ("wCards", &[2, 0, 0])];
        let mut p = evening(k, 0, &save);
        p.walk_to(440, false);
        let named = |p: &Player| (12..18).any(|r| page_row(p, r) == "A Take The bell");
        for _ in 0..400 {
            if named(&p) {
                break;
            }
            p.hold(pad::A, 3);
            p.hold(0, 9);
        }
        assert!(named(&p), "the new tune has no name");
        assert!((12..18).any(|r| page_row(&p, r) == "B Keep Flat stones"));
        let hear = |p: &mut Player, b| {
            p.hold(b, 3);
            p.hold(0, 20);
            p.bytes("wHomeTune", 12)
        };
        let old = hear(&mut p, pad::LEFT);
        let new = hear(&mut p, pad::RIGHT);
        assert_ne!(old, new, "both buttons play one tune");
        assert_eq!(hear(&mut p, pad::LEFT), old);
        picture_held(&p, "swapping");
        p.hold(answer, 3);
        p.hold(0, 60);
        p.byte("wKept")
    };
    assert_eq!((kept(pad::B), kept(pad::A)), (2, 1));
    Pass
}

/// The end of the jetty is not the end of the walk. Sitting there is.
fn the_jetty_waits(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut p = evening(k, 5, &[]);
    p.walk_to(680, true);
    p.hold(pad::RIGHT | pad::B, 600);
    assert_eq!((p.byte("wFrozen"), p.byte("wScene")), (0, 5), "it ended");
    assert!(p.word("wX") <= JETTY + 8, "off the end");
    p.hold(pad::LEFT, 60);
    assert!(p.word("wX") < JETTY - 20, "no way back");
    p.sit(JETTY, Choice::Keep);
    assert_eq!(p.byte("wWalks"), 1);
    picture_held(&p, "the jetty");
    Pass
}

/// Words at a seat do not wait for somebody who has gone.
fn unread_words_turn_by_themselves(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    for (place, x) in SEATS_OF.iter().enumerate() {
        let Some(x) = x else { continue };
        let mut p = evening(k, place as u8, &[("wWalks", &[1]), ("wMet", &[3])]);
        p.walk_to(*x, false);
        p.hold(pad::DOWN, 4);
        p.until(1200, "words at the seat", |p| p.byte("wFrozen") == 1);
        p.until(4 * 3600, "the words to go", |p| p.byte("wFrozen") == 0);
        p.until(3600, "sleep", |p| p.byte("wSleep") == 1);
        picture_held(&p, "nobody there");
    }
    // Known bad: words somebody asked for do wait.
    let mut p = evening(k, 0, &[]);
    p.walk_to(140, false);
    p.tap(pad::A);
    p.hold(0, 3000);
    assert_eq!(p.byte("wFrozen"), 1);
    Pass
}

fn bells_are_even(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut gaps = vec![];
    for wait in 0..4 {
        let mut p = evening(k, 2, &[]);
        p.walk_to(724, false);
        p.hold(0, 7 * wait);
        for _ in 0..400 {
            if p.in_native("SignalBells") {
                break;
            }
            p.hold(pad::A, 3);
            p.hold(0, 5);
        }
        p.until(200, "the first bell", |p| p.byte("wGame") == 2);
        let mut between = [0u64; 2];
        for (gap, left) in between.iter_mut().zip([1, 0]) {
            let from = p.c.frame;
            p.until(200, "a bell", |p| p.byte("wGame") == left);
            *gap = p.c.frame - from;
        }
        assert!(between[0].abs_diff(between[1]) <= 1, "{between:?}");
        gaps.push(between[0]);
    }
    println!("    {gaps:?} frames between bells");
    assert!(gaps.iter().all(|g| (50..100).contains(g)));
    Pass
}

/// A swan, a slow card and somebody home again, each on its own evening and no
/// sooner, and everything said about them is true.
fn later_evenings_bring_more(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let visit = |place: u8, x: u16, walks: usize, swans: u32| {
        let mut past = vec![Night::default(); walks];
        for (i, n) in past.iter_mut().enumerate() {
            (n.wick, n.told[0]) = (3, ((i as u32) < swans) as u32);
        }
        if walks > 19 {
            past[19].cards = 1 << 26; // the snail has been met at home
        }
        let tonight = Night {
            wick: 3,
            ..Night::default()
        };
        let f = fields(&past, &tonight, Some(place));
        let f: Vec<(&str, &[u8])> = f.iter().map(|(n, v)| (*n, &v[..])).collect();
        let mut p = k.player("gambatte", Some(&k.save_with(&f))).unwrap();
        p.diary = Some(Diary::new(past, tonight));
        p.begin(false);
        p.hold(0, 400);
        p.walk_to(x, false);
        for _ in 0..4 {
            p.hold(pad::A, 3);
            p.hold(0, 3);
            p.talk(Choice::Keep);
            p.hold(0, 20);
        }
        let d = p.diary.take().unwrap();
        assert!(d.wrong.is_empty(), "walk {}: {:?}", walks + 1, d.wrong);
        (p.byte("wAlbumMore"), d.heard)
    };
    let more = |place, x, walks, swans| visit(place, x, walks, swans).0;
    assert_eq!((more(0, 372, 4, 3), more(0, 372, 4, 2)), (1, 0), "swan");
    assert_eq!((more(0, 372, 3, 3)), 0, "swan too soon");
    assert_eq!((more(3, 487, 9, 0), more(3, 487, 8, 0)), (2, 0), "post");
    assert_eq!((more(5, 330, 19, 0), more(5, 330, 18, 0)), (4, 0), "snail");
    for (place, x, walks, swans, words) in [
        (
            0,
            372,
            4,
            3,
            "A swan. It looks at you as though you were late.",
        ),
        (0, 372, 5, 3, "It has decided you are furniture."),
        (
            0,
            372,
            6,
            3,
            "It is raining. The swan has noticed, and blames you.",
        ),
        (
            0,
            372,
            9,
            3,
            "White on white. It thinks you cannot see it. You nod.",
        ),
        (
            0,
            540,
            14,
            0,
            "Off the boat. The other side is nice and also damp.",
        ),
        (
            1,
            690,
            15,
            0,
            "I brought you some weather. It fell off at the bridge.",
        ),
        (
            2,
            510,
            16,
            0,
            "The train offered. I said I was in no hurry. It left.",
        ),
        (
            3,
            370,
            17,
            0,
            "That apple is still here. So is my trail. Good.",
        ),
        (4, 430, 18, 0, "Up is slower. So I have brought more time."),
        (
            5,
            330,
            19,
            0,
            "Home. I only went to see if I would come back.",
        ),
        (
            5,
            330,
            20,
            0,
            "I live under the step. Third leaf. Do knock.",
        ),
        (0, 372, 19, 0, "Twenty. You may be a regular."),
    ] {
        let heard = visit(place, x, walks, swans).1;
        assert!(heard.contains_key(words), "no {words:?} in {heard:?}");
    }
    Pass
}

/// Small things that are easy to get wrong: a swing that runs down, a button
/// pressed at nobody, and somebody asked the same thing for ever.
fn small_answers(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut p = evening(k, 3, &[("wWalks", &[1]), ("wMet", &[3])]);
    p.walk_to(752, false);
    while !p.in_native("SwingRide") {
        p.hold(pad::A, 3);
        p.hold(0, 5);
    }
    let (mut last, mut far, mut after) = (0i32, 0, 0);
    let mut off = false;
    while p.in_native("SwingRide") {
        let near = (p.byte("wSwingPhase").wrapping_add(6) & 127) < 4;
        off |= p.byte("wSwingLevel") == 4;
        let b = if off {
            pad::B
        } else if near {
            pad::A
        } else {
            0
        };
        p.hold(b, 1);
        let now = p.byte("wSwingOff") as i8 as i32;
        assert!(
            (now - last).abs() <= 3,
            "the swing jumped from {last} to {now}"
        );
        far = far.max(now.abs());
        after += off as u32;
        last = now;
    }
    assert!(
        far >= 14 && last == 0,
        "it reached {far} and stopped at {last}"
    );
    assert!((60..260).contains(&after), "{after} frames to hang still");
    p.talk(Choice::LetGo);
    drop(p);
    // A at nobody: a hum over the shell, and Wick a moment later. No words.
    let mut p = evening(k, 0, &[("wWalks", &[1]), ("wMet", &[3])]);
    p.walk_to(360, false);
    p.hold(0, 500);
    p.hold(pad::A, 2);
    assert!(p.bytes("wFx", 120).iter().step_by(12).any(|t| *t != 0));
    assert_eq!(p.byte("wFrozen"), 0);
    let mut glow = 0;
    for _ in 0..50 {
        p.hold(0, 1);
        glow = glow.max(p.byte("wWickGlow"));
    }
    assert!(glow > 30, "Wick did not answer");
    // Mash A beside Pell for a minute: each thing is said once.
    p.diary = Some(Diary::new(vec![Night::default()], Night::default()));
    p.walk_to(140, false);
    for _ in 0..450 {
        p.hold(pad::A, 3);
        p.hold(0, 5);
    }
    let heard = &p.diary.as_ref().unwrap().heard;
    assert!(heard.len() >= 5, "only {heard:?}");
    assert!(heard.values().all(|n| *n == 1), "said again: {heard:?}");
    Pass
}

/// A press that closes the words may stay down and count. A direction closes words
/// too, and leaves what asks for patience.
fn hands_may_stay_down(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let to = |p: &mut Player, game: &str, b: u16| {
        p.hold(pad::A, 3);
        for _ in 0..20 {
            // Read, then press and stay on the button.
            for i in 0..150 {
                if p.in_native(game) {
                    return;
                }
                p.hold(if i < 90 { 0 } else { b }, 1);
            }
        }
        panic!("{game} never began");
    };
    // The stone wall: words away with A, and A kept down from there.
    let mut p = evening(k, 4, &[("wWalks", &[1]), ("wMet", &[3])]);
    p.walk_to(920, false);
    to(&mut p, "HushMill", pad::A);
    let mut frames = 0;
    while p.in_native("HushMill") && frames < 400 {
        p.hold(pad::A, 1);
        frames += 1;
    }
    assert_ne!(p.byte("wSailStill"), 0, "the mill goes on");
    assert!((200..300).contains(&frames), "{frames} frames");
    p.talk(Choice::Keep);
    drop(p);
    // And a direction goes on with the walk at once, before and while hushing.
    for wait in [0, 100] {
        let mut p = evening(k, 4, &[("wWalks", &[1]), ("wMet", &[3])]);
        p.walk_to(920, false);
        to(&mut p, "HushMill", pad::DOWN);
        p.hold(0, 5);
        p.hold(pad::A, wait);
        p.hold(pad::LEFT, 20);
        assert_eq!(p.byte("wFrozen"), 0, "pinned after {wait}");
        assert_eq!(p.byte("wSailStill"), 0);
        assert!(p.word("wX") < 920);
    }
    // The bucket: the same, and the glint is the moment.
    let mut far = vec![];
    for lean in [4, 30, 50, 90] {
        let mut p = evening(k, 0, &[("wWalks", &[1]), ("wMet", &[3])]);
        p.walk_to(304, false);
        to(&mut p, "SkipStones", pad::A);
        // Kept down: sixteen frames until it counts.
        p.hold(pad::A, 16 + lean);
        while p.in_native("SkipStones") {
            p.hold(0, 1);
        }
        far.push(p.byte("wSkips"));
    }
    println!("    skips after leaning 4, 30, 50 and 90 frames: {far:?}");
    assert!(
        far[2] > far[1] && far[1] > far[0] && far[2] > far[3],
        "{far:?}"
    );
    Pass
}

/// The choir asks for more each week, a kite once up is up for good, and the last
/// card of all is not passed over.
fn later_evenings_know(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut long = vec![];
    for walks in [0u8, 2, 7, 14] {
        let mut p = evening(k, 1, &[("wWalks", &[walks]), ("wMet", &[3])]);
        p.walk_to(430, false);
        while !p.in_native("FrogChoir") {
            p.hold(pad::A, 3);
            p.hold(0, 5);
        }
        p.diary = Some(Diary::new(vec![], Night::default()));
        let mut most = 0;
        for _ in 0..4000 {
            if !p.in_native("FrogChoir") {
                break;
            }
            if p.byte("wGamePhase") == 1 {
                if p.byte("wGameAt") == 0 {
                    most = most.max(p.byte("wGameRound"));
                }
                let note = p.bytes("wGame", 8)[p.byte("wGameAt") as usize] as usize;
                p.hold([pad::LEFT, pad::UP, pad::RIGHT][note], 3);
                p.hold(0, 12);
            } else {
                p.hold(0, 1);
            }
        }
        long.push(most);
    }
    assert_eq!(long, [4, 5, 6, 7], "notes in the last round");
    // Let up long ago, and passed by tonight.
    let all_but_one = [0xff, 0xff, 0xff - 2];
    let last = |album: &[u8]| {
        let past = [
            ("wWalks", &[7u8][..]),
            ("wMet", &[3]),
            ("wDeeds", &[2]),
            ("wAlbum", album),
            ("wAlbumMore", &[7]),
        ];
        let mut p = evening(k, 5, &past);
        p.diary = Some(Diary::new(vec![], Night::default()));
        p.sit(200, Choice::Keep);
        p.finish(Choice::Keep);
        assert_eq!(p.byte("wDeeds") & 2, 2, "the kite came down");
        let told = p.diary.as_ref().unwrap().heard.keys();
        told.filter(|l| l.contains("Every card there is")).count()
    };
    assert_eq!(last(&all_but_one), 1, "the last card, and not a word");
    assert_eq!(last(&[0xff, 0, 0]), 0, "praise for a third of them");
    Pass
}

/// The sign among the reeds turns two places round, and both ways lead home.
fn either_way_leads_home(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let way = |choice| {
        let mut p = evening(k, 1, &[]);
        p.walk_to(960, false);
        p.tap(pad::A);
        p.hold(0, 200);
        p.tap(pad::A); // the words are out, now the question
        p.hold(0, 60);
        p.tap(choice);
        p.talk(Choice::Keep);
        let mut seen = vec![];
        while p.byte("wScene") != 5 {
            p.go_on(true);
            seen.push(p.byte("wScene"));
        }
        picture_held(&p, "both ways");
        seen
    };
    assert_eq!(way(pad::A), [2, 3, 4, 5]);
    assert_eq!(way(pad::B), [3, 2, 4, 5]);
    Pass
}

/// A seat lifts the walker, and something small happens before long. Six
/// things come round before any of them comes back.
fn sitting_still_is_worth_it(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    for (place, x, high) in [
        (0, 648, 8),
        (1, 256, 5),
        (2, 256, 8),
        (4, 804, 2),
        (5, 200, 8),
    ] {
        let mut p = evening(k, place, &[("wWalks", &[1]), ("wMet", &[3])]);
        p.walk_to(x - 16, false);
        p.hold(pad::DOWN, 4);
        p.hold(0, 400);
        while p.byte("wFrozen") == 1 {
            p.talk(Choice::LetGo);
        }
        p.hold(pad::DOWN, 4);
        p.hold(0, 60);
        assert_eq!(p.byte("wLift"), high, "the seat in place {place}");
        assert!(p.word("wX").abs_diff(x) < 9);
        let (mut bag, mut seen) = (p.byte("wIdleBag"), 0);
        for _ in 0..9000 {
            p.hold(0, 1);
            let now = p.byte("wIdleBag");
            if now != bag {
                seen += 1;
                bag = now;
            }
            if bag == 0x3f {
                break;
            }
        }
        assert_eq!(bag, 0x3f, "only {seen} things in place {place}");
        p.hold(pad::RIGHT, 20);
        assert_eq!(p.byte("wLift"), 0);
        picture_held(&p, "sitting");
    }
    Pass
}

/// The lifted steps go into the last song, and only they do.
fn steps_join_the_song(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let sung = |lifts: [u8; 12]| {
        let mut p = evening(k, 5, &[("wLifts", &lifts), ("wKept", &[1, 2, 0, 1, 1, 0])]);
        to_the_song(&mut p);
        let mut heard = vec![];
        let mut last = p.byte("wHomeSang");
        while p.in_native("Finale") {
            p.hold(0, 1);
            if p.byte("wHomeSang") != last {
                last = p.byte("wHomeSang");
                if last != 0 {
                    heard.push(p.byte("wHomeStep"));
                }
            }
        }
        p.talk(Choice::LetGo);
        let songs = p.bytes("wSongLifts", 12);
        (heard, songs)
    };
    let mut lifts = [0; 12];
    (lifts[0], lifts[3], lifts[11]) = (0x81, 0x10, 0x80);
    let (heard, kept) = sung(lifts);
    assert_eq!(heard, [0, 7, 28, 95, 96, 103, 124, 191]);
    assert_eq!(kept, lifts, "the song book has them too");
    // Known bad: plain steps must leave the song alone.
    assert!(sung([0; 12]).0.is_empty());
    Pass
}

/// A walk in progress is not thrown away without asking.
fn a_new_walk_asks_first(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let ask = |choice| {
        let save = k.save_with(&[
            ("wUnderway", &[1]),
            ("wAtPlace", &[3]),
            ("wKept", &[1, 2, 3, 0, 0, 0]),
        ]);
        let mut p = k.player("gambatte", Some(&save)).unwrap();
        p.until(900, "the title", |p| {
            p.byte("wScene") == 6 && p.byte("wFade") == 0
        });
        p.hold(0, 30);
        p.tap(pad::START);
        p.hold(0, 40);
        p.tap(pad::DOWN);
        p.tap(pad::A);
        p.until(200, "the question", |p| p.byte("wFrozen") == 1);
        // The words, then the answer.
        p.hold(0, 200);
        p.tap(pad::A);
        p.hold(0, 60);
        p.tap(choice);
        p.hold(0, 60);
        p.bytes("wKept", 3)
    };
    assert_eq!(ask(pad::B), [1, 2, 3]);
    assert_eq!(ask(pad::A), [0, 0, 0]);
    Pass
}

/// In the telescope, Quill names a wrong figure and points to the right one.
fn quill_answers(k: &Kit) -> Outcome {
    if core_path("gambatte").is_none() {
        return Skipped("no gambatte core".into());
    }
    let mut p = evening(k, 4, &[]);
    p.walk_to(548, false);
    p.tap(pad::A);
    p.until(900, "the sky", |p| {
        p.in_native("StarSearch") && p.byte("wFlat") == 1 && p.byte("wFade") == 0
    });
    p.until(600, "the first words to leave", |p| {
        p.byte("wPaperY") == 144
    });
    p.tap(pad::A);
    p.hold(0, 60);
    assert!(p.byte("wPaperY") < 144, "no answer to a wrong guess");
    p.until(600, "the words to leave", |p| p.byte("wPaperY") == 144);
    p.until(900, "a hint nobody asked for", |p| p.byte("wPaperY") < 144);
    p.talk(Choice::Keep);
    assert_eq!(p.bytes("wCards", 2)[1] & 0x10, 0x10, "and it can be found");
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
    drop(p);
    // Two ears: not the same in both, and neither louder over a few bars.
    for place in 0..6 {
        let mut p = evening(k, place, &[]);
        p.hold(0, 120);
        p.c.take_audio();
        p.hold(0, 1800);
        let a = p.c.take_audio();
        let of = |f: fn(f64, f64) -> f64| {
            let v: Vec<i16> = a
                .as_chunks::<2>()
                .0
                .iter()
                .flat_map(|s| [f(s[0] as f64, s[1] as f64) as i16; 2])
                .collect();
            listen(rate, &v).loud
        };
        let (left, right) = (of(|l, _| l), of(|_, r| r));
        let side = of(|l, r| (l - r) / 2.0) / of(|l, r| (l + r) / 2.0);
        let lean = 20.0 * (left / right).log10();
        println!("    place {place}: leans {lean:+.1} dB, side to middle {side:.2}");
        assert!(lean.abs() < 1.5, "place {place} leans {lean:.1} dB");
        assert!(side > 0.1, "place {place} is the same in both ears");
    }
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
    let (mut left, mut last) = (p.byte("wToneWait"), p.byte("wSung"));
    for _ in 0..frames {
        p.hold(buttons, 1);
        // A note has just started when its time left goes up. An answer may cut
        // a long note short, and then only its pitch tells.
        let (now, note) = (p.byte("wToneWait"), p.c.work()[sung - 0xc000]);
        if (now > left || note != last) && p.word("wTonePtr") as usize == list + 4 {
            out.push(note);
        }
        (left, last) = (now, note);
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
    let low = steps(&mut p, pad::RIGHT, 160);
    p.walk_to(190, false);
    p.hold(0, 60);
    assert_eq!(p.bytes("wLifts", 12), [0; 12]);
    let high = steps(&mut p, pad::RIGHT | pad::UP, 160);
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
        steps(&mut p, pad::RIGHT, 160).len()
    };
    let (answered, alone) = (again(Some(&save)), again(None));
    assert!(answered >= alone + 3, "{answered} notes against {alone}");
    Pass
}

type Test = (&'static str, fn(&Kit) -> Outcome);
const TESTS: [Test; 39] = [
    ("hands_may_stay_down", hands_may_stay_down),
    ("later_evenings_know", later_evenings_know),
    ("old_lines_rest", old_lines_rest),
    ("old_saves_are_carried_over", old_saves_are_carried_over),
    (
        "things_stay_as_they_were_left",
        things_stay_as_they_were_left,
    ),
    ("either_way_leads_home", either_way_leads_home),
    ("sitting_still_is_worth_it", sitting_still_is_worth_it),
    ("steps_join_the_song", steps_join_the_song),
    ("a_new_walk_asks_first", a_new_walk_asks_first),
    ("quill_answers", quill_answers),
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
    ("no_line_is_late", no_line_is_late),
    ("hurrying_is_never_late", hurrying_is_never_late),
    ("nothing_untrue_is_said", nothing_untrue_is_said),
    ("false_lines_are_caught", false_lines_are_caught),
    (
        "the_song_is_kept_before_she_says_so",
        the_song_is_kept_before_she_says_so,
    ),
    (
        "every_place_can_be_walked_back_to",
        every_place_can_be_walked_back_to,
    ),
    ("left_alone_it_dozes_off", left_alone_it_dozes_off),
    ("small_answers", small_answers),
    (
        "later_layouts_are_carried_over",
        later_layouts_are_carried_over,
    ),
    ("nobody_is_lost_for_words", nobody_is_lost_for_words),
    ("the_swap_says_what_is_what", the_swap_says_what_is_what),
    ("the_jetty_waits", the_jetty_waits),
    (
        "unread_words_turn_by_themselves",
        unread_words_turn_by_themselves,
    ),
    ("bells_are_even", bells_are_even),
    ("later_evenings_bring_more", later_evenings_bring_more),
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
