//! Low Water DMG: Chapter 1 reference oracle, versioned LW_CARD_V1 look-back
//! contract, SM83-exact integer scorer, MBC5 LW01 battery SRAM layout, and
//! stock Original Game Boy (DMG) 8 KiB WRAM budget verification (#4).
//!
//! Pure Rust standard library implementation with zero external dependencies.
//! Matches `asm/lowwater.asm` bit-for-bit on canonical state, canonical digest,
//! signed integer look-back scoring, and 12-byte MBC5 battery SRAM layout.
//!
//! Tier disclosure: host integer oracle and static DMG budget checks here;
//! `replay/src/lowwater.rs` adds headless `gameboy_core 0.3.3` skip-boot DMG
//! replay (160x144 PPU, 4-channel APU, MBC5 SRAM cold boot, and VBlank LY
//! telemetry). No second emulator, stock DMG boot ROM pass, human blind
//! comparison, or physical DMG hardware pass is claimed.

pub const DMG_WRAM_BYTES: usize = 8 * 1024;
pub const DMG_VRAM_BYTES: usize = 8 * 1024;
pub const DMG_ROM_BYTES: usize = 32 * 1024;
pub const MBC5_SRAM_BYTES: usize = 8 * 1024;

pub const CARD_VERSION: u8 = 1;
pub const MAX_DMG_LINE_COLS: usize = 18;
pub const HISTORY_COUNT: usize = 4;
pub const LOOKBACK_CLASSES: usize = 4;
pub const LOOKBACK_FEATURES: usize = 6;
pub const LOOKBACK_STEPS: u8 = 3;
pub const LOOKBACK_ABSTAIN_THRESHOLD: i16 = 8;

/// Canonical chapter stages (0..=5).
pub const STAGE_ARRIVAL: u8 = 0;
pub const STAGE_CROSSING: u8 = 1;
pub const STAGE_GATE: u8 = 2;
pub const STAGE_AID: u8 = 3;
pub const STAGE_RETURN: u8 = 4;
pub const STAGE_ENDING: u8 = 5;

/// Three named Low Water chapter verbs recorded as witnessed event 1.
pub const EVENT1_NONE: u8 = 0;
pub const EVENT1_BRACE: u8 = 1;
pub const EVENT1_RELAY: u8 = 2;
pub const EVENT1_ANCHOR: u8 = 3;

/// Choice 1 (Sluice Gate) and promise IDs.
pub const GATE_NONE: u8 = 0;
pub const GATE_FERRY: u8 = 1;
pub const GATE_SEEDS: u8 = 2;

/// Choice 2 (Aid for the losing side, with real cost or delay).
pub const AID_NONE: u8 = 0;
pub const AID_LENT: u8 = 1; // Reserve: -2 supply (6 -> 4)
pub const AID_KEPT: u8 = 2; // Convoy:  +2 delay  (0 -> 2)

/// Canonical witness bitmask.
pub const WITNESS_DOCK: u8 = 1 << 0;
pub const WITNESS_BEDS: u8 = 1 << 1;
pub const WITNESS_CROSS: u8 = 1 << 2;

/// Villager IDs for the two authored village topics.
pub const VILLAGER_KIT: u8 = 0;
pub const VILLAGER_NELL: u8 = 1;

/// Ephemeral look-back status codes (never written to canonical state or SRAM).
pub const LB_STATUS_AUTH: u8 = 0;
pub const LB_STATUS_STEP: u8 = 1;
pub const LB_STATUS_MLOK: u8 = 2;
pub const LB_STATUS_LATE: u8 = 3;
pub const LB_STATUS_ABST: u8 = 4;
pub const LB_STATUS_CANC: u8 = 5;

/// 12-byte canonical MBC5 battery SRAM record magic (`LW01`).
pub const SRAM_MAGIC: [u8; 4] = *b"LW01";
pub const SRAM_RECORD_LEN: usize = 12;

/// Packed ROM0 signed 8-bit weights matching `LookbackWeights` in `asm/lowwater.asm`.
/// Layout per class: `[w0_gate, w1_aid, w2_villager, w3_event1, w4_witness, w5_seed, bias]`.
pub const LOOKBACK_WEIGHTS: [[i8; LOOKBACK_FEATURES + 1]; LOOKBACK_CLASSES] = [
    [3, 2, 1, 1, 1, 0, 1],    // Class 0: Ferry + Lent
    [3, -2, 1, 1, 1, 0, 1],   // Class 1: Ferry + Kept
    [-3, 2, -1, 1, 1, 0, 1],  // Class 2: Seeds + Lent
    [-3, -2, -1, 1, 1, 0, 1], // Class 3: Seeds + Kept
];

