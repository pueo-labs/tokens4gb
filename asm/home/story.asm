; Words, neighbours and rules. Everything here is data: change a line, a place
; or a rule without touching the engine. Lines hold eighteen letters, which
; leaves the same margin on both sides.

DEF A_SEAT EQU 64

; Story flags. Flag 0 means none.
DEF FL_PELL EQU 1
DEF FL_TRAIN EQU 2
DEF FL_MITTEN EQU 3
DEF FL_RETURNED EQU 4
DEF FL_BRAM EQU 5
DEF FL_NAN_DOOR EQU 6
DEF FL_NAN_JETTY EQU 7
DEF FL_OWL EQU 8
DEF FL_FROGS EQU 9
DEF FL_MOLE EQU 10
DEF FL_KITE EQU 11
DEF FL_BOAT EQU 12
DEF FL_LETTER EQU 13
DEF FL_LAMP EQU 14
DEF FL_PELL_TWICE EQU 15
DEF FL_BRAM_TWICE EQU 16
DEF FL_MOLE_TWICE EQU 17
DEF FL_OWL_TWICE EQU 18
DEF FL_STILL EQU 19      ; the mill is at rest for tonight
DEF FL_MOSS EQU 20       ; the snail is in this place
DEF FL_KITE_UP EQU 21
DEF FL_BOAT_IN EQU 22    ; a folded boat has reached the jetty
DEF FL_LANE EQU 23       ; the orchard comes before the halt
DEF FL_MOSS_MET EQU 24
DEF FL_KITE_OFF EQU 25   ; no longer on its post
DEF FL_PELL_HUM EQU 26   ; everything said: a nod from now on
DEF FL_MOLE_HUM EQU 27
DEF FL_OWL_HUM EQU 28
DEF FL_BRAM_HUM EQU 29
DEF FL_MOSS_HUM EQU 30
DEF FL_NAN_HUM EQU 32
DEF FL_SLEPT EQU 33      ; dozed off somewhere tonight
DEF FL_SEATED EQU 34     ; and the five after it: three seconds in that seat
DEF FL_AGAIN EQU 31      ; at least one walk finished before this one
; From 40 on they are kept apart, at the end of the save.
DEF FL_LATER EQU 40      ; told the frogs "another night"
DEF FL_PROMISE EQU 41    ; promised Bram to look
DEF FL_LET_LIE EQU 42    ; left the letter in the boat alone
DEF FL_SWAN EQU 43       ; there is one after all
DEF FL_TREE EQU 44       ; the bare tree has been explained
DEF FL_LIGHT_TALE EQU 45 ; Wick has told tonight's part
DEF FL_CARD_POST EQU 46  ; the slow post has been collected tonight

DEF CARD_BELL EQU 0
DEF CARD_STONES EQU 1
DEF CARD_MOON EQU 2
DEF CARD_LIGHTS EQU 3
DEF CARD_FROGS EQU 4
DEF CARD_BOAT EQU 5
DEF CARD_TRAIN EQU 6
DEF CARD_LAMP EQU 7
DEF CARD_MITTEN EQU 8
DEF CARD_APPLES EQU 9
DEF CARD_PAIR EQU 10
DEF CARD_SWING EQU 11
DEF CARD_STARS EQU 12
DEF CARD_MILL EQU 13
DEF CARD_METEORS EQU 14
DEF CARD_DOOR EQU 15
DEF CARD_JETTY EQU 16
DEF CARD_MINUTE EQU 17
DEF CARD_COMPANY EQU 18
DEF CARD_CORNERS EQU 19
DEF CARD_SEATS EQU 20
DEF CARD_SAME EQU 21
DEF CARD_LATE EQU 22
DEF CARD_WHOLE EQU 23
DEF CARD_SWAN EQU 24
DEF CARD_POST EQU 25
DEF CARD_BACK EQU 26
DEF NO_CARD EQU $ff
; Things that wait for a later evening: walks finished before it.
DEF WALK_SWAN EQU 4
DEF WALK_POST EQU 9
DEF WALK_MOSS EQU 14     ; the snail comes back, a place each walk
DEF WALK_HOME EQU 19     ; and is home
DEF JETTY_X EQU 728

SECTION FRAGMENT "Story", ROMX

; A lift raises a drawing off the ground. For a seat it is the height of the
; plank, and the walker climbs up to it.
; x, lift, tile, kind, flag, script, card
MACRO actor
    dw \1
    db \2, \3, \4, \5
    dw \6
    db \7
ENDM

StoryPlaces: dw AtFerry, AtReeds, AtHalt, AtOrchard, AtHill, AtHouse

AtFerry:
    db SONG_FERRY
    dw 66, 0, 0
    db 6
    actor 152, 0, SPR_HERON, A_WIDE | A_TALL | A_WEST, 0, ScriptPell, NO_CARD
    actor 304, 0, NO_TILE, 0, 0, ScriptStones, CARD_STONES
    actor 440, 0, NO_TILE, 0, 0, ScriptBell, CARD_BELL
    actor 648, 8, NO_TILE, A_SEAT, 0, ScriptMoon, CARD_MOON
    actor 540, 0, SPR_MOSS, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
    actor 372, -14, SPR_SWAN, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_SWAN, ScriptSwan, NO_CARD
AtReeds:
    db SONG_REEDS
    dw 24, 930, ScriptCatchUp
    db 5
    actor 256, 5, NO_TILE, A_SEAT, 0, ScriptLights, CARD_LIGHTS
    actor 430, 5, SPR_FROG, A_WIDE | A_TWO | A_MIRROR, 0, ScriptFrogs, CARD_FROGS
    actor 828, 0, NO_TILE, 0, 0, ScriptBoat, CARD_BOAT
    actor 960, 0, NO_TILE, 0, 0, ScriptSign, NO_CARD
    actor 690, 0, SPR_MOSS, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
AtHalt:
    db SONG_HALT
    dw 24, 470, ScriptTrain
    db 7
    actor 256, 8, NO_TILE, A_SEAT, 0, ScriptBench, CARD_MITTEN
    actor 404, 0, NO_TILE, 0, 0, ScriptBoard, NO_CARD
    actor 660, 0, SPR_MOLE, A_WIDE | A_TWO | A_WEST, 0, ScriptMole, NO_CARD
    actor 724, 0, SPR_LEVER, A_WIDE, FL_LAMP, ScriptLever, CARD_LAMP
    actor 724, 0, SPR_LEVER_ON, A_WIDE | A_SHOWN_BY, FL_LAMP, ScriptLever, CARD_LAMP
    actor 330, 0, SPR_HEDGEHOG, A_WIDE | A_TWO | A_SHOWN_BY, FL_LANE, ScriptBram, CARD_PAIR
    actor 510, 0, SPR_MOSS, A_WIDE | A_TWO | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
AtOrchard:
    db SONG_ORCHARD
    dw 24, 0, 0
    db 5
    actor 250, 0, NO_TILE, 0, 0, ScriptApples, CARD_APPLES
    actor 487, 0, NO_TILE, 0, 0, ScriptLetterBox, NO_CARD
    actor 640, 0, SPR_HEDGEHOG, A_WIDE | A_TWO | A_WEST, 0, ScriptBram, CARD_PAIR
    actor 752, 0, NO_TILE, 0, 0, ScriptSwing, CARD_SWING
    actor 370, 0, SPR_MOSS, A_WIDE | A_TWO | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
AtHill:
    db SONG_HILL
    dw 24, 0, 0
    db 8
    actor 276, 0, NO_TILE, 0, 0, ScriptKite, NO_CARD
    actor 284, 2, SPR_KITE, A_WIDE, FL_KITE_OFF, 0, NO_CARD
    actor KITE_X, KITE_LIFT, SPR_KITE, A_WIDE | A_BOB | A_SHOWN_BY, FL_KITE_UP, 0, NO_CARD
    actor 548, 0, NO_TILE, 0, 0, ScriptTelescope, CARD_STARS
    actor 613, 10, SPR_OWL, A_WIDE | A_TWO | A_WEST, 0, ScriptOwl, NO_CARD
    actor 804, 2, NO_TILE, A_SEAT, 0, ScriptBlanket, CARD_METEORS
    actor 920, 0, NO_TILE, 0, 0, ScriptWall, CARD_MILL
    actor 430, 0, SPR_MOSS, A_WIDE | A_TWO | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
