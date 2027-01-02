# Tokens4GB

**New work for the original Game Boy, made with everything we know now.**

Four shades, four buttons and a screen the size of a matchbox. It went everywhere with us, and it never asked for much. We think it still has things to say.

Today we can bake a turning 3D scene into a handful of tiles, measure every cycle of a frame, and try a hundred versions of a walk until one feels right. We are also building small minds for it: a companion who waited with you, remembers it, and says so next time. In your pocket, on the machine itself, with nothing to connect to.

We want you to say "wow, I had no idea it could do that", and then to carry it around because you love it.

Tokens4GB is games, apps and the tools to make your own, in assembly for a stock DMG cartridge.

**Where it is today.** One finished game, played in emulators only, and a few experiments. [A Song for the Walk Home](#a-song-for-the-walk-home) is complete. Its sound has not been heard by a person, and it has never run on a console. The silent walk below it is the first experiment: its controller replay reaches three different shelter postcards in a DMG emulator from cartridge entry and skips the boot ROM. There is no language model, generated token, stock boot or hardware pass.

This is independent homebrew, not affiliated with or endorsed by the hardware makers.

[Roadmap](ROADMAP.md) · [Design guide](docs/design-guide.md) · [Hardware budget](docs/hardware-budget.md) · [Model plan](docs/model-plan.md) · [Prior art](docs/prior-art.md)

## A Song for the Walk Home

An original game for the 1989 Game Boy. You are a small turtle, just off the last ferry, and the rest of the way home is on foot. It is evening, it is about ten minutes, and there is soup.

| Dusk at the ferry | A snow evening | The song you brought home |
| --- | --- | --- |
| ![The turtle on the footbridge, mirrored in the water](docs/frames/home-ferry.png) | ![The orchard under snow](docs/frames/home-snow.png) | ![Lanterns over the dark lake, and Nan listening](docs/frames/home-song.png) |

Six places lie between the boat and the lake house. In each of them something answers when you stop: a bell, a choir of frogs, a mole who signals by ear, a mitten with no hand in it. What you find becomes a postcard with a tune, and you may carry one tune from each place. At the end you sit down on the jetty, and the machine plays them in order as one song. You can also carry nothing. That is a song too.

Come back and it is another evening. It rains, or it snows, or stars fall. The neighbours have news, and the news goes somewhere: by the third week somebody has a goose. Nobody keeps score, nothing can be lost, and a small light called Wick may come along and remember how you walk.

### Why it belongs on this machine

- **It is the size of a walk.** A screen for one person, four shades for an evening, and a switch you can turn off at any bench. The cartridge holds the place.
- **The lake is real.** An interrupt at the end of every line turns the picture over below the waterline and lets it sway. Hills, moon, windows and even the title are mirrored live.
- **Your feet are in the band.** Each step plays a note of the chord that is sounding. The song at the end has your steps in it.
- **Wick is an agent in native code.** It looks, picks one of seven permitted actions, has that checked and sees what came of it. It is written rules. No model runs on this cartridge, nothing was trained, and every line was written beforehand. See [docs/companion.md](docs/companion.md).

### Play

~~~sh
cargo run --release -- home
~~~

That needs Rust and [RGBDS](https://rgbds.gbdev.io) (built and tested with 1.0.5), and writes `target/home/walkhome.gb`. Open it in a Game Boy emulator that starts without a boot ROM. For a console, read [docs/real-hardware.md](docs/real-hardware.md) first.

| Button | |
| --- | --- |
| Left, Right | walk; hold **Up** to lift a step an octave, **B** to hurry |
| **A** | greet what the small sign points at, or hum |
| **Down** | sit; stay a while and something happens |
| **Start** | the song so far, save and rest |
| **Select** | ask Wick to hush, or to come out again |

Words close with A or a direction. Saving happens by itself.

### What is measured and what is not

Measured, by playing the real image through its buttons in two emulators (`cargo test --release --test home`; it needs the gambatte and sameboy libretro cores, and says so when one is missing):

- No frame is missed in the full walks the tests play.
- Every line in the game is listed in [src/home/truth.rs](src/home/truth.rs), as always true or true under a written condition, and a diary kept from the screen and the buttons checks it whenever the line is shown. Faults are planted on purpose, and the test fails if they get through.
- Saves survive a cut at many points of a write, and cartridges from the four older layouts are read.
- Over 25 simulated evenings no remark by Wick comes back within five evenings. Signs, menus, the rules of the small games and Nan's good night may.

Not measured: **nobody has listened to it.** The score is checked for time, pitch range and level, and that is all. No person has been timed or watched playing it. It has never run on a console, and the image that is built here leaves the boot logo blank. How it is made is in [docs/design.md](docs/design.md).

## Walk home, the first experiment

| The bridge | By the reeds | Straight home | After waiting |
| --- | --- | --- | --- |
| ![A turtle at the footbridge](docs/frames/bridge.png) | ![A light joins the turtle by the reeds](docs/frames/reeds.png) | ![Moon on water](docs/frames/alone.png) | ![A postcard about waiting](docs/frames/together.png) |

These 160 by 144 frames come from the [controller replay](replay/src/main.rs). It maps four LCD shades to a dusk palette. No host art is overlaid.

- **D-pad** moves the turtle. Walk east to the last plank and press **A** to sit. **B** or a direction leaves immediately. **Start** clears the walk. Release held buttons after starting.
- At the bell, press **A** to make it sway. See what the shelter remembers.
- From the start, tap Right twice, Down three times and Right three times. Wait on the diamond for 30 frames. Take three more steps east, then three north. Finish the walk with your companion. This observation takes priority over the bell.

### Meet your previous walk

![The old walk pauses at the reeds while the turtle reaches the shelter](docs/frames/previous.png)

Try the optional `target/trail.gb` with the same DMG skip-boot settings. Wait at the reeds on your first trip. Sit at the shelter, release A, then tap **Select** alone to start a second trip. Hurry east along the main bridge. The hollow ring still takes the detour and waits where you waited. It yields to the turtle and companion.

**Select** hides or reveals the moving ring. **Start** discards both trips and begins a fresh recording. If the first trip exceeds 87 moves or 1,800 frames, Select at the shelter reports `WALK TOO LONG`. No partial trail plays. Nothing is saved to cartridge RAM.

### Build and replay

Install Rust with Clippy and rustfmt, a POSIX shell, and [RGBDS 1.0.5](https://github.com/gbdev/rgbds/releases/tag/v1.0.5) on PATH. Install FFmpeg, sha256sum and cmp for the separate image comparison. Run from the root.

~~~sh
cargo fetch --locked --manifest-path replay/Cargo.toml
# No further network access required
sh walk.sh
sh verify-frames.sh
cargo test --manifest-path replay/Cargo.toml --frozen
cargo fmt --manifest-path replay/Cargo.toml --check
cargo clippy --manifest-path replay/Cargo.toml --all-targets --frozen -- -D warnings
~~~

For manual play, load target/walk.gb with an emulator set to DMG and skip the bootstrap. The 48-byte logo field is deliberately blank. A stock DMG bootstrap would reject it. Do not distribute the image. The inspector reports the blank field even when the header and global sums are consistent.

The [build receipt](docs/walk.sha256) ties three local 32 KiB builds to five raw PPM captures. The original `walk.gb` and its four pictures keep their original hashes. The fifth picture comes from `trail.gb`. Only the replay harness needs `probe.gb`. CI verifies the file hashes and compares every decoded README pixel against the corresponding capture. To try an edit, change the two lines of the Together card in [asm/walk.asm](asm/walk.asm) and its expectations in the replay. Use capital letters and spaces, up to 18 characters per line. Rebuild and inspect target/together.ppm. The original hash check should fail after a deliberate edit.

### Original walk evidence and limits

- RGBDS 1.0.5 placed 2,788 bytes including header space in ROM0. The image has no mapper, cartridge RAM or saves. The linker map reports 11 bytes of WRAM state. Calls nest two deep with interrupts disabled, using four more bytes of stack by inspection. This is a static count.
- Graphics use 91 tiles (1,456 bytes), 280 background map entries and four 32-byte Window rows. Two 8 by 8 objects can overlap a scanline. The game clears OAM at startup and writes the active objects and changed postcard during VBlank. See [Pan Docs on LCD control](https://gbdev.io/pandocs/LCDC.html) and [joypad reads](https://gbdev.io/pandocs/Joypad_Input.html).
- The separate host replay uses gameboy_core 0.3.3 (Apache-2.0) with bitflags 1.3.2 (MIT or Apache-2.0). The standard library can inspect a file but cannot run SM83 instructions or render the LCD. This Rust core starts at $0100 without system media and permits a bounded, headless input replay. Neither crate enters the game. The local run used Rust 1.99.1.
- The replay checks held input through boot and reset, early departure from the reeds, the gate, cancellation while A stays down, a fresh walk and the displayed letters and sprites. A second emulator, normal-speed input latency, peak stack, graphics slack under load and physical testing remain open.

## Check a local DMG build

Install Rust with Clippy and rustfmt. The command uses only the standard library. No ROMs, emulator, boot image or network access are needed to run the root inspector tests.

~~~sh
cargo fmt --check
cargo clippy --all-targets --frozen -- -D warnings
cargo test --frozen
cargo run --frozen -- inspect path/to/your-build.gb
~~~

The inspector follows [Pan Docs on cartridge headers](https://gbdev.io/pandocs/The_Cartridge_Header.html). It reports physical file offsets, 16 KiB bank count, mapper, external RAM and battery flag. It accepts two initial build profiles.

| Cartridge type | ROM | External RAM |
| --- | --- | --- |
| 00 ROM only | 32 KiB | None |
| 19 MBC5 | 32 KiB through 8 MiB, powers of two | None |
| 1A or 1B MBC5 | Same | 8, 32, 64 or 128 KiB, battery for 1B |

A nonzero exit means an unsupported profile, read failure or inconsistent image. The check rejects CGB-only builds, extra or missing bytes, inconsistent RAM, and invalid header or global checksums. The global checksum is a project build check even though the DMG does not enforce it. Reading stops after 8 MiB plus one byte. No image-supplied string is printed or executed.

For a failure exercise, copy a valid local build and flip one byte after offset 0x150. The copy should fail the global checksum. These sums only detect some accidental changes. They do not establish authenticity, boot logo validity, correct bank switching, WRAM fit or permission to distribute. Tests create synthetic images with no logo or game content.

Next for [issue 1](https://github.com/pueo-labs/tokens4gb/issues/1) are independent replay and measured stack and display costs before setting a model budget. Cartridge RAM reported here does not increase the stock 8 KiB WRAM.

## Why this machine

A few buttons and a little monochrome screen should make a place feel personal. Let the player come back and discover that a small choice mattered, not type a paragraph into a pretend desktop chat box.

**First playable experiment:** **A Song for the Walk Home.** Cross a footbridge at dusk and follow an original four-channel score that changes as you wander. At the shelter, the companion can offer one short observation about your walk; sitting, leaving, and the authored fallback work without a model. [First-slice plan](https://github.com/pueo-labs/tokens4gb/issues/1). Pocket Post Office is a later idea.

**Baseline:** Original Game Boy (DMG), SM83 assembly, stock clock. Start with a homebrew boot and measure the 8 KiB WRAM budget alongside display/input, stack, and any explicitly declared mapper and cart RAM. Game Boy Color banks and double speed are a separate profile, not evidence for DMG.

## Same promises across the family

- Target code, game framework, math kernels, and in-game agent harness in native assembly. Host-side model inspection, packing, integer reference, build and eval tools in Rust. Standard assemblers/linkers and emulators are tools, not runtime dependencies. No required Python, cloud inference, or cross-repo toolkit.
- A small, documented open-weight model on the target itself. Host arithmetic is a reference, not a hidden inference path. Record checkpoint/tokenizer rights, identity and hashes, quantization and packed sizes. A hardcoded or authored fallback is useful but never labeled inference.
- One example people can play, inspect, and build from source. Include a repeatable starter recipe and exact steps for an emulator replay before advertising the kit as usable.
- The game owns state, saves, and allowed actions. The on-target harness gives the model only relevant state, validates output, applies a fixed budget, and supports cancel and a truthful fallback. Model output never directly edits game state.
- Keep builds reproducible offline after explicit asset/tool acquisition. Record tool versions on receipts; test newer supported versions before adopting them. No proprietary firmware, commercial games, or borrowed art/audio in the repository. Audit weights, boot/header requirements, branding and assets before any public binary release.
- Keep separate receipts for host math, target math, visible gameplay, and physical hardware. Show measured input latency, memory and inference timing beside the exact build used. A synthetic kernel fixture is not a completed model, and an emulator pass is not a hardware pass.

## How much of a walk fits in 180 bytes?

The [host experiment](replay/src/trail.rs) locates the turtle in each displayed frame by matching its opaque pixels, including the seated and mirrored poses. It then checks every decoded position against that raw trace. Each route lasts 1,800 frames.

| Route | Bytes including header |
| --- | ---: |
| Straight home | 35 |
| Ring the bell | 35 |
| Turn back and cross again | 67 |
| Wait by the reeds, then pause 900 more frames | 47 |

Five bytes store the starting tile, duration and move count. Each move takes two bytes for its frame and direction. Waiting takes no extra space. Even the final frame fits the frame field. A walk with an 88th move or a jump across tiles yields no record. These bytes describe positions only. The host test also checks the card transition between frames 29 and 30 at the reeds.

The [optional SM83 implementation](asm/trail.inc) now replays all 7,200 positions against those traces. The [native comparison](docs/previous.md) checks the original screen outside the ring, the wait counter, both length limits and immediate cancellation. A blind comparison of the ring with the companion and a second emulator remain open.

### Living four-shade shelter postcard

`sh walk.sh` also builds an optional `target/living.gb` (+496 ROM0 bytes, +5 WRAM0 bytes over `walk.gb`, leaving the static builds and [build receipt](docs/walk.sha256) untouched). While seated at the shelter, 14 of 280 background cells animate across 8 four-shade cels (raindrops over the roof, swaying reeds, water shimmer, and a 48-frame bounded native reply-window pane) using 277 asset bytes compared to 2,400 bytes for 8 prepacked full maps. The Window postcard stays bit-identical to `walk.gb`, **B**, a direction, or **Start** cancels in one displayed frame, and the diagnostic probe records worst-case post-draw `LY 150`. See [docs/living.md](docs/living.md) for the equal-budget table, planted-fault checks, and open limits (no audio, inference, second emulator, or hardware pass claimed).

### Low Water baked-camera clue

`sh walk.sh` also builds optional standalone DMG images from [asm/lock.asm](asm/lock.asm): `target/lock.gb` (four-shade ordered dither), `target/lock_silhouette.gb` (high-contrast silhouette), and diagnostic `target/lock_probe.gb` (3,259 ROM0 bytes, 13 WRAM0 bytes, leaving `walk.gb`, `trail.gb`, `probe.gb`, `living.gb`, and [docs/walk.sha256](docs/walk.sha256) untouched). Four baked 12 by 8 views share one 58-tile dictionary (896 scene asset bytes vs 960 bytes for a 32 by 14 horizontal pan strip and 6,144 bytes for four raw 96 by 64 bitmaps). The controller replay enters the drained lock, turns to reveal the dark mark behind the railing, refuses premature neighbor choices, picks East or West without extra buttons or text entry, leaves and reopens with zero missing or duplicated clues, records worst-case turn `LY 151`, and compares monochrome clue contrast (`+0.605` dither vs `+0.878` silhouette shade steps). See [docs/lock.md](docs/lock.md) for full measurements and open limits.

### Low Water DMG Chapter 1 pocket RPG

`sh walk.sh` also builds optional standalone `MBC5 + RAM + BATTERY` DMG images from [asm/lowwater.asm](asm/lowwater.asm): `target/lowwater.gb` (5,442 ROM0 bytes, 46 WRAM0 bytes = 30 canonical/runtime + 16 ephemeral ML, 1,088 VRAM tile bytes, 28 packed `i8` weight bytes) and diagnostic `target/lowwater_probe.gb` (5,575 ROM0 bytes, worst post-probe `LY 152`), leaving all Walk Home and Lock artifacts untouched byte-for-byte. The playable DMG cartridge includes a walkable four-shade village circuit (Kit at Dock, Ivo at Sluice Gate, Nell at Seed Beds), a two-button crossing verb wheel (`BRACE`, `RELAY`, `ANCHOR`) with slip retry, four canonical histories (`H0..H3`) with five pairwise-distinct 160 by 112 scenes, a four-channel DMG APU melody whose arrangement shifts on gate choice (with safe one-time CH3 wave load and quiet-rest ending), canonical-only 12-byte `LW01` battery SRAM verified across cold-boot power cycles, and an optional capped 3-frame SM83 integer look-back job (OFF by default; zero required wait on late open, 1-frame `B` cancel, and verified `model-off == model-on` invariance across state, pixels, 8 KiB SRAM, and APU PCM). Run `cargo run --frozen -- lowwater` for the host oracle and stock 8 KiB WRAM budget report, and see [docs/lowwater.md](docs/lowwater.md) for full receipts, planted negative controls, and open limits (no second emulator, stock DMG boot ROM, human blind comparison, or physical DMG pass claimed).

## Host showcase

The canonical image is the unframed 160 by 144 DMG display (`docs/frames/together.png`), also exported as an unframed 3x SVG.

[![Walk Home DMG host showcase. The dusk LCD stays fixed inside the framed bezel.](docs/showcase/fixed.svg)](docs/showcase/native.svg)

[Unframed DMG replay](docs/showcase/native.svg) ·
[Left](docs/showcase/left.svg) · [Fixed](docs/showcase/fixed.svg) · [Right](docs/showcase/right.svg)

Open the three framed SVGs at the same zoom. The dusk backdrop, handheld shell and bezel highlight shift by different amounts while the 160 by 144 display stays fixed at (144, 108) in every 768 by 648 view. The surround is an original host illustration and is absent from the cartridge. No CRT effect, pixel tinting, boot milestone or physical hardware claim is made.

After running `sh walk.sh`, verify the views from the repository root:

~~~sh
cargo test --manifest-path replay/Cargo.toml --frozen compare_views
~~~

To regenerate the four SVGs after an intentional scene change, run that command with `DMG_SHOWCASE_REFRESH=1`, inspect the diff, then repeat without it. The [showcase check](replay/src/showcase.rs) reads every LCD pixel back from the color runs, rejects gaps and overlaps, checks that the screen block is painted last outside every surround layer, and fails on a one-pixel change.

## This platform’s Rust tools

`rom inspect` checks mapper/header and bank layout, and `rom lowwater` runs the Low Water DMG Chapter 1 reference oracle, `LW_CARD_V1` look-back contract, and stock 8 KiB WRAM budget checks. The separate Rust replay checks controller routes, screens, MBC5 SRAM cold boots, and 4-channel APU output. Bank-aware model packing, multi-token parity and physical timing remain planned.

## Build order

The [roadmap](ROADMAP.md) breaks these steps into milestones with evidence for each.

1. Measure the platform’s real memory and timing envelope; boot a visible original screen and play one fully authored interaction, including cancel.
2. Match the Rust reference on the target assembly kernels, verify packed weights, and generate one exact token from a real small checkpoint. A corrupted-weight or wrong-output fixture must fail.
3. Add the scoped agent interaction. Boot to visible UI; integer host/target parity on a real tiny checkpoint for one held-out prompt through one generated token; then measure joypad cancel, scratch high-water, cycles, and quality against the authored shelter interaction. Audit boot-header compatibility bytes, model and assets before public ROM release.
4. Document a fresh checkout, first playable replay, and one modification from the starter. Publish a short capture, honest limits, and how to reproduce it. Real hardware and public ROM distribution are separate gates.

References: [Pan Docs](https://gbdev.io/pandocs/) and [RGBDS](https://github.com/gbdev/rgbds).

## License and material scope

Copyright (c) 2027 Nick Seal (Pueo Labs project).

From this revision, the original assembly, Rust implementation, build/test source, and original written documentation owned by Nick Seal are available under the [Apache License 2.0](LICENSE). This grants no new rights in third-party material and does not withdraw any prior grant or change previous releases.

Generated or imported assets, model weights and checkpoints, tokenizers, fixture data, fonts, graphics and music (including material embedded in source) are outside this new grant unless their rights are separately established. Existing upstream rights, license terms, and attribution continue to apply. Cargo license metadata identifies the original package code; publication, asset redistribution and binary release remain separate review gates.

The generated PNG frames in `docs/frames/`, SVG views in `docs/showcase/`, and recorded build hashes in `docs/walk.sha256` are not newly licensed as assets by this change. RGBDS, the `gameboy_core` replay dependency, system boot ROMs and logo bytes remain separate.

Game Boy and related platform names describe compatibility only. No endorsement or trademark permission is implied.