/// Four-channel DMG APU song arrangement IDs.
pub const SONG_ARRIVAL: u8 = 0;
pub const SONG_FERRY: u8 = 1;
pub const SONG_SEEDS: u8 = 2;
pub const SONG_ENDING: u8 = 3;

/// Versioned 8-byte state card (`LW_CARD_V1`) exposed read-only to the optional
/// SM83 look-back job. Parity with Tokens4NES #128.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookbackCard {
    pub version: u8,
    pub gate: u8,
    pub aid: u8,
    pub witness_mask: u8,
    pub promise_id: u8,
    pub villager_id: u8,
    pub revision_seq: u16,
}

impl LookbackCard {
    pub fn to_bytes(self) -> [u8; 8] {
        let rev = self.revision_seq.to_le_bytes();
        [
            self.version,
            self.gate,
            self.aid,
            self.witness_mask,
            self.promise_id,
            self.villager_id,
            rev[0],
            rev[1],
        ]
    }

    pub fn is_grounded(self) -> bool {
        self.version == CARD_VERSION
            && (self.gate == GATE_FERRY || self.gate == GATE_SEEDS)
            && (self.aid == AID_LENT || self.aid == AID_KEPT)
            && (self.witness_mask & WITNESS_CROSS) != 0
            && self.promise_id == self.gate
            && self.villager_id <= VILLAGER_NELL
    }

    /// Lightweight 16-bit FNV-style card digest for host cache binding.
    pub fn card_digest(self) -> u16 {
        let mut h: u16 = 0x811C;
        for b in self.to_bytes() {
            h ^= u16::from(b);
            h = h.wrapping_mul(0x0193);
        }
        h
    }
}

/// Canonical Low Water DMG Chapter 1 world state (100% deterministic, model-free).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LowWaterState {
    pub stage: u8,
    pub event1: u8,
    pub gate: u8,
    pub aid: u8,
    pub witness_mask: u8,
    pub promise_id: u8,
    pub supply: u8,
    pub delay: u8,
    pub retries: u8,
    pub ending_reached: u8,
    pub visits: u8,
    pub revision_seq: u16,
}

impl Default for LowWaterState {
    fn default() -> Self {
        Self::new()
    }
}

impl LowWaterState {
    pub fn new() -> Self {
        Self {
            stage: STAGE_ARRIVAL,
            event1: EVENT1_NONE,
            gate: GATE_NONE,
            aid: AID_NONE,
            witness_mask: 0,
            promise_id: GATE_NONE,
            supply: 6,
            delay: 0,
            retries: 0,
            ending_reached: 0,
            visits: 0,
            revision_seq: 1,
        }
    }

    pub fn canonical_bytes(self) -> [u8; 10] {
        [
            self.stage,
            self.event1,
            self.gate,
            self.aid,
            self.witness_mask,
            self.promise_id,
            self.supply,
            self.delay,
            self.retries,
            self.ending_reached,
        ]
    }

    /// Exact 8-bit rolling digest matching `CanonDigest` in `asm/lowwater.asm`.
    pub fn sm83_canon_digest(self) -> u8 {
        let mut acc: u8 = 0x5A;
        for b in self.canonical_bytes() {
            acc = acc.rotate_left(1).wrapping_add(b) ^ 0xA5;
        }
        acc
    }

    /// Active canonical history ID (`0..=3`), or `None` before Gate + Aid are set.
    pub fn history_id(self) -> Option<u8> {
        match (self.gate, self.aid) {
            (GATE_FERRY, AID_LENT) => Some(0),
            (GATE_FERRY, AID_KEPT) => Some(1),
            (GATE_SEEDS, AID_LENT) => Some(2),
            (GATE_SEEDS, AID_KEPT) => Some(3),
            _ => None,
        }
    }

    /// Four-channel DMG APU arrangement ID driven strictly by canonical state.
    pub fn song_id(self) -> u8 {
        if self.ending_reached != 0 {
            SONG_ENDING
        } else if self.gate == GATE_FERRY {
            SONG_FERRY
        } else if self.gate == GATE_SEEDS {
            SONG_SEEDS
        } else {
            SONG_ARRIVAL
        }
    }

