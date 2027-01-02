# On a real Game Boy

Nobody has run this on real hardware yet. Everything below the next section was checked in emulators and by inspecting the image. Please treat a first run on a console as a test and tell us what happened.

## Make the image

RGBDS 1.0.5 (the version it is built and tested with) and a Rust toolchain are all that is needed.

```
cargo run --release -- home --cartridge
cargo run --release -- inspect target/home/walkhome-cart.gb
```

The console compares 48 bytes of the cartridge with its own copy before it starts a game. This repository does not contain those bytes. `--cartridge` asks your installed `rgbfix` to fill them in on your own machine, and `inspect` tells you whether the result is what a DMG boot ROM compares, by digest. The plain `home` build leaves them blank, which is fine for an emulator and will stop on a console. Please do not commit or upload the cartridge build here.

## Put it on a cartridge

| | |
| --- | --- |
| File | `target/home/walkhome-cart.gb`, 256 KiB (2 Mbit) |
| Mapper | MBC5 with RAM and battery, header type `1B` |
| RAM | 8 KiB (64 Kbit), FRAM or battery-backed SRAM |
| Console | DMG, Pocket, Light. Made for four shades |

**Flash cartridge with a card slot.** Copy the file to the card and start it. Saves are written as 8 KiB. Some of these cartridges only store the save to the card after a reset or a button, so follow its manual before switching off.

**Single-game flash cartridge.** Any MBC5 board with at least 256 KiB of flash and 8 KiB of RAM, written with the tool that came with your programmer. Choose MBC5 and 64 Kbit RAM if it asks. Then read it back and compare.

Back up the save of whatever was on the cartridge first.

## Check these first

1. The title appears with its reflection, and the reflection is steady. It depends on an interrupt at the end of every line, and it is the part most likely to show a difference between machines.
2. Walk right through Windmill Hill while the sails turn. Nothing should tear at the top of the screen.
3. Reach the reeds, switch off, switch on. The title should offer "Walk on".
4. Leave it off for a day and look again, which tests the battery.
5. Listen. The music has been measured, and never heard by a person.

## With your own boot ROM in an emulator

Nobody may hand you one, but if you have dumped your own console the replay harness can use it, so the run starts where a console does:

```
TOKENS4GB_BOOT_ROM=/path/to/your/dump cargo test --release --test home
```

It is copied to a temporary folder for the run and removed. This has not been run here, because there was no dump to run it with.

## Not tested

Any console, any flash cartridge, battery life, Super Game Boy, Game Boy Color, link cable (unused) and printer (unused).
