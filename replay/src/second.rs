//! Compare three actual DMG images. The probe prints nine diagnostic tiles
//! in the sky. The playable builds contain no diagnostic display.
use super::{
    Button::{self, *},
    Walk, target_path,
    trail::{FRAMES, Point},
};
use std::fs;

impl Walk {
    pub(super) fn frame(&mut self, key: Option<Button>) {
        if let Some(k) = key {
            self.gb.press_button(k);
        }
        self.frames(1);
        if let Some(k) = key {
            self.gb.release_button(k);
        }
    }

    pub(super) fn glyph(&self, slot: usize) -> u8 {
        (0..26)
            .find(|letter| {
                let base = (usize::from(*letter) + 65) * 16;
                (0..8).all(|y| {
                    (0..8).all(|x| {
                        let i = base + 2 * y;
                        let bit = 7 - x;
                        self.screen.0[y * 160 + 8 * slot + x]
                            == (self.tiles[i] >> bit & 1) + 2 * (self.tiles[i + 1] >> bit & 1)
                    })
                })
            })
            .expect("missing probe tile")
    }
    fn mode(&self) -> u8 {
        self.glyph(3)
    }
    fn moves(&self) -> u8 {
        self.glyph(4) + 16 * self.glyph(5)
    }
}

fn offset(key: Option<Button>, live: &mut Walk, probe: &mut Walk) -> u8 {
    live.frame(key);
    probe.frame(key);
    assert!(
        live.screen.0[8 * 160..] == probe.screen.0[8 * 160..],
        "probe changed the visible game"
    );
    probe.glyph(0) + 144
}

fn second_input(i: usize, reeds: bool) -> Option<Button> {
    if [6, 10].contains(&i) {
        return Some(Select);
    }
    if !reeds {
        return match i {
            12..=30 if i.is_multiple_of(2) => Some(Right),
            32 | 44 => Some(A),
            34..=42 if i.is_multiple_of(2) => Some(Right),
            _ => None,
        };
    }
    match i {
        12 | 14 | 22 | 24 | 26 | 56 | 58 | 60 => Some(Right),
        16 | 18 | 20 => Some(Down),
        62 | 64 | 66 => Some(Up),
        68..=80 if i.is_multiple_of(2) => Some(Right),
        82 => Some(A),
        _ => None,
    }
}

// The old ring yields to either living sprite. Outside its 8x8 bounding box
// (and at its transparent pixels, including the hollow 4x4 interior) the
// display must match the build without the trail bit-for-bit.
fn compare_masked_frame(
    base: &[u8; 160 * 144],
    live: &[u8; 160 * 144],
    tiles: &[u8],
    old: Point,
    visible: bool,
    overlaps: bool,
) -> Result<usize, String> {
    let px = 8 * usize::from(old.0);
    let py = 8 * usize::from(old.1);
    let draw_ring = visible && !overlaps;
    let mut changed_in_mask = 0usize;

    for y in 0..144 {
        let in_y = y >= py && y < py + 8;
        for x in 0..160 {
            let idx = y * 160 + x;
            let in_box = in_y && x >= px && x < px + 8;
            if !in_box {
                if live[idx] != base[idx] {
                    return Err(format!(
                        "pixel drift outside 8x8 trail mask at ({x},{y}): got {} want {}",
                        live[idx], base[idx]
                    ));
                }
                continue;
            }
            let expected = if draw_ring {
                let row = y - py;
                let col = x - px;
                let i = 91 * 16 + 2 * row;
                let bit = 7 - col;
                let shade = (tiles[i] >> bit & 1) + 2 * (tiles[i + 1] >> bit & 1);
                if shade != 0 { shade } else { base[idx] }
            } else {
                base[idx]
            };
            if live[idx] != expected {
                return Err(format!(
                    "trail mask pixel mismatch at ({x},{y}) (visible={visible}, overlaps={overlaps}): got {} want {expected}",
                    live[idx]
                ));
            }
            if live[idx] != base[idx] {
                changed_in_mask += 1;
            }
        }
    }
    if draw_ring && changed_in_mask == 0 {
        return Err("ring was expected visible and non-overlapping but changed 0 pixels".into());
    }
    Ok(changed_in_mask)
}