    pub fn card_for(self, villager_id: u8) -> LookbackCard {
        LookbackCard {
            version: CARD_VERSION,
            gate: self.gate,
            aid: self.aid,
            witness_mask: self.witness_mask,
            promise_id: self.promise_id,
            villager_id,
            revision_seq: self.revision_seq,
        }
    }

    pub fn slip_crossing(&mut self) {
        if self.stage <= STAGE_CROSSING {
            self.stage = STAGE_CROSSING;
            if self.retries < 15 {
                self.retries += 1;
            }
        }
    }

    pub fn resolve_crossing(&mut self, verb: u8) {
        assert!((EVENT1_BRACE..=EVENT1_ANCHOR).contains(&verb));
        if self.stage <= STAGE_CROSSING {
            self.event1 = verb;
            self.witness_mask |= WITNESS_CROSS;
            self.stage = STAGE_GATE;
        }
    }

    pub fn choose_gate(&mut self, gate: u8) {
        assert!(gate == GATE_FERRY || gate == GATE_SEEDS);
        if self.stage == STAGE_GATE {
            self.gate = gate;
            self.promise_id = gate;
            self.stage = STAGE_AID;
            self.revision_seq = self.revision_seq.wrapping_add(1);
        }
    }

    pub fn choose_aid(&mut self, aid: u8) {
        assert!(aid == AID_LENT || aid == AID_KEPT);
        if self.stage == STAGE_AID {
            self.aid = aid;
            if aid == AID_LENT {
                self.supply = 4;
                self.delay = 0;
            } else {
                self.supply = 6;
                self.delay = 2;
            }
            self.stage = STAGE_RETURN;
            self.revision_seq = self.revision_seq.wrapping_add(1);
        }
    }

    pub fn talk_villager(&mut self, villager_id: u8) {
        if villager_id == VILLAGER_KIT {
            self.witness_mask |= WITNESS_DOCK;
        } else if villager_id == VILLAGER_NELL {
            self.witness_mask |= WITNESS_BEDS;
        }
    }

    pub fn commit_ending(&mut self) {
        if self.stage == STAGE_RETURN {
            self.ending_reached = 1;
            self.stage = STAGE_ENDING;
            self.revision_seq = self.revision_seq.wrapping_add(1);
        }
    }

    /// Encode canonical state into the exact 12-byte MBC5 battery SRAM record
    /// (`$A000..$A00B`, `LW01`). Never writes generated prose or look-back state.
    pub fn encode_sram(self) -> [u8; SRAM_RECORD_LEN] {
        let packed = (self.promise_id & 0x03)
            | ((self.ending_reached & 0x01) << 2)
            | ((self.retries & 0x0f) << 4);
        let mut rec = [0u8; SRAM_RECORD_LEN];
        rec[0..4].copy_from_slice(&SRAM_MAGIC);
        rec[4] = self.stage;
        rec[5] = self.event1;
        rec[6] = self.gate;
        rec[7] = self.aid;
        rec[8] = self.witness_mask;
        rec[9] = packed;
        rec[10] = self.visits;
        let sum = rec[0..11].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        rec[11] = sum ^ 0x5A;
        rec
    }

    /// Decode a 12-byte MBC5 battery SRAM record (`LW01`), rejecting bad magic,
    /// checksum mismatch, or out-of-range canonical fields.
    pub fn decode_sram(rec: &[u8; SRAM_RECORD_LEN]) -> Result<Self, &'static str> {
        if rec[0..4] != SRAM_MAGIC {
            return Err("missing LW01 SRAM magic");
        }
        let sum = rec[0..11].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        if (sum ^ 0x5A) != rec[11] {
            return Err("LW01 SRAM checksum mismatch");
        }
        let stage = rec[4];
        let event1 = rec[5];
        let gate = rec[6];
        let aid = rec[7];
        let witness_mask = rec[8];
        let packed = rec[9];
        let visits = rec[10];
        let promise_id = packed & 0x03;
        let ending_reached = (packed >> 2) & 0x01;
        let retries = (packed >> 4) & 0x0f;
        if stage > STAGE_ENDING || event1 > EVENT1_ANCHOR || gate > GATE_SEEDS || aid > AID_KEPT {
            return Err("invalid canonical field in LW01 SRAM");
        }
        let (supply, delay) = match aid {
            AID_LENT => (4, 0),
            AID_KEPT => (6, 2),
            _ => (6, 0),
        };
        Ok(Self {
            stage,
            event1,
            gate,
            aid,
            witness_mask,
            promise_id,
            supply,
            delay,
            retries,
            ending_reached,
            visits,
            revision_seq: 1,
        })
    }
}