AtHouse:
    db SONG_HOUSE
    dw 24, 668, JettySign ; a caption, not a script
    db 8
    actor JETTY_X, 1, NO_TILE, A_SEAT, 0, ScriptJettyEnd, NO_CARD
    actor 200, 8, NO_TILE, A_SEAT, 0, ScriptMinute, CARD_MINUTE
    actor 500, 0, NO_TILE, 0, FL_NAN_DOOR, ScriptDoor, CARD_DOOR
    actor 524, 0, SPR_NAN, A_WIDE | A_MIRROR | A_SHOWN_BY, FL_NAN_DOOR, ScriptNanDoor, NO_CARD
    actor 690, 0, SPR_NAN, A_WIDE | A_TWO | A_WEST | A_MIRROR | A_SHOWN_BY, FL_NAN_JETTY, 0, NO_CARD
    actor 460, 0, NO_TILE, 0, 0, ScriptWindow, NO_CARD
    actor 330, 0, SPR_MOSS, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
    actor 612, -9, SPR_BOAT, A_WIDE | A_BOB | A_SHOWN_BY, FL_BOAT_IN, ScriptBoatIn, NO_CARD

; ---- beginnings -----------------------------------------------------------------

ScriptLetter:
    who "A card from Nan", SFX_TALK_LOW
    say "The lake house is", "warm. The kettle", "is on."
    say "Take the long way.", "Every way home has", "a song in it."
    say "Keep one tune from", "each place, and", "bring me yours."
    done
; After that it is a different letter on each of five evenings in turn.
ScriptAgain:
    flag_on FL_AGAIN
    who "A card from Nan", SFX_TALK_LOW
    if_walks 6, .later
.evening
    if_night 2, .warm
    if_night 3, .wind
    if_night 4, .snow
    if_night 5, .stars
    if_ever CARD_SWAN, .tune
    if_told TALE_PELL, 3, .swan
.tune
    if_any wLastKept, 6, .hum
    say "I still have the", "quiet you brought", "me last time."
    goto .rain
.hum
    say "I have hummed your", "last one all week."
.rain
    say "It looks like", "rain. You do not", "melt. I checked."
    if_any wLastLifts, 12, .high
    say "Hold Up as you go", "and your steps", "sing it higher."
    done
.high
    say "Where you sang", "high last time,", "the path hums it."
    done
.warm
    say "Too warm to sleep.", "The small lights", "think so too."
    say "Bring me whatever", "the evening gives", "you. No hurry."
    done
.wind
    say "The wind took my", "washing. See a", "sock? Be kind."
    say "It will be in your", "face all the way.", "Lean on it a bit."
    done
.snow
    say "Snow today. I put", "the big kettle on.", "And the small one."
    if_ever CARD_SWAN, .sit
    if_told TALE_PELL, 3, .swan
.sit
    say "Sit somewhere on", "the way. Snow is", "best heard so."
    done
.stars
    say "They say the stars", "will fall tonight.", "Mind your shell."
    say "I have saved you", "the window seat", "and some cake."
    done
; From the seventh evening on, what is new comes before the weather.
.later
    if_ever CARD_BACK, .second
    if_walks WALK_HOME, .step
    if_walks WALK_MOSS + 1, .second
    if_walks WALK_MOSS, .boat
    if_ever CARD_POST, .second
    if_walks WALK_POST, .post
.second
    if_ever CARD_SWAN, .skies
    if_told TALE_PELL, 3, .swan
.skies
    if_night 2, .warm2
    if_night 3, .wind2
    if_night 4, .snow2
    if_night 5, .stars2
    say "Rain again. I have", "put the bucket", "under the music."
    done
.warm2
    say "It is so warm that", "the butter went", "out for a walk."
    done
.wind2
    say "Found the sock. It", "was on the weather", "cock. Keep going."
    done
.snow2
    say "Snow. Both kettles", "are on. The cat is", "on the kettles."
    done
.stars2
    say "Stars tonight. I", "have the window", "seat warm already."
    done
.post
    say "Something came for", "you. I sent it to", "Quill by mistake."
    done
.boat
    say "Somebody waved", "from the boat. It", "took a while."
    done
.step
    say "Somebody lives", "under my step now.", "Slowly."
    done
.swan
    say "Pell writes: NO", "SWAN HERE. Twice.", "Do go and look."
    done
ScriptReplace:
    say "You are part way", "home already.", "Start a new walk?"
    ask "Begin again", "Keep my walk", .keep
    result 0
    done
.keep
    result 1
    done
; Both copies of the save were damaged.
ScriptLost:
    say "Your old walks got", "wet and cannot be", "read. I am sorry."
    say "This is a fresh", "start. The rest is", "as it was."
    done
; The cartridge did not hold what was written to it.
ScriptNoSave:
    say "This cartridge did", "not keep the walk.", "Check its battery."
    done
ScriptNoSongs:
    say "No songs yet.", "Walk home once and", "one will be here."
    done

; ---- the ferry bridge -------------------------------------------------------------

ScriptPell: elsewhere PellTalk

; Everything has been said. A nod, and the evening goes on. No paper comes up
; for it: a sheet with a name and no words looks like a fault.
MACRO nod
    mood 1
    sound SFX_LIGHT
    fx SPR_NOTE, 0, 70, 0, -7, 0, 24, 0
    pause 44
    done
ENDM
ScriptNod: nod

; Only when Pell has gone on about it for long enough.
ScriptSwan:
    ripple 1
    if_ever CARD_SWAN, .known
    say "A swan. It looks", "at you as though", "you were late."
    close_paper
    pause 40
    ripple 2
    card CARD_SWAN
    done
.known
    if_night 1, .rain
    if_night 4, .snow
    say "It has decided you", "are furniture."
    done
.rain
    say "It is raining. The", "swan has noticed,", "and blames you."
    done
.snow
    say "White on white. It", "thinks you cannot", "see it. You nod."
    done

ScriptBell:
    sound SFX_BELL
    fx SPR_NOTE, -6, 68, -5, -7, 0, 30, 0
    pause 22
    fx SPR_NOTE, 8, 66, 6, -6, 0, 30, 0
    ripple 2
    pause 70
    if_card CARD_BELL, .rung
    say "It swings a while", "after you let go."
    close_paper
    pause 60
    sound SFX_BELL
    pause 20
    fx SPR_SPARK, 40, 58, 0, 0, 0, 40, F_TWINKLE
    pause 70
    say "Across the water,", "another bell", "answers."
    card CARD_BELL
    done
.rung
    say "Across the water,", "someone is getting", "tired of this."
    done

ScriptStones:
    if_card CARD_STONES, .again
    say "A bucket of flat", "stones. HELP", "YOURSELF, it says."
.again
    say "Hold A to lean", "back. Let go to", "throw."
    native SkipStones
    if_fail .sank
    say "It skips away into", "the dark, and the", "rings come back."
    if_card CARD_STONES, .over
    card CARD_STONES
.over
    done
.sank
    say "Plop. The lake has", "one more stone."
    ask "Try again", "Leave it", .over
    goto .again

; The fish and the moons come first, with the water in full view. The words
; would cover it, so they wait, and they are about something already seen.
ScriptMoon:
    pause 50
    sound SFX_SKIP
    fx SPR_FISH, 34, 100, 9, -26, 3, 18, F_WIDE
    ripple 1
    pause 38
    fx SPR_SPLASH, 56, 98, 0, 0, 0, 12, 0
    sound SFX_PLOP
    ripple 3
    pause 50
    fx SPR_MOON, 46, 116, 0, 0, 0, 90, F_WIDE
    sound SFX_TWINKLE
    pause 180
    if_card CARD_MOON, .over
    say "A fish jumped, and", "for a moment there", "were two moons."
    close_paper
    pause 30
    card CARD_MOON
.over
    done

; ---- the reeds --------------------------------------------------------------------

ScriptLights:
    fx SPR_SPARK, -40, 84, 4, -2, 0, 120, F_TWINKLE | F_MIRROR
    pause 40
    fx SPR_SPARK, 46, 76, -4, 1, 0, 120, F_TWINKLE | F_MIRROR
    sound SFX_TWINKLE
    pause 40
    fx SPR_SPARK, 12, 62, -2, 2, 0, 110, F_TWINKLE | F_MIRROR
    fx SPR_SPARK, -18, 70, 3, 1, 0, 110, F_TWINKLE | F_MIRROR
    pause 90
    if_card CARD_LIGHTS, .over
    say "You sit. The reeds", "decide that you", "are one of them."
    close_paper
    pause 30
    native WickJoins
    if_fail .old
    who "A small light", SFX_TALK_WICK
    say "Oh! You stopped.", "Hardly anyone", "stops."
    say "I'm Wick. Very", "small, but I go a", "long way."
    say "May I come? Select", "tells me to hush."
.old
    card CARD_LIGHTS
.over
    done