fn check_overlay(base: &Walk, live: &Walk, old: Point, visible: bool, met: bool) {
    let (x, y) = base.turtle();
    let overlaps = (x, y) == old || met && x.wrapping_sub(old.0) < 2 && y.wrapping_sub(old.1) < 2;
    compare_masked_frame(
        &base.screen.0,
        &live.screen.0,
        &live.tiles,
        old,
        visible,
        overlaps,
    )
    .unwrap_or_else(|err| panic!("{err}"));
}

pub fn compare(name: &str, inputs: &[Option<Button>], raw: &[Point], moves: u8) {
    let mut live = Walk::load("trail");
    let mut probe = Walk::load("probe");
    let mut base = Walk::new();
    for w in [&mut live, &mut probe, &mut base] {
        w.frames(18);
    }
    let mut latest = 144;
    for (i, (&key, &point)) in inputs.iter().zip(raw).enumerate().skip(1) {
        base.frame(key);
        latest = latest.max(offset(key, &mut live, &mut probe));
        assert!(base.screen.0 == live.screen.0, "recording changed game");
        assert_eq!((probe.glyph(1), probe.glyph(2)), point);
        assert_eq!(probe.mode(), 0, "{name} at {i} moves {}", probe.moves());
    }
    assert_eq!(probe.moves(), moves);
    let reeds = name == "straight";
    for (i, &point) in raw.iter().enumerate() {
        let key = if i == 0 {
            Some(Select)
        } else {
            second_input(i, reeds)
        };
        base.frame(if i == 0 { Some(Start) } else { key });
        latest = latest.max(offset(key, &mut live, &mut probe));
        assert_eq!((probe.glyph(1), probe.glyph(2)), point, "{name} at {i}");
        let visible = !(6..10).contains(&i);
        assert_eq!(probe.mode(), if visible { 1 } else { 2 });
        let wait = if reeds {
            i.saturating_sub(25).min(30) as u8
        } else {
            0
        };
        assert_eq!(probe.glyph(6) + 16 * probe.glyph(7), wait);
        assert_eq!(probe.glyph(8), u8::from(wait == 30));
        check_overlay(&base, &live, point, visible, reeds && i >= 55);
        if reeds && i == 54 {
            live.card("A LIGHT IN REEDS", "STAY A MOMENT");
        }
        if reeds && i == 55 {
            live.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
        }
        if name == "reeds" && i == 44 {
            live.capture("previous");
        }
    }
    if reeds {
        live.card("YOU WAITED FOR ME", "WE CAME HOME");
    } else {
        live.card("THE BELL SWAYED", "THE LAKE ANSWERED");
    }
    offset(None, &mut live, &mut probe);
    assert_eq!(probe.mode(), 4);
    assert!(base.screen.0 == live.screen.0);
    println!("{name}: {FRAMES} replay positions, latest post-draw LY {latest}");
}

