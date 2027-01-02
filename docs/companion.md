# Wick

Wick is the small light that may join the walk. It is an agent in the plain sense: it looks at the state of the walk, picks one call from a short closed list, has that call checked, carries it out, sees what came of it, and remembers a little between walks. It is **authored rules in native code**. It is not a learned model, nothing in it was trained, and it does not generate text. All of its lines were written by hand.

## One turn

About once a second, when no earlier call is still running:

1. **Observe.** `Observe` copies twelve bytes: place, seconds here, stillness, pose, postcards found here, tune kept here tonight, tune kept here last time, position, words left, hints ignored, walks finished, and the next thing ahead that is still new. That last one means looking at every neighbour, so `LookAhead` finds it a quarter of a second before the rest.
2. **Choose.** `PolicyChoose` reads those bytes and returns a tool in A and an argument in B.
3. **Check.** `ToolCheck` refuses a tool outside the list, a line or neighbour that does not exist, humming when nobody is sitting, speech past the allowance of the place, and hints once two have been ignored. Nothing is said over a sleeping turtle, and what was seen before a conversation is looked at again after it. A refused call becomes "follow" and is counted in `wRejected`.
4. **Act.** `ToolRun` does it and writes it to an eight-entry log, `wTrace`.
5. **See.** `CompanionWatch` notices whether a hint was followed or ignored. That result changes later choices on this walk and, through the battery, on later ones.

## Tools

| Number | Name | Argument | Effect |
| --- | --- | --- | --- |
| 0 | follow | none | stay by the walker |
| 1 | say | line 0 to 98, or 255 for one of the rested lines of the place | show one written line |
| 2 | lead | neighbour | drift toward something new and wait there |
| 3 | hum | none | add a voice to the music while the walker sits |
| 4 | glow | none | brighten for a moment |
| 5 | settle | none | land on the shell and hum on from there |
| 6 | remember | fact 0 to 7 | keep one fact about the walker |

No tool can move the walker, press a button, keep a tune, change a postcard or write the save by itself.

## Policy

`CompanionRules` in `asm/home/story.asm` is a table read from the top: place, condition, value, tool, argument. The first rule that holds and still has something to do wins. Every other frame has seven units of thought: a rule for another place costs one and a rule that has to be worked out costs three, so a decision is spread over a few frames and never costs one. What was chosen is checked and begun on the next turn, and dropped if anything came in between. The order is the character: resting together comes first, then greeting, then one step of its own story, then the tune that was just kept compared with last time, then pace, then hints.

`PolicyChoose` is one jump. Anything that reads the twelve bytes and answers in A and B, or sets carry to be asked again in the next frame, can take its place, and the check behind it does not change.

Each line has a condition that makes it true, not only likely. "You don't stop much, do you?" needs a walker who never sat down tonight and found at most one thing. "This is where I found you" needs the seat where it happened. A habit is asked about only if the last walk showed it, and only while it does not show here tonight. "Nothing from the halt tonight. Yet." is about tonight and says so. After "I'll be quiet now" Wick says nothing more at the lake house.

A line that was said stays away for five evenings. The evening is kept with the line in the save, and the check refuses it as well, so no rule can bring it back sooner.

Wick has a story that goes on. Somebody up there keeps writing. On the fourteenth evening at the earliest, and only with a walker who has listened so far, Wick goes up from the hill to say no in person, and comes back down at the lake house the same evening. While Wick is up there nothing is said and no tool runs. From then on a small star stays over the hill, and Wick is on every walk as before.

When the walker dozes off, Wick lands on the shell and keeps the light on.

## Stopping it

Select sends Wick in at once. The current words leave, the light goes out and no tool runs until Select is pressed again. The choice is kept in the save.

## What the tests show

`src/home/truth.rs` judges every line in the story, Wick's included, on a diary kept from the screen, the walker and the buttons. It never reads the rule that chose the line. See "Nothing untrue" in [design.md](design.md).

`cargo test --release --test home` plays the real image by controller. It shows that Wick comments on the same or a different tune after a power cycle, and says neither without the battery; that the log does not move after Select; and that six impossible rules written into the table are refused and logged nowhere while the walk carries on.