; The first walk need not be lonely even for someone who never sits.
ScriptCatchUp:
    native WickMissing
    if_fail .over
    native WickJoins
    who "A small light", SFX_TALK_WICK
    say "Wait! I am not", "built for running.", "I have no legs."
    say "I'm Wick. You went", "right past me. I", "came anyway."
    say "Select tells me to", "hush, if you like."
.over
    done

ScriptFrogs:
    who "Ollo", SFX_FROG
    if_set FL_FROGS, .again
    flag_on FL_FROGS
    if_then FL_LATER, .promised
    if_ever CARD_FROGS, .known
    if_before FL_FROGS, .still
    say "Shh. We are one", "voice short, and", "the moon is up."
    say "Left is low. Up is", "middle. Right is", "high. Watch us."
    say "We sing, then you", "sing it back. Yes?"
    goto .sing
.promised
    say "You said another", "night. This is", "another night."
    goto .how
.still
    say "You again! Still", "one voice short.", "Still yours."
    goto .how
.known
    if_night 1, .forgot
    if_night 3, .forgot
    if_night 5, .humming
    say "Our turtle! We", "kept your place by", "the log."
    goto .how
.forgot
    say "Shh. We had it all", "day, and now it is", "gone. Help us."
    goto .how
.humming
    say "You came. Now we", "can stop humming", "and sing."
.how
    say "Left low, then Up,", "Right high. Watch."
    goto .sing
.again
    say "From the top then.", "Left, Up, Right.", "Low to high."
.sing
    mood 1
    native FrogChoir
    if_late .left
    if_fail .wrong
    who "Ollo", SFX_FROG
    if_card CARD_FROGS, .encore
    if_ever CARD_FROGS, .found
    say "That was it! You", "can hear the gap", "close, can't you?"
    card CARD_FROGS
    done
.found
    say "There it is again.", "We only ever lose", "it between walks."
    card CARD_FROGS
    done
.encore
    say "Better every time.", "Don't tell the", "others I said so."
    done
.wrong
    mood 0
    who "Ollo", SFX_FROG
    say "Hm. Brave, though."
    ask "Once more", "Another night", .later
    goto .sing
.later
    flag_on FL_LATER
    done
; Walking off is no mistake.
.left
    mood 0
    who "Ollo", SFX_FROG
    say "We'll be here. It", "is our log."
    done

ScriptBoat:
    if_set FL_BOAT, .gone
    say "An old boat. On", "the seat a page of", "somebody's letter."
    ask "Fold it", "Leave it", .over
    flag_on FL_BOAT
    flag_off FL_LET_LIE
    say "You fold it twice,", "and twice again."
    close_paper
    sound SFX_TURN
    fx SPR_BOAT, 30, 88, 5, 0, 0, 0, F_WIDE | F_MIRROR
    ripple 1
    pause 120
    say "It sits up and", "sails. It knows", "where to go."
    card CARD_BOAT
    done
.gone
    say "Only the boat now,", "going nowhere very", "peacefully."
    done
.over
    flag_on FL_LET_LIE
    say "You leave it. Some", "letters are only", "resting."
    done

; A choice with nothing wrong in it: which of two places comes next.
ScriptSign:
    say "One post, two", "arms. STATION ROAD", "and ORCHARD LANE."
    ask "Station first", "Orchard first", .lane
    flag_off FL_LANE
    say "By the station,", "then. The orchard", "will keep."
    done
.lane
    flag_on FL_LANE
    say "By the orchard,", "then. Trains run", "late anyway."
    done

; A snail going the other way. Each walk finds it one place further along.
ScriptMoss:
    if_set FL_MOSS_HUM, ScriptNod
    who "Moss", SFX_TALK_LOW
    if_set FL_MOSS_MET, .more
    flag_on FL_MOSS_MET
    if_walks WALK_MOSS, .back
    if_walks 6, .ferry
    if_before FL_MOSS_MET, .friend
    say "I am going to the", "ferry. I left this", "morning. Or May."
    if_walks 2, .passing
    say "You live here? How", "quick. I am nearly", "past the garden."
    done
.passing
    say "You go the other", "way? How quick.", "Mind my trail."
    done
.friend
    if_walks 5, .reeds
    if_walks 4, .halt
    if_walks 3, .orchard
    say "You again! We are", "both fast. It is", "downhill now."
    done
.orchard
    say "An apple fell next", "to me. I am three", "days into it."
    done
.halt
    say "I considered the", "train. But then", "you miss it all."
    done
.reeds
    say "I can smell the", "lake. Or I am the", "lake. Damp, so."
    done
.ferry
    say "Made it! You took", "six walks. I took", "one."
    say "The boat goes at", "first light. I may", "run for it."
    done
; Six walks out, a winter across the water, and six walks back.
.back
    if_walks WALK_HOME, .home
    if_walks WALK_MOSS + 4, .hill
    if_walks WALK_MOSS + 3, .apple
    if_walks WALK_MOSS + 2, .train
    if_walks WALK_MOSS + 1, .weather
    say "Off the boat. The", "other side is nice", "and also damp."
    done
.weather
    say "I brought you some", "weather. It fell", "off at the bridge."
    done
.train
    say "The train offered.", "I said I was in no", "hurry. It left."
    done
.apple
    say "That apple is", "still here. So is", "my trail. Good."
    done
.hill
    say "Up is slower. So I", "have brought more", "time."
    done
.home
    if_ever CARD_BACK, .settled
    say "Home. I only went", "to see if I would", "come back."
    card CARD_BACK
    done
.settled
    say "I live under the", "step. Third leaf.", "Do knock."
    done
.more
    flag_on FL_MOSS_HUM
    if_walks WALK_HOME, .staying
    say "Don't let me keep", "you. I am passing", "a leaf."
    done
.staying
    say "I'm not going", "anywhere. It is", "taking all day."
    done

ScriptBoatIn:
    if_set FL_BOAT, .tonight
    say "Your boat from", "last time. It has", "been here since."
    done
.tonight
    say "The paper boat. It", "knew the way, and", "it got in first."
    done

; ---- the night halt -----------------------------------------------------------------

ScriptBench:
    pause 30
    if_set FL_MITTEN, .over
    if_set FL_RETURNED, .over
    if_ever CARD_MITTEN, .again
    if_set FL_BRAM, .left
    say "Something soft is", "under you.", "A mitten."
    say "Small. Red, you", "think. It smells", "of apples."
    goto .take
.left
    say "Something soft. A", "mitten. A left", "one."
    goto .take
.again
    if_told TALE_BRAM, 5, .left_there
    if_told TALE_BRAM, 2, .name
.evening
    if_night 3, .back
    if_night 5, .back
    if_night 1, .soft
    say "You know it before", "you look. Small,", "red, and lost."
    goto .take
.back
    say "The red mitten,", "back on its bench.", "It likes it here."
    goto .take
.soft
    say "Something soft.", "You don't need to", "look this time."
    goto .take
.name
    if_night 1, .evening
    if_night 5, .evening
    say "The red mitten. It", "has BRAM sewn in.", "It looks proud."
    goto .take
.left_there
    if_night 2, .usual
    if_night 4, .usual
    say "The mitten, right", "where it was put.", "You sit anyway."
    goto .take
.usual
    say "Small, red, and", "not lost at all.", "You take it home."
.take
    flag_on FL_MITTEN
    flag_off FL_BRAM_HUM ; there is more to say to the owner now
    card CARD_MITTEN
.over
    done

ScriptBoard:
    if_set FL_LAMP, .lever
    if_set FL_TRAIN, .gone
    say "NEXT TRAIN", "through, not", "stopping."
    done
.gone
    say "NEXT TRAIN", "when the signal", "says so."
    done
.lever
    say "NEXT TRAIN", "whenever somebody", "pulls the lever."
    done

ScriptTrain:
    sound SFX_WHISTLE
    native TrainStart
    flag_on FL_TRAIN
    sound SFX_TRAIN
    done

ScriptWave:
    sound SFX_LIGHT
    fx SPR_NOTE, 0, 74, 0, -8, 0, 24, 0
    if_card CARD_TRAIN, .over
    pause 30
    sound SFX_WHISTLE
    pause 30
    say "You wave at every", "window. In the end", "one, a hand."
    close_paper
    pause 40
    flag_off FL_MOLE_HUM
    card CARD_TRAIN
.over
    done

ScriptMole: elsewhere MoleTalk

; Pull it well and something comes of it, tonight and every time after.
ScriptLever:
    if_set FL_LAMP, .again
    say "A signal lever.", "Listen for three", "bells, then A."
.try
    native SignalBells
    if_late .late
    if_fail .early
    sound SFX_LEVER
    flag_on FL_LAMP
    pause 20
    sound SFX_LIGHT
    fx SPR_SPARK, 31, 72, 0, 0, 0, 90, F_TWINKLE
    say "Down the line a", "lamp turns over.", "All clear."
    card CARD_LAMP
    goto .train
