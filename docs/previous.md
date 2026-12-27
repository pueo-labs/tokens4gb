# A second visit to the reeds

The original walk has no recorder. `sh walk.sh` also assembles it with `TRAIL` defined, then with both `TRAIL` and `PROBE`. All three builds start at cartridge entry and leave the logo field blank. Keep the ROMs local.

## What the cartridge remembers

Frame zero is the starting tile. Time begins with the first successful move east. Delays before that step cost nothing. After it, every displayed frame counts, including time spent reading the shelter card. A separate Select press while seated closes the recording. Release Select to advance the second walk. A second visit plays once. Start clears the record length, cursor validity and visible object even while the turtle is still on its starting tile.

Each move stores `4 * frame + direction` as two little-endian bytes. Directions 0 through 3 mean east, west, south and north. The five-byte header holds two origin coordinates, a two-byte duration and a move count. The cartridge never reads past the count. Move 88 or frame 1,801 invalidates the record. A hidden ring keeps time and never sends movement or button events back into the game.

## Native evidence

- RGBDS 1.0.5 reports 3,218 ROM0 bytes for the optional build. It adds one eight-by-eight tile and one object. At most three objects share a scanline.
- WRAM reserves 179 bytes for the longest record, six for the reader and mode, and eleven for the original game. With interrupts disabled and two nested calls, the static peak including four stack bytes is 200 bytes. The four measured records use 35, 35, 67 and 47 bytes before the six working bytes.
- The [replay](../replay/src/second.rs) checks all 1,800 samples on each route against the displayed turtle from the original game. It checks the playable image against the original through recording and playback, allowing changes only at the ring's opaque pixels. It hides the ring for four frames and checks that the same live controller route gives the same cards. The wait counter reaches 29 without a companion and 30 with one.
- The diagnostic build samples LY after the drawing routine returns. It reports that sample, the old position, mode, move count, wait count and companion flag in nine sky tiles. The latest sample across these routes was line 150, including Window changes. [DMG VBlank](https://github.com/gbdev/pandocs/blob/master/src/Rendering.md) begins at line 144. The probe stops on a sample outside 144 through 152. This is a scanline observation in one emulator. It gives neither an exact cycle count nor a physical timing guarantee.
- The core can return a full audio buffer on the same step as VBlank. The harness waits for the two writes to the last pixel, background then Window, so that coincident events do not skip a sample. This relies on the always-open Window and the pinned core.

The [receipt](walk.sha256) covers the original, playable and diagnostic images. `previous.ppm` is playback frame 44 of the reeds recording, when the new trip has already rung the bell and reached the shelter. The screenshot uses the playable build without diagnostic letters. The prototype stays separate pending a blind test of whether people distinguish the ring from the companion.
