# A Song for the Walk Home: design

One evening walk, six places, one song. The player is a small turtle going home from the last ferry. Each place holds three postcards, and each postcard has a tune. You may bring one tune from each place. At the lake house the six tunes are played in order, by the machine, as one song that is yours. A kept place is a melody there; a place where every tune was let go is heard as its accompaniment alone, and the card says so before you choose.

There is no failure, no timer on screen and no score. Small games can be tried again or left. Walking straight home is allowed, and the song is then silence, which Nan also likes.

## The walk

| Place | People and things | Postcards |
| --- | --- | --- |
| The Ferry Bridge | Pell, a heron | the bell, skipping stones, the second moon |
| The Reeds | Ollo and the choir, where Wick joins | small lights, choir practice, a paper boat |
| The Night Halt | Tamsin, a mole who signals by ear | the train, the lamp, a mitten |
| The Orchard | Bram, a hedgehog with one cold hand | windfalls, a matching pair, the swing |
| Windmill Hill | Quill, an owl who loses figures, and a kite in the grass | the telescope, the mill at rest, falling lights |
| The Lake House | Nan | the front door, the long way round, one more minute |

Six more cards are keepsakes for how a walk went: with company, with one place seen completely, with every seat used, with any of the last eight songs again, home in a hurry, and with a whole song.

Three cards have their own evening and cannot be found before it. From the fifth walk a swan may be beside the ferry bridge, once Pell has denied it three times. From the tenth there is slow post at Quill's letter box. From the fifteenth Moss comes back the whole way, and is home under the step on the twentieth. 27 cards in all, and when the last one goes up Nan says so before anything else.

The opening letter and the first conversation teach the whole control set. The middle is free. A signpost among the reeds asks one question: the road passes the Halt and then the orchard, the lane takes them the other way round. Both lead home, and the song follows the order of places in the table either way. The end is the last seat on the jetty. Standing there is not the end, sitting down is. Then the evening goes one shade darker, the song plays, and a paper lantern floats out for every tune that was kept. In the second verse the lanterns rise.

The replay player sees everything in 7 minutes 28 seconds when it presses A at once, and in 8 minutes 55 seconds when it looks at each page for two and a half seconds. It never hesitates, misses a game or turns back, so a person should need about ten. No person has been timed yet.

## No two evenings alike

The number of finished walks picks the kind of evening: clear the first time, then rain, small lights, wind with leaves, snow, and a night when stars fall, in turn. Letters, a few greetings and some of Wick's lines follow it. Nan, Pell and the letter box say something else each time. What you did is still there: a boat folded last time reaches the lake house jetty, and a kite that was ever let up is still up. On a snow evening the six places are drawn again in white, with snow on roofs and branches, no apples and no flowers. Moss, a snail on the way to the ferry, is met at the lake house on the second walk and one place further on each walk after that.

Four stories move one step a walk, and only when somebody stops for them: Pell and the swan that is not there, Bram and who made the mitten, Tamsin's cousin in the tunnel, and what Wick did before there was anybody to walk with. Each step is counted in the save, so a step is never skipped and never told twice.

All of them end, each on its own evening, and afterwards that friend talks about something else:

| From evening | What happens | What is different after it |
| --- | --- | --- |
| 7 | Quill finishes chart ten | |
| 8 to 10 | nothing yet at the ferry, then a honk in the night; a letter for Wick; knocking under the platform; a spare mitten is begun | |
| 11 | a goose came, because Pell hinted | the goose stands at the ferry |
| 12 | Tamsin's cousin came up through the platform | two moles at the Halt, one with a lamp |
| 13 | the goose checks tickets, and Pell had to get off; Bram has outgrown the mitten | the mitten keeps its place on the bench |
| 14 | Wick goes up to say no in person, and is back at the lake house; new mittens for Bram | a small bright star stays over the hill |
| 15, 16 | Quill finds a star that is not lost; the cousin likes the trains from underneath | |
| 17 | Gran comes to sit in the orchard | Gran knits by the swing |
| 18 | Quill writes RESERVED under the small star | |