.again
    say "It says clear. You", "pull it again, for", "the sound."
    close_paper
    flag_off FL_LAMP     ; up, and down once more
    sound SFX_CREAK
    pause 24
    sound SFX_LEVER
    flag_on FL_LAMP
    pause 30
.train
    sound SFX_WHISTLE
    native TrainStart
    flag_on FL_TRAIN
    sound SFX_TRAIN
    done
.early
    flag_on FL_LAMP      ; it gives a little, and springs back
    pause 8
    flag_off FL_LAMP
    who "Tamsin", SFX_TALK_MID
    say "On the third!", "Everyone is early", "at first."
    ask "Again", "Leave it", .over
    goto .try
.late
    who "Tamsin", SFX_TALK_MID
    say "That was the third", "going by. A little", "sooner."
    ask "Again", "Leave it", .over
    goto .try
.over
    done

; ---- the orchard ----------------------------------------------------------------------

ScriptApples:
    if_card CARD_APPLES, .bare
    say "The last apples", "hold on. Press A", "to lean on it."
    native ShakeTree
    say "You keep the small", "one. Small ones", "are always best."
    card CARD_APPLES
    done
.bare
    native ShakeBare
    if_set FL_TREE, .shaken
    flag_on FL_TREE
    say "Only leaves now.", "The tree would", "like a rest."
.shaken
    done

ScriptLetterBox:
    if_set FL_LETTER, .empty
    if_ever CARD_POST, .note
    if_walks WALK_POST, .post
.note
    flag_on FL_LETTER
    sound SFX_CREAK
    if_set FL_AGAIN, .again
    say "A note: GONE UP", "THE HILL. SUPPER", "IS IN THE OVEN. Q."
    done
.again
    if_night 2, .warm
    if_night 3, .wind
    if_night 4, .snow
    if_night 5, .stars
    say "A note: HAVE WE", "MET THIS STAR", "BEFORE? LATE. Q."
    done
.warm
    say "A note: DO NOT", "FEED THE OWL. THE", "OWL SAID SO. Q."
    done
.wind
    say "A note: CHART 9", "BLEW AWAY. IT WAS", "WRONG ANYWAY. Q."
    done
.snow
    say "A note: FOUND A", "NEW STAR. NO. IT", "WAS SNOW. Q."
    done
.stars
    say "A note: DON'T WAIT", "UP. I SHALL BE", "COUNTING. Q."
    done
; The slow post.
.post
    flag_on FL_LETTER
    flag_on FL_CARD_POST
    sound SFX_CREAK
    say "Under Quill's note", "is a card for you.", "It has a trail."
    card CARD_POST
    done
.empty
    if_set FL_CARD_POST, .trail
    say "You put the note", "back just as it", "was."
    done
.trail
    say "Only the trail", "now. It goes on", "down the post."
    done

ScriptBram: elsewhere BramTalk

ScriptSwing:
    if_card CARD_SWING, .ride
    say "A plank, two", "ropes, and a kind", "old branch."
.ride
    say "Press A each time", "you pass the", "bottom."
    native SwingRide
    if_fail .slow
    if_card CARD_SWING, .over
    say "For a moment you", "can see the whole", "way home."
    card CARD_SWING
.over
    done
.slow
    say "You sway to a", "stop. That was", "nice too."
    ask "Again", "Climb down", .over
    goto .ride

; ---- windmill hill ------------------------------------------------------------------------

ScriptKite:
    if_set FL_KITE, .gone
    if_set FL_KITE_UP, .still
    say "A paper kite, tied", "to its post. Its", "tail is asleep."
    ask "Let it up", "Let it sleep", .over
    flag_on FL_KITE
    flag_on FL_KITE_OFF
    close_paper
    sound SFX_RUSTLE
    fx SPR_KITE, 8, 82, 4, -10, 0, 55, F_WIDE
    pause 110
    flag_on FL_KITE_UP
    say "It climbs to the", "end of its string,", "and looks about."
    say "It will still be", "up there when you", "come by again."
    done
.still
    flag_on FL_KITE
    say "Your kite, still", "up from last time.", "It tugs hello."
    done
.gone
    say "The string hums in", "your hand. All", "well up there."
.over
    done

ScriptOwl: elsewhere OwlTalk

ScriptTelescope:
    native StarSearch
    if_fail .later
    if_card CARD_STARS, .over
    flag_off FL_OWL_HUM  ; Quill will want to hear
    card CARD_STARS
.over
    done
.later
    say "You step back. The", "sky goes on being", "up there."
    done

ScriptBlanket:
    pause 30
    say "You lie back. Keep", "count of them if", "you like."
    close_paper
    native CountMeteors
    if_fail .off
    say "Exactly so. Quill", "got a different", "number."
    goto .card
.off
    say "Or was it?", "They were quick."
.card
    if_card CARD_METEORS, .over
    card CARD_METEORS
.over
    done

ScriptWall:
    if_card CARD_MILL, .over
    say "A wall the right", "height to lean on.", "Hold A and hush."
    native HushMill
    if_fail .moved
    say "The sails stop,", "and stay stopped.", "The grass thinks."
    card CARD_MILL
    done
.moved
    say "The mill creaks", "on. Hold A until", "it forgets you."
    done
.over
    say "Still. Stiller", "than a picture of", "it."
    done

; ---- the lake house -----------------------------------------------------------------------------

ScriptMinute:
    pause 90
    if_card CARD_MINUTE, .over
    say "You can see the", "lamp from here. It", "will keep."
    close_paper
    pause 60
    card CARD_MINUTE
.over
    done

ScriptWindow:
    say "Two cups on the", "table. One is", "yours."
    done

ScriptDoor:
    sound SFX_KNOCK
    pause 40
    flag_on FL_NAN_DOOR
    sound SFX_CREAK
    pause 30
    who "Nan", SFX_TALK_LOW
    if_walks 6, .second
    if_night 1, .rain
    if_night 2, .warm
    if_night 3, .wind
    if_night 4, .snow
    if_night 5, .stars
    say "I heard you on the", "path. Nobody else", "walks like that."
    goto .in
.rain
    if_any wSat, P_HILL, .puddle ; it is dry from the hill on
    say "You are wet right", "through. Good. The", "kettle is on."
    goto .in
.puddle
    say "You are wet, and", "you sat down in", "it. Of course."
    goto .in
.warm
    say "The door was open", "anyway. It is that", "warm. Hello, you."
    goto .in
.wind
    say "Quick, before the", "leaves get in.", "Too late. Hello."
    goto .in
.snow
    say "Stamp your feet. I", "saw you come down", "the bank."
    goto .in
.stars
    say "Did you wish? No,", "don't say. Tell", "the kettle."
    goto .in
.second
    if_night 1, .rain2
    if_night 2, .warm2
    if_night 3, .wind2
    if_night 4, .snow2
    say "I counted nine and", "left the rest for", "you. Hello."
    goto .in
.rain2
    say "Wet again. I have", "put a towel where", "you drip."
    goto .in
.warm2
    say "Too warm to knit.", "I have been ready", "since noon."
    goto .in
.wind2
    say "I swept twice. The", "leaves think it is", "a game."
    goto .in
.snow2
    say "Snow on your", "shell. Leave it.", "It suits you."
.in
    if_card CARD_DOOR, .kept
    card CARD_DOOR
.kept
    who "Nan", SFX_TALK_LOW
    if_walks 1, .usual
    say "Now then. Did you", "bring me one? Come", "and sit out there."
    done
; What reached her before the walker did. Each evening asks in another order.
.usual
    if_night 2, .mill
    if_night 3, .kite
    if_night 4, .mitten
    if_night 5, .rest
.train
    if_set FL_LAMP, .blew
.mill
    if_set FL_STILL, .hushed
.kite
    if_set FL_KITE, .flying
.mitten
    if_set FL_RETURNED, .waved
.rest
    if_set FL_SLEPT, .slept
    if_set FL_BOAT, .boat
    if_set FL_LAMP, .blew
    if_set FL_STILL, .hushed
    if_night 4, .chair
    if_night 2, .moth
    say "I have kept our", "places at the end.", "Bring the song."
    done
.moth
    say "I have been saving", "my ears all day.", "Come to the water."
    done
.chair
    say "I have blanket and", "cup. You bring the", "song. Come on."
    done
.blew
    say "A train blew, and", "I thought: that's", "a good third bell."
    goto .water
.hushed
    say "The mill stopped.", "I thought: there", "you are, then."
    goto .water
.flying
    say "I can see a kite", "from the sink. Now", "I wash up slowly."
    goto .water
