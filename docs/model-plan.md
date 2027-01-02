# Model plan

**Status of this page:** background. Designing and training a custom model is one separate open item, and no milestone, tool, app or game waits for it. The shapes, costs and training notes below are sizing examples, not work in progress. `stories260K` is kept as a parity fixture and is not the model for any app or game.

The cartridge needs two models with different jobs. One proves the arithmetic. The other earns a place in a game. Budgets and their assumptions are in [hardware-budget.md](hardware-budget.md).

## Designs compared

| Design | Time per token on DMG | Training needed | Strength | Weakness | Decision |
| --- | --- | --- | --- | --- | --- |
| stories260K, int8 transformer | 10 to 18 s, estimate | No | Open checkpoint shared with the NES and SNES kits | Too slow for play, cache grows with context | Parity reference |
| Small int7 transformer | About 2 s, [reported by Chat-GBC](https://github.com/rudydel/Chat-GBC/tree/db83f9b1052c498fe93153a74251f62610a27a9e) | Yes | Shown on this CPU | Cache in cartridge RAM, 32% exact on held-out fact phrasings by its own test | Comparison only |
| Ternary GRU with token gates in ROM | 0.24 to 1.05 s, estimate | Yes | Flat cost, 256 to 512 bytes of state, no cache | Forgets what training did not teach it to keep | First game model |
| Ternary minGRU with experts | 962,790 cycles, 0.92 s if it ran unchanged at DMG clock, derived | Yes | More weights than it computes | Norms and a router add kernels, existing build uses Color RAM | Second candidate |
| Backoff n-gram table | A few thousand cycles, estimate | Counting only | Almost free, trivial to verify | No memory beyond a few tokens | Required control |
| GRU with hashed n-gram memory | GRU time plus a small lookup, estimate | Yes | Uses spare ROM instead of cycles | Unproven at this size | Research bet |

A selector with four classes already runs in Low Water. Its 28 weights were written by hand, not trained. It shows that a bounded job can share a frame with a game. It is not a language model.

## Two lanes

**Reference lane.** Import the unchanged stories260K checkpoint by hash, apply the [quantization rule used on NES](https://github.com/pueo-labs/Tokens4NES/blob/21d6cda/docs/math.md), and match a Rust integer reference on logits and tokens. No training is needed. This is the first exact token.

**Game lane.** Train a small ternary GRU for one job: a short observation at the shelter. Start at 128 wide and 512 tokens. Train with the exact cartridge arithmetic in the forward pass. Export only integer tables. Training waits for a free GPU machine, or a later long CPU run.

## Why a recurrent model suits this game

A walk is a sequence of events. Each event can be fed to the model when it happens, with no head pass. At 128 wide that costs 384 rows, about 170,752 cycles or 0.20 s at 80% CPU **[estimate]**. By the time the player sits down the model has already read the walk. Twelve output tokens at 0.46 s then take about 5.5 s. The authored line is available at once.

The whole memory of the walk is 256 bytes. That makes cancel simple: keep a copy from before the job and restore it.

## Number formats to settle in the bench

| Value | Starting choice | Check |
| --- | --- | --- |
| State | int16, read as int6 | Saturation count over held-out text |
| Weights | -1, 0, 1, four per byte as an index from 0 to 80 | Every packed row decoded and compared on the host |
| Table entry | Unsigned byte: 128 + sum of four, range 4 to 252 for int6 | 128 + 4 x 31 = 252 fits. Plant a 32 and the check must fail |
| Row sum | 16 bits | 256 x 31 = 7,936 |
| Gates | 256-byte tables | Exhaustive comparison |
| Head | 16-bit score, lowest token ID wins a tie | Planted tie |

## Quality gates

Parity and value are separate, as in the [NES evaluation ladder](https://github.com/pueo-labs/Tokens4NES/blob/21d6cda/docs/evaluation-rigor.md).

1. Kernel, layer, token and float fidelity tiers T0 to T3 pass before any speed is quoted.
2. Report bits per character on held-out text, because vocabularies differ.
3. For the game job, hold out whole walk families. Pair walks that visit the same places but differ in order or in who waited. Score whether the line matches the right walk.
4. Compare against the authored line, the n-gram control and a shuffled-history control at equal ROM size. Keep the authored line as default unless the model wins on the held-out set.
5. Claims about what players prefer need a blind study.

## What carries over from the other kits

| Lesson | Carries over | Differs here |
| --- | --- | --- |
| Integer reference and parity tiers | Yes | The runner is a Game Boy core instead of `sim65` |
| Admit, step, read once, cancel, epoch | Yes, same lifecycle cases | Registers and carry convention are new |
| Interrupts never move the mapper | Yes | The stack pointer kernel adds a stricter rule |
| stories260K quantization, norms, softmax tables | Yes | Multiply kernel and bank layout are new |
| Group-major ternary lookup | The idea | NES indexes with Y. SM83 is faster row by row through HL |
| SNES hardware multiply and DMA results | No | This machine has neither |
| SNES prompt prefix restore | Yes | For a GRU the prefix is only the state bytes |
| Rust student trainer | Recipe and run records | Code is copied or rewritten here. There is no shared dependency |
