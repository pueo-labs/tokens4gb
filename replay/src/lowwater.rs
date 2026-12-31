//! Headless DMG emulator replay, 4-history model-off == model-on invariance,
//! 4-channel APU arrangement audit, MBC5 LW01 battery SRAM cold-boot reopen,
//! VBlank LY timing, and planted-fault negative controls for Low Water DMG (#4).

use super::{Clock, Screen, target_path};
use gameboy_core::{
    Button::{self, *},
    Gameboy, StepResult,
};
use std::{collections::BTreeSet, fs};

const FONT_BASE: usize = 32;
const DIGIT_BASE: usize = 58;
const WINDOW_START: usize = 112 * 160;
const SRAM_BANK0_LEN: usize = 8 * 1024;
const SRAM_RECORD_LEN: usize = 12;

const STAGE_RETURN: u8 = 4;
const STAGE_ENDING: u8 = 5;

const EVENT1_BRACE: u8 = 1;
const EVENT1_RELAY: u8 = 2;
const EVENT1_ANCHOR: u8 = 3;

const GATE_FERRY: u8 = 1;
const GATE_SEEDS: u8 = 2;

const AID_LENT: u8 = 1;
const AID_KEPT: u8 = 2;

const LB_STATUS_AUTH: u8 = 0;
const LB_STATUS_MLOK: u8 = 2;
const LB_STATUS_LATE: u8 = 3;
const LB_STATUS_CANC: u8 = 5;

