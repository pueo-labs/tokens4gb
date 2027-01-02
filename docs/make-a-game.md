# Your first Game Boy game

In ten minutes you have a small game of your own: you build it, play it, change its rules and its pictures, and let two emulators check it. You need this kit, Rust and [RGBDS](https://rgbds.gbdev.io/install). You never type an assembler command.

The game is Crumpet. A hedgehog catches toast on its spines and brings it to the breakfast table. It has music, sounds, a pause and a best score that stays when the power is off.

![Crumpet](../starters/crumpet/tests/pictures/title.png)

## 1. See what is installed

Type this in the folder of the kit:

```sh
cargo t4 doctor
```

The first `cargo t4` builds the tool itself, which takes up to a minute. After that the commands start at once. `doctor` names each tool that is missing and says how to get it. The two emulators, SameBoy and Gambatte, are needed for `run` and `test` only. Without them you can still convert, build, and play in an emulator of your own.

## 2. Start your game and play it

```sh
cargo t4 new ../my-game
cd ../my-game
cargo t4 build
```

The folder is yours to break. Now open `build/crumpet.gb` in any Game Boy emulator.

- **START** begins a round and pauses it.
- **Left** and **right** walk. Catch the toast, and walk into the table to put it down.
- More toast at once is worth more: 1, 3, 6, 10, and 20 for five. But it is heavy.
- Burnt toast makes the hedgehog drop everything. Three good ones in the grass end the round.

Turn the emulator off and on again. Your best score is still there.

## 3. Change a rule

Open `src/rules.inc` in a text editor. Each number has a line that says what it does. Make the hedgehog faster:

```text
DEF WALK_SPEED   EQU 700    ; with nothing to carry
```

```sh
cargo t4 build
```

Play it again. If you make a mistake, `build` names the file and the line, and the old image stays as it was.

## 4. Change a picture

Open `art/toast.png` in a paint program that keeps hard pixels. It holds three frames of 16 by 8: good toast, burnt toast and crumbs. Paint a red heart on the first one, save, and convert:

```sh
cargo t4 art toast
```

Red is a fifth colour, and this screen has four shades. So the tool says where it is and offers two ways out:

```text
gb.shades  5 colours, and the screen has 4 shades and clear
  Where   #C02020 first at 3,2, art/toast.png
  Found   5 colours   Limit 4 shades and clear   calculated
  Fix 1   To choose yourself, write under line 21 of game.t4:
            shade #C02020 3  Try this, saving not worked out.
  Fix 2   Let the tool choose, and look at what it makes: cargo t4 art toast --reduce  Try this, saving not worked out.
```

Write the line of the first fix where it says. 0 is white and 3 is black, and the tool offers one that fits. Then:

```sh
cargo t4 art toast
cargo t4 build
```

Look at two files in `build/art/toast`. `rebuilt-4x.png` is made from the converted tiles alone, so it is what the console shows. `pocket.png` guesses how it looks on the slow, green screen of the first Game Boy, without a light. Small grey details are often lost there.

## 5. Add a picture

Save a picture of 8 by 8 pixels as `art/kite.png`, with a clear background. Then ask for the line that it needs:

```sh
cargo t4 art art/kite.png --as sprite 8x8
```

Write that line at the end of `game.t4`. Then this tells you which lines to paste into which file:

```sh
cargo t4 art kite
```

Paste them, build, and the kite is there.

A photo or a painting works too. Cut it to 160 by 144 pixels, give it a line in `game.t4` that ends in `as background`, and use `--reduce`. The tool picks the shades, mixes them, and lets similar tiles share a place. Your picture stays as it is unless you add `--apply`, and then a copy of it is kept.

## 6. Let the emulators play

A route is a text file with what to press and what to expect. `tests/first-toast.route` catches one toast:

```sh
cargo t4 run tests/first-toast.route
```

You see what happened and when, and `build/run/first-toast` holds the pictures and the sound. All routes together:

```sh
cargo t4 test
```

Each route is played in SameBoy twice, once with noise in memory at the start and once with zeros, and then in Gambatte. After a route the power goes off and on, and the best score has to be there.

Did you change the toast or the speed? Then a route may fail, and that is what it is for. It names the line, what it expected and what it found. If a picture changed because you wanted it to, store the new one with the command that the message shows, such as:

```sh
cargo t4 run --route tests/round.route --accept
```

`test` also fails when you changed a file and did not build. It compares what the files hold, not their dates.

## What game.t4 says

| Line | Meaning |
| --- | --- |
| `name "Crumpet"` | The name in the cartridge, up to 15 letters |
| `board mbc5 rom 32K save 8K` | The cartridge. `board rom` is the plain one |
| `keep best` | Under `board`: this value stays when the power is off |
| `main src/main.asm` | The source that includes the others |
| `value score wScore word` | A name for a place in memory, for your routes |
| `art hill art/hill.png as background` | Also `as window`, `as sprite 16x16`, `as letters "ABC"` |
| `scene title` | Under `art`: only on the screen together with the same scene |
| `mirror` | Under a sprite: each frame also turned left to right |
| `reduce` | Under `art`: always let the tool choose shades and tiles |

A comment starts with `#` in the first column.

## What is not here yet

- Colours for the Game Boy Color, and pictures that change their tiles while they are shown.
- A view of how much time each frame has left. Crumpet counts late frames itself, in `wLate`.
- Proof from a real Game Boy. That console looks for a logo that this kit does not hold, so the image you build runs in emulators only. `cargo t4 build --cartridge` lets your own RGBDS write a second image with it.
- Games with a second player on the cable.