.waved
    say "Word is, somebody", "has two mittens.", "Word is, you."
    goto .water
.slept
    say "You look rested.", "Nodded off on the", "way? Very good."
    goto .water
.boat
    say "A paper boat came", "in first. I gave", "it a biscuit."
.water
    say "Come and sit out", "at the end."
    done
ScriptNanDoor:
    if_set FL_NAN_HUM, ScriptNod
    flag_on FL_NAN_HUM
    who "Nan", SFX_TALK_LOW
    say "Go on to the end,", "and sit. Songs", "carry best there."
    done

ScriptJettyEnd:
    if_set FL_NAN_DOOR, .together
    pause 40
    say "You walk past your", "own front door, to", "where the lake is."
    if_card CARD_JETTY, .kept
    card CARD_JETTY
.kept
    flag_on FL_NAN_JETTY
    sound SFX_CREAK
    pause 30
    who "Nan", SFX_TALK_LOW
    say "There you are. I", "had the door open", "and everything."
    goto .play
.together
    flag_off FL_NAN_DOOR
    flag_on FL_NAN_JETTY
    pause 30
    who "Nan", SFX_TALK_LOW
.play
    say "There. Let's hear", "it, then. All of", "it, ferry first."
    say "Press START if you", "would like the tea", "before the end."
    native Finale
    native FinaleWords
    done

; What Nan says depends on the song that was played.
NanSpeaks:
    who "Nan", SFX_TALK_LOW
    done
NanWhole:
    say "Six places and not", "one gap. I counted", "on my fingers."
    done
NanSame:
    say "The same tunes as", "last time. Good.", "They fit you."
    done
NanGaps:
    say "I like the quiet", "parts. That's you", "looking at things."
    done
NanSilent:
    say "Not one note. What", "a long, lovely", "quiet. Thank you."
    done
; No tunes, but the steps sang.
NanOnly:
    say "No tunes at all.", "Only you, walking.", "I liked that."
    done
NanFeet:
    say "And your own feet,", "high and clear all", "the way through."
    done
NanFeetSome:
    say "And your own feet,", "singing high in", "places. I heard."
    done
NanBoth:
    say "And you brought a", "light with you.", "Come in, both."
    done
NanSaucer:
    say "Wick too? Good. I", "put out the small", "saucer."
    done
NanSoup:
    say "In, both of you.", "The soup has been", "very patient."
    done
NanAlone:
    say "Kettle's on. Come", "in and tell me the", "rest."
    done
; What the next evening will be like. She is never wrong about it.
NanSky: dw .0, .1, .2, .3, .4
.0:
    say "It smells of rain", "for next time.", "Come anyway."
    done
.1:
    say "Next time will be", "warm. The small", "lights come out."
    done
.2:
    say "The wind is going", "round. Next time,", "hold on to things."
    done
.3:
    say "I can smell snow.", "Next time, bring", "the thick shell."
    done
.4:
    say "The stars are", "loose. Next time", "one or two drop."
    done
NanSwan:
    say "Pell sends word:", "NO SWANS AT ALL.", "I'd go and look."
    done
NanPost:
    say "The post is slow.", "Something of yours", "is at Quill's."
    done
NanBoat:
    say "The far boat is in", "next time. There", "is a snail on it."
    done
NanTrail:
    say "There's a trail on", "the path. It is", "nearly here."
    done
ScriptEnd:
    say "Your song is in", "the book. Good", "night."
    done
ScriptEndQuiet:
    say "One quiet page in", "the book. Good", "night."
    done
; The cartridge did not keep it, so she does not say that the book did.
ScriptHeld:
    say "I will remember it", "for you. Good", "night."
    done

; ---- the four who talk most ------------------------------------------------

; Their words fill a bank of their own. Each has a first part for the first
; evening and a story that moves a step on every walk.
SECTION "People", ROMX
PeopleNod: nod

PellTalk:
    if_set FL_PELL_HUM, PeopleNod
    who "Pell", SFX_TALK_LOW
    if_set FL_PELL, .more
    flag_on FL_PELL
    if_set FL_AGAIN, .again
    say "Last boat's in.", "Walking home? Hold", "B if you must run."
    say "If something lets", "you, press A. Down", "sits you down."
    say "Your steps sing.", "Hold Up to lift", "them."
    say "START: your song", "so far, or a rest.", "Off you go."
    done
; Another evening: a word about the last one, then how things stand with the
; swans.
.again
    if_last P_FERRY, 1, .rang
    if_last P_FERRY, 2, .threw
    if_last P_FERRY, 3, .sat
    if_had CARD_BELL, .rang
    if_had CARD_STONES, .threw
    if_had CARD_MOON, .sat
    if_least wLastHurried + P_FERRY, 3, .fast
    say "You came back. The", "hummers mostly do."
    goto .swans
.fast
    say "You went by rather", "fast last time. My", "bell missed you."
    goto .swans
.rang
    if_had CARD_STONES, .rang2
.rang1
    if_night 2, .ringer
    if_night 4, .ringer
    say "My bell ringer!", "They still talk of", "it over there."
    goto .swans
.ringer
    say "You rang last", "time. I have had", "to polish it."
    goto .swans
.rang2
    if_had CARD_MOON, .all
    goto .rang1
.all
    if_night 1, .rang1
    if_night 3, .rang1
    if_night 4, .rang1
    say "Bell, bucket and", "bench, last time.", "Full marks."
    goto .swans
.threw
    say "I counted your", "skips last time.", "I won't say."
    goto .swans
.sat
    say "You sat with the", "moon last time. It", "asked after you."
.swans
    if_told TALE_PELL, 6, .geese
    if_told TALE_PELL, 5, .friend
    if_told TALE_PELL, 4, .named
    if_told TALE_PELL, 3, .hush
    if_told TALE_PELL, 2, .bread
    if_told TALE_PELL, 1, .feather
    say "No swans here. I", "did see one. It", "was a bag."
    tell TALE_PELL
    done
.feather
    say "Found a feather.", "White. Long. Must", "be a big pigeon."
    tell TALE_PELL
    done
.bread
    say "Somebody ate the", "bread I put out.", "For the pigeons."
    tell TALE_PELL
    done
.hush
    if_set FL_SWAN, .there
    done
.there
    say "Don't look. Past", "the stones. It may", "hear us."
    tell TALE_PELL
    done
.named
    say "I call it Swan. I", "considered other", "names. Briefly."
    tell TALE_PELL
    done
.friend
    say "It seems happy. I", "have started to", "mention geese."
    tell TALE_PELL
    done
.geese
    say "No geese yet. I", "keep mentioning", "them."
    done
.more
    if_set FL_PELL_TWICE, .last
    flag_on FL_PELL_TWICE
    if_set FL_AGAIN, .evening
    say "A bell, a bucket", "of stones, a bench", "at the end."
    say "That's the whole", "tour. Mind the", "swans."
    done
.evening
    if_walks 6, .evening2
    if_night 2, .warm
    if_night 3, .wind
    if_night 4, .snow
    if_night 5, .stars
    say "Rain on the water.", "Only the lake", "going visiting."
    done
.warm
    say "Warm one. Look at", "them all, out over", "the planks."
    done
.wind
    say "Leaves everywhere.", "I swept. I have", "stopped sweeping."
    done
.snow
    say "Snow! I scraped", "the boat. It was", "still cold."
    done
.stars
    say "Look up now and", "then tonight. One", "fell in my tea."
    done
.evening2
    if_night 2, .warm2
    if_night 3, .wind2
    if_night 4, .snow2
    if_night 5, .stars2
    say "Rain again. The", "lake says it is", "nobody's fault."
    done
.warm2
    say "Warm. One of those", "lights asked me", "the time."
    done
.wind2
    say "I have named some", "of the leaves.", "There goes Colin."
    done
.snow2
    say "I made a small", "ferryman. Already", "looks tired."
    done
.stars2
    say "Another star in my", "tea. I drink it", "faster now."
    done
.last
    flag_on FL_PELL_HUM
    if_set FL_AGAIN, .parting
    say "There aren't any", "swans. I like to", "mention them."
    done
.parting
    if_walks WALK_MOSS, .sailed
    if_walks 7, .boat
.sailed
    if_then FL_BOAT, .paper
    if_then FL_KITE, .kite
.rope
    say "Off you go. I have", "a rope to look at."
    done
.boat
    say "Moss caught the", "boat. By a nose.", "It took all night."
    done
.paper
    if_night 3, .kite1
    if_night 5, .rope
    say "A paper boat went", "by last time. It", "had no ticket."
    done
.kite1
    if_then FL_KITE, .kite
    goto .rope
