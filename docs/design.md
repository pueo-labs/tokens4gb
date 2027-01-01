# A Song for the Walk Home: design

One evening walk, six places, one song. The player is a small turtle going home from the last ferry. Each place holds three postcards, and each postcard has a tune. You may bring one tune from each place. At the lake house the six tunes are played in order, by the machine, as one song that is yours.

There is no failure, no timer on screen and no score. Small games can be tried again or left. Walking straight home is allowed, and the song is then silence, which Nan also likes.

## The walk

| Place | People and things | Postcards |
| --- | --- | --- |
| The Ferry Bridge | Pell, a heron | the bell, skipping stones, the second moon |
| The Reeds | Ollo and the choir, where Wick joins | small lights, choir practice, a paper boat |
| The Night Halt | Tamsin, a mole who signals by ear | the train, the lamp, a mitten |
| The Orchard | Bram, a hedgehog with one cold hand | windfalls, a matching pair, the swing |
| Windmill Hill | Quill, an owl who loses figures | the telescope, the mill at rest, falling lights |
| The Lake House | Nan | the front door, the long way round, one more minute |

Six more cards are keepsakes for how a walk went: with company, with one place seen completely, with every seat used, with last night's song again, home in a hurry, and with a whole song. They are the reason for a tenth walk.

The opening letter and the first conversation teach the whole control set. The middle is free. The end is the jetty: the evening goes one shade darker, the song plays, and a paper lantern floats out for every tune that was kept. In the second verse the lanterns rise.

The replay player sees everything in 7 minutes 15 seconds when it presses A at once, and in 8 minutes 37 seconds when it looks at each page for two and a half seconds. It never hesitates, misses a game or turns back, so a person should need about ten. No person has been timed yet.

## The steps are the instrument

The core loop in one sentence: walk a melody into the evening, stop for what answers, and choose which six tunes come home.

A footstep plays the note the accompaniment is on, so it is always in the chord. East sings an octave up, west stays low, and holding Up lifts the step once more and lets a small quaver go. Notes wait for the next sixteenth, and one that lands on the beat rings longer. Each place has its own tone. The cartridge remembers, for every 64 pixels of path, whether you sang high there. On the next walk the same stretch answers your step with that high note, so a second walk is a duet with the first.

It does not record whole melodies, and the song at the end is made of the kept tunes and not of the steps.

## Signature moment: the lake is real

The world is reflected in the water, live, on a stock machine. An interrupt runs at the end of every screen line and changes the scroll position and the palette for the next one. Below the waterline it walks back up through the picture, squeezed and swaying, so hills, moon, houses, the train lamps and even the title lettering are mirrored from the same 1 KiB of map. Objects get darker, flipped twins. Nothing is drawn twice and nothing is prerendered. The finale puts the player's own song and lanterns on that water.

The same interrupt gives six scroll speeds and a sky that darkens from dusk to midnight as you walk.

## Identity

**Title.** "A Song for the" in the game's type, "Walk Home" in heavy rounded letters that stand on the far shore and are mirrored in the lake.

**Palette.** Four shades. The darkest is the ink of outlines and of anything near. White is kept for light: moon, windows, lamps, lanterns, paper. Skies are made of two neighbouring shades mixed by line, which reads as haze on the real screen and costs no tiles.

**Type.** One 8 by 8 face drawn for this game: wide, soft corners, two-pixel stems, tall lower case. Lines hold nineteen characters. Words appear on a sheet of paper that slides up from the bottom; its dotted edge carries the speaker's name. Text types out quickly, A finishes the page, and a small lantern means there is more.

**Motion.** Nothing jumps. Paper slides four lines a frame, places cross in three fade steps, the camera eases ahead of the walker. The water sways by a slow sine that swells when something touches it. Idle things blink.

**Sound.** Four channels, each with one job: pulse one sings, pulse two answers or plays arpeggios, the wave channel is bass, noise is brushes. Every place has its own score in the same family of chords, and sitting down thins it to two voices. Effects borrow a channel for a moment and give it back. The score is authored in `src/home/music.rs`; a build fails if any part is not exactly in time.

**Input.** Left and Right walk, and each step is a note. Hold Up to lift it. Hold B to hurry. A greets what the small sign points at, and waves at trains. Down sits. Start pauses, plays the song so far, or saves and rests. Select asks Wick to hush or to come out. A press is answered on the same frame it is read.

**Media.** Cartridge label: the word "Home" upside down in dark water under its upright self. Header title `WALKHOMESONG`, version 0, licensee `HB`.

## Budgets

| Resource | Use | Limit |
| --- | --- | --- |
| Cartridge ROM | 256 KiB image, 8 switchable banks holding data | 512 banks on MBC5 |
| Fixed bank | 15.6 KiB | 16 KiB |
| Work RAM | 2.0 KiB for state, plus line tables and buffers | 8 KiB |
| Battery RAM | two copies of 256 bytes | 8 KiB |
| Background tiles | 135 to 159 for each place | 160 |
| Objects | 128 tiles, 40 objects, 8 by 16 | hardware |
| Vertical blank | object copy, one map column, three tiles, palette: ends on line 151 at worst in the replays | line 153 |
| Frame | no missed frame while walking in the replays | 60 a second, near enough |

## Saving

The long memory (postcards, songs, habits) and the walk in progress are written together at every new place and every postcard. Two copies take turns. The mark of a copy is spoiled before it is written and restored last, and the copy is read back. A power cut during a write leaves the older copy whole. If both are damaged the game says so and starts again, and if the cartridge does not hold a save, "Save and rest" says that too.