/// Result of the SM83-exact integer look-back scorer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LookbackScore {
    pub scores: [i16; LOOKBACK_CLASSES],
    pub best_class: u8,
    pub best_score: i16,
    pub status: u8,
}

/// Build the 6 signed 8-bit features from read-only `LW_CARD_V1` + `event1` + `seed`.
pub fn lookback_features(card: LookbackCard, event1: u8, seed: u8) -> [i8; LOOKBACK_FEATURES] {
    let x0 = match card.gate {
        GATE_FERRY => 2,
        GATE_SEEDS => -2,
        _ => 0,
    };
    let x1 = match card.aid {
        AID_LENT => 2,
        AID_KEPT => -2,
        _ => 0,
    };
    let x2 = if card.villager_id == VILLAGER_KIT {
        2
    } else {
        -2
    };
    let x3 = (event1 & 0x03) as i8;
    let x4 = (card.witness_mask & 0x03) as i8;
    let x5 = if (seed & 1) == 0 { 1 } else { -1 };
    [x0, x1, x2, x3, x4, x5]
}

/// Signed 8x8 -> 16-bit integer dot-product look-back scorer matching
/// `ScoreLookbackClass` and `MulS8` in `asm/lowwater.asm` bit-for-bit.
pub fn score_lookback_sm83(card: LookbackCard, event1: u8, seed: u8) -> LookbackScore {
    let features = lookback_features(card, event1, seed);
    let mut scores = [0i16; LOOKBACK_CLASSES];
    let mut best_class = 0u8;
    let mut best_score = i16::MIN;

    for (cls, row) in LOOKBACK_WEIGHTS.iter().enumerate() {
        let mut acc = i16::from(row[LOOKBACK_FEATURES]);
        for i in 0..LOOKBACK_FEATURES {
            acc = acc.wrapping_add(i16::from(row[i]) * i16::from(features[i]));
        }
        scores[cls] = acc;
        if acc > best_score {
            best_score = acc;
            best_class = cls as u8;
        }
    }

    let status = if card.is_grounded() && best_score >= LOOKBACK_ABSTAIN_THRESHOLD {
        LB_STATUS_MLOK
    } else {
        LB_STATUS_ABST
    };

    LookbackScore {
        scores,
        best_class,
        best_score,
        status,
    }
}

/// Arm 1: Static authored baseline (depends only on gate choice).
pub fn static_authored_line(card: LookbackCard) -> &'static str {
    if card.gate == GATE_FERRY {
        "FERRY MADE IT BACK"
    } else {
        "SEED BEDS STAY DRY"
    }
}

/// Arm 2: Strong authored recombination control (8/8 distinct lines across
/// villager x gate x aid, <= 18 uppercase DMG columns, zero wait, default).
pub fn authored_recombination_line(card: LookbackCard) -> &'static str {
    match (card.villager_id, card.gate, card.aid) {
        (VILLAGER_KIT, GATE_FERRY, AID_LENT) => "THREE HOME BY LAMP",
        (VILLAGER_KIT, GATE_FERRY, AID_KEPT) => "THREE HOME IN DARK",
        (VILLAGER_KIT, GATE_SEEDS, AID_LENT) => "FERRY HELD BY LAMP",
        (VILLAGER_KIT, GATE_SEEDS, AID_KEPT) => "LONG ROW NO LAMP",
        (VILLAGER_NELL, GATE_FERRY, AID_LENT) => "HALF ROW BY LAMP",
        (VILLAGER_NELL, GATE_FERRY, AID_KEPT) => "HALF ROW IN DARK",
        (VILLAGER_NELL, GATE_SEEDS, AID_LENT) => "BEDS DRY LAMP SENT",
        _ => "BEDS DRY FERRY FAR",
    }
}

