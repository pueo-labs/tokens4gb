# A second visit to the reeds

The original walk has no recorder. `sh walk.sh` also assembles it with `TRAIL` defined (`target/trail.gb`), then with both `TRAIL` and `PROBE` (`target/probe.gb`). All three builds start at cartridge entry and leave the 48-byte logo field blank. Keep the ROMs local.

## What the cartridge remembers

Frame zero is the starting tile. Time begins with the first successful move east. Delays before that step cost nothing. After it, every displayed frame counts, including time spent reading the shelter card. A separate Select press while seated closes the recording. Release Select to advance the second walk. A second visit plays once (pressing Select at the shelter after `Finished` does not start a third visit). Start clears the record length, cursor validity and visible object within one displayed frame, both during a walk and mid-playback.

Each move stores `4 * frame + direction` as two little-endian bytes. Directions 0 through 3 mean east, west, south and north. The five-byte header holds two origin coordinates, a two-byte duration and a move count. The cartridge never reads past the count. Move 88 or frame 1,801 invalidates the record (`TooLong`), and Select at the shelter reports `WALK TOO LONG` instead of replaying a partial walk; B still leaves the shelter and Start begins a fresh walk. A hidden ring keeps time and never sends movement or button events back into the game.

## Measured budget and route sizes

Measured from RGBDS 1.0.5 linker maps (`target/walk.map`, `target/trail.map`, `target/probe.map`) and verified by [replay/src/second.rs](../replay/src/second.rs) and [replay/src/trail.rs](../replay/src/trail.rs):

| Metric | Static `walk.gb` | Optional `trail.gb` | Diagnostic `probe.gb` | Delta (`trail` vs `walk`) |
| --- | ---: | ---: | ---: | ---: |
| ROM0 used (including header) | 2,788 B | 3,218 B | 3,292 B | +430 B |
| Shared 4-shade 8x8 tiles | 91 (1,456 B) | 92 (1,472 B) | 92 (1,472 B) | +1 tile (+16 B) |
| WRAM0 state + record | 11 B | 196 B | 196 B | +185 B (179 B record + 6 B reader) |
| Static peak WRAM (+4 B stack, DI) | 15 B | 200 B | 200 B | +185 B (of 8,192 B WRAM) |
| Max active OAM objects / scanline | 2 | 3 | 3 | +1 (DMG limit: 10/line) |
| Worst post-draw `LY` (incl. Window) | N/A | N/A | 150 | Within VBlank (144..152) |

Normal 1,800-frame routes stay far below the 180-byte record limit (compared to 1,800 bytes for a naive 1-byte/frame joypad movie):

| Route (1,800 frames) | Recorded bytes (incl. 5-byte header) | Compression vs 1,800 B pad movie |
| --- | ---: | ---: |
| Straight home | 35 B | 51.4x |
| Ring the bell | 35 B | 51.4x |
| Turn back and cross again (rapid reversals) | 67 B | 26.9x |
| Wait by the reeds, then pause 900+ frames | 47 B | 38.3x |

## Native evidence

- **7,200-frame position oracle:** [replay/src/second.rs](../replay/src/second.rs) checks all 1,800 samples on each of the four routes against the rendered turtle from `walk.gb`, plus exact 29-vs-30 frame wait transitions at the reeds.
- **Interrupted walk and one-frame mid-playback cancel:** walking 7 tiles toward the reeds, aborting with Start, and completing a fresh 15-move straight-home walk replays only the fresh walk with zero leaked detour moves. Mid-playback while the ring is visibly drawn at `(7, 12)` separate from the turtle, pressing Select hides every ring pixel within 1 displayed frame while keeping the playback clock advancing, and pressing Start clears the ring, mode, and move counter back to clean startup within 1 displayed frame.
- **Trail hidden vs visible invariance and masked-frame check:** running `trail.gb` visible vs `trail.gb` hidden (Select pressed after `AwaitRelease` clears) vs `walk.gb` under identical live inputs (including blocked wall/water collisions, the old ring pausing 30+ frames at `(7, 12)` while the live turtle stays on the bridge, 29-vs-30 frame live waits, and sprite overlaps) confirms every card, collision, wait counter, and companion reunion matches identically. `compare_masked_frame` checks every pixel outside the 8x8 ring bounding box (and transparent pixels inside the hollow ring) for exact bit identity against `walk.gb`, while confirming the ring yields whenever it overlaps the turtle or companion.
- **Diagnostic timing observation:** `probe.gb` samples `LY` immediately after drawing returns and reports `LY`, old `(X, Y)`, mode, move count, wait count, and companion flag in nine sky tiles. The latest sample across all routes including Window changes was line `150` (VBlank runs `144..153`; the probe halts with LCD off outside `144..152`). This is one emulator's scanline observation, not a cycle proof or physical timing guarantee.
- **Objective sprite morphology (Ring vs Companion):** read directly from the linked `trail.gb` 2bpp tile table, the companion (`Friend`, tile 20) is a filled 5x5 spark (`13` opaque pixels, solid shade-2 center at `(3, 2)`), whereas the previous-walk trail (`Ring`, tile 91) is a full 8x8 hollow ring (`36` opaque pixels, all `16` interior 4x4 pixels transparent so background shows through, `41/64` pixels differing from `Friend`).
- **Planted-fault negative controls (`cargo test --manifest-path replay/Cargo.toml --frozen`):**
  1. Disabling `xor 3` in `SelectTrail.toggle` causes the 1-frame Select hide check to fail.
  2. NOPing `ret z` in `PlayTrail.draw` causes the turtle-overlap yield check to fail.
  3. Raising `cp HIGH(MaxFrames)` in `TrailTick` confirms the 1,800-frame overflow guard is active and tested.
  4. Mutating a single pixel outside the 8x8 trail mask causes `compare_masked_frame` to reject the frame.
- **Exact build binding and open limits:** the [receipt](walk.sha256) binds unchanged `walk.gb`, `trail.gb`, `probe.gb`, and all five PPM captures (`previous.ppm` is playback frame 44 of the reeds recording on the playable build without diagnostic letters). `gameboy_core 0.3.3` can return `AudioBufferFull` on the same step as VBlank, so the harness waits for both writes to the last pixel (background then Window). The prototype stays separate pending a human blind comparison of whether players distinguish the ring from the companion, a second emulator cross-check, and physical DMG hardware testing.
