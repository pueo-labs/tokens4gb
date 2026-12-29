//! Replay, VBlank timing, dither-vs-silhouette readability, and budget checks
//! for the optional Low Water DMG four-shade baked-camera clue prototype (#6).
use super::{
    Button::{self, *},
    Walk, target_path,
};
use std::fs;

const FONT_BASE: usize = 32;
const VIEWPORT_X: usize = 32;
const VIEWPORT_Y: usize = 16;
const VIEWPORT_W: usize = 96;
const VIEWPORT_H: usize = 64;
const VIEW_TILES: usize = 12 * 8;
const VIEW_COUNT: usize = 4;
const BG_FULL_TILES: usize = 20 * 14;
const WINDOW_START: usize = 112 * 160;

// Clue region inside View 1 (Railing): viewport cols 3..7, rows 4..6
// -> screen x in 56..88, y in 48..64 (32 x 16 = 512 pixels).
const CLUE_X0: usize = VIEWPORT_X + 3 * 8;
const CLUE_X1: usize = VIEWPORT_X + 7 * 8;
const CLUE_Y0: usize = VIEWPORT_Y + 4 * 8;
const CLUE_Y1: usize = VIEWPORT_Y + 6 * 8;

// Adjacent clean railing reference: viewport cols 7..10, rows 4..6
// -> screen x in 88..112, y in 48..64 (24 x 16 = 384 pixels).
const REF_X0: usize = VIEWPORT_X + 7 * 8;
const REF_X1: usize = VIEWPORT_X + 10 * 8;