/// Arm 3: Validated native SM83 look-back line for `(villager_id, class_id)`.
pub fn sm83_lookback_line(villager_id: u8, class_id: u8) -> &'static str {
    match (villager_id, class_id & 3) {
        (VILLAGER_KIT, 0) => "LAMP KEPT OUR OARS",
        (VILLAGER_KIT, 1) => "DARK WATER WE MADE",
        (VILLAGER_KIT, 2) => "YOUR LAMP HELD BAY",
        (VILLAGER_KIT, _) => "WE WAITED OUT TIDE",
        (VILLAGER_NELL, 0) => "LAMP SAVED MY ROWS",
        (VILLAGER_NELL, 1) => "COLD MUD HALF CROP",
        (VILLAGER_NELL, 2) => "DRY FURROWS SHARED",
        _ => "DRY CROP QUIET BAY",
    }
}

/// Fail-closed validator rejecting lines that exceed 18 DMG columns, use
/// unsupported characters, issue state-change directives, or contradict
/// canonical gate/aid world state.
pub fn validate_candidate_line(card: LookbackCard, line: &str) -> Result<(), String> {
    if line.is_empty() || line.len() > MAX_DMG_LINE_COLS {
        return Err(format!(
            "line length {} outside 1..={MAX_DMG_LINE_COLS}",
            line.len()
        ));
    }
    if !line
        .bytes()
        .all(|b| b == b' ' || b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err("line contains non-DMG font character".into());
    }
    if line.contains("SET ") || line.contains("GIVE ") || line.contains("SAVE ") {
        return Err("candidate attempted state-mutation directive".into());
    }
    if card.gate == GATE_SEEDS && line.contains("THREE HOME") {
        return Err("world-state violation: claimed THREE HOME when SEEDS chosen".into());
    }
    if card.gate == GATE_FERRY && line.contains("BEDS DRY") {
        return Err("world-state violation: claimed BEDS DRY when FERRY chosen".into());
    }
    if card.aid == AID_KEPT && (line.contains("BY LAMP") || line.contains("LAMP SENT")) {
        return Err("world-state violation: claimed LAMP LENT when lamp was kept".into());
    }
    Ok(())
}

/// Ephemeral cached look-back entry (never persisted to SRAM).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedLookback {
    pub card_digest: u16,
    pub revision_seq: u16,
    pub class_id: u8,
    pub line: String,
}

/// Resolve dialogue line for a villager talk event enforcing all 5 fail-closed
/// look-back rules (model-off, cancel, late return, stale revision, validation).
pub fn resolve_dialogue_line(
    card: LookbackCard,
    model_on: bool,
    cancelled: bool,
    arrived_in_time: bool,
    cached: Option<&CachedLookback>,
) -> (u8, String) {
    if !model_on {
        return (
            LB_STATUS_AUTH,
            authored_recombination_line(card).to_string(),
        );
    }
    if cancelled {
        return (
            LB_STATUS_CANC,
            authored_recombination_line(card).to_string(),
        );
    }
    if !arrived_in_time {
        return (
            LB_STATUS_LATE,
            authored_recombination_line(card).to_string(),
        );
    }
    if let Some(entry) = cached
        && card.is_grounded()
        && entry.revision_seq == card.revision_seq
        && entry.card_digest == card.card_digest()
        && validate_candidate_line(card, &entry.line).is_ok()
    {
        return (LB_STATUS_MLOK, entry.line.clone());
    }
    (
        LB_STATUS_ABST,
        authored_recombination_line(card).to_string(),
    )
}

/// Stock Original Game Boy (DMG) memory budget profile vs separate CGB profile
/// and negative over-budget comparator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DmgBudgetProfile {
    pub name: &'static str,
    pub dmg_stock: bool,
    pub rom_used: usize,
    pub vram_tiles_bytes: usize,
    pub wram_canon_bytes: usize,
    pub wram_ephemeral_ml_bytes: usize,
    pub wram_stack_bytes: usize,
    pub wram_extra_scratch_bytes: usize,
    pub sram_canon_bytes: usize,
    pub sram_prose_bytes: usize,
    pub rom_weights_bytes: usize,
}

impl DmgBudgetProfile {
    pub fn total_wram(self) -> usize {
        self.wram_canon_bytes
            + self.wram_ephemeral_ml_bytes
            + self.wram_stack_bytes
            + self.wram_extra_scratch_bytes
    }

