# Tokens4GB roadmap

From authored scenes to a finished kit for the original Game Boy. [Issue #1](https://github.com/pueo-labs/tokens4gb/issues/1) holds the agreed scope. This page orders it. Read the [hardware budget](docs/hardware-budget.md), [model plan](docs/model-plan.md) and [prior art](docs/prior-art.md) for the numbers and sources.

## Where the project stands

**2027-01-02:** one game is finished. A Song for the Walk Home is built by `cargo run --release -- home`: six places, 27 postcards, friends whose stories end, a companion made of written rules, sound in four channels and a battery save. It plays from boot to its ending in two emulators with no late frame in the tested walks. No person has listened to it or played it, and it has not run on a console. The table below is about the earlier experiments.

| Works in the replay core | Not shown yet |
| --- | --- |
| Walk Home, its previous-walk ring and living postcard, played by controller and compared pixel by pixel | Any trained model, tokenizer or generated token on the cartridge |
| A baked-camera clue in two drawing styles | A second emulator, or a start from a boot ROM |
| Low Water Chapter 1 with four histories, four-channel music and a battery save | Sound in Walk Home. Sound checked against DMG channel 3 behavior |
| A 28-weight selector in Low Water, matched to Rust. Its weights were written by hand | A cycle count for any model kernel |
| A header and layout inspector for cartridges up to 8 MiB | A build or replay larger than 32 KiB |
| | A person playing it, or a physical Game Boy |

On 2027-01-01 four of the cartridges drew a first screen in a local SameBoy core, and two of them in Gambatte. There was no input and no timing, so this is a hint and not milestone 1 evidence.

The replay core is `gameboy_core` 0.3.3. It starts after the boot ROM with cleared memory and ignores several hardware limits. [What it cannot see](docs/hardware-budget.md#what-the-replay-core-cannot-see).

## Evidence labels

- **T0** kernel, **T1** layer, **T2** token: cartridge equals the Rust integer reference.
- **T3**: the integer reference stays close to the float model by a published margin.
- **Skip-boot replay**, **open-boot replay**, **stock boot** and **physical** are four different results. None implies the next.
- Each result names the ROM hash, mapper, emulator version and boot path. Color double speed is a separate profile.

## Milestones

Work may overlap when the listed dependency is met. A milestone closes only when its failing control has been seen to fail.

Custom model work is one separate open item, described by its limits and interface. Where a milestone mentions a trained model, its exit is reached with the best rules or authored version, and a model may take the slot later if it wins on held-out cases.

### 1. A cold start that could have failed

Boot every cartridge in SameBoy from its own open DMG boot ROM and replay the same routes in mGBA. Drive both through a small Rust host that loads the emulator's libretro core, the method the SNES kit uses in [`emu.rs`](https://github.com/pueo-labs/tokens4snes/blob/main/tools/tokens4snes-cli/src/emu.rs), so no Lua driver is needed. Start with filled memory as well as cleared memory. Stop Low Water from retriggering channel 3 while it plays.

**Exit:** both emulators reach the same screens and saves on named ROM hashes. A build with one initialization removed fails under filled memory. A blank-logo build is reported as open-boot only, never as stock boot.

*No training.*

### 2. Kernel bench

Move to a banked MBC5 image. Time int8 and ternary rows with interrupts off, interrupts between rows, and a stream that never disables them. Keep the walk, music and input running.

**Exit:** T0 match on both emulators, with cycles, RAM, ROM and worst interrupt delay per kernel. A swapped bank and one changed weight each fail. Replace the estimates in the budget with the results.

*Needs 1. No training, synthetic weights.*

### 3. First exact token

Run the unchanged stories260K checkpoint in SM83 assembly against a Rust integer reference.

**Exit:** the first generated token and its 512 logits match for a held-out prompt, then a 16-token run matches. One flipped weight byte must break it. T3 is reported on held-out text.

*Needs 2. No training. The checkpoint is supplied locally and never committed.*

### 4. Standalone bench cartridge

A player chooses a prompt or types one, sees progress, reads the text and cancels. An inspector shows the model, hash, memory and measured time. The runtime uses the admit, step, read and cancel lifecycle and passes the sister kits' [lifecycle cases](https://github.com/pueo-labs/Tokens4NES/blob/main/test/abi/lifecycle-v1.txt).

**Exit:** a controller replay starts from boot, finishes one reply and cancels another. A planted stale reply never appears.

*Needs 3 for the live model. The lifecycle can start after 2 with a fixture.*

### 5. First full game

**Status 2027-01-02:** done in two emulators, in a gentler form than planned here: nothing closes and nothing is lost, and the choices are whom to stop for and which tunes to carry. Still open: a listener, players and a console.

Walk Home gets its original score and becomes a game with decisions: limited daylight, routes that close, things to carry or leave, and endings that depend on them. A walk with a postcard at the end is not enough by itself. The shelter's line about this walk is authored or chosen by rules. The card shows at once and leaving is always immediate.

**Exit:** the game plays from boot to more than one ending. Two walks with the same places and different events get different, correct lines on held-out routes. Playtest notes say whether people wanted another walk. A walk that ignores every choice must not reach the best ending.

*Needs 1. No training.*

### 6. Model maker

Rust tools check whether a model fits, pack it, verify it and compare it with a control on held-out cases.

**Exit:** an oversized model is refused before packing. Predicted bytes equal the packed file for three synthetic models. A package with one changed weight is refused.

*Needs 2. No training.*

### 7. Music, pictures and speech

[Pocket Afterglow](https://github.com/pueo-labs/tokens4gb/issues/3) for music, small tile postcards, and speech from channel register frames. Each starts with the best authored version and its cost.

**Exit:** each has a normal-speed capture, a worst-frame measurement and an authored control. Speech is called intelligible only after listeners outside the project transcribe it.

*Needs 1. No training.*

### 8. Second game

Pocket Post Office. The game owns addresses, contents and delivery. Rules suggest why two parcels belong together, and a model may take that slot later.

**Exit:** complete play from boot to an ending. A planted wrong address in a suggestion cannot change a delivery. It uses the kit without copying Walk Home internals.

*Needs 4. The authored game can start after 1.*

### 9. A kit someone else can use

A starter cartridge, a short guide and a clean-checkout check.

**Exit:** someone who did not write it changes one scene, rebuilds offline and runs the checks from the guide alone. A deliberately broken edit is caught.

*Needs 5, then repeat with 8.*

### 10. Physical Game Boy

Run a fixed candidate on an original DMG. Record console, cartridge, ROM hash, boot path, readback, audio, LCD photos and time per token.

**Exit:** the receipt compares physical and emulator time and lists every difference. A Color or a clone does not count as DMG. Starting a game from a flash cartridge menu does not prove that the cartridge would pass the stock boot ROM.

*Can begin after 1 and repeats for later candidates. It gates hardware claims, not development.*

## First two weeks of work

1. Open-boot and second-emulator replay, with filled memory.
2. Channel 3 fix in Low Water.
3. Banked MBC5 fixture and harness.
4. Kernel bench and interrupt comparison.
5. Rust reference and packer for stories260K.

None of these trains a model.

## Research bets

These are proposals, each with a stopping point.

- **The companion that walked with you.** Feed events to a recurrent model during the walk, so the reply at the shelter starts at once.
- **ROM as memory.** Put hashed n-gram rows in spare megabytes beside a small recurrent core. Compare at equal cycles.

The large goal joins them: a 1989 handheld at stock clock whose companion remembers the walk, writes a fresh line in seconds while the music plays, and does it on a physical DMG with every token checked.

## Not planned

- Color double speed as a hidden requirement, or extra compute inside the cartridge.
- Training on the console, or a host that answers for it.
- C, a tracker engine or any other project's kernels in the cartridge.
- Committed weights, ROM images, boot ROMs or logo data.
- Public binaries without a separate release review.