#[derive(Debug)]
struct LwBudget {
    rom0_used: usize,
    probe_rom0_used: usize,
    wram0_used: usize,
    wram_canon_runtime: usize,
    wram_ephemeral_ml: usize,
    scene_tiles: usize,
    font_tiles: usize,
    vram_tiles_bytes: usize,
    base_map_bytes: usize,
    weights_bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ProbeSample {
    ly: u8,
    stage: u8,
    history: u8,
    model_on: u8,
    lb_step: u8,
    lb_status: u8,
    lb_class: u8,
    canon_digest: u8,
    visits: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AudioStats {
    buffers: usize,
    nonzero_samples: usize,
    mean_abs_milli: u64,
    pcm_hash: u64,
}

#[derive(Debug, Clone, Copy)]
struct HistorySpec {
    id: u8,
    label: &'static str,
    verb_cycles: usize,
    verb_id: u8,
    gate: u8,
    aid: u8,
    expected_digest: u8,
    end_line1: &'static str,
    kit_recomb: &'static str,
    nell_recomb: &'static str,
    kit_lb: &'static str,
    nell_lb: &'static str,
}

const HISTORIES: [HistorySpec; 4] = [
    HistorySpec {
        id: 0,
        label: "H0",
        verb_cycles: 0,
        verb_id: EVENT1_BRACE,
        gate: GATE_FERRY,
        aid: AID_LENT,
        expected_digest: 0x6e,
        end_line1: "H0 FERRY AND LAMP",
        kit_recomb: "THREE HOME BY LAMP",
        nell_recomb: "HALF ROW BY LAMP",
        kit_lb: "LAMP KEPT OUR OARS",
        nell_lb: "LAMP SAVED MY ROWS",
    },
    HistorySpec {
        id: 1,
        label: "H1",
        verb_cycles: 1,
        verb_id: EVENT1_RELAY,
        gate: GATE_FERRY,
        aid: AID_KEPT,
        expected_digest: 0x56,
        end_line1: "H1 FERRY NO LAMP",
        kit_recomb: "THREE HOME IN DARK",
        nell_recomb: "HALF ROW IN DARK",
        kit_lb: "DARK WATER WE MADE",
        nell_lb: "COLD MUD HALF CROP",
    },
    HistorySpec {
        id: 2,
        label: "H2",
        verb_cycles: 2,
        verb_id: EVENT1_ANCHOR,
        gate: GATE_SEEDS,
        aid: AID_LENT,
        expected_digest: 0xbf,
        end_line1: "H2 SEEDS AND LAMP",
        kit_recomb: "FERRY HELD BY LAMP",
        nell_recomb: "BEDS DRY LAMP SENT",
        kit_lb: "YOUR LAMP HELD BAY",
        nell_lb: "DRY FURROWS SHARED",
    },
    HistorySpec {
        id: 3,
        label: "H3",
        verb_cycles: 1,
        verb_id: EVENT1_RELAY,
        gate: GATE_SEEDS,
        aid: AID_KEPT,
        expected_digest: 0xac,
        end_line1: "H3 SEEDS NO LAMP",
        kit_recomb: "LONG ROW NO LAMP",
        nell_recomb: "BEDS DRY FERRY FAR",
        kit_lb: "WE WAITED OUT TIDE",
        nell_lb: "DRY CROP QUIET BAY",
    },
];

struct LwRun {
    gb: Gameboy,
    screen: Screen,
    tiles: Vec<u8>,
    audio_buffers: usize,
    audio_nonzero: usize,
    audio_abs_sum: f64,
    audio_sample_count: usize,
    audio_hash: u64,
}

impl LwRun {
    #[cfg(test)]
    fn load(name: &str) -> Self {
        let rom = fs::read(target_path(&format!("{name}.gb"))).unwrap();
        let symbols = fs::read_to_string(target_path(&format!("{name}.sym"))).unwrap();
        Self::from_rom_and_symbols(rom, &symbols)
    }

    fn from_rom_and_symbols(rom: Vec<u8>, symbols: &str) -> Self {
        assert_eq!(rom.len(), 32768);
        assert_eq!(
            &rom[0x104..0x134],
            &[0; 48],
            "Low Water DMG dev build requires a deliberately blank logo"
        );
        assert_eq!(rom[0x143], 0x00, "must remain stock DMG (no CGB flag)");
        assert_eq!(
            &rom[0x147..0x14a],
            &[0x1b, 0x00, 0x02],
            "expected MBC5 + 32 KiB ROM + 8 KiB battery SRAM"
        );
        let tiles = rom[sym_addr(symbols, "Tiles")..sym_addr(symbols, "TilesEnd")].to_owned();
        let gb = Gameboy::from_rom(rom, Box::new(Clock)).unwrap();
        Self {
            gb,
            screen: Screen([0; 160 * 144], 0),
            tiles,
            audio_buffers: 0,
            audio_nonzero: 0,
            audio_abs_sum: 0.0,
            audio_sample_count: 0,
            audio_hash: 0xcbf29ce484222325,
        }
    }

    fn reset_audio_stats(&mut self) {
        self.audio_buffers = 0;
        self.audio_nonzero = 0;
        self.audio_abs_sum = 0.0;
        self.audio_sample_count = 0;
        self.audio_hash = 0xcbf29ce484222325;
    }

    fn audio_stats(&self) -> AudioStats {
        let mean_abs_milli = if self.audio_sample_count == 0 {
            0
        } else {
            ((self.audio_abs_sum / self.audio_sample_count as f64) * 1000.0).round() as u64
        };
        AudioStats {
            buffers: self.audio_buffers,
            nonzero_samples: self.audio_nonzero,
            mean_abs_milli,
            pcm_hash: self.audio_hash,
        }
    }

    fn frames(&mut self, count: usize) {
        for _ in 0..count {
            self.screen.1 = 0;
            let mut completed = false;
            for _ in 0..200_000 {
                let res = self.gb.emulate(&mut self.screen);
                if matches!(res, StepResult::AudioBufferFull) {
                    self.audio_buffers += 1;
                    for &s in self.gb.get_audio_buffer() {
                        let a = s.abs();
                        if a > 1e-6 {
                            self.audio_nonzero += 1;
                        }
                        self.audio_abs_sum += f64::from(a);
                        self.audio_sample_count += 1;
                        let q = (s * 16384.0).round() as i32;
                        for b in q.to_le_bytes() {
                            self.audio_hash ^= u64::from(b);
                            self.audio_hash = self.audio_hash.wrapping_mul(0x100000001b3);
                        }
                    }
                }
                if self.screen.1 == 2 {
                    completed = true;
                    break;
                }
            }
            assert!(completed, "no complete LCD frame");
        }
    }

    fn frame(&mut self, key: Option<Button>) {
        if let Some(k) = key {
            self.gb.press_button(k);
        }
        self.frames(1);
        if let Some(k) = key {
            self.gb.release_button(k);
        }
    }

    fn sram_bank0(&self) -> Vec<u8> {
        self.gb.get_cartridge().get_ram()[..SRAM_BANK0_LEN].to_vec()
    }

    fn capture(&self, name: &str) {
        let colors = [
            [236, 242, 201],
            [162, 193, 154],
            [78, 120, 116],
            [26, 43, 62],
        ];
        let mut ppm = b"P6\n160 144\n255\n".to_vec();
        for shade in self.screen.0 {
            ppm.extend(colors[shade as usize]);
        }
        fs::write(target_path(&format!("{name}.ppm")), ppm).unwrap();
    }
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
        .find_map(|s| {
            let trimmed = s.strip_suffix(&suffix)?;
            trimmed
                .strip_prefix("00:")
                .or_else(|| trimmed.strip_prefix("c0:"))
        })
        .unwrap_or_else(|| panic!("missing symbol {label}"));
    usize::from_str_radix(raw, 16).unwrap()
}

fn measure_budget() -> LwBudget {
    let lw_map = fs::read_to_string(target_path("lowwater.map")).unwrap();
    let probe_map = fs::read_to_string(target_path("lowwater_probe.map")).unwrap();
    let lw_sym = fs::read_to_string(target_path("lowwater.sym")).unwrap();

    let rom0_used = parse_map_used(&lw_map, "ROM0");
    let probe_rom0_used = parse_map_used(&probe_map, "ROM0");
    let wram0_used = parse_map_used(&lw_map, "WRAM0");

    let canon_start = sym_addr(&lw_sym, "CanonStart");
    let runtime_end = sym_addr(&lw_sym, "RuntimeEnd");
    let ml_start = sym_addr(&lw_sym, "MlStart");
    let ml_end = sym_addr(&lw_sym, "MlEnd");
    let wram_canon_runtime = runtime_end - canon_start;
    let wram_ephemeral_ml = ml_end - ml_start;
    assert_eq!(wram_canon_runtime + wram_ephemeral_ml, wram0_used);

    let tiles_start = sym_addr(&lw_sym, "Tiles");
    let scene_end = sym_addr(&lw_sym, "SceneTilesEnd");
    let tiles_end = sym_addr(&lw_sym, "TilesEnd");
    let scene_tiles = (scene_end - tiles_start) / 16;
    let font_tiles = (tiles_end - scene_end) / 16;
    let vram_tiles_bytes = tiles_end - tiles_start;
    let base_map_bytes = sym_addr(&lw_sym, "BaseMapEnd") - sym_addr(&lw_sym, "BaseMap");
    let weights_bytes =
        sym_addr(&lw_sym, "LookbackWeightsEnd") - sym_addr(&lw_sym, "LookbackWeights");

    LwBudget {
        rom0_used,
        probe_rom0_used,
        wram0_used,
        wram_canon_runtime,
        wram_ephemeral_ml,
        scene_tiles,
        font_tiles,
        vram_tiles_bytes,
        base_map_bytes,
        weights_bytes,
    }
}

fn probe_glyph(w: &LwRun, slot: usize) -> u8 {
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
        .unwrap_or_else(|| {
            let row0: Vec<u8> = (0..8).map(|x| w.screen.0[8 * slot + x]).collect();
            let row1: Vec<u8> = (0..8).map(|x| w.screen.0[160 + 8 * slot + x]).collect();
            panic!("missing lowwater probe glyph at slot {slot}, row0={row0:?}, row1={row1:?}")
        })
}

fn read_probe(probe: &LwRun) -> ProbeSample {
    let hi = probe_glyph(probe, 7);
    let lo = probe_glyph(probe, 8);
    ProbeSample {
        ly: probe_glyph(probe, 0) + 144,
        stage: probe_glyph(probe, 1),
        history: probe_glyph(probe, 2),
        model_on: probe_glyph(probe, 3),
        lb_step: probe_glyph(probe, 4),
        lb_status: probe_glyph(probe, 5),
        lb_class: probe_glyph(probe, 6),
        canon_digest: (hi << 4) | (lo & 0x0f),
        visits: probe_glyph(probe, 9),
    }
}

fn check_lw_card(w: &LwRun, a: &str, b: &str) -> Result<(), String> {
    for (row, text) in [a, b].iter().enumerate() {
        for (i, ch) in format!("{text:<18}").bytes().enumerate() {
            let index = match ch {
                b' ' => 0,
                b'A'..=b'Z' => FONT_BASE + usize::from(ch - b'A'),
                b'0'..=b'9' => DIGIT_BASE + usize::from(ch - b'0'),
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

fn step_pair(
    key: Option<Button>,
    play: &mut LwRun,
    probe: &mut LwRun,
    latest_ly: &mut u8,
) -> ProbeSample {
    play.frame(key);
    probe.frame(key);
    assert_eq!(
        play.screen.0[8 * 160..],
        probe.screen.0[8 * 160..],
        "lowwater_probe diverged from lowwater on visible rows 1..17"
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

fn tap_pair(key: Button, play: &mut LwRun, probe: &mut LwRun, latest_ly: &mut u8) -> ProbeSample {
    let _ = step_pair(Some(key), play, probe, latest_ly);
    step_pair(None, play, probe, latest_ly)
}

fn walk_pair(
    key: Button,
    steps: usize,
    play: &mut LwRun,
    probe: &mut LwRun,
    latest_ly: &mut u8,
) -> ProbeSample {
    let mut s = read_probe(probe);
    for _ in 0..steps {
        s = tap_pair(key, play, probe, latest_ly);
    }
    s
}

/// Extract rows 1..13 (y=8..112) of the 160x144 village display (excludes probe row 0 and Window).
fn extract_village_bg(screen: &[u8; 160 * 144]) -> Vec<u8> {
    screen[8 * 160..WINDOW_START].to_vec()
}

struct RomBundle<'a> {
    play_rom: &'a [u8],
    play_sym: &'a str,
    probe_rom: &'a [u8],
    probe_sym: &'a str,
}

/// Reference 12-byte LW01 SRAM record for a completed history ending (retries=1, visits=0).
fn expected_ending_lw01_sram(spec: HistorySpec) -> [u8; SRAM_RECORD_LEN] {
    let packed = (spec.gate & 3) | (1 << 2) | (1 << 4);
    let mut rec = [0u8; SRAM_RECORD_LEN];
    rec[0..4].copy_from_slice(b"LW01");
    rec[4] = STAGE_ENDING;
    rec[5] = spec.verb_id;
    rec[6] = spec.gate;
    rec[7] = spec.aid;
    rec[8] = 0x07;
    rec[9] = packed;
    rec[10] = 0;
    let sum = rec[0..11].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
    rec[11] = sum ^ 0x5A;
    rec
}

struct HistoryRunResult {
    arrival_bg: Vec<u8>,
    return_bg: Vec<u8>,
    ending_sram: Vec<u8>,
    ending_probe: ProbeSample,
    arrival_audio: AudioStats,
    return_audio: AudioStats,
    ending_audio: AudioStats,
    kit_lb_class: u8,
    nell_lb_class: u8,
}

fn run_history_route(
    spec: HistorySpec,
    model_on: bool,
    roms: &RomBundle<'_>,
    latest_ly: &mut u8,
    capture_ppm: bool,
) -> HistoryRunResult {
    let mut play = LwRun::from_rom_and_symbols(roms.play_rom.to_vec(), roms.play_sym);
    let mut probe = LwRun::from_rom_and_symbols(roms.probe_rom.to_vec(), roms.probe_sym);

    // Held A across power-on must be gated by AwaitRelease.
    play.gb.press_button(A);
    probe.gb.press_button(A);
    play.frames(2);
    probe.frames(2);
    for _ in 0..8 {
        let s = step_pair(None, &mut play, &mut probe, latest_ly);
        assert_eq!(s.stage, 0);
        assert_eq!(s.model_on, 0);
    }
    play.gb.release_button(A);
    probe.gb.release_button(A);
    let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    let _ = step_pair(None, &mut play, &mut probe, latest_ly);

    check_lw_card(&play, "LOW WATER  ML OFF", "A GATE  TALK K N").unwrap();
    let arrival_bg = extract_village_bg(&play.screen.0);

    // Measure 32 frames of Arrival 4-channel DMG APU melody.
    play.reset_audio_stats();
    for _ in 0..32 {
        let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    }
    let arrival_audio = play.audio_stats();

    // 1. Walk west to Dock (x = 9 -> 5) and hear Kit pre-crossing topic, then return to Gate (x = 9).
    let _ = walk_pair(Left, 4, &mut play, &mut probe, latest_ly);
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "KIT  THREE STRAND", "BY THE BAY TONIGHT").unwrap();
    let _ = tap_pair(B, &mut play, &mut probe, latest_ly);
    let _ = walk_pair(Right, 4, &mut play, &mut probe, latest_ly);

    // 2. Enter Crossing Hazard at Sluice Gate, slip once (Down), cycle verb wheel, commit verb.
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "CROSSING  BRACE", "B NEXT  A COMMIT").unwrap();
    let _ = tap_pair(Down, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "SLIP TRY AGAIN", "B VERB  A ACT").unwrap();
    for _ in 0..spec.verb_cycles {
        let _ = tap_pair(B, &mut play, &mut probe, latest_ly);
    }
    match spec.verb_id {
        EVENT1_BRACE => check_lw_card(&play, "SLIP TRY AGAIN", "B VERB  A ACT")
            .or_else(|_| check_lw_card(&play, "CROSSING  BRACE", "B NEXT  A COMMIT"))
            .unwrap(),
        EVENT1_RELAY => check_lw_card(&play, "CROSSING  RELAY", "B NEXT  A COMMIT").unwrap(),
        EVENT1_ANCHOR => check_lw_card(&play, "CROSSING  ANCHOR", "B NEXT  A COMMIT").unwrap(),
        _ => unreachable!(),
    }
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "GATE  A FERRY", "      B SEED BEDS").unwrap();

    // 3. Choose Gate (A = Ferry, B = Seeds), then Aid (A = Lend Lamp, B = Keep Lamp).
    let gate_btn = if spec.gate == GATE_FERRY { A } else { B };
    let _ = tap_pair(gate_btn, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "AID   A LEND LAMP", "      B KEEP LAMP").unwrap();
    let aid_btn = if spec.aid == AID_LENT { A } else { B };
    let ret_sample = tap_pair(aid_btn, &mut play, &mut probe, latest_ly);
    assert_eq!(ret_sample.stage, STAGE_RETURN);
    assert_eq!(ret_sample.history, spec.id);
    check_lw_card(&play, "VILLAGE REMEMBERS", "TALK K N  A ENDING").unwrap();

    // Capture return-village 160x112 map BEFORE talking to any villager.
    let return_bg = extract_village_bg(&play.screen.0);
    if capture_ppm {
        play.capture(&format!("lowwater_h{}", spec.id));
    }

    // Measure 32 frames of Gate-shifted 4-channel DMG APU melody.
    play.reset_audio_stats();
    for _ in 0..32 {
        let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    }
    let return_audio = play.audio_stats();

    // Optionally enable SM83 look-back (ModelOn = 1).
    if model_on {
        let toggled = tap_pair(Select, &mut play, &mut probe, latest_ly);
        assert_eq!(toggled.model_on, 1);
        check_lw_card(&play, "VILLAGE  ML READY", "TALK K N  A ENDING").unwrap();
    }

    // 4. Walk west to Dock / Kit (x = 9 -> 4: 5 taps = 10 frames, enough for 3-frame SM83 slice).
    let at_kit = walk_pair(Left, 5, &mut play, &mut probe, latest_ly);
    let mut kit_lb_class = 0u8;
    let kit_talk = tap_pair(A, &mut play, &mut probe, latest_ly);
    if model_on {
        assert_eq!(at_kit.lb_status, LB_STATUS_MLOK);
        assert_eq!(at_kit.lb_step, 0);
        assert_eq!(kit_talk.lb_class, spec.id);
        kit_lb_class = kit_talk.lb_class;
        check_lw_card(&play, spec.kit_lb, "KIT  SM83 LOOKBACK").unwrap();
    } else {
        assert_eq!(at_kit.lb_step, 0);
        assert_eq!(at_kit.lb_status, LB_STATUS_AUTH);
        check_lw_card(&play, spec.kit_recomb, "KIT  AUTH RECOMB").unwrap();
    }
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);

    // 5. Walk east to Seed Beds / Nell (x = 4 -> 15: 11 taps = 22 frames).
    let at_nell = walk_pair(Right, 11, &mut play, &mut probe, latest_ly);
    let mut nell_lb_class = 0u8;
    let nell_talk = tap_pair(A, &mut play, &mut probe, latest_ly);
    if model_on {
        assert_eq!(at_nell.lb_status, LB_STATUS_MLOK);
        assert_eq!(at_nell.lb_step, 0);
        assert_eq!(nell_talk.lb_class, spec.id);
        nell_lb_class = nell_talk.lb_class;
        check_lw_card(&play, spec.nell_lb, "NELL SM83 LOOKBACK").unwrap();
    } else {
        assert_eq!(at_nell.lb_step, 0);
        assert_eq!(at_nell.lb_status, LB_STATUS_AUTH);
        check_lw_card(&play, spec.nell_recomb, "NELL AUTH RECOMB").unwrap();
    }
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);

    // 6. Walk back to Sluice Gate (x = 15 -> 9) and commit Authored Ending (Stage 5).
    let _ = walk_pair(Left, 6, &mut play, &mut probe, latest_ly);
    let ending_probe = tap_pair(A, &mut play, &mut probe, latest_ly);
    assert_eq!(ending_probe.stage, STAGE_ENDING);
    assert_eq!(ending_probe.history, spec.id);
    assert_eq!(
        ending_probe.canon_digest, spec.expected_digest,
        "{} SM83 CanonDigest mismatch vs Rust oracle",
        spec.label
    );
    check_lw_card(&play, spec.end_line1, "SAVED  START NEW").unwrap();

    // Measure 32 frames of Ending quiet-rest 4-channel APU cadence.
    play.reset_audio_stats();
    for _ in 0..32 {
        let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    }
    let ending_audio = play.audio_stats();

    let ending_sram = play.sram_bank0();
    let expected_rec = expected_ending_lw01_sram(spec);
    assert_eq!(
        &ending_sram[..SRAM_RECORD_LEN],
        &expected_rec,
        "{} LW01 SRAM bytes diverged from canonical spec",
        spec.label
    );
    assert!(
        ending_sram[SRAM_RECORD_LEN..].iter().all(|&b| b == 0xff),
        "{} unexpected writes beyond 12-byte canonical LW01 record",
        spec.label
    );

    // 7. Real cold-boot power-off/on reopen with saved MBC5 battery SRAM.
    let saved_ram_full = play.gb.get_cartridge().get_ram().to_vec();
    let mut reboot_play = LwRun::from_rom_and_symbols(roms.play_rom.to_vec(), roms.play_sym);
    let mut reboot_probe = LwRun::from_rom_and_symbols(roms.probe_rom.to_vec(), roms.probe_sym);
    reboot_play
        .gb
        .get_cartridge_mut()
        .set_ram(saved_ram_full.clone());
    reboot_probe.gb.get_cartridge_mut().set_ram(saved_ram_full);
    reboot_play.frames(2);
    reboot_probe.frames(2);
    let mut cold_sample = read_probe(&reboot_probe);
    for _ in 0..4 {
        cold_sample = step_pair(None, &mut reboot_play, &mut reboot_probe, latest_ly);
    }
    assert_eq!(cold_sample.stage, STAGE_ENDING);
    assert_eq!(cold_sample.history, spec.id);
    assert_eq!(cold_sample.canon_digest, spec.expected_digest);
    assert_eq!(cold_sample.visits, 1, "cold boot must increment Visits");
    assert_eq!(cold_sample.model_on, 0, "cold boot must default ModelOn=0");
    assert_eq!(cold_sample.lb_step, 0, "cold boot must not restore LbStep");
    assert_eq!(
        cold_sample.lb_status, LB_STATUS_AUTH,
        "cold boot must not restore ephemeral prose"
    );
    assert_eq!(
        extract_village_bg(&reboot_play.screen.0),
        return_bg,
        "cold boot village scene diverged from saved history"
    );
    check_lw_card(&reboot_play, spec.end_line1, "SAVED  START NEW").unwrap();

    HistoryRunResult {
        arrival_bg,
        return_bg,
        ending_sram,
        ending_probe,
        arrival_audio,
        return_audio,
        ending_audio,
        kit_lb_class,
        nell_lb_class,
    }
}

/// Verify late dialogue open (zero wait), 1-frame B-cancel, and Start reset with held button.
fn verify_runtime_fail_closed(roms: &RomBundle<'_>, latest_ly: &mut u8) {
    let mut play = LwRun::from_rom_and_symbols(roms.play_rom.to_vec(), roms.play_sym);
    let mut probe = LwRun::from_rom_and_symbols(roms.probe_rom.to_vec(), roms.probe_sym);
    play.frames(2);
    probe.frames(2);
    for _ in 0..4 {
        let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    }

    // Complete H0 crossing quickly (Brace + Ferry + Lend Lamp) to reach Stage 4 (Return).
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly); // enter crossing
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly); // commit BRACE
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly); // FERRY
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly); // LEND LAMP -> Return

    // Enable optional SM83 look-back (ModelOn = 1).
    let on = tap_pair(Select, &mut play, &mut probe, latest_ly);
    assert_eq!(on.model_on, 1);

    // Walk to x = 7 (just outside Kit zone x <= 6).
    let _ = walk_pair(Left, 2, &mut play, &mut probe, latest_ly);

    // 1. Late-return fixture: step into x = 6 (LbStep becomes 1 -> 2 after LookbackSlice),
    //    then IMMEDIATELY press A on the very next frame before 3-frame job completes!
    let step_in = step_pair(Some(Left), &mut play, &mut probe, latest_ly);
    assert_eq!(
        step_in.lb_step, 1,
        "probe should observe LbStep=1 before slice1 runs"
    );
    let late_open = step_pair(Some(A), &mut play, &mut probe, latest_ly);
    assert_eq!(
        late_open.lb_status, LB_STATUS_LATE,
        "opening dialogue mid-job must immediately mark LATE"
    );
    assert_eq!(late_open.lb_step, 0, "late open must abort pending slices");
    check_lw_card(&play, "THREE HOME BY LAMP", "KIT  AUTH RECOMB").unwrap();
    // Release frame and close dialogue with A.
    let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);

    // 2. 1-frame B-cancel fixture: step left to x = 5, let 3-frame SM83 job settle to MLOK,
    //    open dialogue (SM83 LOOKBACK), then press B and verify 1-frame cancel!
    let _ = tap_pair(Left, &mut play, &mut probe, latest_ly);
    let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    let settled = step_pair(None, &mut play, &mut probe, latest_ly);
    assert_eq!(settled.lb_status, LB_STATUS_MLOK);
    assert_eq!(settled.lb_class, 0);
    let _ = tap_pair(A, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "LAMP KEPT OUR OARS", "KIT  SM83 LOOKBACK").unwrap();
    let digest_before = read_probe(&probe).canon_digest;
    let cancelled = step_pair(Some(B), &mut play, &mut probe, latest_ly);
    assert_eq!(
        cancelled.lb_status, LB_STATUS_CANC,
        "B must cancel look-back in 1 displayed frame"
    );
    assert_eq!(cancelled.lb_step, 0);
    assert_eq!(
        cancelled.canon_digest, digest_before,
        "B cancel must not mutate canonical state"
    );
    check_lw_card(&play, "VILLAGE  ML READY", "TALK K N  A ENDING").unwrap();
    let _ = step_pair(None, &mut play, &mut probe, latest_ly);

    // 3. Stale invalidation + Start reset while holding Right (AwaitRelease gate + SRAM erase).
    play.gb.press_button(Right);
    probe.gb.press_button(Right);
    let reset = step_pair(Some(Start), &mut play, &mut probe, latest_ly);
    assert_eq!(reset.stage, 0);
    assert_eq!(reset.model_on, 0);
    assert_eq!(reset.lb_step, 0);
    assert_eq!(reset.lb_status, LB_STATUS_AUTH);
    for _ in 0..4 {
        let held = step_pair(None, &mut play, &mut probe, latest_ly);
        assert_eq!(held.stage, 0);
    }
    assert!(
        play.sram_bank0()[..SRAM_RECORD_LEN]
            .iter()
            .all(|&b| b == 0xff),
        "Start reset must erase canonical LW01 SRAM cleanly"
    );
    play.gb.release_button(Right);
    probe.gb.release_button(Right);
    let _ = step_pair(None, &mut play, &mut probe, latest_ly);
    check_lw_card(&play, "LOW WATER  ML OFF", "A GATE  TALK K N").unwrap();
}