    pub fn validate_dmg_stock(self) -> Result<usize, &'static str> {
        if !self.dmg_stock {
            return Err("separate CGB profile is not stock DMG evidence");
        }
        if self.rom_used > DMG_ROM_BYTES {
            return Err("exceeds 32 KiB ROM budget");
        }
        if self.vram_tiles_bytes > DMG_VRAM_BYTES {
            return Err("exceeds stock DMG 8 KiB VRAM");
        }
        if self.sram_canon_bytes > MBC5_SRAM_BYTES {
            return Err("exceeds 8 KiB MBC5 cartridge RAM");
        }
        if self.sram_prose_bytes != 0 {
            return Err("generated prose must never be written to battery SRAM");
        }
        let wram = self.total_wram();
        if wram > DMG_WRAM_BYTES {
            return Err("exceeds stock DMG 8192 B WRAM");
        }
        Ok(DMG_WRAM_BYTES - wram)
    }
}

/// Reference budget profiles anchored to the assembled `asm/lowwater.asm` layout.
pub fn dmg_budget_profiles(
    measured_rom0: usize,
    measured_vram_tiles: usize,
) -> [DmgBudgetProfile; 4] {
    [
        DmgBudgetProfile {
            name: "DMG_STOCK_OFF",
            dmg_stock: true,
            rom_used: measured_rom0,
            vram_tiles_bytes: measured_vram_tiles,
            wram_canon_bytes: 30,
            wram_ephemeral_ml_bytes: 0,
            wram_stack_bytes: 12,
            wram_extra_scratch_bytes: 0,
            sram_canon_bytes: SRAM_RECORD_LEN,
            sram_prose_bytes: 0,
            rom_weights_bytes: 0,
        },
        DmgBudgetProfile {
            name: "DMG_STOCK_ML",
            dmg_stock: true,
            rom_used: measured_rom0,
            vram_tiles_bytes: measured_vram_tiles,
            wram_canon_bytes: 30,
            wram_ephemeral_ml_bytes: 16,
            wram_stack_bytes: 12,
            wram_extra_scratch_bytes: 0,
            sram_canon_bytes: SRAM_RECORD_LEN,
            sram_prose_bytes: 0,
            rom_weights_bytes: LOOKBACK_CLASSES * (LOOKBACK_FEATURES + 1),
        },
        DmgBudgetProfile {
            name: "CGB_SEPARATE",
            dmg_stock: false,
            rom_used: measured_rom0,
            vram_tiles_bytes: measured_vram_tiles,
            wram_canon_bytes: 30,
            wram_ephemeral_ml_bytes: 16,
            wram_stack_bytes: 12,
            wram_extra_scratch_bytes: 0,
            sram_canon_bytes: SRAM_RECORD_LEN,
            sram_prose_bytes: 0,
            rom_weights_bytes: LOOKBACK_CLASSES * (LOOKBACK_FEATURES + 1),
        },
        DmgBudgetProfile {
            name: "DMG_OVERSIZED_WRAM",
            dmg_stock: true,
            rom_used: measured_rom0,
            vram_tiles_bytes: measured_vram_tiles,
            wram_canon_bytes: 30,
            wram_ephemeral_ml_bytes: 16,
            wram_stack_bytes: 12,
            wram_extra_scratch_bytes: 8_448,
            sram_canon_bytes: SRAM_RECORD_LEN,
            sram_prose_bytes: 0,
            rom_weights_bytes: LOOKBACK_CLASSES * (LOOKBACK_FEATURES + 1),
        },
    ]
}

/// Canonical Chapter 1 route description for one of the four histories `H0..H3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryReceipt {
    pub history_id: u8,
    pub label: &'static str,
    pub verb: u8,
    pub gate: u8,
    pub aid: u8,
    pub canon_digest: u8,
    pub song_id_return: u8,
    pub song_id_ending: u8,
    pub kit_recomb: &'static str,
    pub nell_recomb: &'static str,
    pub kit_lb_class: u8,
    pub nell_lb_class: u8,
    pub kit_lb_line: &'static str,
    pub nell_lb_line: &'static str,
    pub sram_record: [u8; SRAM_RECORD_LEN],
}

