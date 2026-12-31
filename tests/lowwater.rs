use rom::lowwater::{
    AID_KEPT, AID_LENT, CARD_VERSION, DMG_WRAM_BYTES, EVENT1_ANCHOR, EVENT1_BRACE, EVENT1_RELAY,
    GATE_FERRY, GATE_SEEDS, LB_STATUS_ABST, LB_STATUS_AUTH, LB_STATUS_CANC, LB_STATUS_LATE,
    LB_STATUS_MLOK, LookbackCard, LowWaterState, SRAM_RECORD_LEN, VILLAGER_KIT, VILLAGER_NELL,
    WITNESS_BEDS, WITNESS_CROSS, WITNESS_DOCK, authored_recombination_line, dmg_budget_profiles,
    resolve_dialogue_line, run_all_histories, score_lookback_sm83, sm83_lookback_line,
    validate_candidate_line, verify_lookback_contract,
};
use std::{collections::BTreeSet, process::Command};

#[test]
fn all_four_histories_have_distinct_digests_and_valid_sram() {
    let receipts = run_all_histories();
    assert_eq!(receipts.len(), 4);
    let mut digests = BTreeSet::new();
    let mut classes = BTreeSet::new();
    for r in receipts {
        digests.insert(r.canon_digest);
        classes.insert(r.kit_lb_class);
        assert_eq!(r.kit_lb_class, r.history_id);
        assert_eq!(r.nell_lb_class, r.history_id);
        let decoded = LowWaterState::decode_sram(&r.sram_record).unwrap();
        assert_eq!(decoded.sm83_canon_digest(), r.canon_digest);
        assert_eq!(decoded.ending_reached, 1);
    }
    assert_eq!(
        digests.len(),
        4,
        "all 4 histories must yield distinct digests"
    );
    assert_eq!(
        classes.len(),
        4,
        "all 4 histories must map to distinct classes"
    );
}

#[test]
fn sram_rejects_corrupted_magic_checksum_and_fields() {
    let r = run_all_histories()[0];
    let mut bad_magic = r.sram_record;
    bad_magic[0] = b'X';
    assert!(LowWaterState::decode_sram(&bad_magic).is_err());

    let mut bad_sum = r.sram_record;
    bad_sum[SRAM_RECORD_LEN - 1] ^= 0x01;
    assert!(LowWaterState::decode_sram(&bad_sum).is_err());

    let mut bad_stage = r.sram_record;
    bad_stage[4] = 9;
    let sum = bad_stage[0..11]
        .iter()
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    bad_stage[11] = sum ^ 0x5A;
    assert!(LowWaterState::decode_sram(&bad_stage).is_err());
}

#[test]
fn lookback_contract_and_negative_controls_hold() {
    verify_lookback_contract().unwrap();

    for (verb, gate, aid, expected_class) in [
        (EVENT1_BRACE, GATE_FERRY, AID_LENT, 0),
        (EVENT1_RELAY, GATE_FERRY, AID_KEPT, 1),
        (EVENT1_ANCHOR, GATE_SEEDS, AID_LENT, 2),
        (EVENT1_RELAY, GATE_SEEDS, AID_KEPT, 3),
    ] {
        for villager in [VILLAGER_KIT, VILLAGER_NELL] {
            let card = LookbackCard {
                version: CARD_VERSION,
                gate,
                aid,
                witness_mask: WITNESS_DOCK | WITNESS_BEDS | WITNESS_CROSS,
                promise_id: gate,
                villager_id: villager,
                revision_seq: 4,
            };
            let s = score_lookback_sm83(card, verb, 0);
            assert_eq!(s.status, LB_STATUS_MLOK);
            assert_eq!(s.best_class, expected_class);
            let lb = sm83_lookback_line(villager, s.best_class);
            validate_candidate_line(card, lb).unwrap();
            let recomb = authored_recombination_line(card);
            validate_candidate_line(card, recomb).unwrap();
            assert_ne!(lb, recomb);

            // Model-off, late, and cancel must always serve authored recombination.
            assert_eq!(
                resolve_dialogue_line(card, false, false, true, None),
                (LB_STATUS_AUTH, recomb.to_string())
            );
            assert_eq!(
                resolve_dialogue_line(card, true, false, false, None),
                (LB_STATUS_LATE, recomb.to_string())
            );
            assert_eq!(
                resolve_dialogue_line(card, true, true, true, None),
                (LB_STATUS_CANC, recomb.to_string())
            );
            assert_eq!(
                resolve_dialogue_line(card, true, false, true, None),
                (LB_STATUS_ABST, recomb.to_string())
            );
        }
    }
}

#[test]
fn stock_dmg_budget_accepts_fitting_and_rejects_cgb_or_overbudget() {
    let profiles = dmg_budget_profiles(5_600, 1_120);
    assert!(profiles[0].validate_dmg_stock().is_ok());
    assert!(profiles[1].validate_dmg_stock().is_ok());
    assert!(profiles[0].total_wram() < DMG_WRAM_BYTES);
    assert!(profiles[1].total_wram() < DMG_WRAM_BYTES);
    assert!(profiles[2].validate_dmg_stock().is_err());
    assert!(profiles[3].validate_dmg_stock().is_err());

    let mut prose_leak = profiles[1];
    prose_leak.sram_prose_bytes = 18;
    assert!(prose_leak.validate_dmg_stock().is_err());
}

#[test]
fn cli_lowwater_subcommand_reports_all_histories_and_profiles() {
    let output = Command::new(env!("CARGO_BIN_EXE_rom"))
        .arg("lowwater")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    for needle in [
        "DMG_STOCK_OFF",
        "DMG_STOCK_ML",
        "CGB_SEPARATE",
        "DMG_OVERSIZED_WRAM",
        "H0_FERRY_LENT",
        "H1_FERRY_KEPT",
        "H2_SEEDS_LENT",
        "H3_SEEDS_KEPT",
        "5/5 fail-closed fixtures PASS",
    ] {
        assert!(
            stdout.contains(needle),
            "missing `{needle}` in stdout:\n{stdout}"
        );
    }
}