pub fn verify() {
    let budget = measure_budget();
    assert!(budget.rom0_used <= 16_384, "ROM0 exceeded 16 KiB");
    assert!(budget.probe_rom0_used > budget.rom0_used);
    assert_eq!(budget.wram0_used, 46);
    assert_eq!(budget.wram_canon_runtime, 30);
    assert_eq!(budget.wram_ephemeral_ml, 16);
    assert_eq!(budget.scene_tiles, 32);
    assert_eq!(budget.font_tiles, 36);
    assert_eq!(budget.vram_tiles_bytes, 1_088);
    assert_eq!(budget.base_map_bytes, 280);
    assert_eq!(budget.weights_bytes, 28);

    let play_rom = fs::read(target_path("lowwater.gb")).unwrap();
    let play_sym = fs::read_to_string(target_path("lowwater.sym")).unwrap();
    let probe_rom = fs::read(target_path("lowwater_probe.gb")).unwrap();
    let probe_sym = fs::read_to_string(target_path("lowwater_probe.sym")).unwrap();
    let roms = RomBundle {
        play_rom: &play_rom,
        play_sym: &play_sym,
        probe_rom: &probe_rom,
        probe_sym: &probe_sym,
    };

    let mut latest_ly = 144u8;
    let mut scenes = Vec::new();
    let mut return_audio_by_gate = [None; 3];
    let mut arrival_audio_ref = None;
    let mut ending_audio_ref = None;

    for spec in HISTORIES {
        let off = run_history_route(spec, false, &roms, &mut latest_ly, true);
        let on = run_history_route(spec, true, &roms, &mut latest_ly, false);

        // Model-off == Model-on invariance across canonical state, map, SRAM, and APU audio.
        assert_eq!(off.ending_probe.canon_digest, on.ending_probe.canon_digest);
        assert_eq!(off.return_bg, on.return_bg);
        assert_eq!(
            off.ending_sram, on.ending_sram,
            "{} SRAM diverged between model-off and model-on",
            spec.label
        );
        assert_eq!(
            off.return_audio.pcm_hash, on.return_audio.pcm_hash,
            "{} APU PCM diverged between model-off and model-on",
            spec.label
        );
        assert_eq!(on.kit_lb_class, spec.id);
        assert_eq!(on.nell_lb_class, spec.id);

        if scenes.is_empty() {
            scenes.push(off.arrival_bg.clone());
        }
        scenes.push(off.return_bg.clone());
        arrival_audio_ref = Some(off.arrival_audio);
        return_audio_by_gate[usize::from(spec.gate)] = Some(off.return_audio);
        ending_audio_ref = Some(off.ending_audio);
    }

    // All 5 village scenes (Arrival + H0..H3) must be pairwise distinct BEFORE NPC explanation.
    for i in 0..scenes.len() {
        for j in (i + 1)..scenes.len() {
            assert_ne!(
                scenes[i], scenes[j],
                "village scenes {i} and {j} collapsed to identical pixels"
            );
        }
    }

    // 4-channel DMG APU checks: non-silent PCM, distinct Arrival / Ferry / Seeds / Ending signatures.
    let arr_a = arrival_audio_ref.unwrap();
    let ferry_a = return_audio_by_gate[usize::from(GATE_FERRY)].unwrap();
    let seeds_a = return_audio_by_gate[usize::from(GATE_SEEDS)].unwrap();
    let end_a = ending_audio_ref.unwrap();
    for (label, stats) in [
        ("arrival", arr_a),
        ("ferry", ferry_a),
        ("seeds", seeds_a),
        ("ending", end_a),
    ] {
        assert!(stats.buffers > 0, "{label} produced zero audio buffers");
        assert!(
            stats.nonzero_samples > 100,
            "{label} produced silent audio ({stats:?})"
        );
    }
    let audio_hashes: BTreeSet<u64> = [
        arr_a.pcm_hash,
        ferry_a.pcm_hash,
        seeds_a.pcm_hash,
        end_a.pcm_hash,
    ]
    .into_iter()
    .collect();
    assert_eq!(
        audio_hashes.len(),
        4,
        "4-channel DMG APU arrangements must produce 4 distinct PCM signatures"
    );
    assert!(
        end_a.mean_abs_milli < ferry_a.mean_abs_milli
            && end_a.mean_abs_milli < seeds_a.mean_abs_milli,
        "ending quiet-rest energy ({}) should sit below active Ferry ({}) and Seeds ({})",
        end_a.mean_abs_milli,
        ferry_a.mean_abs_milli,
        seeds_a.mean_abs_milli
    );

    verify_runtime_fail_closed(&roms, &mut latest_ly);

    println!(
        "lowwater: {} ROM0 B (probe {} B), {} WRAM0 B ({} canon + {} ML), {} VRAM tile B, 28 weight B, 4 histories off==on + MBC5 LW01 cold-boot PASS, 5 distinct scenes, 4 distinct APU arrangements (milli-abs arr={} ferry={} seeds={} end={}), worst LY {latest_ly}",
        budget.rom0_used,
        budget.probe_rom0_used,
        budget.wram0_used,
        budget.wram_canon_runtime,
        budget.wram_ephemeral_ml,
        budget.vram_tiles_bytes,
        arr_a.mean_abs_milli,
        ferry_a.mean_abs_milli,
        seeds_a.mean_abs_milli,
        end_a.mean_abs_milli,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowwater_budget_and_full_dmg_replay() {
        verify();
    }

    #[test]
    fn planted_fault_negative_controls_fail_closed() {
        let play_rom = fs::read(target_path("lowwater.gb")).unwrap();
        let play_sym = fs::read_to_string(target_path("lowwater.sym")).unwrap();
        let probe_rom = fs::read(target_path("lowwater_probe.gb")).unwrap();
        let probe_sym = fs::read_to_string(target_path("lowwater_probe.sym")).unwrap();

        // Planted fault 1: corrupt Class 0 weights in LookbackWeights (negate w0, w1)
        // and verify SM83 look-back class diverges from Rust oracle (H0 expects class 0).
        let mut bad_w_play = play_rom.clone();
        let mut bad_w_probe = probe_rom.clone();
        let w_play = sym_addr(&play_sym, "LookbackWeights");
        let w_probe = sym_addr(&probe_sym, "LookbackWeights");
        for (rom, off) in [(&mut bad_w_play, w_play), (&mut bad_w_probe, w_probe)] {
            rom[off] = (-3i8) as u8;
            rom[off + 1] = (-2i8) as u8;
        }
        let bad_w_bundle = RomBundle {
            play_rom: &bad_w_play,
            play_sym: &play_sym,
            probe_rom: &bad_w_probe,
            probe_sym: &probe_sym,
        };
        let mut ly = 144;
        let caught_weights = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_history_route(HISTORIES[0], true, &bad_w_bundle, &mut ly, false);
        }));
        assert!(
            caught_weights.is_err(),
            "corrupted LookbackWeights must fail SM83-vs-Rust parity"
        );

        // Planted fault 2: disable CancelLookback with `ret` ($c9) and verify 1-frame B-cancel fails.
        let mut bad_c_play = play_rom.clone();
        let mut bad_c_probe = probe_rom.clone();
        bad_c_play[sym_addr(&play_sym, "CancelLookback")] = 0xc9;
        bad_c_probe[sym_addr(&probe_sym, "CancelLookback")] = 0xc9;
        let bad_c_bundle = RomBundle {
            play_rom: &bad_c_play,
            play_sym: &play_sym,
            probe_rom: &bad_c_probe,
            probe_sym: &probe_sym,
        };
        let mut ly2 = 144;
        let caught_cancel = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            verify_runtime_fail_closed(&bad_c_bundle, &mut ly2);
        }));
        assert!(
            caught_cancel.is_err(),
            "disabled CancelLookback must fail 1-frame B-cancel check"
        );

        // Planted fault 3: patch SaveSram to write ModelOn instead of Visits,
        // proving model-off == model-on SRAM invariance catches ephemeral ML leaks into SRAM!
        let mut bad_s_play = play_rom.clone();
        let mut bad_s_probe = probe_rom.clone();
        let visits_addr = sym_addr(&play_sym, "Visits") as u16;
        let model_addr = sym_addr(&play_sym, "ModelOn") as u16;
        let visits_ld = [0xfa, visits_addr as u8, (visits_addr >> 8) as u8];
        let model_ld = [0xfa, model_addr as u8, (model_addr >> 8) as u8];
        for (rom, sym) in [(&mut bad_s_play, &play_sym), (&mut bad_s_probe, &probe_sym)] {
            let start = sym_addr(sym, "SaveSram");
            let end = sym_addr(sym, "EraseSram");
            let pos = rom[start..end]
                .windows(3)
                .position(|w| w == visits_ld)
                .expect("ld a, [Visits] inside SaveSram");
            rom[start + pos..start + pos + 3].copy_from_slice(&model_ld);
        }
        let bad_s_bundle = RomBundle {
            play_rom: &bad_s_play,
            play_sym: &play_sym,
            probe_rom: &bad_s_probe,
            probe_sym: &probe_sym,
        };
        let mut ly3 = 144;
        let off = run_history_route(HISTORIES[0], false, &bad_s_bundle, &mut ly3, false);
        let on_caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_history_route(HISTORIES[0], true, &bad_s_bundle, &mut ly3, false)
        }));
        assert!(
            on_caught.is_err() || off.ending_sram != on_caught.unwrap().ending_sram,
            "ephemeral ML byte leaked into SRAM must fail invariance check"
        );

        // Planted fault 4: flip 1 pixel in Window card and verify card checker rejects it.
        let mut bad_win = LwRun::load("lowwater");
        bad_win.frames(4);
        assert!(check_lw_card(&bad_win, "LOW WATER  ML OFF", "A GATE  TALK K N").is_ok());
        bad_win.screen.0[120 * 160 + 8] ^= 1;
        assert!(check_lw_card(&bad_win, "LOW WATER  ML OFF", "A GATE  TALK K N").is_err());
    }
}