The evenings are the earliest ones. Somebody who passes a friend by hears the same steps later, in the same order. Wick is away for one stretch of one evening, from the telescope to the lake house, and never on any later walk.
 
From the seventh walk, when the kinds of evening come round again, the greetings about them are new ones. Nan closes the walk with a word about the next evening, which is always true.

What you change stays changed. The lever at the Halt goes over and brings a train each time it is pulled, the mill stays hushed once it is hushed, and the telescope, the frogs and the bells each say what went wrong and point to the next try. None of it can be failed and nothing has to be seen. The choir sings four notes at first, five from the third evening, six from the eighth and seven from the fifteenth. A stone skips further when it is let go just as it glints.

Small remarks rest. The cartridge keeps the evening on which each was last said, and leaves it out for five evenings after that. Where something has to be said, as at a door, the one that has rested longest is taken.

Sitting down is an activity. Each seat lifts the turtle onto it, the score thins, and every seven to eleven seconds one small thing happens: a fish, ducks, a far bell, a moth on the nose, a train on the other shore. There are six by the water and six on dry land, and all six come round before one comes back.

Every place can be left the way it was entered: stand at the west edge and keep pushing left for a third of a second, and the place before comes back with everything in it as it was. Standing there is not leaving.

Left alone, the turtle sits down after twenty seconds and is asleep after forty. The air goes darker, fireflies come out if the weather lets them, and now and then a star falls. Any button wakes it, and that press does nothing else. A pressed with nobody near hums the chord over the shell, and Wick answers.

Somebody who has said everything nods from then on, with a note in place of a sheet of paper, and no button is shown over them. Words that come up at a seat turn by themselves after twenty seconds without a button, because nobody may be there.

## Nothing untrue

The neighbours remember, so they can be wrong. Every line is listed in `src/home/truth.rs`: always true, or true only under a condition written there in Rust. A line in neither list fails the tests. A diary watches the picture, the walker and the buttons, and judges each line at the moment it is on the screen. A sheet that comes up and goes again without words is a fault too. So are words that stand on the sheet for a second and that nobody has judged, wherever in the program they come from: the telescope once named a lost figure on an evening when it had been found, and the check had read only the story file. The test plays evenings with made-up pasts that start in any place, and lives of several whole walks on one cartridge. `TRUTH=evenings,lives,walks,first` plays more. Eight choices in the cartridge are turned into lies on purpose, and each has to be caught; `PLANTS=n` tries every nth choice there is.

## The steps are the instrument

The core loop in one sentence: walk a melody into the evening, stop for what answers, and choose which six tunes come home.

A footstep plays the note the accompaniment is on, so it is always in the chord. East sings an octave up, west stays low, and holding Up lifts the step once more and lets a small quaver go. Notes wait for the next sixteenth, and one that lands on the beat rings longer. Each place has its own tone. The cartridge remembers, for every 64 pixels of path, whether you sang high there. On the next walk the same stretch answers your step with that high note, so a second walk is a duet with the first.

A spark a few paces behind shows where that answer comes from.

The same marks join the song at the end. A place is sixteen eighth notes in it and sixteen stretches on the path, so each stretch where you sang high adds one chord note at its own moment, with a small lit quaver over the lake. Nan points it out. The songs in the book keep their steps too. It does not record whole melodies.

## Signature moment: the lake is real

The world is reflected in the water, live, on a stock machine. An interrupt runs at the end of every screen line and changes the scroll position and the palette for the next one. Below the waterline it walks back up through the picture, squeezed and swaying, so hills, moon, houses, the train lamps and even the title lettering are mirrored from the same 1 KiB of map. Objects get darker, flipped twins. Nothing is drawn twice and nothing is prerendered. The finale puts the player's own song and lanterns on that water.