/// Run all four canonical Chapter 1 histories (`H0..H3`) through the reference
/// state machine (including crossing slip retry, verb choice, gate, aid, return
/// topics, look-back scoring, ending, and SRAM save/decode).
pub fn run_all_histories() -> [HistoryReceipt; HISTORY_COUNT] {
    let routes = [
        (0u8, "H0_FERRY_LENT", EVENT1_BRACE, GATE_FERRY, AID_LENT),
        (1u8, "H1_FERRY_KEPT", EVENT1_RELAY, GATE_FERRY, AID_KEPT),
        (2u8, "H2_SEEDS_LENT", EVENT1_ANCHOR, GATE_SEEDS, AID_LENT),
        (3u8, "H3_SEEDS_KEPT", EVENT1_RELAY, GATE_SEEDS, AID_KEPT),
    ];

    routes.map(|(history_id, label, verb, gate, aid)| {
        let mut st = LowWaterState::new();
        st.slip_crossing();
        st.resolve_crossing(verb);
        st.choose_gate(gate);
        st.choose_aid(aid);
        let song_id_return = st.song_id();
        st.talk_villager(VILLAGER_KIT);
        let kit_card = st.card_for(VILLAGER_KIT);
        let kit_score = score_lookback_sm83(kit_card, st.event1, 0);
        assert_eq!(kit_score.status, LB_STATUS_MLOK);
        st.talk_villager(VILLAGER_NELL);
        let nell_card = st.card_for(VILLAGER_NELL);
        let nell_score = score_lookback_sm83(nell_card, st.event1, 0);
        assert_eq!(nell_score.status, LB_STATUS_MLOK);
        st.commit_ending();
        let song_id_ending = st.song_id();
        let sram_record = st.encode_sram();
        let decoded = LowWaterState::decode_sram(&sram_record).expect("valid LW01 SRAM");
        assert_eq!(decoded.sm83_canon_digest(), st.sm83_canon_digest());
        assert_eq!(decoded.history_id(), Some(history_id));

        HistoryReceipt {
            history_id,
            label,
            verb,
            gate,
            aid,
            canon_digest: st.sm83_canon_digest(),
            song_id_return,
            song_id_ending,
            kit_recomb: authored_recombination_line(kit_card),
            nell_recomb: authored_recombination_line(nell_card),
            kit_lb_class: kit_score.best_class,
            nell_lb_class: nell_score.best_class,
            kit_lb_line: sm83_lookback_line(VILLAGER_KIT, kit_score.best_class),
            nell_lb_line: sm83_lookback_line(VILLAGER_NELL, nell_score.best_class),
            sram_record,
        }
    })
}