.kite
    say "There's a kite on", "the hill. Yours? I", "waved to be safe."
    done

MoleTalk:
    if_set FL_MOLE_HUM, PeopleNod
    who "Tamsin", SFX_TALK_MID
    if_set FL_MOLE, .more
    flag_on FL_MOLE
    if_before FL_MOLE, .again
    if_set FL_LAMP, .you
    say "Evening. I keep", "the signals. I", "can't see, mind."
    say "I go by the bell.", "One, two, and pull", "on the third."
    say "Want a go? There's", "the lever. Wait", "for the third one."
    done
.you
    say "Evening. So that", "was you, then!", "Clean as a bell."
    say "I keep the signals", "by ear. You pulled", "it on the third."
    done
.again
    if_set FL_LAMP, .did
    if_last P_HALT, 2, .knows
    if_had CARD_LAMP, .knows
    say "You came back. The", "trains never do.", "Same ones, I mean."
    goto .cousin
.did
    say "I knew that pull.", "Nobody else waits", "for the third."
    goto .cousin
.knows
    if_night 3, .oiled
    if_night 5, .oiled
    say "My relief is here!", "Lever's where you", "left it."
    goto .cousin
.oiled
    say "You pulled it well", "last time. I oiled", "it. I think."
.cousin
    if_told TALE_TAMSIN, 5, .waiting
    if_told TALE_TAMSIN, 4, .coming
    if_told TALE_TAMSIN, 3, .hat
    if_told TALE_TAMSIN, 2, .light
    if_told TALE_TAMSIN, 1, .end
    say "My cousin writes.", "The tunnel's well.", "No other news."
    tell TALE_TAMSIN
    done
.end
    say "Cousin got to the", "far end. Found it", "was also a start."
    tell TALE_TAMSIN
    done
.light
    say "Cousin met a light", "in the tunnel. It", "was not a train."
    tell TALE_TAMSIN
    done
.hat
    say "It was the lamp on", "Cousin's own hat.", "They are friends."
    tell TALE_TAMSIN
    done
.coming
    say "Cousin is coming", "to see me. By", "tunnel. So: later."
    tell TALE_TAMSIN
    done
.waiting
    say "No cousin yet. I", "listen at the hole", "most evenings."
    done
.more
    if_card CARD_TRAIN, .waved
    if_ever CARD_TRAIN, .last ; somebody who has done it needs no telling
    if_set FL_MOLE_TWICE, .last
    flag_on FL_MOLE_TWICE
    say "When one goes by,", "wave. Press A.", "They like that."
    done
.waved
    flag_on FL_MOLE_HUM
    if_night 2, .windows
    if_night 4, .windows
    say "The driver blew", "for you? All I get", "is the draught."
    done
.windows
    say "They waved? I felt", "the windows go by.", "Warm ones."
    done
.last
    flag_on FL_MOLE_HUM
    if_set FL_AGAIN, .evening
    say "My cousin inspects", "tunnels. We are", "very proud."
    done
.evening
    if_night 2, .moths
    if_night 3, .leaves
    if_night 4, .snow
    if_night 5, .stars
    say "Rain on the rails.", "Each one is tuned", "to something else."
    done
.moths
    say "Warm rails sing", "flat. I have", "written to them."
    done
.leaves
    say "Leaves on the line", "they say. I say:", "on my hat."
    done
.snow
    say "Snow. Trains come", "in on tiptoe. You", "have to listen."
    done
.stars
    say "Stars falling, are", "they? Nobody asked", "for a signal."
    done

BramTalk:
    if_set FL_BRAM_HUM, PeopleNod
    who "Bram", SFX_TALK_HIGH
    if_set FL_RETURNED, .friends
    if_set FL_MITTEN, .found
    if_set FL_BRAM, .waiting
    flag_on FL_BRAM
    if_told TALE_BRAM, 5, .wink
    if_then FL_PROMISE, .promised
    if_then FL_RETURNED, .once
    if_before FL_RETURNED, .again
    if_before FL_BRAM, .still
    say "Have you seen a", "mitten? Like this", "one. But left."
    if_least wScene, P_ORCHARD, .far
    say "I had it here. I", "had it on the", "bench."
    goto .will_you
.far
    say "I had it at the", "station. I had it", "on the bench."
.will_you
    ask "I'll look", "I might", .might
    flag_on FL_PROMISE
    say "Promise? Good. I", "will stand here", "and be cold."
    done
.might
    say "That's all right.", "Might is most of a", "yes."
    done
.promised
    if_then FL_RETURNED, .kept
    say "You said you'd", "look. It's fine. I", "said I'd wait."
    done
.kept
    say "You said you'd", "look, and you did!", "So. It's gone."
    done
.again
    say "I lost a mitten", "again. Gran says", "it's on purpose."
    done
.once
    if_told TALE_BRAM, 2, .lend
    say "Don't laugh. It's", "gone again. The", "bench, I think."
    done
.lend
    say "It was here a walk", "ago. I think it", "misses the bench."
    done
.wink
    if_night 2, .cold_bench
    if_night 5, .cold_bench
    say "I've lost my", "mitten. You know", "where I lost it."
    done
.cold_bench
    say "The bench has it.", "It was the bench's", "turn."
    done
.still
    say "Still looking. It", "is small and red", "and left. Like me."
    done
.waiting
    if_set FL_BRAM_TWICE, .cold
    flag_on FL_BRAM_TWICE
    if_least wScene, P_ORCHARD, .swing
    say "I looked all round", "it. I didn't look", "on it."
    done
.swing
    if_card CARD_SWING, .swung
    if_ever CARD_SWING, .cold
    say "There's a swing.", "Go on. Press A", "at the bottom."
    done
.swung
    say "You swung! I saw", "feet over the", "wall. All four."
    done
.cold
    flag_on FL_BRAM_HUM
    if_before FL_BRAM, .pocket
    say "It's fine. I have", "one warm hand and", "one pocket."
    done
.pocket
    if_night 2, .ghost
    if_night 4, .ghost
    say "I put an apple in", "the other one. It", "isn't a hand."
    done
.ghost
    say "This hand asked", "where the other", "one goes at night."
    done
.found
    flag_off FL_MITTEN
    flag_on FL_RETURNED
    mood 1
    if_before FL_RETURNED, .hello
    say "That's it! That's", "the one! It's", "still warm!"
    sound SFX_CARD
    fx SPR_NOTE, -12, 80, -5, -6, 0, 30, 0
    fx SPR_NOTE, 10, 78, 5, -6, 0, 30, 0
    pause 50
    say "I kept this one on", "so it would know", "what to match."
    card CARD_PAIR
    done
; Each time it comes home there is a little more to tell.
.hello
    if_night 2, .arrived
    if_night 5, .arrived
    say "There it is! Hello", "left one. You came", "by turtle."
    goto .home
.arrived
    say "Left one! Where", "have you been? No,", "let it rest."
.home
    sound SFX_CARD
    fx SPR_NOTE, -12, 80, -5, -6, 0, 30, 0
    fx SPR_NOTE, 10, 78, 5, -6, 0, 30, 0
    pause 50
    if_told TALE_BRAM, 6, .next
    if_told TALE_BRAM, 5, .pair
    if_told TALE_BRAM, 4, .truth
    if_told TALE_BRAM, 3, .saw
    if_told TALE_BRAM, 2, .asked
    if_told TALE_BRAM, 1, .sewed
    say "Gran knitted a", "string to join", "them. I lost that."
    goto .told
.sewed
    say "Gran sewed my name", "in it. Now when", "it's lost, I am."
    goto .told
.asked
    say "Gran asked who", "finds it. I said a", "turtle. She knew."
    goto .told
.saw
    say "I saw you find it.", "You sat down. You", "stayed a while."
    goto .told
.truth
    say "It isn't lost. I", "put it there. You", "sit down, then."
    goto .told
.pair
    say "Gran made one for", "the bench. I said", "it was cold."
.told
    tell TALE_BRAM
    card CARD_PAIR
    done
.next
    say "Same again next", "time? I'll lose it", "properly."
    card CARD_PAIR
    done
.friends
    flag_on FL_BRAM_HUM
    if_before FL_RETURNED, .still_two
    say "Look. Two."
    done
.still_two
    if_night 2, .wave
    if_night 4, .wave
    say "Look. Still two."
    done
.wave
    say "This one is waving", "at that one."
    done

OwlTalk:
    if_set FL_OWL_HUM, PeopleNod
    who "Quill", SFX_TALK_MID
    if_set FL_OWL, .more
    flag_on FL_OWL
    if_last P_HILL, 1, .found
    if_had CARD_STARS, .found
    if_before FL_OWL, .again
    say "Careful of the", "charts. Well, no,", "they're wrong."
    say "I lose a figure", "every night. Look,", "and A asks me."
    done