The same interrupt gives six scroll speeds and a sky that darkens from dusk to midnight as you walk.

## Identity

**Title.** "A Song for the" in the game's type, "Walk Home" in heavy rounded letters that stand on the far shore and are mirrored in the lake.

**Palette.** Four shades. The darkest is the ink of outlines and of anything near. White is kept for light: moon, windows, lamps, lanterns, paper. Skies are made of two neighbouring shades mixed by line, which reads as haze on the real screen and costs no tiles.

**Type.** One 8 by 8 face drawn for this game: wide, soft corners, two-pixel stems, tall lower case. Lines hold eighteen characters, so there is a margin on both sides. Words appear on a sheet of paper that slides up from the bottom; its dotted edge carries the speaker's name. Text types out quickly, A finishes the page, and a small lantern means there is more.

**Motion.** Nothing jumps. Paper slides four lines a frame, places cross in three fade steps, the camera eases ahead of the walker. The water sways by a slow sine that swells when something touches it. Idle things blink.

**Sound.** Four channels, each with one job: pulse one sings, pulse two answers or plays arpeggios, the wave channel is bass, noise is brushes. Every place has its own score in the same family of chords, and sitting down thins it to two voices. Effects borrow a channel for a moment and give it back. For headphones, the notes of the accompaniment hop from ear to ear and the hats answer from the other side; tune, bass and effects stay in the middle. Voices that play in one ear are written louder, so the one speaker of the machine hears them at their old weight. The score is authored in `src/home/music.rs`; a build fails if any part is not exactly in time.

**Input.** Left and Right walk, and each step is a note. Hold Up to lift it. Hold B to hurry. A greets what the small sign points at, and waves at trains. Down sits. Start pauses, shows the song so far, or saves and rests. The song page names the tune of each place and plays the one it points at, and the finished songs open the same way. When a second card is found in one place, the card names both tunes, and Left and Right play them. Select asks Wick to hush or to come out. A press is answered on the same frame it is read.

**Media.** Cartridge label: the word "Home" upside down in dark water under its upright self. Header title `WALKHOMESONG`, version 0, licensee `HB`.

## Budgets

| Resource | Use | Limit |
| --- | --- | --- |
| Cartridge ROM | 256 KiB image, 13 switchable banks holding data and the rooms, games and evenings | 512 banks on MBC5 |
| Fixed bank | 15.8 KiB | 16 KiB |
| Work RAM | 2.7 KiB with line tables and buffers | 8 KiB |
| Battery RAM | two copies of 1,024 bytes, and the older layouts until they are retired | 8 KiB |
| Background tiles | 133 to 160 for each place, bare and under snow | 160 |
| Objects | 128 tiles, 40 objects, 8 by 16 | hardware |
| Vertical blank | object copy, one map column, three tiles, palette: ends on line 151 at worst in the replays | line 153 |
| Frame | no missed frame in either replay, and every line of the picture drawn with its own scroll and shade; the drawing of weather, words and the companion is spread so that none is lost | 60 a second, near enough |

## Saving

The long memory (postcards, songs, habits) and the walk in progress are written together at every new place, at every postcard, and before Nan says that the song is in the book. Two copies take turns. The mark of a copy is spoiled before it is written and restored last, and the copy is read back. A power cut during a write leaves the older copy whole. If both are damaged the game says so at the first press and starts again. "Save and rest" names the place the walk goes on from, or says that the cartridge did not hold it. "New walk" asks first when a walk is under way.

This is layout 6. Layout 4 added what was found and done on the last walk, and on any walk, to the end of layout 3. Layout 5 adds the three late cards, a few more things done, and how far the four stories are. Layout 6 adds the evening on which each small line was last said, Quill's story and a few endings, and has two larger copies of its own. Cartridges with layouts 2 to 5 are read, and their copies are left untouched until both new ones have been written and read back.
