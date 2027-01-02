# Hardware budget for a model on the original Game Boy

Every number here is tagged. **[source]** was read from the linked page. **[measured]** came from this repository's builds or the named author's. **[derived]** follows from arithmetic shown. **[estimate]** rests on an assumption that a bench has not checked. No model kernel has run in this repository yet.

Target: original Game Boy, stock clock. Game Boy Color double speed is a separate profile and never evidence for this one.

## The machine

| Resource | Amount | Tag |
| --- | ---: | --- |
| CPU | 4,194,304 Hz master clock, 1,048,576 machine cycles per second | [source: specifications](https://gbdev.io/pandocs/Specifications.html) |
| Frame | 154 lines x 456 dots / 4 = 17,556 machine cycles, 59.73 per second | [derived from rendering](https://gbdev.io/pandocs/Rendering.html) |
| VBlank | 4,560 dots / 4 = 1,140 machine cycles | [derived] |
| Work RAM | 8,192 bytes, plus 127 bytes of HRAM | [source: memory map](https://gbdev.io/pandocs/Memory_Map.html) |
| Video RAM | 8,192 bytes, 384 tiles plus two maps | [source](https://gbdev.io/pandocs/Memory_Map.html) |
| Multiply | None | [source: opcode table](https://gbdev.io/gb-opcodes/optables/) |

Random contents are the normal power-on state of work RAM, HRAM and cartridge RAM ([power-up](https://gbdev.io/pandocs/Power_Up_Sequence.html)).

## The cartridge

MBC5 is the planned mapper: up to 8 MiB ROM in 16 KiB banks and up to 128 KiB RAM in 8 KiB banks, with no skipped bank numbers ([MBC5](https://gbdev.io/pandocs/MBC5.html)). [MBC3](https://gbdev.io/pandocs/MBC3.html) stops at 2 MiB and 32 KiB but has a clock. MBC1 cannot select every bank number. A current flash cartridge that lists 8 MiB, 128 KiB and MBC5 exists ([EverDrive-GB X7](https://krikzz.com/our-products/cartridges/edgbx7.html)), so the full mapper range can be tested later.

The opcode table gives one timing per instruction whatever the address. Cartridge RAM therefore costs the same as work RAM, and lookup tables can move there **[derived]**. Two cautions: a game must save and restore the RAM bank around its own saves, and tables must not overwrite the save bank.

ROM is the only generous resource. A 1 MiB image holds 64 banks. Spend ROM to save cycles.

## Cost of one weight

| Path | Machine cycles per weight | Tag |
| --- | ---: | --- |
| Plain C int8 | about 676 | measured by [chatgbc's author](https://github.com/crashtheuniverse/chatgbc/blob/319d8d06930298abf2c7a247c1febf1f6d4601de/docs/MAKING-OF.md) for gbc-transformer |
| 7-bit weights, square table | about 22 | [author's count](https://github.com/rudydel/Chat-GBC/blob/db83f9b1052c498fe93153a74251f62610a27a9e/docs/ARCHITECTURE.md) |
| 4-bit weights, product table | 19 | [author's count](https://github.com/crashtheuniverse/chatgbc/blob/319d8d06930298abf2c7a247c1febf1f6d4601de/VERSIONS.md) |
| Ternary, 3 per lookup, 16-bit sums | 12 / 3 = 4 | [author's count](https://github.com/crashtheuniverse/chatgbc/blob/319d8d06930298abf2c7a247c1febf1f6d4601de/src/sweep.asm) |
| Ternary, 4 per lookup, 8-bit sums with carry | about 2 | [author's count](https://github.com/NikolSavova/gameboy-storyteller/tree/90fd4fc0cd9680b7f51448d2dbfbb16c5b495473#how-it-fits) |

The last row can be rebuilt from the opcode table. Eight weights cost `pop de` 3, then twice `ld l,r` 1, `add a,[hl]` 2 and a carry branch 3. That is 15 cycles for 8 weights. A row of n inputs costs 15 x (n / 8) for the sums, one `inc h` at each table page change and about 24 to store and restart. For n = 256 that is 480 + 21 + 24 = 525 cycles **[derived]**.

## Seconds per token for a ternary GRU

The model shape follows Storyteller: 3d + V rows of d ternary inputs. Building the tables costs about 308 cycles per group of four inputs **[derived from a count of its listing]**. Storyteller's 25 double-speed frames are 25 x 35,112 = 877,800 cycles. Take away 1,280 x 525 for rows and 64 x 308 for tables and about 145 cycles per row remain for gates, head and sampling. That remainder is fitted to one project, so the 256-wide line below agrees with it by construction.

    cycles = (3d + V) x (row(d) + 145) + (d / 4) x 308

| Width d, vocabulary V | Ternary weights | Cycles per token | All CPU | 80% of CPU | Work RAM for tables and state | ROM for gates, weights, bigrams |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 96, 256 | 52,224 | 201,056 | 0.19 s | 0.24 s | 2,912 B | 149 KiB |
| 128, 512 | 114,688 | 385,280 | 0.37 s | 0.46 s | 4,224 B | 476 KiB |
| 192, 512 | 208,896 | 606,656 | 0.58 s | 0.72 s | 5,824 B | 595 KiB |
| 256, 512 | 327,680 | 877,312 | 0.84 s | 1.05 s | 7,936 B | 720 KiB |

All times are **[estimate]**. The 80% column reserves 3,511 cycles of each frame for the game, music and VBlank, which has not been measured with a real score. RAM counts tables in 256-byte pages, one shared output buffer, a 16-bit state and its quantized copy. At 128 wide: 11 x 256 + 1,024 + 256 + 128 = 4,224 bytes. ROM at 128 wide: 512 x 384 gate bytes + 896 rows x 32 bytes + 512 x 512 bigram bytes = 487,424 bytes.

The first sizing target is 128 wide. It leaves 3,968 bytes of work RAM for the game without touching cartridge RAM. At 256 wide the tables must move to cartridge RAM before any game fits.

## Seconds per token for stories260K

This checkpoint has 259,328 weight multiplies per token plus 640 for each cached position ([NES derivation](https://github.com/pueo-labs/Tokens4NES/blob/21d6cda/docs/math.md)). At 25 cached positions that is 275,328. With 22 cycles each and the NES finding that other work adds 116% at that length:

    275,328 x 22 x 2.16 = 13.1 million cycles = 12.5 s

A full int8 product may cost more than 22 cycles. At 30 cycles and 51 positions the same sum gives 18.0 s. Plan for 10 to 18 seconds **[estimate]**. For comparison chatgbc v0.3 ran a 4-bit version in 12,918,757 cycles, which would be 12.3 s at the DMG clock **[derived]**, but that build used Color RAM banks.

The cache needs 5 layers x 2 x 32 = 320 bytes per position. 32 KiB of cartridge RAM holds 102 positions before scale bytes.

## Interrupts and the stack pointer

The two-cycle kernel uses the stack pointer to read weights. Interrupts must be off while it does. If one fired, the CPU would push the return address to the ROM area, where [MBC5 treats writes as bank changes](https://gbdev.io/pandocs/MBC5.html), and the return address would be lost **[derived]**.

Storyteller keeps interrupts off for 256 rows, about 256 x 525 = 134,400 cycles, or 7.7 DMG frames. Music and input cannot wait that long. Turning interrupts back on after each row bounds the delay to one row: 274 cycles at 128 wide, 2.4 of the 10 VBlank lines. A stream read through DE never needs interrupts off, at about 12 cycles per four weights instead of 7.5 **[derived]**. The kernel bench must compare both while music plays.

Interrupt handlers must not write mapper registers unless they restore the saved bank.

## Display, sound and storage

- At about 4.5 cycles per byte for an unrolled copy, 900 usable VBlank cycles move about 200 bytes, or 12 tiles **[estimate]**. A 64-tile picture takes 6 frames.
- OAM DMA takes 160 cycles and [limits the CPU to HRAM on DMG](https://gbdev.io/pandocs/OAM_DMA_Transfer.html).
- Sample playback at 8,192 Hz allows 128 cycles per sample. Counting the ISSOtm handler with register saves and interrupt entry gives about 56, or 44% of the CPU, and one byte per sample empties a 16 KiB bank in 2 seconds **[estimate]**. Speech built from per-frame register writes is the better match.
- Retriggering channel 3 while it reads can [overwrite wave RAM on DMG](https://gbdev.io/pandocs/Audio_details.html#obscure-behavior).

## What the replay core cannot see

The current evidence comes from `gameboy_core` 0.3.3, last published in 2020. Reading its source shows these gaps:

- It starts at cartridge entry with work RAM, video RAM and OAM set to zero. Code that forgets to initialize a byte still passes.
- It accepts video RAM writes in every LCD mode. A late draw would not corrupt the picture as it can on hardware.
- OAM DMA completes at once and does not block the CPU.
- Horizontal blank has a fixed length and time advances one whole instruction at a time.
- Channel 3 does not model wave RAM corruption or playback locks.

Results from it remain useful for logic, controls and pixels. Cycle budgets, draw deadlines and sound need a second emulator.
