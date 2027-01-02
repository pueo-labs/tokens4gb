# Low Water DMG: Chapter 1 Pocket RPG, Four-Channel Arrangement, and Bounded SM83 Look-Back Study

Companion implementation and verification receipt for [issue 4](https://github.com/pueo-labs/tokens4gb/issues/4). `walk.gb`, `trail.gb`, `probe.gb`, `living.gb`, `living_probe.gb`, `lock.gb`, `lock_silhouette.gb`, `lock_probe.gb`, [docs/walk.sha256](walk.sha256), `docs/frames/*.png`, and `docs/showcase/*.svg` remain untouched byte-for-byte.

## Verification tier and honest limits

- **Verified locally now (DMG skip-boot emulator replay + host integer oracle + static budget tier):**
  - Pure Rust stdlib Chapter 1 reference oracle, versioned 8-byte `LW_CARD_V1` state card, 12-byte canonical `LW01` MBC5 SRAM encoder/decoder, SM83-exact signed integer look-back scorer, 3-arm comparison (static authored vs 8/8 authored recombination vs SM83 look-back), 5 fail-closed look-back fixtures, and stock DMG 8 KiB WRAM budget checker ([src/lowwater.rs](../src/lowwater.rs), `cargo run --frozen -- lowwater`, [tests/lowwater.rs](../tests/lowwater.rs)).
  - Standalone Original Game Boy DMG SM83 cartridge ([asm/lowwater.asm](../asm/lowwater.asm)) assembled with `RGBDS 1.0.5` (`rgbasm -Wall -Werror`) into `target/lowwater.gb` and diagnostic `target/lowwater_probe.gb` (`MBC5 + RAM + BATTERY`, header `$1B`, `32 KiB` ROM, `8 KiB` cartridge RAM, blank 48-byte logo, zero CGB flags), validated by `rom inspect`.
  - Headless `gameboy_core 0.3.3` skip-boot DMG replay ([replay/src/lowwater.rs](../replay/src/lowwater.rs)) across all four canonical histories (`H0..H3`) start-to-ending BOTH model-off (default) and model-on, verifying identical canonical state, SM83 `CanonDigest`, 160x112 4-shade village background pixels, 8 KiB MBC5 `LW01` battery SRAM, and 4-channel DMG APU PCM output, plus real power-off/on cold-boot SRAM reopen, live late-return / 1-frame `B` cancel / `Start` reset fixtures, post-probe VBlank `LY <= 152`, and 4 planted-fault ROM-patched negative controls.
- **Not claimed yet (open gates for issue 4):**
  - No second DMG emulator cross-check (e.g., SameBoy or BGB).
  - Channel 3 is not proven on DMG. The wave load happens once with the channel off, but `AudioTick` retriggers channel 3 for each bass note without stopping it. [Pan Docs](https://gbdev.io/pandocs/Audio_details.html) describes wave RAM corruption from that on DMG, and `gameboy_core` does not model it. The PCM comparison cannot detect it.
  - No stock DMG boot ROM pass (the 48-byte logo field is deliberately blank for local homebrew builds).
  - No human playtest or blind authored-recombination vs learned-look-back comparison (authored recombination stays the default).
  - No physical Original Game Boy (DMG-01) hardware or non-backlit LCD contrast pass. No proprietary firmware, commercial assets, or public binary distribution are included.

## Target profile and assembled cartridge receipts

Baseline machine: Original Game Boy (DMG), SM83 CPU at stock clock, `160 x 144` 4-shade PPU (`BGP = $E4`, `OBP0 = $E4`), 4-channel DMG APU, `8,192 B` (`8 KiB`) WRAM, `8,192 B` (`8 KiB`) VRAM, declared `MBC5 + RAM + BATTERY` (`$1B`, `2 x 16 KiB` ROM = `32 KiB`, `8 KiB` battery SRAM, zero CGB flags). Game Boy Color banks and double speed stay a separate, rejected profile for DMG evidence.

| Artifact | Mapper / Header | ROM0 used | WRAM0 used | Static peak WRAM (+12 B stack, DI) | SHA-256 |
| --- | --- | ---: | ---: | ---: | --- |
| `target/lowwater.gb` | `MBC5` (`$1B`, 32 KiB ROM, 8 KiB battery SRAM, blank logo) | `5,442 B` | `46 B` | `58 B` / `8,192 B` | `031b6c417392dc5c70102916df7c6a1b18ffb2e03f2d8272dd220b633a3e4ac4` |
| `target/lowwater_probe.gb` | Same (`-D LW_PROBE`, 10 sky row-0 telemetry glyphs) | `5,575 B` | `46 B` | `58 B` / `8,192 B` | `ad9973af8611d8a53ea6bd09e6927e8b26d1a67825ee9ef56be58b30b732332c` |

Build tools recorded on receipt: `RGBDS 1.0.5`, `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `gameboy_core 0.3.3` (replay crate only; root `rom` crate uses Rust stdlib only with zero external dependencies).

## Stock DMG 8 KiB WRAM, VRAM, ROM, and MBC5 SRAM budget

| Component / Profile | Scope | ROM0 | VRAM tiles | WRAM (canon + ML + stack) | MBC5 SRAM (canon / prose) | Verdict |
| --- | --- | ---: | ---: | ---: | --- | --- |
| `DMG_STOCK_OFF` (default) | Stock DMG, model OFF | `5,442 B` (`0 B` weights) | `1,088 B` (68 tiles) | `42 B` (`30 + 0 + 12`) / `8,192 B` | `12 B` / `0 B` | PASS (`8,150 B` WRAM free) |
| `DMG_STOCK_ML` (optional) | Stock DMG, SM83 look-back ON | `5,442 B` (`28 B` `i8` weights) | `1,088 B` (68 tiles) | `58 B` (`30 + 16 + 12`) / `8,192 B` | `12 B` / `0 B` | PASS (`8,134 B` WRAM free) |
| `CGB_SEPARATE` | Separate CGB profile | `5,442 B` | `1,088 B` | `58 B` | `12 B` / `0 B` | REJECTED for DMG evidence |
| `DMG_OVERSIZED_WRAM` | Negative over-budget comparator | `5,442 B` | `1,088 B` | `8,506 B` / `8,192 B` | `12 B` / `0 B` | REJECTED (`+314 B` over WRAM) |

Tile dictionary breakdown (`1,088 B` total): `32` four-shade scene, sprite, and `T4` family micro-mark tiles (`512 B`) + `36` zero-gap uppercase alphanumeric font tiles (`A..Z`, `0..9`, `576 B`). Base walkable village map (`BaseMap`): `280 B` (`20 x 14`). Active OAM sprites: `4` (`Player`, `Kit`, `Ivo`, `Nell`, max `4/scanline` against the DMG `10/scanline` limit).

## Four-history canonical parity and model-off == model-on receipts (`gameboy_core 0.3.3`)

Every history (`H0..H3`) boots with held `A` gated by `AwaitRelease`, walks to Kit pre-crossing, enters the Sluice Gate crossing hazard, takes a crossing slip retry (`Down`, `Retries = 1`) without losing story progress, applies one of the three named verbs (`BRACE`, `RELAY`, `ANCHOR`) via the two-button verb wheel, chooses Gate (`FERRY` vs `SEEDS`) and Aid (`LEND LAMP` reserve `-2` supply vs `KEEP LAMP` convoy `+2` delay), transforms the 160x112 4-shade village scene and 4-channel DMG APU arrangement before NPC explanation, talks to Kit and Nell, commits the authored ending (`Stage 5`), writes 12-byte canonical `LW01` SRAM (`$A000..$A00B`, leaving `$A00C..$BFFF` untouched `$FF`), and survives a real power-off/on cold boot with `Visits = 1` and zero restored ephemeral look-back state.

| History | Route (Verb / Gate / Aid) | `CanonDigest` (SM83 == Rust) | APU arrangement (`return -> end`) | SM83 look-back class (`Kit / Nell`) | Authored recombination (`Kit` / `Nell`) | `off == on` (state, BG, SRAM, APU) |
| --- | --- | --- | --- | --- | --- | --- |
| `H0` | `BRACE` / `FERRY` / `LENT` | `0x6e` | `Ferry -> Ending` | `C0 / C0` | `THREE HOME BY LAMP` / `HALF ROW BY LAMP` | `true` |
| `H1` | `RELAY` / `FERRY` / `KEPT` | `0x56` | `Ferry -> Ending` | `C1 / C1` | `THREE HOME IN DARK` / `HALF ROW IN DARK` | `true` |
| `H2` | `ANCHOR` / `SEEDS` / `LENT` | `0xbf` | `Seeds -> Ending` | `C2 / C2` | `FERRY HELD BY LAMP` / `BEDS DRY LAMP SENT` | `true` |
| `H3` | `RELAY` / `SEEDS` / `KEPT` | `0xac` | `Seeds -> Ending` | `C3 / C3` | `LONG ROW NO LAMP` / `BEDS DRY FERRY FAR` | `true` |

Measured replay telemetry (`gameboy_core 0.3.3`):
- **5/5 pairwise-distinct 160x112 village scenes:** `Arrival`, `H0`, `H1`, `H2`, and `H3` (captured locally to `target/lowwater_h0.ppm` .. `target/lowwater_h3.ppm`).
- **4-channel DMG APU synthesis:** Preloads one original 16-byte CH3 wave into `$FF30..$FF3F` once while CH3 DAC (`$FF1A`) is off and never writes wave RAM while active; uses CH1 lead pulse, CH2 counter-melody pulse, CH3 wave bass (authored rests via `NR32 = 0`), and CH4 soft tide noise. Real `gameboy_core` PCM output confirms 4 pairwise-distinct arrangement signatures with mean absolute amplitude (milli-units): `Arrival = 31`, `Ferry = 59`, `Seeds = 61`, `Ending quiet rest = 28` (strictly quieter than active Ferry/Seeds), and bit-identical PCM between model-off and model-on runs.
- **VBlank timing:** `Draw` splits atomic village tile patches (`PatchVillageMap`) from Window card updates (`DrawWindowCard`), and deferred MBC5 SRAM flush (`FlushSramIfDirty`), `AudioTick`, and `LookbackSlice` run strictly after VBlank draw. `lowwater_probe.gb` samples `LY` at the end of `LowWaterProbe` after all 10 row-0 VRAM writes and halts LCD off outside `144..=152`; worst-case post-probe scanline across all routes was **LY 152**.

## Controls and bounded SM83 look-back contract

Zero keyboard or text entry is required. Model-off (`AUTH RECOMB`) is the default.

- **D-pad:** walk the village circuit connecting Dock (Kit, west), Sluice Gate (Ivo, center), and Seed Beds (Nell, east), plus the lower bank loop.
- **A:** interact at Gate (Crossing -> Gate -> Aid -> Ending) or talk to Kit / Nell; commits verb or selects `FERRY` / `LEND LAMP`.
- **B:** cycles crossing verb (`BRACE` -> `RELAY` -> `ANCHOR`), selects `SEEDS` / `KEEP LAMP`, or cancels dialogue and any pending/cached look-back in **1 displayed frame** (`CANC`).
- **Down (in Crossing):** simulates a crossing hazard slip (`Retries += 1`, shows `SLIP TRY AGAIN`) without losing story progress.
- **Select:** toggles optional SM83 look-back (`0` OFF default / `1` ON) and clears any cached recollection.
- **Start:** clean reset (zeroes WRAM, invalidates look-back, erases `LW01` SRAM, enforces `AwaitRelease` on held buttons).

The optional SM83 look-back job reads only the `LW_CARD_V1` canonical state (`Gate`, `Aid`, `WitnessMask`, `Event1`, `TalkVillager`, `RevLo/RevHi`), executes exact signed 8x8 -> 16-bit integer dot products (`MulS8`) over 28 packed ROM0 `i8` weights across 3 bounded active-display frames (`LbStep 1 -> 2 -> 3 -> 0`), checks canonical grounding and `LbThreshold = 8`, and commits only ephemeral `LbStatus` / `LbClass`. Opening dialogue before frame 3 immediately displays authored recombination (`LATE`) with zero required wait.

## Planted-fault negative controls verified on `gameboy_core 0.3.3`

Unit tests in [replay/src/lowwater.rs](../replay/src/lowwater.rs) and [tests/lowwater.rs](../tests/lowwater.rs) verify that planted faults fail closed:

1. **Corrupted ROM0 `LookbackWeights`:** negating `Class 0` weights in `target/lowwater.gb` breaks SM83-vs-Rust look-back class parity and fails the replay.
2. **Disabled 1-frame `B` cancel:** patching `CancelLookback` to `ret` (`$C9`) causes the 1-frame cancel assertion (`LbStatus == CANC`) to fail.
3. **Ephemeral ML leak into MBC5 SRAM:** patching `SaveSram` to write `ModelOn` into byte 10 instead of `Visits` causes the `LW01` SRAM spec and model-off == model-on SRAM invariance checks to fail.
4. **Window HUD pixel tamper & host contract guards:** flipping 1 pixel in the Window card fails `check_lw_card`; corrupting `LW01` magic/checksum/fields, leaking prose bytes into SRAM budget, supplying CGB or over-8-KiB WRAM profiles, or emitting contradictory / state-mutating candidate lines all fail closed.

## Reproduce locally

~~~sh
cargo fmt --check
cargo clippy --all-targets --frozen -- -D warnings
cargo test --frozen
cargo run --frozen -- lowwater
sh walk.sh
sh verify-frames.sh
cargo test --manifest-path replay/Cargo.toml --frozen
cargo fmt --manifest-path replay/Cargo.toml --check
cargo clippy --manifest-path replay/Cargo.toml --all-targets --frozen -- -D warnings
~~~