.again
    if_night 3, .you
    if_night 5, .you
    say "Ah, a second pair", "of eyes. I've lost", "a figure again."
    done
.you
    say "You again, good. I", "have looked at it", "too long myself."
    done
.found
    if_night 3, .warm
    if_night 5, .warm
    if_night 2, .arrow
    say "My best assistant!", "Mine is the only", "sky that wanders."
    done
.arrow
    say "You found it last", "time. I drew an", "arrow. It's gone."
    done
.warm
    say "There you are. I", "kept the telescope", "warm for you."
    done
.more
    if_card CARD_STARS, .thanks
    if_set FL_OWL_TWICE, .last
    flag_on FL_OWL_TWICE
    if_card CARD_METEORS, .lay
    if_ever CARD_METEORS, .last
    say "There's a blanket", "further on, if you", "like them falling."
    done
.lay
    say "You lay on the", "blanket. I have", "put you on a map."
    done
.thanks
    flag_on FL_OWL_HUM
    if_set FL_AGAIN, .more_thanks
    say "So THAT is where", "it goes. I'll draw", "a little arrow."
    done
.more_thanks
    if_night 1, .sorry
    if_night 3, .sorry
    if_night 4, .pin
    say "Found. I told it", "you were coming.", "It hid better."
    done
.sorry
    say "There! It says it", "is sorry. Hm.", "Look at it."
    done
.pin
    say "I shall pin it", "down. Chart ten:", "one sky, one pin."
    done
.last
    flag_on FL_OWL_HUM
    if_set FL_STILL, .quiet
    if_set FL_AGAIN, .evening
.nine
    say "The miller stops", "at nine. You can", "hear it stop."
    done
.quiet
    say "You stopped the", "mill. Good. It", "turned my pages."
    done
.evening
    if_night 1, .cloud
    if_night 2, .moon
    if_night 3, .name
    if_night 4, .white
    say "Eleven so far. Or", "one, eleven times.", "I must ask it."
    done
.cloud
    say "A cloud sat on", "chart six. I have", "drawn the cloud."
    done
.moon
    say "The moon is on no", "chart of mine. Too", "easy, I said once."
    done
.name
    say "I named a star for", "you. It set early.", "No offence meant."
    done
.white
    say "I drew the snow by", "mistake. It is my", "best chart yet."
    done

; ---- postcards -------------------------------------------------------------------------------------

MACRO words
    ASSERT STRLEN(\1) <= 18 && STRLEN(\2) <= 18 && STRLEN(\3) <= 18
    db \1, 10, \2, 10, \3, 0
ENDM
; They have a bank of their own, with the hints for the album.
SECTION "Card words", ROMX
CardTexts:
    DEF N = 0
    REPT CARD_COUNT
        dw Words{d:N}
        DEF N += 1
    ENDR
Words0: words "The bell", "You rang. Somebody", "rang back."
Words1: words "Flat stones", "Flat stones know a", "little of flying."
Words2: words "Two moons", "You stopped, so", "you saw the other."
Words3: words "Lights", "They only come to", "people who sit."
Words4: words "The choir", "Low, middle, high,", "and one turtle."
Words5: words "Paper boat", "Folded small, and", "off to anywhere."
Words6: words "The train", "They waved first,", "or you did."
Words7: words "All clear", "Pulled on the", "third bell."
Words8: words "A mitten", "One mitten, still", "warm somehow."
Words9: words "Windfalls", "One for you. Wasps", "have the others."
Words10: words "A pair", "Bram had kept the", "other one on."
Words11: words "The swing", "The branch held.", "It always has."
Words12: words "The stars", "It was there all", "along, up there."
Words13: words "Still mill", "So quiet you could", "hear the grass."
Words14: words "Meteors", "Nobody agrees on", "how many."
Words15: words "Front door", "Open before the", "second knock."
Words16: words "The jetty", "Past the door, to", "where the lake is."
Words17: words "One minute", "Nearly home. Not", "quite yet."
Words18: words "Company", "A small light, and", "a long way to go."
Words19: words "Every corner", "One place, and you", "missed nothing."
Words20: words "Five good seats", "You sat in every", "one of them."
Words21: words "The same song", "Two evenings, one", "tune. It is yours."
Words22: words "Running late", "You ran, and the", "lamp still burned."
Words23: words "A whole song", "Six places, and no", "quiet between."
Words24: words "No swans", "Pell was very firm", "about it."
Words25: words "The slow post", "ARRIVED. ALSO WET", "HERE. BACK BY MAY."
Words26: words "There and back", "Twelve walks, and", "never once late."

; For an empty mount: where to look.
AlbumHints:
    dw HintFerry, HintReeds, HintHalt, HintOrchard, HintHill, HintHouse
    dw Hint18, Hint19, Hint20, Hint21, Hint22, Hint23, Hint24, Hint25, Hint26
HintFerry: words "An empty mount", "Something on the", "ferry bridge."
HintReeds: words "An empty mount", "Something among", "the reeds."
HintHalt: words "An empty mount", "Something at the", "night halt."
HintOrchard: words "An empty mount", "Something in the", "orchard."
HintHill: words "An empty mount", "Something on", "windmill hill."
HintHouse: words "An empty mount", "Something by the", "lake house."
Hint18: words "An empty mount", "Don't walk home", "alone."
Hint19: words "An empty mount", "Find all a place", "has in one walk."
Hint20: words "An empty mount", "Sit everywhere you", "can in one walk."
Hint21: words "An empty mount", "Bring home a song", "from your book."
Hint22: words "An empty mount", "Be home before the", "kettle boils."
Hint23: words "An empty mount", "Bring Nan a tune", "from every place."
Hint24: words "An empty mount", "Ask Pell about the", "swans. Every walk."
Hint25: words "An empty mount", "The post is slow.", "Ten walks or so."
Hint26: words "An empty mount", "A snail comes home", "in its own time."

SECTION "Wick", ROMX
; ---- Wick --------------------------------------------------------------------------------------------

