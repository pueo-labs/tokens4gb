//! Replay, VBlank scanline, cancellation, and equal-budget comparison for
//! the optional living four-shade shelter postcard build (#7).
use super::{
    Button::{self, *},
    Walk, target_path,
};
use std::fs;

const BG_CELLS: usize = 20 * 14;
const ANIMATED_CELLS: usize = 13;
const CEL_COUNT: usize = 8;
const CEL_FRAMES: usize = 8;
const REPLY_WINDOW_FRAMES: usize = 48;
const WINDOW_START: usize = 112 * 160;

// The 14 background tile coordinates (col, row) allowed to change while seated:
// 6 roof/shore rain cells, 4 swaying reed cells, 3 water shimmer cells, and
// 1 shelter reply-window wall pane at (18, 8).
const LIVING_CELLS: [(usize, usize); ANIMATED_CELLS + 1] = [
    (16, 6),
    (17, 6),
    (18, 6),
    (16, 7),
    (17, 7),
    (18, 7),
    (16, 13),
    (18, 13),
    (19, 12),
    (19, 13),
    (17, 11),
    (17, 12),
    (17, 13),
    (18, 8),
];

#[derive(Debug)]
struct BudgetReport {
    walk_rom0: usize,
    living_rom0: usize,
    walk_wram0: usize,
    living_wram0: usize,
    walk_tiles: usize,
    living_tiles: usize,
    cel_table_bytes: usize,
    asset_bytes: usize,
    code_bytes: usize,
    prepacked_8_shared_maps: usize,
    prepacked_4_shared_maps: usize,
    prepacked_8_unshared_packs: usize,
    prepacked_8_raw_bitmaps: usize,
    equal_budget_maps_for_assets: usize,
    equal_budget_maps_for_total: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProbeSample {
    ly: u8,
    active: u8,
    cel: u8,
    reply_state: u8,
    reply_timer: u8,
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

fn measure_budget() -> BudgetReport {
    let walk_map = fs::read_to_string(target_path("walk.map")).unwrap();
    let living_map = fs::read_to_string(target_path("living.map")).unwrap();
    let walk_sym = fs::read_to_string(target_path("walk.sym")).unwrap();
    let living_sym = fs::read_to_string(target_path("living.sym")).unwrap();

    let walk_rom0 = parse_map_used(&walk_map, "ROM0");
    let living_rom0 = parse_map_used(&living_map, "ROM0");
    let walk_wram0 = parse_map_used(&walk_map, "WRAM0");
    let living_wram0 = parse_map_used(&living_map, "WRAM0");

    let walk_tile_bytes = sym_addr(&walk_sym, "TilesEnd") - sym_addr(&walk_sym, "Tiles");
    let living_tile_bytes = sym_addr(&living_sym, "TilesEnd") - sym_addr(&living_sym, "Tiles");
    assert_eq!(walk_tile_bytes % 16, 0);
    assert_eq!(living_tile_bytes % 16, 0);
    let walk_tiles = walk_tile_bytes / 16;
    let living_tiles = living_tile_bytes / 16;
    let extra_tile_bytes = living_tile_bytes - walk_tile_bytes;

    let cel_table_bytes =
        sym_addr(&living_sym, "LivingDataEnd") - sym_addr(&living_sym, "LivingBaseTiles");
    let asset_bytes = extra_tile_bytes + cel_table_bytes;
    let rom0_delta = living_rom0 - walk_rom0;
    let code_bytes = rom0_delta - asset_bytes;

    // Equal-scene comparisons for 20x14 (280-cell) background frames:
    // 1. Prepacked full-screen BG tilemaps sharing the same 101-tile dictionary.
    let prepacked_8_shared_maps = CEL_COUNT * BG_CELLS + extra_tile_bytes;
    let prepacked_4_shared_maps = 4 * BG_CELLS + extra_tile_bytes;
    // 2. Unshared per-cel tile+map packs (~25 unique scene tiles + 280-byte map each).
    let prepacked_8_unshared_packs = CEL_COUNT * (25 * 16 + BG_CELLS);
    // 3. Raw 160x112 2bpp bitmaps (280 tiles * 16 B per cel).
    let prepacked_8_raw_bitmaps = CEL_COUNT * BG_CELLS * 16;

    BudgetReport {
        walk_rom0,
        living_rom0,
        walk_wram0,
        living_wram0,
        walk_tiles,
        living_tiles,
        cel_table_bytes,
        asset_bytes,
        code_bytes,
        prepacked_8_shared_maps,
        prepacked_4_shared_maps,
        prepacked_8_unshared_packs,
        prepacked_8_raw_bitmaps,
        equal_budget_maps_for_assets: asset_bytes / BG_CELLS,
        equal_budget_maps_for_total: rom0_delta / BG_CELLS,
    }
}

fn read_probe(probe: &Walk) -> ProbeSample {
    let ly = probe.glyph(0) + 144;
    let active = probe.glyph(1);
    let cel = probe.glyph(2);
    let reply_state = probe.glyph(3);
    let reply_timer = probe.glyph(4) + 16 * probe.glyph(5);
    ProbeSample {
        ly,
        active,
        cel,
        reply_state,
        reply_timer,
    }
}

fn check_window_identical(base: &[u8; 160 * 144], live: &[u8; 160 * 144]) -> Result<(), String> {
    if base[WINDOW_START..] != live[WINDOW_START..] {
        let diff = base[WINDOW_START..]
            .iter()
            .zip(&live[WINDOW_START..])
            .position(|(a, b)| a != b)
            .unwrap();
        let idx = WINDOW_START + diff;
        return Err(format!(
            "Window pixel mismatch at ({}, {})",
            idx % 160,
            idx / 160
        ));
    }
    Ok(())
}

fn check_only_living_cells_changed(
    base: &[u8; 160 * 144],
    live: &[u8; 160 * 144],
) -> Result<(), String> {
    check_window_identical(base, live)?;
    for y in 0..112 {
        let ty = y / 8;
        for x in 0..160 {
            let tx = x / 8;
            if LIVING_CELLS.contains(&(tx, ty)) {
                continue;
            }
            let idx = y * 160 + x;
            if base[idx] != live[idx] {
                return Err(format!(
                    "unexpected pixel change outside living cells at ({x}, {y}) tile ({tx}, {ty})"
                ));
            }
        }
    }
    Ok(())
}

fn cell_pixels_differ(a: &[u8; 160 * 144], b: &[u8; 160 * 144], cells: &[(usize, usize)]) -> bool {
    cells.iter().any(|&(tx, ty)| {
        (0..8).any(|dy| {
            let y = ty * 8 + dy;
            (0..8).any(|dx| {
                let x = tx * 8 + dx;
                a[y * 160 + x] != b[y * 160 + x]
            })
        })
    })
}

fn step_triplet(
    key: Option<Button>,
    base: &mut Walk,
    live: &mut Walk,
    probe: &mut Walk,
) -> ProbeSample {
    base.frame(key);
    live.frame(key);
    probe.frame(key);
    assert!(
        live.screen.0[8 * 160..] == probe.screen.0[8 * 160..],
        "living probe changed visible game pixels"
    );
    let sample = read_probe(probe);
    assert!(
        (144..=152).contains(&sample.ly),
        "post-draw LY {} left VBlank",
        sample.ly
    );
    sample
}

fn tap_triplet(
    key: Button,
    base: &mut Walk,
    live: &mut Walk,
    probe: &mut Walk,
    latest_ly: &mut u8,
) -> ProbeSample {
    let s1 = step_triplet(Some(key), base, live, probe);
    *latest_ly = (*latest_ly).max(s1.ly);
    let s2 = step_triplet(None, base, live, probe);
    *latest_ly = (*latest_ly).max(s2.ly);
    s2
}

#[cfg(test)]
fn verify_cels_on_seated(live: &mut Walk, base_seated: &[u8; 160 * 144]) -> Vec<[u8; 160 * 144]> {
    let mut cels = Vec::with_capacity(CEL_COUNT);
    for cel_idx in 0..CEL_COUNT {
        check_only_living_cells_changed(base_seated, &live.screen.0).unwrap();
        assert_ne!(
            live.screen.0, *base_seated,
            "cel {cel_idx} did not change any animated scene pixels"
        );
        cels.push(live.screen.0);
        if cel_idx + 1 < CEL_COUNT {
            live.frames(CEL_FRAMES);
        }
    }
    for i in 0..cels.len() {
        for j in (i + 1)..cels.len() {
            assert_ne!(cels[i], cels[j], "cels {i} and {j} are indistinguishable");
        }
    }
    cels
}

#[cfg(test)]
fn check_living_against_reference(
    mut live: Walk,
    expected_cels: &[[u8; 160 * 144]],
) -> Result<(), String> {
    live.frames(18);
    live.walk(Right, 15);
    live.frame(Some(A));
    for (idx, expected) in expected_cels.iter().enumerate() {
        if live.screen.0 != *expected {
            return Err(format!("cel {idx} rendered pixels differ from reference"));
        }
        if idx + 1 < expected_cels.len() {
            live.frames(CEL_FRAMES);
        }
    }
    Ok(())
}

fn verify_secondary_cards(latest_ly: &mut u8) {
    // 1. Bell route -> Echo postcard ("THE BELL SWAYED" / "THE LAKE ANSWERED").
    {
        let mut base = Walk::new();
        let mut live = Walk::load("living");
        let mut probe = Walk::load("living_probe");
        for w in [&mut base, &mut live, &mut probe] {
            w.frames(18);
        }
        for _ in 0..10 {
            tap_triplet(Right, &mut base, &mut live, &mut probe, latest_ly);
        }
        tap_triplet(A, &mut base, &mut live, &mut probe, latest_ly);
        for _ in 0..5 {
            tap_triplet(Right, &mut base, &mut live, &mut probe, latest_ly);
        }
        assert!(base.screen.0 == live.screen.0);
        let s = step_triplet(Some(A), &mut base, &mut live, &mut probe);
        *latest_ly = (*latest_ly).max(s.ly);
        assert_eq!(s.active, 1);
        for f in 0..(CEL_COUNT * CEL_FRAMES) {
            if f > 0 {
                let s = step_triplet(None, &mut base, &mut live, &mut probe);
                *latest_ly = (*latest_ly).max(s.ly);
                assert_eq!(s.active, 1);
            }
            live.card("THE BELL SWAYED", "THE LAKE ANSWERED");
            check_only_living_cells_changed(&base.screen.0, &live.screen.0).unwrap();
        }
        let cancel = step_triplet(Some(B), &mut base, &mut live, &mut probe);
        *latest_ly = (*latest_ly).max(cancel.ly);
        assert_eq!(cancel.active, 0);
        assert_eq!(cancel.reply_state, 0);
        assert_eq!(cancel.reply_timer, 0);
        assert!(base.screen.0 == live.screen.0);
    }

    // 2. Reeds companion route -> Together postcard ("YOU WAITED FOR ME" / "WE CAME HOME").
    {
        let mut base = Walk::new();
        let mut live = Walk::load("living");
        let mut probe = Walk::load("living_probe");
        for w in [&mut base, &mut live, &mut probe] {
            w.frames(18);
        }
        for (key, steps) in [(Right, 2), (Down, 3), (Right, 3)] {
            for _ in 0..steps {
                tap_triplet(key, &mut base, &mut live, &mut probe, latest_ly);
            }
        }
        for _ in 0..30 {
            let s = step_triplet(None, &mut base, &mut live, &mut probe);
            *latest_ly = (*latest_ly).max(s.ly);
        }
        for (key, steps) in [(Right, 3), (Up, 3), (Right, 7)] {
            for _ in 0..steps {
                tap_triplet(key, &mut base, &mut live, &mut probe, latest_ly);
            }
        }
        assert!(base.screen.0 == live.screen.0);
        let s = step_triplet(Some(A), &mut base, &mut live, &mut probe);
        *latest_ly = (*latest_ly).max(s.ly);
        assert_eq!(s.active, 1);
        for f in 0..(CEL_COUNT * CEL_FRAMES) {
            if f > 0 {
                let s = step_triplet(None, &mut base, &mut live, &mut probe);
                *latest_ly = (*latest_ly).max(s.ly);
                assert_eq!(s.active, 1);
            }
            live.card("YOU WAITED FOR ME", "WE CAME HOME");
            live.tile(130, 65, 20, true);
            live.tile(136, 72, 19, true);
            check_only_living_cells_changed(&base.screen.0, &live.screen.0).unwrap();
        }
        // Leave immediately on Left direction press while seated with companion.
        let cancel = step_triplet(Some(Left), &mut base, &mut live, &mut probe);
        *latest_ly = (*latest_ly).max(cancel.ly);
        assert_eq!(cancel.active, 0);
        assert_eq!(cancel.reply_state, 0);
        assert_eq!(cancel.reply_timer, 0);
        assert!(base.screen.0 == live.screen.0);
        live.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
    }
}

pub fn verify() {
    let budget = measure_budget();
    assert_eq!(budget.walk_rom0, 2788);
    assert_eq!(budget.walk_wram0, 11);
    assert_eq!(budget.living_wram0, 16);
    assert_eq!(budget.walk_tiles, 91);
    assert_eq!(budget.living_tiles, 101);
    assert_eq!(budget.cel_table_bytes, 117);
    assert_eq!(budget.asset_bytes, 277);
    assert_eq!(budget.prepacked_4_shared_maps, 1280);
    assert_eq!(budget.prepacked_8_shared_maps, 2400);
    assert_eq!(budget.prepacked_8_unshared_packs, 5440);
    assert_eq!(budget.equal_budget_maps_for_assets, 0);
    assert_eq!(budget.equal_budget_maps_for_total, 1);
    assert!(budget.prepacked_8_raw_bitmaps > 32768);

    let mut base = Walk::new();
    let mut live = Walk::load("living");
    let mut probe = Walk::load("living_probe");
    for w in [&mut base, &mut live, &mut probe] {
        w.frames(18);
    }
    assert!(base.screen.0 == live.screen.0);

    let mut latest_ly = 144u8;
    // Walking to the shelter must remain 100% pixel-identical to walk.gb.
    for _ in 0..15 {
        let s = tap_triplet(Right, &mut base, &mut live, &mut probe, &mut latest_ly);
        assert_eq!(s.active, 0);
        assert_eq!(s.reply_state, 0);
        assert_eq!(s.reply_timer, 0);
        assert!(base.screen.0 == live.screen.0, "walking changed game");
    }

    // Sit at shelter (Alone postcard) and step through 72 frames (9 cel intervals).
    let entry = step_triplet(Some(A), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(entry.ly);
    assert_eq!(entry.active, 1);
    assert_eq!(entry.cel, 0);
    assert_eq!(entry.reply_state, 1);
    assert_eq!(entry.reply_timer, REPLY_WINDOW_FRAMES as u8);

    let mut cel_frames = Vec::with_capacity(CEL_COUNT + 1);
    let mut pending_even_screen = None;
    let mut pending_odd_screen = None;
    let mut settled_screen = None;

    for frame in 0..((CEL_COUNT + 1) * CEL_FRAMES) {
        let sample = if frame == 0 {
            entry
        } else {
            let s = step_triplet(None, &mut base, &mut live, &mut probe);
            latest_ly = latest_ly.max(s.ly);
            s
        };
        let expected_cel = ((frame / CEL_FRAMES) % CEL_COUNT) as u8;
        let expected_reply_state = if frame < REPLY_WINDOW_FRAMES { 1 } else { 2 };
        let expected_reply_timer = (REPLY_WINDOW_FRAMES.saturating_sub(frame)) as u8;
        assert_eq!(sample.active, 1, "frame {frame}");
        assert_eq!(sample.cel, expected_cel, "frame {frame}");
        assert_eq!(sample.reply_state, expected_reply_state, "frame {frame}");
        assert_eq!(sample.reply_timer, expected_reply_timer, "frame {frame}");

        live.card("MOON ON WATER", "A LONG WAY HOME");
        live.tile(136, 72, 19, true);
        check_only_living_cells_changed(&base.screen.0, &live.screen.0).unwrap();

        if frame % CEL_FRAMES == 0 {
            cel_frames.push(live.screen.0);
        }
        if frame == 0 {
            pending_even_screen = Some(live.screen.0);
        } else if frame == CEL_FRAMES {
            pending_odd_screen = Some(live.screen.0);
        } else if frame == REPLY_WINDOW_FRAMES {
            settled_screen = Some(live.screen.0);
        }
    }

    // All 8 cels are pairwise distinct and distinct from static walk.gb.
    for i in 0..CEL_COUNT {
        assert_ne!(cel_frames[i], base.screen.0, "cel {i} matched static scene");
        for j in (i + 1)..CEL_COUNT {
            assert_ne!(cel_frames[i], cel_frames[j], "cels {i} and {j} identical");
        }
    }

    // Verify each animated feature genuinely changes pixels across the 8 cels.
    let rain_cells = &LIVING_CELLS[0..6];
    let reed_cells = &LIVING_CELLS[6..10];
    let shimmer_cells = &LIVING_CELLS[10..13];
    let pane_cell = &LIVING_CELLS[13..14];

    assert!(
        cel_frames[..CEL_COUNT]
            .iter()
            .any(|f| cell_pixels_differ(&base.screen.0, f, rain_cells)),
        "roof/shore raindrops never changed pixels"
    );
    assert!(
        cel_frames[..CEL_COUNT]
            .iter()
            .any(|f| cell_pixels_differ(&base.screen.0, f, reed_cells)),
        "swaying reeds never changed pixels"
    );
    assert!(
        cel_frames[..CEL_COUNT].iter().any(|f| cell_pixels_differ(
            &base.screen.0,
            f,
            shimmer_cells
        )),
        "water shimmer never changed pixels"
    );

    // Reply-window pane distinguishes pending-even (WallDim), pending-odd (Wall),
    // and settled (WallWarm).
    let pe = pending_even_screen.unwrap();
    let po = pending_odd_screen.unwrap();
    let st = settled_screen.unwrap();
    assert!(cell_pixels_differ(&base.screen.0, &pe, pane_cell));
    assert!(!cell_pixels_differ(&base.screen.0, &po, pane_cell));
    assert!(cell_pixels_differ(&base.screen.0, &st, pane_cell));
    assert!(cell_pixels_differ(&pe, &st, pane_cell));

    // Cel wrap at frame 64 matches cel 0 on all 13 animated scene cells.
    assert!(
        !cell_pixels_differ(&cel_frames[0], &cel_frames[CEL_COUNT], &LIVING_CELLS[..13]),
        "cel wrap at frame 64 drifted from cel 0"
    );

    // Cancel 1: B press after reply window settled -> immediate 1-frame departure.
    let cancel_settled = step_triplet(Some(B), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(cancel_settled.ly);
    assert_eq!(cancel_settled.active, 0);
    assert_eq!(cancel_settled.cel, 0);
    assert_eq!(cancel_settled.reply_state, 0);
    assert_eq!(cancel_settled.reply_timer, 0);
    assert!(base.screen.0 == live.screen.0);
    live.card("A  SIT AT SHELTER", "B  LEAVE");
    let _ = step_triplet(None, &mut base, &mut live, &mut probe);

    // Cancel 2: Re-sit starts fresh (zero leaked state); hold A and press B mid-pending.
    let resit = step_triplet(Some(A), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(resit.ly);
    assert_eq!(resit.active, 1);
    assert_eq!(resit.cel, 0);
    assert_eq!(resit.reply_state, 1);
    assert_eq!(resit.reply_timer, REPLY_WINDOW_FRAMES as u8);
    for _ in 0..18 {
        let s = step_triplet(None, &mut base, &mut live, &mut probe);
        latest_ly = latest_ly.max(s.ly);
    }
    assert_eq!(read_probe(&probe).reply_state, 1);
    assert_eq!(read_probe(&probe).reply_timer, 30);
    for w in [&mut base, &mut live, &mut probe] {
        w.gb.press_button(A);
    }
    let cancel_pending_b = step_triplet(Some(B), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(cancel_pending_b.ly);
    assert_eq!(cancel_pending_b.active, 0);
    assert_eq!(cancel_pending_b.cel, 0);
    assert_eq!(cancel_pending_b.reply_state, 0);
    assert_eq!(cancel_pending_b.reply_timer, 0);
    assert!(base.screen.0 == live.screen.0);
    live.card("A  SIT AT SHELTER", "B  LEAVE");
    for w in [&mut base, &mut live, &mut probe] {
        w.gb.release_button(A);
    }
    let _ = step_triplet(None, &mut base, &mut live, &mut probe);

    // Cancel 3: Re-sit and press Left direction mid-pending -> 1-frame departure + step west.
    let resit2 = step_triplet(Some(A), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(resit2.ly);
    assert_eq!(resit2.reply_timer, REPLY_WINDOW_FRAMES as u8);
    for _ in 0..10 {
        let s = step_triplet(None, &mut base, &mut live, &mut probe);
        latest_ly = latest_ly.max(s.ly);
    }
    let cancel_pending_left = step_triplet(Some(Left), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(cancel_pending_left.ly);
    assert_eq!(cancel_pending_left.active, 0);
    assert_eq!(cancel_pending_left.reply_state, 0);
    assert_eq!(cancel_pending_left.reply_timer, 0);
    assert!(base.screen.0 == live.screen.0);
    assert_eq!(live.turtle(), (16, 9));
    let _ = step_triplet(None, &mut base, &mut live, &mut probe);

    // Cancel 4: Start reset mid-pending while holding Right -> 1-frame clean reset.
    let _ = tap_triplet(Right, &mut base, &mut live, &mut probe, &mut latest_ly);
    let _ = step_triplet(Some(A), &mut base, &mut live, &mut probe);
    for _ in 0..12 {
        let s = step_triplet(None, &mut base, &mut live, &mut probe);
        latest_ly = latest_ly.max(s.ly);
    }
    for w in [&mut base, &mut live, &mut probe] {
        w.gb.press_button(Right);
    }
    let reset = step_triplet(Some(Start), &mut base, &mut live, &mut probe);
    latest_ly = latest_ly.max(reset.ly);
    assert_eq!(reset.active, 0);
    assert_eq!(reset.cel, 0);
    assert_eq!(reset.reply_state, 0);
    assert_eq!(reset.reply_timer, 0);
    assert!(base.screen.0 == live.screen.0);
    assert_eq!(live.turtle(), (2, 9));
    for _ in 0..4 {
        let s = step_triplet(None, &mut base, &mut live, &mut probe);
        latest_ly = latest_ly.max(s.ly);
        assert!(base.screen.0 == live.screen.0);
        assert_eq!(live.turtle(), (2, 9));
    }
    for w in [&mut base, &mut live, &mut probe] {
        w.gb.release_button(Right);
    }

    verify_secondary_cards(&mut latest_ly);

    println!(
        "living: +{} ROM0 B (+{} asset B vs {} B for 8 full maps, +{} code B), +{} WRAM0 B, 8 cels/14 cells, 1-frame cancel, latest post-draw LY {latest_ly}",
        budget.living_rom0 - budget.walk_rom0,
        budget.asset_bytes,
        budget.prepacked_8_shared_maps,
        budget.code_bytes,
        budget.living_wram0 - budget.walk_wram0,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_and_equal_size_comparison() {
        let b = measure_budget();
        assert_eq!(b.walk_rom0, 2788);
        assert_eq!(b.living_rom0 - b.walk_rom0, 496);
        assert_eq!(b.walk_wram0, 11);
        assert_eq!(b.living_wram0, 16);
        assert_eq!(b.living_tiles - b.walk_tiles, 10);
        assert_eq!(b.cel_table_bytes, 117);
        assert_eq!(b.asset_bytes, 277);
        assert_eq!(b.code_bytes, 219);
        assert_eq!(b.prepacked_4_shared_maps, 1280);
        assert_eq!(b.prepacked_8_shared_maps, 2400);
        assert_eq!(b.prepacked_8_unshared_packs, 5440);
        assert_eq!(b.prepacked_8_raw_bitmaps, 35840);
        assert_eq!(b.equal_budget_maps_for_assets, 0);
        assert_eq!(b.equal_budget_maps_for_total, 1);
    }

    #[test]
    fn living_replay_and_cancel() {
        verify();
    }

    #[test]
    fn planted_fault_cel_and_tile_mutations_fail() {
        // Capture clean reference cels first.
        let mut base = Walk::new();
        base.frames(18);
        base.walk(Right, 15);
        base.frame(Some(A));
        let mut clean = Walk::load("living");
        clean.frames(18);
        clean.walk(Right, 15);
        clean.frame(Some(A));
        let expected_cels = verify_cels_on_seated(&mut clean, &base.screen.0);
        assert!(check_living_against_reference(Walk::load("living"), &expected_cels).is_ok());

        let rom_bytes = fs::read(target_path("living.gb")).unwrap();
        let symbols = fs::read_to_string(target_path("living.sym")).unwrap();

        // Planted fault 1: mutate one cel entry in LivingCels (cel 0 cell 2 -> static Shore).
        let mut mutated_cel_rom = rom_bytes.clone();
        let cel0_rain_offset = sym_addr(&symbols, "LivingCels") + 2;
        mutated_cel_rom[cel0_rain_offset] = 27; // Shore instead of ShoreRainA
        let faulty_cel = Walk::from_rom_and_symbols(mutated_cel_rom, &symbols);
        let cel_err = check_living_against_reference(faulty_cel, &expected_cels).unwrap_err();
        assert!(cel_err.contains("cel 0"), "unexpected error: {cel_err}");

        // Planted fault 2: flip one pixel bit in the animated tile bank (ReedLeft, tile 91).
        let mut mutated_tile_rom = rom_bytes;
        let reed_left_offset = sym_addr(&symbols, "Tiles") + 91 * 16 + 2;
        mutated_tile_rom[reed_left_offset] ^= 0x01;
        let faulty_tile = Walk::from_rom_and_symbols(mutated_tile_rom, &symbols);
        let tile_err = check_living_against_reference(faulty_tile, &expected_cels).unwrap_err();
        assert!(tile_err.contains("cel 1"), "unexpected error: {tile_err}");

        // Planted fault 3: a single-pixel mutation inside the Window postcard is rejected.
        let mut altered_window = expected_cels[0];
        altered_window[120 * 160 + 8] ^= 1;
        assert!(check_window_identical(&base.screen.0, &altered_window).is_err());
    }
}
