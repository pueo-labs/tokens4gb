# Living four-shade shelter postcard

`sh walk.sh` keeps the static `walk.gb`, `trail.gb`, and `probe.gb` builds byte-for-byte unchanged and also assembles two optional DMG images with `LIVING` defined (`target/living.gb` and diagnostic `target/living_probe.gb`). Both are 32 KiB ROM ONLY builds starting at cartridge entry with a blank 48-byte logo field. Keep the assembled ROMs local.

## What changes at the shelter

While walking on the bridge or waiting by the reeds, `living.gb` renders the exact same 160 by 144 pixels as `walk.gb`. Once the turtle sits at the shelter (`A` at column 17), `asm/living.inc` animates 14 background cells out of the 280 visible 20 by 14 background cells (5.0 percent of the scene) across 8 four-shade cels at 8 frames per cel (64 frames per loop):

- **Roof and shore raindrops (6 cells):** rows 6 and 7 across columns 16 through 18 (`Shore`, `West`, `Roof`, `East` paired with 5 raindrop tiles).
- **Swaying reeds (4 cells):** `(16, 13)`, `(18, 13)`, `(19, 12)`, and `(19, 13)` cycling through `Reeds`, `ReedLeft`, and `ReedRight`.
- **Water shimmer (3 cells):** column 17 across rows 11 through 13 alternating `Shine` and `ShineAlt`.
- **Bounded native reply window (1 cell):** right shelter wall pane `(18, 8)` (clear of both the seated turtle at `(136, 72)` and the companion at `(130, 65)`). Sitting starts a 48-frame (6-cel) `ReplyPending` window where the pane alternates softly between `WallDim` and `Wall`, then settles to `WallWarm` (`ReplySettled`). This is a fixed-budget native timer and state harness only, not model inference.

The Window (`$9c00`, scanlines 112 through 143) is never modified by the living animation. All three authored shelter postcards (`Alone`, `Echo`, `Together`) stay bit-identical to `walk.gb` on every cel.

## One-frame cancel and reset

Pressing **B** or any **D-pad direction** while seated (including mid-`ReplyPending`, after `ReplySettled`, or while **A** remains held) clears `Seated`, zeroes all 5 living WRAM state bytes, and restores all 14 background cells to their static baseline tiles inside that same VBlank. Pressing **Start** runs `LivingReset` on that same VBlank and enforces `AwaitRelease` on held buttons. Re-sitting starts cleanly from cel 0 and a fresh 48-frame pending window with no leaked state.

## Measured budget and equal-size comparison

Measured from RGBDS 1.0.5 linker maps (`target/walk.map`, `target/living.map`) and verified by [replay/src/living.rs](../replay/src/living.rs):

| Component | Static `walk.gb` | Living `living.gb` | Delta |
| --- | ---: | ---: | ---: |
| ROM0 used (including header) | 2,788 B | 3,284 B | +496 B |
| Unused padding in 32 KiB ROM ONLY | 29,980 B | 29,484 B | -496 B |
| Shared 4-shade 8x8 tiles | 91 (1,456 B) | 101 (1,616 B) | +10 (+160 B) |
| Changing-region cel + restore tables | 0 B | 117 B | +117 B |
| Living SM83 code + hooks | 0 B | 219 B | +219 B |
| WRAM0 state | 11 B | 16 B | +5 B |
| Static peak stack (interrupts disabled) | 4 B | 6 B | +2 B |
| Static peak WRAM total (out of 8,192 B) | 15 B | 22 B | +7 B |
| Audio / model / cartridge save bytes | 0 B | 0 B | 0 B |

Comparing the 277-byte living asset payload (160 B tiles + 13 B restore tiles + 104 B for 8 cels of 13 cells) against prepacked full-screen 20 by 14 (280-cell) frames:

| Representation | Asset size | Relative to 277 B | Full-screen maps fitting in 277 B / 496 B |
| --- | ---: | ---: | --- |
| Shared dictionary + 8 changing-region cels (`living.gb`) | 277 B | 1.0x | 8 distinct animated cels |
| 4 prepacked full BG tilemaps (shared 101-tile dictionary) | 1,280 B | 4.6x | 0 maps in 277 B; 1 map in 496 B |
| 8 prepacked full BG tilemaps (shared 101-tile dictionary) | 2,400 B | 8.7x | 0 maps in 277 B; 1 map in 496 B |
| 8 unshared per-cel tile+map packs (~25 tiles + 280 B map) | 5,440 B | 19.6x | 0 packs |
| 8 raw 160x112 2bpp bitmaps (280 tiles x 16 B x 8) | 35,840 B | 129.4x | Exceeds 32 KiB ROM ONLY |

Even on the asset payload alone, the 8-cel changing-region scene (277 B) is smaller than a single 280-byte full-screen tilemap. Transferring 13 contiguous-run background bytes plus 1 wall pane byte in VBlank takes 364 T-cycles for the unrolled runs (under one scanline), keeping plenty of VBlank margin for OAM and Window text changes.

## Native replay evidence and honest limits

- **VBlank timing observation:** `target/living_probe.gb` (+58 B diagnostic probe, 3,342 B ROM0) samples `LY` right after `Draw` and `LivingTick` return, writes 6 diagnostic tiles into sky row 0, and halts with LCD off if `LY` leaves `144..=152`. Across walking, sit entry, all 8 cels, pending-to-settled transition, 1-frame `B` and `Left` cancellations, `Start` reset, and all three shelter postcards (`Alone`, `Echo`, `Together`), the worst-case post-draw scanline was **LY 150** (matching `probe.gb`, with 4 scanlines remaining before line 154).
- **Display and control checks:** [replay/src/living.rs](../replay/src/living.rs) checks 100 percent pixel identity with `walk.gb` while walking, verifies all 8 cels are pairwise distinct and distinct from static `walk.gb`, confirms pixel movement in rain, reeds, shimmer, and the reply pane, confirms zero spillover outside the 14 living cells and 100 percent bit-identical Window postcard text on every frame, and verifies 1-frame restoration on `B` (including with `A` held), `Left`, and `Start` (including with `Right` held).
- **Planted-fault negative controls:** Unit tests mutate one cel byte in `LivingCels`, flip one pixel bit in `ReedLeft`, and flip one Window pixel, verifying that the replay checks fail on every planted fault.
- **Local build digests (RGBDS 1.0.5, Rust 1.100.1, `gameboy_core 0.3.3`):** `target/living.gb` (`f06d1c101ffca281ffaf4e419103907f414a181f566cdefffa104d00ed3f2f2f`) and `target/living_probe.gb` (`fc231713d769eadb6c4314b73b28e5d88454625bbcc087269181c4e38d74ac7a`). The baseline [build receipt](walk.sha256) for `walk.gb`, `trail.gb`, `probe.gb`, and all five captures is unchanged.
- **Open items (not claimed here):** This evidence is DMG skip-boot replay in `gameboy_core 0.3.3` only. Four-channel DMG audio, on-target model inference sliced against the reply window, a second emulator cross-check, stock boot ROM pass, and physical Game Boy hardware timing remain open under [issue 7](https://github.com/pueo-labs/tokens4gb/issues/7).