; Rules are read from the top. The first one that holds, and still has
; something to do, is the tool call. Order is the whole personality.
CompanionRules:
    ; resting together
    rule ANY, C_RESTING, 14, T_SETTLE, 0
    rule ANY, C_SAT, 8, T_REMEMBER, FACT_SITTER
    rule P_FERRY, C_SEAT_HAD, CARD_MOON, T_SAY, 0
    rule P_REEDS, C_BEGAN, 1, T_SAY, 1
    rule P_HILL, C_SEAT_HAD, CARD_METEORS, T_SAY, 2
    rule P_FERRY, C_BENCH, 3, T_SAY, 61
    rule P_REEDS, C_BENCH, 3, T_SAY, 62
    rule P_HALT, C_BENCH, 2, T_SAY, 63
    rule P_HILL, C_BENCH, 4, T_SAY, 64
    rule P_HOUSE, C_BENCH, 2, T_SAY, 65
    rule ANY, C_SAT_NEW, 3, T_SAY, 3
    rule ANY, C_SEATED, 0, T_HUM, 0
    ; just woken up
    rule ANY, C_FLAG, FL_SLEPT, T_SAY, 43
    ; arriving, a little differently on each walk
    rule P_FERRY, C_NTH, 1, T_SAY, 33
    rule P_FERRY, C_NTH, 2, T_SAY, 50
    rule P_FERRY, C_NTH, 3, T_SAY, 51
    rule P_FERRY, C_NTH, 4, T_SAY, 52
    rule P_FERRY, C_NTH, 5, T_SAY, 30
    rule P_FERRY, C_NTH, 6, T_SAY, 53
    rule P_FERRY, C_NTH, 7, T_SAY, 54
    rule P_FERRY, C_NTH, 8, T_SAY, 55
    rule P_FERRY, C_NTH, 9, T_SAY, 56
    rule P_FERRY, C_NTH, 14, T_SAY, 57
    rule P_FERRY, C_NTH, 19, T_SAY, 58
    rule P_FERRY, C_SWAN, 0, T_SAY, 59
    rule P_FERRY, C_SWAN, 1, T_SAY, 60
    rule P_FERRY, C_NOTED, FACT_RUNNER, T_SAY, 31
    rule P_FERRY, C_NOTED, FACT_SITTER, T_SAY, 32
    rule P_REEDS, C_MET, 1, T_SAY, 4
    rule P_REEDS, C_UNREAD, 0, T_SAY, 66
    rule P_REEDS, C_THEN, FL_BOAT, T_SAY, 67
    rule P_REEDS, C_POSTED, CARD_LIGHTS, T_SAY, 5
    rule P_HALT, C_RUSHED, 1, T_SAY, 6
    rule P_HALT, C_FIRST, 0, T_SAY, 42
    ; what Wick did before there was anybody to walk with
    rule P_HILL, C_TALE, 0, T_SAY, 44
    rule P_HILL, C_TALE, 1, T_SAY, 45
    rule P_HILL, C_TALE, 2, T_SAY, 46
    rule P_HILL, C_TALE, 3, T_SAY, 47
    rule P_HILL, C_TALE, 4, T_SAY, 48
    rule P_HILL, C_TALE, 5, T_SAY, 49
    ; the tune just kept, against the one before
    rule P_FERRY, C_ALWAYS_KEPT, 3, T_SAY, 7
    rule P_FERRY, C_SAME, 0, T_SAY, 8
    rule P_FERRY, C_OTHER, 0, T_SAY, 9
    rule P_REEDS, C_SAME, 0, T_SAY, 10
    rule P_REEDS, C_OTHER, 0, T_SAY, 11
    rule P_HALT, C_SAME, 0, T_SAY, 12
    rule P_HALT, C_OTHER, 0, T_SAY, 13
    rule P_ORCHARD, C_SAME, 0, T_SAY, 14
    rule P_ORCHARD, C_OTHER, 0, T_SAY, 15
    rule P_HILL, C_SAME, 0, T_SAY, 16
    rule P_HILL, C_OTHER, 0, T_SAY, 17
    rule ANY, C_ALL, 0, T_SAY, 18
    ; what the walker carries and has done, tonight and last time
    rule P_ORCHARD, C_MITTEN, 1, T_SAY, 41
    rule P_ORCHARD, C_MITTEN, 0, T_SAY, 19
    rule P_HILL, C_FLAG, FL_RETURNED, T_SAY, 20
    rule P_HOUSE, C_FLAG, FL_BOAT, T_SAY, 21
    rule P_HALT, C_HAD, CARD_MITTEN, T_SAY, 68
    rule P_ORCHARD, C_HAD, CARD_SWING, T_SAY, 69
    rule P_HILL, C_THEN, FL_KITE, T_SAY, 70
    rule P_HILL, C_THEN, FL_STILL, T_SAY, 71
    ; the evening itself
    rule P_REEDS, C_ENCORE, 1, T_SAY, 72
    rule P_REEDS, C_ENCORE, 2, T_SAY, 73
    rule P_HALT, C_ENCORE, 3, T_SAY, 74
    rule P_HALT, C_ENCORE, 4, T_SAY, 75
    rule P_ORCHARD, C_ENCORE, 5, T_SAY, 76
    rule P_REEDS, C_NIGHT, 1, T_SAY, 35
    rule P_REEDS, C_NIGHT, 2, T_SAY, 36
    rule P_HALT, C_NIGHT, 3, T_SAY, 37
    rule P_HALT, C_NIGHT, 4, T_SAY, 38
    rule P_ORCHARD, C_FELL, 0, T_SAY, 39
    rule P_HILL, C_FLAG, FL_STILL, T_SAY, 40
    ; pace
    rule ANY, C_SLOWED, 5, T_SAY, 22
    rule ANY, C_HURRY, 9, T_REMEMBER, FACT_RUNNER
    rule ANY, C_RACING, 6, T_SAY, 23
    rule ANY, C_TURNED, 0, T_REMEMBER, FACT_LOOKER
    rule ANY, C_TURNED, 0, T_SAY, 24
    ; hints, unless they are not wanted
    rule ANY, C_IGNORED, 2, T_SAY, 25
    rule ANY, C_LONER, 0, T_SAY, 26
    rule P_HALT, C_MISSED, 0, T_SAY, 27
    rule P_HILL, C_MISSED, 0, T_SAY, 28
    rule ANY, C_SKIPPED, 0, T_SAY, 29
    rule ANY, C_LEADABLE, 0, T_LEAD, 0
    rule P_HOUSE, C_ALWAYS, 0, T_SAY, 34
    rule ANY, C_STILL, 14, T_GLOW, 0
    db $fe

DEF LINES = 0
MACRO line
    ASSERT STRLEN(\1) <= 18 && STRLEN(\2) <= 18
    db \1, 10, \2, 0
    DEF LINES += 1
ENDM
CompanionLines:
    DEF N = 0
    REPT 77
        dw Line{d:N}
        DEF N += 1
    ENDR
Line0: line "The bench again.", "It is ours now."
Line1: line "This is where I", "found you sitting."
Line2: line "Same blanket. Same", "sky. Nearly."
Line3: line "You never sat down", "here last time."
Line4: line "You sat down. That", "is how I knew."
Line5: line "I still live here,", "on paper."
Line6: line "You don't stop", "much, do you?"
Line7: line "Always this one,", "from this place."
Line8: line "That tune again!", "I hoped so."
Line9: line "You changed it.", "I like both."
Line10: line "The same reeds,", "the same tune."
Line11: line "You chose another", "one here before."
Line12: line "Our old halt tune.", "It still fits."
Line13: line "Not the one you", "kept last time."
Line14: line "The orchard song,", "same as last time."
Line15: line "You swapped the", "orchard tune."
Line16: line "That hill tune", "again! It's yours."
Line17: line "Another hill tune.", "Same hill, though."
Line18: line "All three cards!", "I looked too."
Line19: line "A mitten, small", "and red. Whose?"
Line20: line "Bram had two warm", "hands. Your doing."
Line21: line "I think your boat", "beat us home."
Line22: line "You ran here last", "time. Nicer, this."
Line23: line "We are going very", "fast. I am small."
Line24: line "You went back for", "a look. I like it."
Line25: line "You find your own", "way. I'll follow."
Line26: line "I won't point. You", "like to find it."
Line27: line "Nothing from the", "halt tonight. Yet."
Line28: line "All that sky, and", "no card tonight."
Line29: line "No tune from here", "last time. Listen?"
Line30: line "I know all your", "footsteps now."
Line31: line "Slowly tonight? Or", "the fast way?"
Line32: line "We could sit down.", "You like sitting."
Line33: line "You came back! I", "was looking out."
Line34: line "There's the lamp.", "I'll be quiet now."
Line35: line "Rain! Each drop is", "a very short song."
Line36: line "Cousins of mine.", "They say little."
Line37: line "Hold on to me. No,", "I'll hold you."
Line38: line "I melt the snow a", "little. Sorry."
Line39: line "One fell! Did you", "see it? I did."
Line40: line "You told the mill", "to hush. It did!"
Line41: line "Bram's mitten. I", "know that red."
Line42: line "We can turn round,", "you know. Always."
Line43: line "You dozed off. I", "kept the light on."
Line44: line "Before you I lit a", "keyhole. Dull job."
Line45: line "I asked to be a", "star. In writing."
Line46: line "They said: too low", "and too chatty."
Line47: line "I still look up.", "Not to check. No."
Line48: line "A star wrote back.", "They have a place."
Line49: line "I said I had one.", "It walks slowly."
Line50: line "Three walks. That", "is a habit now."
Line51: line "I bet a moth you'd", "come. It owes me."
Line52: line "Fifth walk. I have", "stopped counting."
Line53: line "Moss made it. Say", "it slowly."
Line54: line "Pell waved. I did", "too. Small wave."
Line55: line "We could just stay", "here. No? Fine."
Line56: line "Ten walks. My feet", "would be sore."
Line57: line "Somebody got off", "the boat. Slowly."
Line58: line "Twenty. You may be", "a regular."
Line59: line "Is that a swan? I", "won't tell Pell."
Line60: line "The swan looked at", "me. I went out."
Line61: line "Your half of the", "bench is bigger."
Line62: line "I was waiting here", "for a moth. Well."
Line63: line "The next train is", "late. So are we."
Line64: line "I like that star.", "No, that's a mill."
Line65: line "Nan can see us.", "She is pretending."
Line66: line "That letter is", "still not posted."
Line67: line "You sailed a whole", "letter. Bold."
Line68: line "Bench first? I", "know how it goes."
Line69: line "The swing again?", "I'll hold the air."
Line70: line "Your kite stayed", "up. So would I."
Line71: line "The mill still", "talks about you."
Line72: line "If I hiss, it is", "only the rain."
Line73: line "My cousins again.", "Act natural."
Line74: line "That leaf was", "faster than you."
Line75: line "Snow. Everything", "is pretending."
Line76: line "I don't wish on", "them. We've met."
DEF LINE_TALE EQU 44    ; its own story, a step each walk
DEF LINE_TALE_END EQU 50
DEF LINE_QUIET EQU 34
DEF LINE_COUNT EQU LINES
ASSERT LINES <= SAID_SIZE * 8
