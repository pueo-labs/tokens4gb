# Low Water DMG: four-shade baked-camera clue

`sh walk.sh` keeps `walk.gb`, `trail.gb`, `probe.gb`, `living.gb`, `living_probe.gb`, and [docs/walk.sha256](walk.sha256) byte-for-byte unchanged, and also assembles three optional standalone DMG builds from [asm/lock.asm](../asm/lock.asm):

- `target/lock.gb`: default four-shade ordered-dither treatment.
- `target/lock_silhouette.gb` (`-D SILHOUETTE`): high-contrast silhouette treatment using the exact same tile dictionary layout, baked views, and game logic.
- `target/lock_probe.gb` (`-D LOCK_PROBE`): diagnostic build that verifies post-draw `LY` stays inside VBlank (`144..=152`) and reports six telemetry glyphs in unused border row 0 (`$9800..$9805`).

All three are 32 KiB ROM ONLY DMG images starting at cartridge entry with a blank 48-byte logo field, no mapper, no cartridge RAM, and no CGB flags. Keep the assembled ROMs local.

## Scene and controller route

At the drained lock, the player starts outside (`ModeOutside`) and enters, turns between four baked 12 by 8 (96 by 64 pixel) camera angles, discovers a dark mark tucked behind the iron railing, tells the neighbor which path to take, and can leave and reopen cleanly with no extra buttons and no text entry:

- **Enter and reopen (`A` from outside):** enters the lock at View 0 (`Approach`), preserving any discovered clue and neighbor choice across leave/reopen cycles.
- **Turn between four baked views (`Left` / `Right`):** cycles atomically through View 0 (`Approach`, straight-on lock gate where the mark is occluded), View 1 (`Railing`, oblique angle revealing the dark mark behind the iron pickets), View 2 (`Neighbor`, gatehouse landing with the east/west signpost), and View 3 (`Sluice`, drained outflow comparing the muddy west bank and dry east stone steps).
- **Discover the clue (`A` at View 1):** sets `ClueFound = 1` and `ClueCount = 1` idempotently. Pressing `A` again or leaving and reopening never clears or duplicates the clue.
- **Neighbor dialogue gate (`Up` / `Down` and `A` at View 2):** premature action before finding the mark is refused by native game state (`NEIGHBOR WAITS` / `FIND MARK FIRST`). Once the mark is noted, `Up` / `Down` toggles `EAST` vs `WEST` and `A` commits the neighbor choice (`ChoiceEast` or `ChoiceWest`).
- **Leave (`B`) and full reset (`Start`):** `B` returns to the quiet outside card while preserving `ClueFound`, `ClueCount`, and `Choice`. `Start` zeroes all 13 WRAM0 bytes and enforces `AwaitRelease` on held buttons.

The game owns geometry, discovery, dialogue gates, and leave/reopen state in WRAM0. No model weights or on-target inference exist in this prototype.

## Measured budget and equal-size comparison

Measured from RGBDS 1.0.5 linker maps (`target/lock.map`, `target/lock_silhouette.map`, `target/lock_probe.map`) and verified by [replay/src/lock.rs](../replay/src/lock.rs):

| Component | `lock.gb` (dither) | `lock_silhouette.gb` | `lock_probe.gb` |
| --- | ---: | ---: | ---: |
| ROM0 used (including header) | 3,259 B | 3,259 B | 3,312 B |
| Unused padding in 32 KiB ROM ONLY | 29,509 B | 29,509 B | 29,456 B |
| Shared 8x8 tile dictionary (58 tiles, zero-gap `CHARMAP`) | 928 B | 928 B | 928 B |
| Shared scene tiles (32 tiles) | 512 B | 512 B | 512 B |
| Uppercase font tiles (`A`..`Z`, 26 tiles) | 416 B | 416 B | 416 B |
| Four baked 12x8 camera views (4 x 96 B) | 384 B | 384 B | 384 B |
| SM83 code, Window cards, and header | 1,947 B | 1,947 B | 2,000 B |
| WRAM0 state (including 2-byte `SavedSP`) | 13 B | 13 B | 13 B |
| Static peak stack (interrupts disabled, depth 2) | 4 B | 4 B | 4 B |
| Static peak WRAM total (out of 8,192 B) | 17 B | 17 B | 17 B |
| OAM sprites / cartridge RAM / audio / model bytes | 0 B | 0 B | 0 B |

Comparing the 896-byte scene asset payload (512 B shared scene dictionary + 384 B for 4 baked 12x8 views) against static, scrolling, and uncompressed alternatives at the same controller budget:

| Representation | Scene asset size | Relative to 896 B | Gameplay / hardware note |
| --- | ---: | ---: | --- |
| Single static 20x14 BG map (shared 32 tiles) | 792 B | 0.88x | Only 104 B smaller; cannot reveal an occluded mark behind the railing |
| Four baked 12x8 views (`lock.gb`) | 896 B | 1.00x | 1-VBlank atomic turn; reveals occluded railing angle |
| Horizontal `SCX` pan strip (32x14 map, shared 32 tiles) | 960 B | 1.07x | 64 B larger; multi-frame pan, no perspective or occlusion change |
| Four full 20x14 BG maps (shared 32 tiles) | 1,632 B | 1.82x | Exceeds 1-VBlank transfer budget without splitting |
| Four unshared 12x8 tile+map packs | 2,432 B | 2.71x | Duplicates 32-tile dictionary per angle |
| Four raw 96x64 2bpp bitmaps | 6,144 B | 6.86x | 6.86x ROM cost; exceeds single-bank tile VRAM |
| Four raw 160x112 2bpp bitmaps | 17,920 B | 20.00x | Over half of a 32 KiB ROM ONLY cartridge |

## Four-shade ordered dither vs high-contrast silhouette

Both `target/lock.gb` and `target/lock_silhouette.gb` run the exact same controller route in [replay/src/lock.rs](../replay/src/lock.rs) and produce identical Window cards, state transitions, and 3,259 B ROM0 / 13 B WRAM0 budgets. Measuring the rendered 96 by 64 pixel View 1 (`Railing`) viewport across the four monochrome DMG shades (`0` lightest to `3` darkest), comparing the 32 by 16 pixel clue region behind the railing against the adjacent 24 by 16 pixel clean railing reference:

| Metric on View 1 (`Railing`) | Four-shade ordered dither (`lock.gb`) | High-contrast silhouette (`lock_silhouette.gb`) |
| --- | ---: | ---: |
| Viewport shade histogram `[0, 1, 2, 3]` (6,144 px) | `[1178, 1553, 1871, 1542]` | `[3295, 759, 270, 1820]` |
| Mid-tone pixels (shades 1 + 2) | 3,424 (55.7%) | 1,029 (16.7%) |
| Mean shade in clue region (behind railing) | 2.105 | 1.628 |
| Mean shade in adjacent clean railing | 1.500 | 0.750 |
| Clue-to-railing monochrome contrast delta | +0.605 shade steps | +0.878 shade steps |
| Darkest-shade (`3`) pixel share (clue vs clean railing) | 47.7% vs 25.0% (+22.7 pp) | 54.3% vs 25.0% (+29.3 pp) |

**Decision readout:** Both treatments keep the dark mark behind the railing distinguishable without color and cheaper than a 32x14 scrolling pan strip. Ordered dithering preserves stone and sky tonal depth across all four DMG shades, while the high-contrast silhouette variant delivers 1.45x higher monochrome mark-to-railing contrast (`+0.878` vs `+0.605` shade steps) for non-backlit LCD legibility at zero extra ROM or WRAM cost. Keeping the silhouette flag (`-D SILHOUETTE`) alongside the default four-shade build preserves both options on the exact same map table.

## VBlank timing, negative controls, and honest limits

- **VBlank timing observation:** On a camera turn, `Draw` uses `pop de` word reads from ROM0 (safe because `di` is permanent) to swap all 96 viewport tiles plus the 6-tile compass strip atomically in one VBlank, then updates the 36-tile Window caption on the next VBlank (16.7 ms later). `target/lock_probe.gb` verifies `LY` stays in `144..=152` on every frame and halts with LCD off on any overrun. Across held-button boot, enter, all four turns, premature-neighbor refusal, clue discovery, idempotent re-inspection, East and West choices, leave/reopen cycles, and `Start` reset with held input, the worst-case post-draw scanline was **LY 151** (3 scanlines remaining before line 154).
- **Planted-fault negative controls:** Unit tests in [replay/src/lock.rs](../replay/src/lock.rs) erase the dark mark tiles in `View1` (verifying contrast delta collapses to `0`), flip one pixel bit in `RailMarkC` (verifying rendered viewport mismatch), and flip one Window pixel (verifying HUD rejection).
- **Local build digests (RGBDS 1.0.5, `gameboy_core 0.3.3`):**
  - `target/lock.gb`: `47b5e5366bd557bbfd3114804014f857c688ef49d9eb84be6664df6eaae70d76`
  - `target/lock_silhouette.gb`: `83d34b7ccf8a0c238988b7daf864010aedcf53b4cb2e2d2b0921b124a7e50354`
  - `target/lock_probe.gb`: `273fea3a375e0222b6ee2cae54ed37fde888b07a6d188e38dab6a6be85f4ef60`
- **Open items (not claimed here):** This evidence is DMG skip-boot replay in `gameboy_core 0.3.3` only. A second emulator cross-check, stock DMG boot ROM pass, real non-backlit LCD contrast inspection on physical Game Boy hardware, audio, and any on-target model integration remain open under [issue 6](https://github.com/pueo-labs/tokens4gb/issues/6).