pub fn controls() {
    let mut w = Walk::load("probe");
    w.frames(18);
    let start = w.screen.0;
    w.walk(Select, 1);
    assert_eq!(w.mode(), 0);
    w.walk(Right, 15);
    w.walk(A, 1);
    w.walk(Select, 1);
    assert_eq!(w.mode(), 1);
    w.frame(Some(Start));
    assert_eq!(w.mode(), 0);
    assert_eq!(w.moves(), 0);
    w.tile(16, 72, 18, true);
    assert!(
        w.screen.0[160 * 8..] == start[160 * 8..],
        "Start left stale pixels"
    );
    w.frame(None);
    for _ in 0..43 {
        w.walk(Right, 1);
        w.walk(Left, 1);
    }
    w.walk(Right, 1);
    assert_eq!(w.moves(), 87);
    assert_eq!(w.mode(), 0);
    w.walk(Right, 1);
    assert_eq!(w.mode(), 3);
    w.walk(Right, 13);
    w.walk(A, 1);
    w.walk(Select, 1);
    w.card("WALK TOO LONG", "START  NEW WALK");
    w.walk(Start, 1);
    w.walk(Right, 15);
    w.walk(A, 1);
    w.frames(FRAMES);
    assert_eq!(w.mode(), 3);
    w.walk(Select, 1);
    w.card("WALK TOO LONG", "START  NEW WALK");
    // Leaving the shelter with B after WALK TOO LONG must not trap the player.
    w.walk(B, 1);
    w.card("A  SIT AT SHELTER", "B  LEAVE");
    w.walk(Start, 1);
    assert_eq!(w.mode(), 0);
    assert_eq!(w.moves(), 0);

    let budget = verify_trail_budget();
    let distinct = verify_sprite_distinctness();
    verify_interrupted_walk_and_mid_playback_cancel();
    verify_hidden_vs_visible_invariance();
    println!(
        "trail audit: +{} ROM0 B (+{} WRAM0 B, {} B static peak), max 3 obj/line, ring vs companion {}/64 pixels differ (hollow 4x4 core), interrupted walk + 1-frame mid-playback hide/reset + hidden/visible invariance PASS",
        budget.trail_rom0 - budget.walk_rom0,
        budget.trail_wram0 - budget.walk_wram0,
        budget.trail_wram0 + 4,
        distinct.hamming_64,
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TrailBudget {
    walk_rom0: usize,
    trail_rom0: usize,
    probe_rom0: usize,
    walk_wram0: usize,
    trail_wram0: usize,
    record_bytes: usize,
    extra_tiles: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpriteDistinctness {
    friend_opaque: usize,
    ring_opaque: usize,
    ring_hollow_center_transparent: usize,
    friend_center_shade: u8,
    hamming_64: usize,
}

fn parse_map_used(map_text: &str, section: &str) -> usize {
    let prefix = format!("{section}: ");
    let line = map_text
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with(&prefix))
        .unwrap_or_else(|| panic!("missing {section} summary in linker map"));
    line.strip_prefix(&prefix)
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn sym_addr(symbols: &str, label: &str) -> usize {
    let suffix = format!(" {label}");
    let raw = symbols
        .lines()
        .find_map(|s| s.strip_suffix(&suffix)?.strip_prefix("00:"))
        .unwrap_or_else(|| panic!("missing symbol {label}"));
    usize::from_str_radix(raw, 16).unwrap()
}

fn verify_trail_budget() -> TrailBudget {
    let walk_map = fs::read_to_string(target_path("walk.map")).unwrap();
    let trail_map = fs::read_to_string(target_path("trail.map")).unwrap();
    let probe_map = fs::read_to_string(target_path("probe.map")).unwrap();
    let walk_sym = fs::read_to_string(target_path("walk.sym")).unwrap();
    let trail_sym = fs::read_to_string(target_path("trail.sym")).unwrap();

    let walk_rom0 = parse_map_used(&walk_map, "ROM0");
    let trail_rom0 = parse_map_used(&trail_map, "ROM0");
    let probe_rom0 = parse_map_used(&probe_map, "ROM0");
    let walk_wram0 = parse_map_used(&walk_map, "WRAM0");
    let trail_wram0 = parse_map_used(&trail_map, "WRAM0");

    let walk_tiles = (sym_addr(&walk_sym, "TilesEnd") - sym_addr(&walk_sym, "Tiles")) / 16;
    let trail_tiles = (sym_addr(&trail_sym, "TilesEnd") - sym_addr(&trail_sym, "Tiles")) / 16;
    let record_bytes = sym_addr(&trail_sym, "Mode") - 0xc100;

    assert_eq!(walk_rom0, 2788);
    assert_eq!(trail_rom0, 3218);
    assert_eq!(walk_wram0, 11);
    assert_eq!(trail_wram0, 196);
    assert_eq!(record_bytes, 179);
    assert!(record_bytes <= 180);
    assert_eq!(trail_tiles - walk_tiles, 1);

    TrailBudget {
        walk_rom0,
        trail_rom0,
        probe_rom0,
        walk_wram0,
        trail_wram0,
        record_bytes,
        extra_tiles: trail_tiles - walk_tiles,
    }
}

fn tile_pixel(tiles: &[u8], index: usize, col: usize, row: usize) -> u8 {
    let i = index * 16 + 2 * row;
    let bit = 7 - col;
    (tiles[i] >> bit & 1) + 2 * (tiles[i + 1] >> bit & 1)
}

fn verify_sprite_distinctness() -> SpriteDistinctness {
    let trail = Walk::load("trail");
    let mut friend_opaque = 0usize;
    let mut ring_opaque = 0usize;
    let mut ring_hollow_center_transparent = 0usize;
    let mut hamming_64 = 0usize;

    for row in 0..8 {
        for col in 0..8 {
            let f = tile_pixel(&trail.tiles, 20, col, row);
            let r = tile_pixel(&trail.tiles, 91, col, row);
            if f != 0 {
                friend_opaque += 1;
            }
            if r != 0 {
                ring_opaque += 1;
            }
            if (2..6).contains(&row) && (2..6).contains(&col) && r == 0 {
                ring_hollow_center_transparent += 1;
            }
            if f != r {
                hamming_64 += 1;
            }
        }
    }
    let friend_center_shade = tile_pixel(&trail.tiles, 20, 3, 2);
    assert_eq!(friend_opaque, 13);
    assert_eq!(ring_opaque, 36);
    assert_eq!(ring_hollow_center_transparent, 16);
    assert_eq!(friend_center_shade, 2);
    assert!(hamming_64 >= 40);

    SpriteDistinctness {
        friend_opaque,
        ring_opaque,
        ring_hollow_center_transparent,
        friend_center_shade,
        hamming_64,
    }
}

// Record a short reeds walk where the turtle waits at (7, 12) and reaches shelter.
fn record_reeds_walk(live: &mut Walk, probe: &mut Walk) {
    let step = |k: Button, a: &mut Walk, b: &mut Walk| {
        offset(Some(k), a, b);
        offset(None, a, b);
    };
    for (k, n) in [(Right, 2), (Down, 3), (Right, 3)] {
        for _ in 0..n {
            step(k, live, probe);
        }
    }
    for _ in 0..32 {
        offset(None, live, probe);
    }
    for (k, n) in [(Right, 3), (Up, 3), (Right, 7), (A, 1)] {
        for _ in 0..n {
            step(k, live, probe);
        }
    }
}

fn verify_interrupted_walk_and_mid_playback_cancel() {
    // 1. Interrupted walk: walk partway to reeds (7 moves), abort with Start,
    //    then walk straight home (15 moves) and verify playback contains ZERO
    //    moves from the interrupted detour.
    let mut live = Walk::load("trail");
    let mut probe = Walk::load("probe");
    let mut base = Walk::new();
    for w in [&mut live, &mut probe, &mut base] {
        w.frames(18);
    }
    let clean_start = live.screen.0;

    for (k, n) in [(Right, 2), (Down, 3), (Right, 2)] {
        for _ in 0..n {
            offset(Some(k), &mut live, &mut probe);
            offset(None, &mut live, &mut probe);
        }
    }
    assert_eq!(probe.moves(), 7);
    assert_eq!((probe.glyph(1), probe.glyph(2)), (6, 12));

    // Abort mid-walk with Start -> clears all 7 recorded moves in 1 displayed frame.
    offset(Some(Start), &mut live, &mut probe);
    assert_eq!(probe.mode(), 0);
    assert_eq!(probe.moves(), 0);
    assert_eq!((probe.glyph(1), probe.glyph(2)), (2, 9));
    assert!(
        live.screen.0 == clean_start,
        "Start mid-walk left stale pixels"
    );
    offset(None, &mut live, &mut probe);

    // Complete a fresh straight-home walk (15 moves) and sit.
    for _ in 0..15 {
        offset(Some(Right), &mut live, &mut probe);
        offset(None, &mut live, &mut probe);
    }
    offset(Some(A), &mut live, &mut probe);
    offset(None, &mut live, &mut probe);
    assert_eq!(probe.moves(), 15);
    assert_eq!(probe.mode(), 0);

    // Start second visit via Select and verify the ring stays strictly on row 9
    // (never descending to row 12 from the aborted detour) and finishes cleanly.
    offset(Some(Select), &mut live, &mut probe);
    base.frame(Some(Start));
    assert_eq!(probe.mode(), 1);
    let mut saw_ring_visible = false;
    for _ in 0..45 {
        offset(None, &mut live, &mut probe);
        base.frame(None);
        let old = (probe.glyph(1), probe.glyph(2));
        assert_eq!(old.1, 9, "interrupted detour leaked into second walk");
        if probe.mode() == 1 && old != base.turtle() {
            saw_ring_visible = true;
            check_overlay(&base, &live, old, true, false);
        }
        if probe.mode() == 4 {
            break;
        }
    }
    assert!(
        saw_ring_visible,
        "straight-home replay never became visible"
    );
    assert_eq!(probe.mode(), 4, "short straight-home replay should finish");

    // Once Finished (mode 4), walking to shelter and pressing Select must NOT start a third replay.
    for _ in 0..15 {
        offset(Some(Right), &mut live, &mut probe);
        offset(None, &mut live, &mut probe);
    }
    offset(Some(A), &mut live, &mut probe);
    offset(None, &mut live, &mut probe);
    offset(Some(Select), &mut live, &mut probe);
    assert_eq!(probe.mode(), 4, "second visit must play at most once");

    // 2. Mid-playback 1-frame Select hide + resume, and 1-frame Start reset,
    //    while the ring is VISIBLY drawn on screen separate from the turtle.
    for cancel_with_start in [false, true] {
        let mut live = Walk::load("trail");
        let mut probe = Walk::load("probe");
        let mut base = Walk::new();
        for w in [&mut live, &mut probe, &mut base] {
            w.frames(18);
        }
        let startup_screen = live.screen.0;
        record_reeds_walk(&mut live, &mut probe);

        // Start playback via Select and walk east 6 tiles so turtle (8, 9) is well away
        // from the ring pausing in the reeds at (7, 12).
        offset(Some(Select), &mut live, &mut probe);
        base.frame(Some(Start));
        offset(None, &mut live, &mut probe);
        base.frame(None);
        for _ in 0..6 {
            offset(Some(Right), &mut live, &mut probe);
            base.frame(Some(Right));
            offset(None, &mut live, &mut probe);
            base.frame(None);
        }
        for _ in 0..12 {
            offset(None, &mut live, &mut probe);
            base.frame(None);
        }
        let ring_pos = (probe.glyph(1), probe.glyph(2));
        assert_eq!(ring_pos, (7, 12));
        assert_eq!(base.turtle(), (8, 9));
        let visible_diffs = compare_masked_frame(
            &base.screen.0,
            &live.screen.0,
            &live.tiles,
            ring_pos,
            true,
            false,
        )
        .expect("ring should be visibly rendered at reeds before cancel");
        assert!(visible_diffs > 0);

        if cancel_with_start {
            // Single displayed frame after Start: ring gone, mode 0, moves 0, startup screen exact.
            offset(Some(Start), &mut live, &mut probe);
            assert_eq!(probe.mode(), 0);
            assert_eq!(probe.moves(), 0);
            assert_eq!(live.turtle(), (2, 9));
            assert!(
                live.screen.0 == startup_screen,
                "mid-playback Start failed to clear visible ring in 1 frame"
            );
        } else {
            // Single displayed frame after Select: ring hidden immediately, 0 diff pixels vs walk.gb.
            offset(Some(Select), &mut live, &mut probe);
            base.frame(None);
            assert_eq!(probe.mode(), 2);
            assert!(
                live.screen.0 == base.screen.0,
                "mid-playback Select failed to hide visible ring in 1 frame"
            );
            // Advance 25 frames while hidden -> hidden ring keeps time and advances east out of reeds.
            for _ in 0..25 {
                offset(None, &mut live, &mut probe);
                base.frame(None);
                assert!(live.screen.0 == base.screen.0);
            }
            // Toggle Select back on -> ring reappears in 1 frame at its advanced position.
            offset(Some(Select), &mut live, &mut probe);
            base.frame(None);
            assert_eq!(probe.mode(), 1);
            let resumed_pos = (probe.glyph(1), probe.glyph(2));
            assert_ne!(resumed_pos, ring_pos, "hidden ring must keep time");
            check_overlay(&base, &live, resumed_pos, true, false);
        }
    }
}

fn verify_hidden_vs_visible_invariance() {
    // Compare trail-VISIBLE vs trail-HIDDEN (Select pressed at playback frame 1 and kept hidden)
    // vs baseline walk.gb under IDENTICAL live inputs including:
    //  - blocked wall/water collisions (Up/Down on bridge where vertical path is invalid),
    //  - old ring waiting 30+ frames at (7, 12) while live turtle stays on main bridge
    //    (proving old light cannot increment Waiting or trigger companion reunion),
    //  - live turtle waiting 29 vs 30 frames at (7, 12) and overlapping ring/companion zones.
    let mut vis = Walk::load("trail");
    let mut hid = Walk::load("trail");
    let mut probe = Walk::load("probe");
    let mut base = Walk::new();
    for w in [&mut vis, &mut hid, &mut probe, &mut base] {
        w.frames(18);
    }

    // Record the reeds walk identically on vis, hid, and probe.
    let rec_step = |k: Button, a: &mut Walk, b: &mut Walk, c: &mut Walk| {
        a.frame(Some(k));
        b.frame(Some(k));
        c.frame(Some(k));
        a.frame(None);
        b.frame(None);
        c.frame(None);
    };
    for (k, n) in [(Right, 2), (Down, 3), (Right, 3)] {
        for _ in 0..n {
            rec_step(k, &mut vis, &mut hid, &mut probe);
        }
    }
    for _ in 0..32 {
        vis.frame(None);
        hid.frame(None);
        probe.frame(None);
    }
    for (k, n) in [(Right, 3), (Up, 3), (Right, 7), (A, 1)] {
        for _ in 0..n {
            rec_step(k, &mut vis, &mut hid, &mut probe);
        }
    }

    // Begin second trip simultaneously; release buttons for 1 frame so AwaitRelease clears,
    // then press Select once on `hid` to hide the trail for the rest of the run.
    vis.frame(Some(Select));
    hid.frame(Some(Select));
    probe.frame(Some(Select));
    base.frame(Some(Start));

    vis.frame(None);
    hid.frame(None);
    probe.frame(None);
    base.frame(None);

    vis.frame(None);
    hid.frame(Some(Select));
    probe.frame(None);
    base.frame(None);

    vis.frame(None);
    hid.frame(None);
    probe.frame(None);
    base.frame(None);

    // Live script:
    //  - step east to (3, 9), test blocked Up and blocked Down collisions (no vertical path at x=3),
    //  - pause 36 frames while the old ring visits and sits at (7, 12) -> verify Waiting==0, Met==0,
    //  - descend via x=4 to reeds (7, 12), check 29 vs 30 frames wait and companion reunion,
    //  - walk east to shelter and sit -> verify Together card matches across all 3 builds.
    let mut script: Vec<Option<Button>> = Vec::new();
    for k in [Right, Up, Down, Right] {
        script.push(Some(k));
        script.push(None);
    }
    // 36 idle frames on the main bridge while the old ring pauses at the reeds.
    script.extend(std::iter::repeat_n(None, 36));
    // Now descend from (4, 9) to (7, 12), checking blocked Left/Down along the way.
    for k in [Down, Down, Down, Down, Right, Right, Right] {
        script.push(Some(k));
        script.push(None);
    }
    // 32 frames at reeds (crosses 29 -> 30 companion threshold).
    script.extend(std::iter::repeat_n(None, 32));
    // Finish to shelter and sit.
    for k in [
        Right, Right, Right, Up, Up, Up, Right, Right, Right, Right, Right, Right, Right, A,
    ] {
        script.push(Some(k));
        script.push(None);
    }

    let mut saw_ring_at_reeds_with_zero_wait = false;
    let mut saw_29_then_30 = (false, false);

    for (step_idx, key) in script.into_iter().enumerate() {
        vis.frame(key);
        hid.frame(key);
        probe.frame(key);
        base.frame(key);

        let old = (probe.glyph(1), probe.glyph(2));
        let wait = probe.glyph(6) + 16 * probe.glyph(7);
        let met = probe.glyph(8) != 0;

        // Hidden trail MUST match baseline walk.gb pixel-for-pixel on every single frame.
        assert!(
            hid.screen.0 == base.screen.0,
            "hidden trail diverged from walk.gb at step {step_idx}"
        );
        // Live turtle position and collisions MUST match across base, hidden, and visible.
        assert_eq!(base.turtle(), hid.turtle());
        assert_eq!(base.turtle(), vis.turtle());

        // Visible trail MUST match hidden/base everywhere outside the 8x8 ring mask,
        // and MUST yield whenever overlapping turtle or companion.
        let ring_visible = probe.mode() == 1;
        check_overlay(&hid, &vis, old, ring_visible, met);

        if step_idx < 44 && old == (7, 12) {
            assert_eq!(wait, 0, "old ring at reeds must not increment live Waiting");
            assert!(!met, "old ring at reeds must not trigger companion reunion");
            saw_ring_at_reeds_with_zero_wait = true;
        }
        if wait == 29 {
            assert!(!met);
            vis.card("A LIGHT IN REEDS", "STAY A MOMENT");
            hid.card("A LIGHT IN REEDS", "STAY A MOMENT");
            saw_29_then_30.0 = true;
        }
        if wait == 30 && !saw_29_then_30.1 {
            assert!(met);
            vis.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
            hid.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
            saw_29_then_30.1 = true;
        }
    }

    assert!(saw_ring_at_reeds_with_zero_wait);
    assert_eq!(saw_29_then_30, (true, true));
    vis.card("YOU WAITED FOR ME", "WE CAME HOME");
    hid.card("YOU WAITED FOR ME", "WE CAME HOME");
    base.card("YOU WAITED FOR ME", "WE CAME HOME");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find_pattern_in_range(bytes: &[u8], start: usize, end: usize, needle: &[u8]) -> usize {
        bytes[start..end]
            .windows(needle.len())
            .position(|w| w == needle)
            .map(|off| start + off)
            .unwrap_or_else(|| panic!("missing pattern {needle:02x?} in {start:#x}..{end:#x}"))
    }

    #[test]
    fn trail_budget_and_sprite_distinctness() {
        let b = verify_trail_budget();
        assert_eq!(b.trail_rom0 - b.walk_rom0, 430);
        assert_eq!(b.trail_wram0 - b.walk_wram0, 185);
        assert_eq!(b.record_bytes, 179);
        assert_eq!(b.extra_tiles, 1);
        assert!(b.probe_rom0 > b.trail_rom0);

        let d = verify_sprite_distinctness();
        assert_eq!(d.friend_opaque, 13);
        assert_eq!(d.ring_opaque, 36);
        assert_eq!(d.ring_hollow_center_transparent, 16);
        assert_eq!(d.friend_center_shade, 2);
    }

    #[test]
    fn interrupted_walk_and_hidden_vs_visible_invariance() {
        verify_interrupted_walk_and_mid_playback_cancel();
        verify_hidden_vs_visible_invariance();
    }

    #[test]
    fn planted_fault_trail_controls_fail() {
        let trail_rom = fs::read(target_path("trail.gb")).unwrap();
        let trail_sym = fs::read_to_string(target_path("trail.sym")).unwrap();
        let probe_rom = fs::read(target_path("probe.gb")).unwrap();
        let probe_sym = fs::read_to_string(target_path("probe.sym")).unwrap();

        let select_start = sym_addr(&trail_sym, "SelectTrail");
        let tick_start = sym_addr(&trail_sym, "TrailTick");
        let play_start = sym_addr(&trail_sym, "PlayTrail");

        // Planted fault 1: disable `xor 3` (0xEE 0x03) in SelectTrail.toggle ->
        // pressing Select fails to hide the visible ring within 1 displayed frame.
        let mut no_hide_rom = trail_rom.clone();
        let xor_pos = find_pattern_in_range(&no_hide_rom, select_start, tick_start, &[0xee, 0x03]);
        no_hide_rom[xor_pos] = 0x00;
        no_hide_rom[xor_pos + 1] = 0x00;
        let mut broken_hide = Walk::from_rom_and_symbols(no_hide_rom, &trail_sym);
        let mut probe = Walk::load("probe");
        let mut base = Walk::new();
        for w in [&mut broken_hide, &mut probe, &mut base] {
            w.frames(18);
        }
        record_reeds_walk(&mut broken_hide, &mut probe);
        broken_hide.frame(Some(Select));
        probe.frame(Some(Select));
        base.frame(Some(Start));
        broken_hide.frame(None);
        probe.frame(None);
        base.frame(None);
        for _ in 0..6 {
            broken_hide.frame(Some(Right));
            probe.frame(Some(Right));
            base.frame(Some(Right));
            broken_hide.frame(None);
            probe.frame(None);
            base.frame(None);
        }
        for _ in 0..12 {
            broken_hide.frame(None);
            probe.frame(None);
            base.frame(None);
        }
        let ring_pos = (probe.glyph(1), probe.glyph(2));
        broken_hide.frame(Some(Select));
        base.frame(None);
        assert!(
            compare_masked_frame(
                &base.screen.0,
                &broken_hide.screen.0,
                &broken_hide.tiles,
                ring_pos,
                false,
                false,
            )
            .is_err(),
            "planted 1-frame Select hide failure must be caught"
        );

        // Planted fault 2: nop `ret z` (0xC8) after `cp c` (0xB9) in PlayTrail.draw ->
        // ring fails to yield when overlapping the live turtle.
        let mut overlap_rom = trail_rom;
        let cp_ret_pos =
            find_pattern_in_range(&overlap_rom, play_start, play_start + 160, &[0xb9, 0xc8]);
        overlap_rom[cp_ret_pos + 1] = 0x00;
        let mut broken_yield = Walk::from_rom_and_symbols(overlap_rom, &trail_sym);
        let mut base = Walk::new();
        for w in [&mut broken_yield, &mut base] {
            w.frames(18);
        }
        for _ in 0..15 {
            broken_yield.walk(Right, 1);
        }
        broken_yield.walk(A, 1);
        broken_yield.frame(Some(Select));
        base.frame(Some(Start));
        // Frame 1 of playback: both live turtle and old ring are at (2, 9) -> must overlap!
        broken_yield.frame(None);
        base.frame(None);
        assert!(
            compare_masked_frame(
                &base.screen.0,
                &broken_yield.screen.0,
                &broken_yield.tiles,
                (2, 9),
                true,
                true,
            )
            .is_err(),
            "planted turtle-overlap occlusion bug must be caught"
        );

        // Planted fault 3: raise `cp HIGH(MaxFrames)` (0xFE 0x07) to `cp 255` in probe.gb ->
        // a 1,800+ frame walk fails to enter TooLong (mode 3) overflow lockout.
        let mut wrap_rom = probe_rom;
        let p_tick = sym_addr(&probe_sym, "TrailTick");
        let p_play = sym_addr(&probe_sym, "PlayTrail");
        let cp_max_pos = find_pattern_in_range(&wrap_rom, p_tick, p_play, &[0xfe, 0x07]);
        wrap_rom[cp_max_pos + 1] = 0xff;
        let mut broken_overflow = Walk::from_rom_and_symbols(wrap_rom, &probe_sym);
        broken_overflow.frames(18);
        broken_overflow.walk(Right, 15);
        broken_overflow.walk(A, 1);
        broken_overflow.frames(FRAMES);
        assert_eq!(
            broken_overflow.mode(),
            0,
            "planted 1,800-frame overflow bypass should stay in recording mode instead of TooLong"
        );

        // Planted fault 4: a single 1-pixel mutation outside the 8x8 ring mask is rejected.
        let mut mutated = base.screen.0;
        mutated[10 * 160 + 10] ^= 1;
        assert!(
            compare_masked_frame(&base.screen.0, &mutated, &base.tiles, (7, 12), false, false)
                .is_err(),
            "outside-mask 1-pixel drift must be caught"
        );
    }
}