#[derive(Debug)]
struct LockBudget {
    lock_rom0: usize,
    silhouette_rom0: usize,
    probe_rom0: usize,
    wram0: usize,
    scene_tiles: usize,
    font_tiles: usize,
    scene_tile_bytes: usize,
    tile_dict_bytes: usize,
    views_bytes: usize,
    scene_asset_bytes: usize,
    code_and_cards_bytes: usize,
    static_full_map_assets: usize,
    pan_strip_assets: usize,
    four_full_maps_shared: usize,
    four_unshared_packs: usize,
    four_raw_viewport_bitmaps: usize,
    four_raw_fullscreen_bitmaps: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProbeSample {
    ly: u8,
    mode: u8,
    view: u8,
    clue_found: u8,
    choice: u8,
    clue_count: u8,
}

#[derive(Debug, Clone, Copy)]
struct ContrastMetrics {
    histogram: [usize; 4],
    midtone_pixels: usize,
    clue_mean_milli: usize,
    ref_mean_milli: usize,
    contrast_delta_milli: usize,
    clue_dark_pixels: usize,
    ref_dark_pixels: usize,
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

fn measure_budget() -> LockBudget {
    let lock_map = fs::read_to_string(target_path("lock.map")).unwrap();
    let sil_map = fs::read_to_string(target_path("lock_silhouette.map")).unwrap();
    let probe_map = fs::read_to_string(target_path("lock_probe.map")).unwrap();
    let lock_sym = fs::read_to_string(target_path("lock.sym")).unwrap();

    let lock_rom0 = parse_map_used(&lock_map, "ROM0");
    let silhouette_rom0 = parse_map_used(&sil_map, "ROM0");
    let probe_rom0 = parse_map_used(&probe_map, "ROM0");
    let wram0 = parse_map_used(&lock_map, "WRAM0");

    let tiles_start = sym_addr(&lock_sym, "Tiles");
    let scene_end = sym_addr(&lock_sym, "SceneTilesEnd");
    let tiles_end = sym_addr(&lock_sym, "TilesEnd");
    let views_start = sym_addr(&lock_sym, "Views");
    let views_end = sym_addr(&lock_sym, "ViewsEnd");

    let scene_tile_bytes = scene_end - tiles_start;
    let tile_dict_bytes = tiles_end - tiles_start;
    let views_bytes = views_end - views_start;
    assert_eq!(scene_tile_bytes % 16, 0);
    assert_eq!(tile_dict_bytes % 16, 0);
    assert_eq!(views_bytes, VIEW_COUNT * VIEW_TILES);

    let scene_tiles = scene_tile_bytes / 16;
    let font_tiles = (tile_dict_bytes - scene_tile_bytes) / 16;
    let scene_asset_bytes = scene_tile_bytes + views_bytes;
    let code_and_cards_bytes = lock_rom0 - tile_dict_bytes - views_bytes;

    LockBudget {
        lock_rom0,
        silhouette_rom0,
        probe_rom0,
        wram0,
        scene_tiles,
        font_tiles,
        scene_tile_bytes,
        tile_dict_bytes,
        views_bytes,
        scene_asset_bytes,
        code_and_cards_bytes,
        static_full_map_assets: scene_tile_bytes + BG_FULL_TILES,
        pan_strip_assets: scene_tile_bytes + 32 * 14,
        four_full_maps_shared: scene_tile_bytes + VIEW_COUNT * BG_FULL_TILES,
        four_unshared_packs: VIEW_COUNT * (scene_tile_bytes + VIEW_TILES),
        four_raw_viewport_bitmaps: VIEW_COUNT * VIEW_TILES * 16,
        four_raw_fullscreen_bitmaps: VIEW_COUNT * BG_FULL_TILES * 16,
    }
}

fn lock_glyph(w: &Walk, slot: usize) -> u8 {
    (0..26u8)
        .find(|letter| {
            let base = (usize::from(*letter) + FONT_BASE) * 16;
            (0..8).all(|y| {
                (0..8).all(|x| {
                    let i = base + 2 * y;
                    let bit = 7 - x;
                    w.screen.0[y * 160 + 8 * slot + x]
                        == (w.tiles[i] >> bit & 1) + 2 * (w.tiles[i + 1] >> bit & 1)
                })
            })
        })
        .expect("missing lock probe glyph")
}

fn read_probe(probe: &Walk) -> ProbeSample {
    ProbeSample {
        ly: lock_glyph(probe, 0) + 144,
        mode: lock_glyph(probe, 1),
        view: lock_glyph(probe, 2),
        clue_found: lock_glyph(probe, 3),
        choice: lock_glyph(probe, 4),
        clue_count: lock_glyph(probe, 5),
    }
}

fn check_lock_card(w: &Walk, a: &str, b: &str) -> Result<(), String> {
    for (row, text) in [a, b].iter().enumerate() {
        for (i, ch) in format!("{text:<18}").bytes().enumerate() {
            let index = match ch {
                b' ' => 0,
                b'A'..=b'Z' => FONT_BASE + usize::from(ch - b'A'),
                _ => return Err(format!("unsupported card byte {ch}")),
            };
            let x = 8 + i * 8;
            let y = 120 + row * 8;
            for r in 0..8 {
                let off = index * 16 + r * 2;
                for c in 0..8 {
                    let bit = 7 - c;
                    let shade = ((w.tiles[off] >> bit) & 1) + ((w.tiles[off + 1] >> bit) & 1) * 2;
                    let got = w.screen.0[(y + r) * 160 + x + c];
                    if got != shade {
                        return Err(format!(
                            "card mismatch at row {row} col {i} pixel ({c},{r}): expected {shade}, got {got}"
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

fn assert_cards(dither: &Walk, silhouette: &Walk, a: &str, b: &str) {
    check_lock_card(dither, a, b).unwrap_or_else(|e| panic!("dither card ({a} / {b}): {e}"));
    check_lock_card(silhouette, a, b)
        .unwrap_or_else(|e| panic!("silhouette card ({a} / {b}): {e}"));
    assert_eq!(
        dither.screen.0[WINDOW_START..],
        silhouette.screen.0[WINDOW_START..],
        "dither and silhouette Window HUD diverged"
    );
}

fn extract_viewport(screen: &[u8; 160 * 144]) -> Vec<u8> {
    let mut out = Vec::with_capacity(VIEWPORT_W * VIEWPORT_H);
    for y in VIEWPORT_Y..(VIEWPORT_Y + VIEWPORT_H) {
        let row = y * 160;
        out.extend_from_slice(&screen[row + VIEWPORT_X..row + VIEWPORT_X + VIEWPORT_W]);
    }
    out
}

fn measure_railing_contrast(screen: &[u8; 160 * 144]) -> ContrastMetrics {
    let mut histogram = [0usize; 4];
    for y in VIEWPORT_Y..(VIEWPORT_Y + VIEWPORT_H) {
        for x in VIEWPORT_X..(VIEWPORT_X + VIEWPORT_W) {
            histogram[usize::from(screen[y * 160 + x])] += 1;
        }
    }
    let mut clue_sum = 0usize;
    let mut clue_count = 0usize;
    let mut clue_dark = 0usize;
    for y in CLUE_Y0..CLUE_Y1 {
        for x in CLUE_X0..CLUE_X1 {
            let s = usize::from(screen[y * 160 + x]);
            clue_sum += s;
            clue_count += 1;
            if s == 3 {
                clue_dark += 1;
            }
        }
    }
    let mut ref_sum = 0usize;
    let mut ref_count = 0usize;
    let mut ref_dark = 0usize;
    for y in CLUE_Y0..CLUE_Y1 {
        for x in REF_X0..REF_X1 {
            let s = usize::from(screen[y * 160 + x]);
            ref_sum += s;
            ref_count += 1;
            if s == 3 {
                ref_dark += 1;
            }
        }
    }
    let clue_mean_milli = (clue_sum * 1000) / clue_count;
    let ref_mean_milli = (ref_sum * 1000) / ref_count;
    ContrastMetrics {
        histogram,
        midtone_pixels: histogram[1] + histogram[2],
        clue_mean_milli,
        ref_mean_milli,
        contrast_delta_milli: clue_mean_milli.saturating_sub(ref_mean_milli),
        clue_dark_pixels: clue_dark,
        ref_dark_pixels: ref_dark,
    }
}

fn step_triplet(
    key: Option<Button>,
    dither: &mut Walk,
    silhouette: &mut Walk,
    probe: &mut Walk,
    latest_ly: &mut u8,
) -> ProbeSample {
    dither.frame(key);
    silhouette.frame(key);
    probe.frame(key);
    assert!(
        dither.screen.0[8 * 160..] == probe.screen.0[8 * 160..],
        "lock probe changed visible game pixels"
    );
    let sample = read_probe(probe);
    assert!(
        (144..=152).contains(&sample.ly),
        "post-draw LY {} left VBlank",
        sample.ly
    );
    *latest_ly = (*latest_ly).max(sample.ly);
    sample
}

fn tap_triplet(
    key: Button,
    dither: &mut Walk,
    silhouette: &mut Walk,
    probe: &mut Walk,
    latest_ly: &mut u8,
) -> ProbeSample {
    let s1 = step_triplet(Some(key), dither, silhouette, probe, latest_ly);
    let s2 = step_triplet(None, dither, silhouette, probe, latest_ly);
    assert_eq!(
        (s1.mode, s1.view, s1.clue_found, s1.choice, s1.clue_count),
        (s2.mode, s2.view, s2.clue_found, s2.choice, s2.clue_count),
        "state drifted on release frame"
    );
    s2
}

pub fn verify() {
    let budget = measure_budget();
    assert_eq!(budget.lock_rom0, budget.silhouette_rom0);
    assert!(budget.probe_rom0 > budget.lock_rom0);
    assert_eq!(budget.wram0, 13);
    assert_eq!(budget.scene_tiles, 32);
    assert_eq!(budget.font_tiles, 26);
    assert_eq!(budget.scene_tile_bytes, 512);
    assert_eq!(budget.tile_dict_bytes, 928);
    assert_eq!(budget.views_bytes, 384);
    assert_eq!(budget.scene_asset_bytes, 896);
    assert_eq!(
        budget.code_and_cards_bytes,
        budget.lock_rom0 - budget.tile_dict_bytes - budget.views_bytes
    );
    assert_eq!(budget.static_full_map_assets, 792);
    assert_eq!(budget.pan_strip_assets, 960);
    assert_eq!(budget.four_full_maps_shared, 1632);
    assert_eq!(budget.four_unshared_packs, 2432);
    assert_eq!(budget.four_raw_viewport_bitmaps, 6144);
    assert_eq!(budget.four_raw_fullscreen_bitmaps, 17920);

    let mut dither = Walk::load("lock");
    let mut silhouette = Walk::load("lock_silhouette");
    let mut probe = Walk::load("lock_probe");

    // Held A across boot must be blocked by AwaitRelease.
    for w in [&mut dither, &mut silhouette, &mut probe] {
        w.gb.press_button(A);
        w.frames(12);
    }
    let mut latest_ly = 144u8;
    let boot_held = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(boot_held.mode, 0);
    assert_eq!(boot_held.view, 0);
    assert_eq!(boot_held.clue_found, 0);
    assert_eq!(boot_held.clue_count, 0);
    assert_cards(&dither, &silhouette, "LOW WATER LOCK", "A  ENTER LOCK");
    for w in [&mut dither, &mut silhouette, &mut probe] {
        w.gb.release_button(A);
    }
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );

    // 1. Enter the drained lock (View 0: Approach).
    let enter = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (
            enter.mode,
            enter.view,
            enter.clue_found,
            enter.choice,
            enter.clue_count
        ),
        (1, 0, 0, 0, 0)
    );
    assert_cards(&dither, &silhouette, "DRAINED LOCK WALL", "TURN  FIND CLUE");
    let dither_view0 = extract_viewport(&dither.screen.0);
    let sil_view0 = extract_viewport(&silhouette.screen.0);
    dither.capture("lock_dither_approach");

    // 2. Turn Left to View 3 (Sluice), then Left to View 2 (Neighbor) BEFORE finding clue.
    let mut worst_turn_ly = 144u8;
    let to_sluice = step_triplet(
        Some(Left),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    worst_turn_ly = worst_turn_ly.max(to_sluice.ly);
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(to_sluice.view, 3);
    assert_cards(
        &dither,
        &silhouette,
        "DRY SLUICE BASIN",
        "TURN  CHECK RAILS",
    );
    let dither_view3 = extract_viewport(&dither.screen.0);
    let sil_view3 = extract_viewport(&silhouette.screen.0);

    let to_neighbor_early = step_triplet(
        Some(Left),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    worst_turn_ly = worst_turn_ly.max(to_neighbor_early.ly);
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(to_neighbor_early.view, 2);
    assert_cards(&dither, &silhouette, "NEIGHBOR WAITS", "FIND MARK FIRST");
    let dither_view2 = extract_viewport(&dither.screen.0);
    let sil_view2 = extract_viewport(&silhouette.screen.0);
    dither.capture("lock_dither_neighbor");

    // Premature neighbor choice (Up / A before finding dark mark) must be refused.
    let _ = tap_triplet(Up, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    let early_a = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (early_a.clue_found, early_a.choice, early_a.clue_count),
        (0, 0, 0)
    );
    assert_cards(&dither, &silhouette, "NEIGHBOR WAITS", "FIND MARK FIRST");

    // 3. Turn Left to View 1 (Railing): reveals the dark mark behind the railing.
    let to_railing = step_triplet(
        Some(Left),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    worst_turn_ly = worst_turn_ly.max(to_railing.ly);
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(to_railing.view, 1);
    assert_cards(&dither, &silhouette, "DARK MARK BEHIND", "A  NOTE RAILING");
    let dither_view1 = extract_viewport(&dither.screen.0);
    let sil_view1 = extract_viewport(&silhouette.screen.0);
    let dither_railing_screen = dither.screen.0;
    let sil_railing_screen = silhouette.screen.0;
    dither.capture("lock_dither_railing");
    silhouette.capture("lock_silhouette_railing");

    // All 4 baked views must be pairwise distinct in both treatments.
    let dither_views = [&dither_view0, &dither_view1, &dither_view2, &dither_view3];
    let sil_views = [&sil_view0, &sil_view1, &sil_view2, &sil_view3];
    for i in 0..VIEW_COUNT {
        assert_ne!(
            dither_views[i], sil_views[i],
            "view {i} did not differ between dither and silhouette"
        );
        for j in (i + 1)..VIEW_COUNT {
            assert_ne!(
                dither_views[i], dither_views[j],
                "dither views {i} and {j} identical"
            );
            assert_ne!(
                sil_views[i], sil_views[j],
                "silhouette views {i} and {j} identical"
            );
        }
    }

    // Objective monochrome contrast comparison on View 1 (dark mark behind railing).
    let dither_m = measure_railing_contrast(&dither_railing_screen);
    let sil_m = measure_railing_contrast(&sil_railing_screen);
    assert!(
        dither_m.histogram.iter().all(|&c| c > 0),
        "dither build must use all 4 DMG shades"
    );
    assert!(
        dither_m.midtone_pixels > 2000,
        "dither build should carry ordered mid-tone shading"
    );
    assert!(
        sil_m.midtone_pixels * 2 < dither_m.midtone_pixels,
        "silhouette build should strip mid-tone dithering"
    );
    assert!(dither_m.clue_mean_milli > dither_m.ref_mean_milli);
    assert!(sil_m.clue_mean_milli > sil_m.ref_mean_milli);
    assert!(
        dither_m.contrast_delta_milli >= 500,
        "dither mark not dark enough vs railing: {dither_m:?}"
    );
    assert!(
        sil_m.contrast_delta_milli >= 800,
        "silhouette mark not dark enough vs railing: {sil_m:?}"
    );
    assert!(
        sil_m.contrast_delta_milli > dither_m.contrast_delta_milli,
        "silhouette should deliver higher monochrome mark contrast than ordered dither"
    );
    assert!(dither_m.clue_dark_pixels > dither_m.ref_dark_pixels + 100);
    assert!(sil_m.clue_dark_pixels > sil_m.ref_dark_pixels + 150);

    // 4. Identify the clue with A, then verify idempotency (second A never duplicates).
    let found = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (found.clue_found, found.clue_count, found.choice),
        (1, 1, 0)
    );
    assert_cards(&dither, &silhouette, "MARK NOTED  EAST", "TURN TO NEIGHBOR");
    let found_again = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (
            found_again.clue_found,
            found_again.clue_count,
            found_again.choice
        ),
        (1, 1, 0)
    );

    // 5. Leave with B and reopen with A BEFORE telling neighbor: clue persists, zero duplicates.
    let left_mid = step_triplet(
        Some(B),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    worst_turn_ly = worst_turn_ly.max(left_mid.ly);
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(
        (
            left_mid.mode,
            left_mid.view,
            left_mid.clue_found,
            left_mid.clue_count,
            left_mid.choice
        ),
        (0, 0, 1, 1, 0)
    );
    assert_cards(
        &dither,
        &silhouette,
        "CLUE KEPT  REOPEN",
        "A  RETURN TO LOCK",
    );

    let reopen_mid = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (
            reopen_mid.mode,
            reopen_mid.view,
            reopen_mid.clue_found,
            reopen_mid.clue_count,
            reopen_mid.choice
        ),
        (1, 0, 1, 1, 0)
    );
    assert_cards(&dither, &silhouette, "MARK AT RAILING", "TURN TO NEIGHBOR");

    // Revisit View 1 and press A again: still ClueCount == 1, mark still visible.
    let back_railing = step_triplet(
        Some(Right),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    worst_turn_ly = worst_turn_ly.max(back_railing.ly);
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(extract_viewport(&dither.screen.0), dither_view1);
    assert_eq!(extract_viewport(&silhouette.screen.0), sil_view1);
    let nodup = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!((nodup.clue_found, nodup.clue_count), (1, 1));

    // 6. Turn Right to Neighbor (View 2), toggle East/West with Up/Down, confirm East with A.
    let to_neighbor = step_triplet(
        Some(Right),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    worst_turn_ly = worst_turn_ly.max(to_neighbor.ly);
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(to_neighbor.view, 2);
    assert_cards(
        &dither,
        &silhouette,
        "TELL  EAST PATH",
        "A CONFIRM  UP WEST",
    );

    let _ = tap_triplet(Up, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_cards(
        &dither,
        &silhouette,
        "TELL  WEST PATH",
        "A CONFIRM  UP EAST",
    );
    let _ = tap_triplet(
        Down,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_cards(
        &dither,
        &silhouette,
        "TELL  EAST PATH",
        "A CONFIRM  UP WEST",
    );

    let told_east = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (told_east.clue_found, told_east.clue_count, told_east.choice),
        (1, 1, 1)
    );
    assert_cards(
        &dither,
        &silhouette,
        "NEIGHBOR GOES EAST",
        "B LEAVE  START NEW",
    );
    // Further Up/A presses cannot overwrite the committed path.
    let _ = tap_triplet(Up, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    let sticky = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(sticky.choice, 1);

    // 7. Leave and reopen AFTER acting: clue and East choice remain intact.
    let left_done = tap_triplet(B, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (
            left_done.mode,
            left_done.clue_found,
            left_done.clue_count,
            left_done.choice
        ),
        (0, 1, 1, 1)
    );
    assert_cards(
        &dither,
        &silhouette,
        "EAST TOLD  REOPEN",
        "A  RETURN TO LOCK",
    );

    let reopen_done = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (
            reopen_done.mode,
            reopen_done.view,
            reopen_done.clue_found,
            reopen_done.clue_count,
            reopen_done.choice
        ),
        (1, 0, 1, 1, 1)
    );
    assert_cards(
        &dither,
        &silhouette,
        "TOLD NEIGHBOR EAST",
        "B LEAVE  START NEW",
    );

    let check_mark = tap_triplet(
        Right,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(
        (
            check_mark.view,
            check_mark.clue_found,
            check_mark.clue_count,
            check_mark.choice
        ),
        (1, 1, 1, 1)
    );
    assert_cards(
        &dither,
        &silhouette,
        "MARK STILL THERE",
        "B LEAVE  START NEW",
    );
    assert_eq!(extract_viewport(&dither.screen.0), dither_view1);
    assert_eq!(extract_viewport(&silhouette.screen.0), sil_view1);

    // 8. Start reset while holding Right: clean zeroed restart, then West path branch.
    for w in [&mut dither, &mut silhouette, &mut probe] {
        w.gb.press_button(Right);
    }
    let reset = step_triplet(
        Some(Start),
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    assert_eq!(
        (
            reset.mode,
            reset.view,
            reset.clue_found,
            reset.choice,
            reset.clue_count
        ),
        (0, 0, 0, 0, 0)
    );
    for _ in 0..4 {
        let held = step_triplet(
            None,
            &mut dither,
            &mut silhouette,
            &mut probe,
            &mut latest_ly,
        );
        assert_eq!((held.mode, held.view), (0, 0));
    }
    assert_cards(&dither, &silhouette, "LOW WATER LOCK", "A  ENTER LOCK");
    for w in [&mut dither, &mut silhouette, &mut probe] {
        w.gb.release_button(Right);
    }
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    let _ = step_triplet(
        None,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );

    let _ = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    let _ = tap_triplet(
        Right,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    let _ = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    let _ = tap_triplet(
        Right,
        &mut dither,
        &mut silhouette,
        &mut probe,
        &mut latest_ly,
    );
    let _ = tap_triplet(Up, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    let told_west = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (told_west.clue_found, told_west.clue_count, told_west.choice),
        (1, 1, 2)
    );
    assert_cards(
        &dither,
        &silhouette,
        "NEIGHBOR GOES WEST",
        "B LEAVE  START NEW",
    );
    let _ = tap_triplet(B, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_cards(
        &dither,
        &silhouette,
        "WEST TOLD  REOPEN",
        "A  RETURN TO LOCK",
    );
    let reopen_west = tap_triplet(A, &mut dither, &mut silhouette, &mut probe, &mut latest_ly);
    assert_eq!(
        (
            reopen_west.clue_found,
            reopen_west.clue_count,
            reopen_west.choice
        ),
        (1, 1, 2)
    );
    assert_cards(
        &dither,
        &silhouette,
        "TOLD NEIGHBOR WEST",
        "B LEAVE  START NEW",
    );

    println!(
        "lock: {} ROM0 B ({} scene asset B: {} B dict + {} B 4 views vs {} B 4 full maps / {} B raw), {} WRAM0 B, worst turn LY {worst_turn_ly} (latest LY {latest_ly}), railing mark contrast +{}m (dither, {} midtones) vs +{}m (silhouette, {} midtones)",
        budget.lock_rom0,
        budget.scene_asset_bytes,
        budget.scene_tile_bytes,
        budget.views_bytes,
        budget.four_full_maps_shared,
        budget.four_raw_viewport_bitmaps,
        budget.wram0,
        dither_m.contrast_delta_milli,
        dither_m.midtone_pixels,
        sil_m.contrast_delta_milli,
        sil_m.midtone_pixels,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reach_railing_view(mut w: Walk) -> [u8; 160 * 144] {
        w.frames(14);
        w.walk(A, 1);
        w.walk(Right, 1);
        w.screen.0
    }

    #[test]
    fn budget_and_comparison_numbers() {
        let b = measure_budget();
        assert_eq!(b.lock_rom0, b.silhouette_rom0);
        assert!(b.probe_rom0 > b.lock_rom0);
        assert_eq!(b.wram0, 13);
        assert_eq!(b.scene_tiles, 32);
        assert_eq!(b.font_tiles, 26);
        assert_eq!(b.scene_tile_bytes, 512);
        assert_eq!(b.tile_dict_bytes, 928);
        assert_eq!(b.views_bytes, 384);
        assert_eq!(b.scene_asset_bytes, 896);
        assert_eq!(b.code_and_cards_bytes, b.lock_rom0 - 1312);
        assert_eq!(b.static_full_map_assets, 792);
        assert_eq!(b.pan_strip_assets, 960);
        assert_eq!(b.four_full_maps_shared, 1632);
        assert_eq!(b.four_unshared_packs, 2432);
        assert_eq!(b.four_raw_viewport_bitmaps, 6144);
        assert_eq!(b.four_raw_fullscreen_bitmaps, 17920);
    }

    #[test]
    fn lock_replay_dither_vs_silhouette() {
        verify();
    }

    #[test]
    fn planted_fault_missing_mark_and_tile_corruption_fail() {
        let clean_screen = reach_railing_view(Walk::load("lock"));
        let clean_vp = extract_viewport(&clean_screen);
        let clean_m = measure_railing_contrast(&clean_screen);
        assert!(clean_m.contrast_delta_milli >= 500);

        let rom_bytes = fs::read(target_path("lock.gb")).unwrap();
        let symbols = fs::read_to_string(target_path("lock.sym")).unwrap();

        // Planted fault 1: erase the dark mark tiles from View 1 (replace with RailBar = 18).
        let mut erased_mark_rom = rom_bytes.clone();
        let view1_off = sym_addr(&symbols, "View1");
        let rail_bar = 18u8;
        // Row 4 cols 3..7 and row 5 cols 3..6 in View 1 hold RailMarkL/C/R and MarkDrip.
        for col in 3..7 {
            erased_mark_rom[view1_off + 4 * 12 + col] = rail_bar;
        }
        for col in 3..6 {
            erased_mark_rom[view1_off + 5 * 12 + col] = rail_bar;
        }
        let erased_screen =
            reach_railing_view(Walk::from_rom_and_symbols(erased_mark_rom, &symbols));
        let erased_m = measure_railing_contrast(&erased_screen);
        assert_eq!(
            erased_m.contrast_delta_milli, 0,
            "erased mark should eliminate contrast delta"
        );
        assert_ne!(extract_viewport(&erased_screen), clean_vp);

        // Planted fault 2: flip one pixel bit in RailMarkC (tile 21) in the shared tile bank.
        let mut flipped_tile_rom = rom_bytes;
        let mark_c_off = sym_addr(&symbols, "Tiles") + 21 * 16 + 4;
        flipped_tile_rom[mark_c_off] ^= 0x01;
        let flipped_screen =
            reach_railing_view(Walk::from_rom_and_symbols(flipped_tile_rom, &symbols));
        assert_ne!(
            extract_viewport(&flipped_screen),
            clean_vp,
            "single-bit tile mutation was not caught"
        );

        // Planted fault 3: mutate a single pixel inside the Window card.
        let mut bad_win = Walk::load("lock");
        bad_win.frames(14);
        assert!(check_lock_card(&bad_win, "LOW WATER LOCK", "A  ENTER LOCK").is_ok());
        bad_win.screen.0[120 * 160 + 8] ^= 1;
        assert!(check_lock_card(&bad_win, "LOW WATER LOCK", "A  ENTER LOCK").is_err());
    }
}