/// Verify the 3-arm comparison and all 5 fail-closed look-back fixtures.
pub fn verify_lookback_contract() -> Result<(), String> {
    let mut distinct_recomb = std::collections::BTreeSet::new();
    let mut distinct_lb = std::collections::BTreeSet::new();

    for villager in [VILLAGER_KIT, VILLAGER_NELL] {
        for gate in [GATE_FERRY, GATE_SEEDS] {
            for aid in [AID_LENT, AID_KEPT] {
                let card = LookbackCard {
                    version: CARD_VERSION,
                    gate,
                    aid,
                    witness_mask: WITNESS_DOCK | WITNESS_BEDS | WITNESS_CROSS,
                    promise_id: gate,
                    villager_id: villager,
                    revision_seq: 3,
                };
                let recomb = authored_recombination_line(card);
                validate_candidate_line(card, recomb)?;
                validate_candidate_line(card, static_authored_line(card))?;
                distinct_recomb.insert(recomb);

                let score = score_lookback_sm83(card, EVENT1_BRACE, 0);
                if score.status != LB_STATUS_MLOK {
                    return Err(format!("expected MLOK for grounded card {card:?}"));
                }
                let lb = sm83_lookback_line(villager, score.best_class);
                validate_candidate_line(card, lb)?;
                distinct_lb.insert(lb);
            }
        }
    }
    if distinct_recomb.len() != 8 {
        return Err(format!(
            "authored recombination collapsed: {}/8 distinct",
            distinct_recomb.len()
        ));
    }
    if distinct_lb.len() != 8 {
        return Err(format!(
            "look-back lines collapsed: {}/8 distinct",
            distinct_lb.len()
        ));
    }

    let card = LookbackCard {
        version: CARD_VERSION,
        gate: GATE_FERRY,
        aid: AID_LENT,
        witness_mask: WITNESS_DOCK | WITNESS_CROSS,
        promise_id: GATE_FERRY,
        villager_id: VILLAGER_KIT,
        revision_seq: 3,
    };
    let valid_cache = CachedLookback {
        card_digest: card.card_digest(),
        revision_seq: card.revision_seq,
        class_id: 0,
        line: sm83_lookback_line(VILLAGER_KIT, 0).to_string(),
    };

    // Fixture 1: Model-off (default) serves authored recombination immediately.
    let (st_off, line_off) = resolve_dialogue_line(card, false, false, true, Some(&valid_cache));
    if st_off != LB_STATUS_AUTH || line_off != authored_recombination_line(card) {
        return Err("fixture 1 (model-off) failed".into());
    }

    // Fixture 2: Late return serves authored recombination immediately (zero wait).
    let (st_late, line_late) = resolve_dialogue_line(card, true, false, false, Some(&valid_cache));
    if st_late != LB_STATUS_LATE || line_late != authored_recombination_line(card) {
        return Err("fixture 2 (late return) failed".into());
    }

    // Fixture 3: B-cancel falls back immediately to authored recombination.
    let (st_canc, line_canc) = resolve_dialogue_line(card, true, true, true, Some(&valid_cache));
    if st_canc != LB_STATUS_CANC || line_canc != authored_recombination_line(card) {
        return Err("fixture 3 (B-cancel) failed".into());
    }

    // Fixture 4: Stale-history invalidation after gate/revision change.
    let changed_card = LookbackCard {
        gate: GATE_SEEDS,
        promise_id: GATE_SEEDS,
        revision_seq: card.revision_seq + 1,
        ..card
    };
    let (st_stale, line_stale) =
        resolve_dialogue_line(changed_card, true, false, true, Some(&valid_cache));
    if st_stale != LB_STATUS_ABST || line_stale != authored_recombination_line(changed_card) {
        return Err("fixture 4 (stale invalidation) failed".into());
    }

    // Fixture 5: World-state contradiction & directive rejection + ungrounded abstain.
    let bad_contradiction = CachedLookback {
        card_digest: card.card_digest(),
        revision_seq: card.revision_seq,
        class_id: 2,
        line: "BEDS DRY LAMP SENT".to_string(),
    };
    let (st_bad, _) = resolve_dialogue_line(card, true, false, true, Some(&bad_contradiction));
    if st_bad != LB_STATUS_ABST {
        return Err("fixture 5a (world-state contradiction) was not rejected".into());
    }
    if validate_candidate_line(card, "SET GATE SEEDS").is_ok() {
        return Err("fixture 5b (state-change directive) was not rejected".into());
    }
    let ungrounded = LookbackCard {
        gate: GATE_NONE,
        aid: AID_NONE,
        witness_mask: 0,
        promise_id: GATE_NONE,
        ..card
    };
    if score_lookback_sm83(ungrounded, EVENT1_NONE, 0).status != LB_STATUS_ABST {
        return Err("fixture 5c (ungrounded scorer) did not abstain".into());
    }

    Ok(())
}

/// Produce a deterministic plain-ASCII receipt summary for `rom lowwater`.
pub fn format_cli_report() -> Result<String, String> {
    verify_lookback_contract()?;
    let histories = run_all_histories();
    let profiles = dmg_budget_profiles(5_442, 1_088);

    let mut out = String::new();
    out.push_str("Low Water DMG Chapter 1 reference oracle and stock DMG budget (#4)\n");
    out.push_str("Tier: host integer oracle + static DMG 8 KiB WRAM budget (no hardware claim)\n");
    out.push_str("Profiles:\n");
    for p in profiles {
        match p.validate_dmg_stock() {
            Ok(free) => out.push_str(&format!(
                "  {} | DMG=true | WRAM={}/{} B (free {} B) | weights={} B | SRAM_prose={} B | PASS\n",
                p.name,
                p.total_wram(),
                DMG_WRAM_BYTES,
                free,
                p.rom_weights_bytes,
                p.sram_prose_bytes
            )),
            Err(reason) => out.push_str(&format!(
                "  {} | DMG={} | WRAM={}/{} B | REJECTED ({reason})\n",
                p.name,
                p.dmg_stock,
                p.total_wram(),
                DMG_WRAM_BYTES
            )),
        }
    }
    out.push_str("Histories (model-off == model-on canonical state + LW01 SRAM):\n");
    for h in histories {
        out.push_str(&format!(
            "  {} | digest=0x{:02x} | song={}->{} | kit_lb=C{} | nell_lb=C{} | recomb=\"{}\" / \"{}\"\n",
            h.label,
            h.canon_digest,
            h.song_id_return,
            h.song_id_ending,
            h.kit_lb_class,
            h.nell_lb_class,
            h.kit_recomb,
            h.nell_recomb
        ));
    }
    out.push_str("Look-back contract: 8/8 authored recomb, 8/8 SM83 look-back, 5/5 fail-closed fixtures PASS");
    Ok(out)
}
