# Prior art on the Game Boy

Checked January 1, 2027 by opening each repository or page listed. Numbers are the authors' own unless marked derived. None were reproduced here. Revisions are listed so a later reader can tell what changed.

## Language models on this CPU

| Project | Machine | Model | Reported speed | Evidence the author gives |
| --- | --- | --- | --- | --- |
| [Chat-GBC](https://github.com/rudydel/Chat-GBC/tree/db83f9b1052c498fe93153a74251f62610a27a9e) | Original Game Boy and Color | 2-layer transformer, 62k parameters, 7-bit weights, 192 tokens, C and SM83 assembly | About 2 s per token on DMG, half that on Color | PyBoy frame counts and character match against a Python integer simulator. No physical run is described in the README. |
| [chatgbc](https://github.com/crashtheuniverse/chatgbc/tree/319d8d06930298abf2c7a247c1febf1f6d4601de) | Color, double speed | 3-layer minGRU with four ternary experts, 374k parameters, 1,024 tokens, SM83 assembly | 0.46 s per token, 962,790 machine cycles | On-cart timer, bit-exact integer twin. The README shows v0.3, an earlier transformer, on a physical Color. |
| [Storyteller](https://github.com/NikolSavova/gameboy-storyteller/tree/90fd4fc0cd9680b7f51448d2dbfbb16c5b495473) | Color, double speed | One GRU layer, 256 wide, 327,680 ternary weights, 512 tokens, token gates and a bigram table in ROM | About 2.4 tokens per second, 25 frames per token | Token match in PyBoy and a small JavaScript emulator. |
| [gbc-transformer](https://github.com/maddiedreese/gbc-transformer/tree/41c32f89a6e2dcd90bb3ece36ff7b949db5f0ea5) | Color | stories260K, int8, C | One token every 2 min 49 s, estimated over a 45 minute run | Photo and progress counts from a physical Color with an EZ-FLASH Junior. |

[Six open pull requests](https://github.com/maddiedreese/gbc-transformer/pulls) speed up gbc-transformer. Their author reports a combined 10.09x, from about 498 to 50 seconds per token, [cross-checked in PyBoy and SameBoy and not run on silicon](https://hackaday.io/project/206401-transformers-on-retro-game-consoles). The 498 second baseline differs from the repository's 169 second figure. We do not know why, so neither is used for planning.

## What this changes for us

- A transformer already answers questions on an original Game Boy. This project cannot claim to be first at that.
- The open space is a recurrent or ternary model on the **original** machine at stock clock, in native assembly, sharing the frame with a playable game and its four-channel music, and then shown on a physical DMG. We found no project that reports all of that. That is a search result, not proof that none exists.
- The same author took one model from 2,259,829 to 962,790 cycles by changing kernels alone. The gains came from tables built once per input vector, skipping zero activations, and replacing the gate multiply with a lookup ([making of](https://github.com/crashtheuniverse/chatgbc/blob/319d8d06930298abf2c7a247c1febf1f6d4601de/docs/MAKING-OF.md)). Budget a kernel audit, not one attempt.
- chatgbc reports that ternary weights applied after training failed on stories260K (2.9% top-1), while training with them lost 2% or less. A ternary model here means a trained model.
- chatgbc also hit memory that an emulator powers up as zero and hardware does not. Our replay core has the same property. See the [hardware budget](hardware-budget.md#what-the-replay-core-cannot-see).

## Ideas worth testing

| Idea | Source | Test here |
| --- | --- | --- |
| Read weight rows through the stack pointer | Chat-GBC, Storyteller | Fast, but an interrupt during the row would push into ROM space. Compare with an interruptible stream. |
| Per-token gate rows and a bigram table in ROM | Storyteller | Moves work from multiply to lookup. ROM is the one resource with slack. |
| Conditional n-gram memory beside a neural backbone | [Engram, arXiv 2601.07372](https://arxiv.org/abs/2601.07372) | Results are for models up to 27B parameters. Transfer to 100K parameters is a hypothesis. |
| Special tokens that ask the cartridge to copy a stored name | chatgbc (Rei) | Fits the rule that the game owns facts and the model owns phrasing. |

## Boundaries

chatgbc and gbc-transformer are MIT licensed. Chat-GBC and Storyteller showed no license file on the date above, so read them for ideas only and copy nothing. No outside kernel, checkpoint or asset enters this repository. Python, C and GBDK in those projects do not change the rule here: native assembly on the cart and Rust on the host.

## Sound and tools

- [hUGEDriver](https://github.com/SuperDisk/hUGEDriver) is a public domain tracker driver for RGBDS. It is a useful comparison for driver cost. The cart code here stays original.
- [A sample player by ISSOtm](https://gist.github.com/ISSOtm/5cf96e4cf385ca048fc0f190a29688f0) makes 4-bit PCM by switching constant channels through NR51. It explains why refilling channel 3 buzzes, and it takes all four channels.
- [SameBoy](https://github.com/LIJI32/SameBoy/tree/v1.0.5) builds its own open DMG boot ROM and a headless tester. [mGBA 0.11.0](https://github.com/mgba-emu/mgba/blob/0.11.0/CHANGES) added a headless frontend with scripts.
