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
DEF FL_GOOSE EQU 47      ; here on its own account
DEF FL_COUSIN EQU 48     ; came up through the platform
DEF FL_GRAN EQU 49       ; sits by Bram
DEF FL_AWAY EQU 50       ; Wick has gone up to say no
DEF FL_AT_HOME EQU 51    ; the mitten lives on the bench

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
DEF WALK_GOOSE EQU 10
DEF WALK_COUSIN EQU 11
DEF WALK_GRAN EQU 16
DEF WALK_STAR EQU 13     ; Wick goes up, and comes back
DEF JETTY_X EQU 728
DEF JETTY_SIGN EQU 668   ; no other gate has its low byte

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
    db 7
    actor 152, 0, SPR_HERON, A_WIDE | A_TALL | A_WEST, 0, ScriptPell, NO_CARD
    actor 304, 0, NO_TILE, 0, 0, ScriptStones, CARD_STONES
    actor 440, 0, NO_TILE, 0, 0, ScriptBell, CARD_BELL
    actor 648, 8, NO_TILE, A_SEAT, 0, ScriptMoon, CARD_MOON
    actor 540, 0, SPR_MOSS, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
    actor 372, -14, SPR_SWAN, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_SWAN, ScriptSwan, NO_CARD
    actor 206, 0, SPR_GOOSE, A_WIDE | A_TWO | A_MIRROR | A_SHOWN_BY, FL_GOOSE, ScriptGoose, NO_CARD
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
    db 8
    actor 256, 8, NO_TILE, A_SEAT, 0, ScriptBench, CARD_MITTEN
    actor 404, 0, NO_TILE, 0, 0, ScriptBoard, NO_CARD
    actor 660, 0, SPR_MOLE, A_WIDE | A_TWO | A_WEST, 0, ScriptMole, NO_CARD
    actor 724, 0, SPR_LEVER, A_WIDE, FL_LAMP, ScriptLever, CARD_LAMP
    actor 724, 0, SPR_LEVER_ON, A_WIDE | A_SHOWN_BY, FL_LAMP, ScriptLever, CARD_LAMP
    actor 330, 0, SPR_HEDGEHOG, A_WIDE | A_TWO | A_SHOWN_BY, FL_LANE, ScriptBram, CARD_PAIR
    actor 510, 0, SPR_MOSS, A_WIDE | A_TWO | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
    actor 604, 0, SPR_COUSIN, A_WIDE | A_TWO | A_SHOWN_BY, FL_COUSIN, ScriptCousin, NO_CARD
AtOrchard:
    db SONG_ORCHARD
    dw 24, 0, 0
    db 6
    actor 250, 0, NO_TILE, 0, 0, ScriptApples, CARD_APPLES
    actor 487, 0, NO_TILE, 0, 0, ScriptLetterBox, NO_CARD
    actor 640, 0, SPR_HEDGEHOG, A_WIDE | A_TWO | A_WEST, 0, ScriptBram, CARD_PAIR
    actor 752, 0, NO_TILE, 0, 0, ScriptSwing, CARD_SWING
    actor 370, 0, SPR_MOSS, A_WIDE | A_TWO | A_SHOWN_BY, FL_MOSS, ScriptMoss, NO_CARD
    actor 690, 0, SPR_GRAN, A_WIDE | A_TWO | A_WEST | A_SHOWN_BY, FL_GRAN, ScriptGran, NO_CARD
AtHill:
    db SONG_HILL
    dw 24, 866, ScriptStar ; shut by Tonight on all evenings but one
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
    dw 24, JETTY_SIGN, JettySign ; a caption, not a script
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
    if_told TALE_ALBUM, 2, .usual
    if_told TALE_ALBUM, 1, .album
.usual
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
    if_told TALE_NAN, 2, .back
    if_told TALE_NAN, 1, .goose
    if_walks 20, .twenty
.back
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
    rest .other
    say "Rain again. I have", "put the bucket", "under the music."
    done
.warm2
    rest .other
    say "It is so warm that", "the butter went", "out for a walk."
    done
.wind2
    rest .other
    say "Found the sock. It", "was on the weather", "cock. Keep going."
    done
.snow2
    rest .other
    say "Snow. Both kettles", "are on. The cat is", "on the kettles."
    done
.stars2
    rest .other
    say "Stars tonight. I", "have the window", "seat warm already."
    done
.other
    one_of .soup, .chair, .cat, .moth, .spoon, .window
.soup
    say "There is soup. It", "is yesterday's. It", "got better."
    done
.chair
    say "I moved your chair", "nearer. Then back.", "It knows best."
    done
.cat
    say "The cat walked as", "far as the gate.", "That is your job."
    done
.moth
    say "A moth read this", "first. It says you", "may come."
    done
.spoon
    say "I can't find the", "good spoon. Look", "up now and then."
    done
.window
    say "I can see the lake", "from here, and no", "you on it yet."
    done
.album
    say "All of your cards", "are up. The wall", "stopped leaning."
    tell TALE_ALBUM
    done
.twenty
    say "Twenty walks. I", "have kept count in", "the flour."
    tell TALE_NAN
    done
.goose
    if_told TALE_PELL, 9, .tea
    goto .back
.tea
    say "A goose came to", "tea. It has views", "on the cake."
    tell TALE_NAN
    done
.post
    rest .second
    say "Something came for", "you. I sent it to", "Quill by mistake."
    done
.boat
    say "Somebody waved", "from the boat. It", "took a while."
    done
.step
    say "Somebody lives", "under my step now.", "Slowly."
    done
.swan
    rest .skies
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
ScriptGoose: elsewhere GooseTalk
ScriptCousin: elsewhere CousinTalk
ScriptGran: elsewhere GranTalk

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

; Wick's answer. One evening it goes up and says it, and the walker goes on
; alone for a while. It comes down again by the lake house.
ScriptStar:
    native WickReady
    if_fail .over
    who "Wick", SFX_TALK_WICK
    say "It asks so nicely.", "Three letters. You", "can't post a no."
    say "I am going up to", "say it. Walk on. I", "know the way."
    native WickGoes
.over
    done
ScriptWickBack:
    native WickComesBack
    who "Wick", SFX_TALK_WICK
    say "I said no. It is", "easier in person.", "I cried a bit."
    say "They left the lamp", "on up there. With", "my name on it."
    say "Nobody walks, up", "there. Come on. I", "can smell soup."
    tell TALE_WICK
    done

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
    rest ScriptNod
    say "It has decided you", "are furniture."
    done
.rain
    rest ScriptNod
    say "It is raining. The", "swan has noticed,", "and blames you."
    done
.snow
    rest ScriptNod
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
    small "It swings a while", "after you let go."
    close_paper
    pause 60
    sound SFX_BELL
    pause 20
    fx SPR_SPARK, 40, 58, 0, 0, 0, 40, F_TWINKLE
    pause 70
    small "Across the water,", "another bell", "answers."
    card CARD_BELL
    done
.rung
    small "Across the water,", "someone is getting", "tired of this."
    done

ScriptStones:
    if_card CARD_STONES, .again
    small "A bucket of flat", "stones. HELP", "YOURSELF, it says."
.again
    small "Hold A to lean", "back. Let go when", "the stone glints."
.throw
    native SkipStones
    if_late .over
    if_fail .sank
    small "It skips away into", "the dark, and the", "rings come back."
    if_card CARD_STONES, .over
    card CARD_STONES
.over
    done
.sank
    say "Plop. The lake has", "one more stone."
    ask "Try again", "Leave it", .over
    say "Hold A. Let go", "when the stone", "glints."
    goto .throw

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
    small "A fish jumped, and", "for a moment there", "were two moons."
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
    small "You sit. The reeds", "decide that you", "are one of them."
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
    one_of .place, .forgot, .humming, .cold, .gap, .ready, .moon
.place
    say "Our turtle! We", "kept your place by", "the log."
    goto .how
.cold
    say "Cold feet, warm", "throats. Come and", "stand in the gap."
    goto .how
.gap
    say "There is a hole in", "the song. It is", "shaped like you."
    goto .how
.ready
    say "Ready? We are. We", "have been since", "Tuesday."
    goto .how
.moon
    say "The moon asked for", "the long one. We", "said: with whom?"
    goto .how
.forgot
    say "Shh. We had it all", "day, and now it is", "gone. Help us."
    goto .how
.humming
    say "You came. Now we", "can stop humming", "and sing."
.how
    small "Left low, then Up,", "Right high. Watch."
    goto .sing
.again
    one_of .top1, .top2, .top3, .top4, .top5, .top6
.top1
    say "From the top then.", "Left, Up, Right.", "Low to high."
    goto .topsaid
.top2
    say "Left is low. Right", "is high. Up is the", "moon, in between."
    goto .topsaid
.top3
    say "You know it. Left,", "Up, Right. We will", "start small."
    goto .topsaid
.top4
    say "Left, Up, Right.", "The reeds know it.", "Ask any of them."
    goto .topsaid
.top5
    say "As before. Left,", "Up, Right. Small", "phrases first."
    goto .topsaid
.top6
    say "Left, Up, Right.", "Watch our chins.", "They go first."
.topsaid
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
    one_of .found1, .found2, .found3, .found4, .found5, .found6
.found1
    say "There it is again.", "We only ever lose", "it between walks."
    goto .sung
.found2
    say "That's the one! It", "was under us all", "the time."
    goto .sung
.found3
    say "All of it! Now the", "moon can go to bed", "if it likes."
    goto .sung
.found4
    say "Listen. Even the", "reeds stopped to", "hold it up."
    goto .sung
.found5
    say "We felt that one", "in the knees."
    goto .sung
.found6
    say "Once is right. To", "sing it twice is", "showing off."
.sung
    card CARD_FROGS
    done
.encore
    one_of .well1, .well2, .well3, .well4, .well5, .well6
.well1
    say "Better every time.", "Don't tell the", "others I said so."
    goto .wellsaid
.well2
    say "Lovely. One of us", "cried. It was the", "log. Logs do."
    goto .wellsaid
.well3
    say "That one goes in.", "In where? We don't", "know. In."
    goto .wellsaid
.well4
    say "Hear it go out?", "It comes back at", "breakfast."
    goto .wellsaid
.well5
    say "Good. Now nobody", "can say we only", "croak."
    goto .wellsaid
.well6
    say "We will hum that", "until it is worn", "out. So: Tuesday."
.wellsaid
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
    small "An old boat. On", "the seat a page of", "somebody's letter."
    ask "Fold it", "Leave it", .over
    flag_on FL_BOAT
    flag_off FL_LET_LIE
    small "You fold it twice,", "and twice again."
    close_paper
    sound SFX_TURN
    fx SPR_BOAT, 30, 88, 5, 0, 0, 0, F_WIDE | F_MIRROR
    ripple 1
    pause 120
    small "It sits up and", "sails. It knows", "where to go."
    card CARD_BOAT
    done
.gone
    rest ScriptNod
    say "Only the boat now,", "going nowhere very", "peacefully."
    done
.over
    flag_on FL_LET_LIE
    small "You leave it. Some", "letters are only", "resting."
    done

; A choice with nothing wrong in it: which of two places comes next.
ScriptSign:
    small "One post, two", "arms. STATION ROAD", "and ORCHARD LANE."
    ask "Station first", "Orchard first", .lane
    flag_off FL_LANE
    small "By the station,", "then. The orchard", "will keep."
    done
.lane
    flag_on FL_LANE
    small "By the orchard,", "then. Trains run", "late anyway."
    done

; A snail going the other way. Each walk finds it one place further along.
ScriptMoss:
    if_set FL_MOSS_HUM, ScriptNod
    if_set FL_MOSS_MET, .more
    flag_on FL_MOSS_MET
    who "Moss", SFX_TALK_LOW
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
.arrived
    say "Home. I only went", "to see if I would", "come back."
    card CARD_BACK
    done
.settled
    one_of .step, .door, .quick, .leaf, .across, .tomorrow, .crumbs
.step
    say "I live under the", "step. Third leaf.", "Do knock."
    done
.door
    say "I went to the door", "today. I may go", "back on Friday."
    done
.quick
    say "You were quick. I", "had only just said", "you were coming."
    done
.leaf
    say "I have met a leaf.", "We are taking it", "slowly."
    done
.across
    say "Across the water", "they have a step", "too. Not mine."
    done
.tomorrow
    say "I was going to say", "something. Come by", "tomorrow."
    done
.crumbs
    say "Nan brings crumbs.", "One does me until", "the autumn."
    done
.more
    flag_on FL_MOSS_HUM
    if_walks WALK_HOME, .staying
    rest ScriptNod
    who "Moss", SFX_TALK_LOW
    say "Don't let me keep", "you. I am passing", "a leaf."
    done
.staying
    rest ScriptNod
    who "Moss", SFX_TALK_LOW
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
    if_told TALE_BRAM, 9, .lives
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
    rest .any
    say "You know it before", "you look. Small,", "red, and lost."
    goto .take
.back
    rest .any
    say "The red mitten,", "back on its bench.", "It likes it here."
    goto .take
.soft
    rest .any
    say "Something soft.", "You don't need to", "look this time."
    goto .take
.any
    one_of .any1, .any2, .any3, .any4, .any5
.any1
    say "The mitten. You", "move over, so that", "it can sit too."
    goto .take
.any2
    say "There is a mitten", "between you and", "the arm rest."
    goto .take
.any3
    say "The mitten is a", "bit warm. So was", "the seat."
    goto .take
.any4
    say "A mitten. It waits", "the way you wait", "for a train."
    goto .take
.any5
    say "You pat the bench.", "One of the boards", "is a mitten."
    goto .take
.name
    if_night 1, .evening
    if_night 5, .evening
    rest .any
    say "The red mitten. It", "has BRAM sewn in.", "It looks proud."
    goto .take
.left_there
    if_night 2, .usual
    if_night 4, .usual
    rest .any
    say "The mitten, right", "where it was put.", "You sit anyway."
    goto .take
.usual
    rest .any
    say "Small, red, and", "not lost at all.", "You take it home."
.take
    flag_on FL_MITTEN
    flag_off FL_BRAM_HUM ; there is more to say to the owner now
    card CARD_MITTEN
.over
    done
; It has stopped being lost.
.lives
    if_card CARD_MITTEN, .over
    small "It lives here now:", "one mitten, red.", "You sit together."
    close_paper
    pause 30
    card CARD_MITTEN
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
    small "You wave at every", "window. In the end", "one, a hand."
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
    small "A signal lever.", "Listen for three", "bells, then A."
.try
    native SignalBells
    if_late .late
    if_fail .early
    sound SFX_LEVER
    flag_on FL_LAMP
    pause 20
    sound SFX_LIGHT
    fx SPR_SPARK, 31, 72, 0, 0, 0, 90, F_TWINKLE
    small "Down the line a", "lamp turns over.", "All clear."
    card CARD_LAMP
    goto .train
.again
    small "It says clear. You", "pull it again, for", "the sound."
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
    if_night 4, .white
    small "The last apples", "hold on. Press A", "to lean on it."
    goto .lean
.white
    small "Under the snow a", "few apples hold", "on. Press A: lean."
.lean
    native ShakeTree
    small "You keep the small", "one. Small ones", "are always best."
    card CARD_APPLES
    done
.bare
    native ShakeBare
    if_set FL_TREE, .shaken
    flag_on FL_TREE
    if_night 4, .tired
    small "Only leaves now.", "The tree would", "like a rest."
.shaken
    done
.tired
    small "Only snow now. The", "tree would like to", "be left asleep."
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
    rest .more
    say "A note: HAVE WE", "MET THIS STAR", "BEFORE? LATE. Q."
    done
.warm
    rest .more
    say "A note: DO NOT", "FEED THE OWL. THE", "OWL SAID SO. Q."
    done
.wind
    rest .more
    say "A note: CHART 9", "BLEW AWAY. IT WAS", "WRONG ANYWAY. Q."
    done
.snow
    rest .more
    say "A note: FOUND A", "NEW STAR. NO. IT", "WAS SNOW. Q."
    done
.stars
    rest .more
    say "A note: DON'T WAIT", "UP. I SHALL BE", "COUNTING. Q."
    done
.more
    one_of .more1, .more2, .more3, .more4, .more5, .more6
.more1
    say "A note: BACK SOON.", "THE SKY IS LATE", "AGAIN. Q."
    done
.more2
    say "A note: I OWE THE", "MOON A SHILLING.", "DON'T ASK. Q."
    done
.more3
    say "A note: PENCILS!", "WHO HAS THEM? OH.", "I HAVE. Q."
    done
.more4
    say "A note: IF LOST,", "RETURN SKY TO THE", "HILL. Q."
    done
.more5
    say "A note: NO POST.", "THIS IS THE POST.", "SORRY. Q."
    done
.more6
    say "A note: COUNTED", "THEM ALL. LOST", "COUNT. HAPPY. Q."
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
    small "A plank, two", "ropes, and a kind", "old branch."
.ride
    small "Press A each time", "you pass the", "bottom."
    native SwingRide
    if_fail .slow
    if_card CARD_SWING, .over
    small "For a moment you", "can see the whole", "way home."
    card CARD_SWING
.over
    done
.slow
    small "You sway to a", "stop. That was", "nice too."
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
    small "It will still be", "up there when you", "come by again."
    done
.still
    flag_on FL_KITE
    rest .gone
    say "Your kite, still", "up from last time.", "It tugs hello."
    done
.gone
    rest ScriptNod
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
    small "You step back. The", "sky goes on being", "up there."
    done

ScriptBlanket:
    pause 30
    small "You lie back. Keep", "count of them if", "you like."
    close_paper
    native CountMeteors
    if_fail .off
    one_of .count1, .count2, .count3, .count4, .count5, .count6
.count1
    say "Exactly so. Quill", "got a different", "number."
    goto .countsaid
.count2
    say "Exactly so. You", "counted, and they", "held still for it."
    goto .countsaid
.count3
    say "Every one of them.", "Somebody ought to", "write it down."
    goto .countsaid
.count4
    say "Right again. The", "sky looks a little", "put out."
    goto .countsaid
.count5
    say "Just so. No more,", "no fewer. One had", "a tail."
    goto .countsaid
.count6
    say "Correct. Nobody is", "keeping score, but", "correct."
.countsaid
    goto .card
.off
    say "Or was it?", "They were quick."
.card
    if_card CARD_METEORS, .over
    card CARD_METEORS
.over
    done

ScriptWall:
    if_card CARD_MILL, .hushed
    small "A wall the right", "height to lean on.", "Hold A and hush."
    native HushMill
    if_late .over
    if_fail .moved
    small "The sails stop,", "and stay stopped.", "The grass thinks."
    card CARD_MILL
    done
.moved
    say "The mill creaks", "on. Hold A until", "it forgets you."
.over
    done
.hushed
    rest ScriptNod
    say "Still. Stiller", "than a picture of", "it."
    done

; ---- the lake house -----------------------------------------------------------------------------

ScriptMinute:
    pause 90
    if_card CARD_MINUTE, .over
    small "You can see the", "lamp from here. It", "will keep."
    close_paper
    pause 60
    card CARD_MINUTE
.over
    done

; Nan's words fill a bank of their own too.
ScriptWindow: elsewhere WindowTalk
ScriptDoor: elsewhere DoorTalk
ScriptNanDoor: elsewhere NanDoorTalk
ScriptJettyEnd: elsewhere JettyEndTalk
NanWhole: elsewhere NanWholeTalk
NanSame: elsewhere NanSameTalk
NanGaps: elsewhere NanGapsTalk
NanSilent: elsewhere NanSilentTalk
NanOnly: elsewhere NanOnlyTalk
NanFeet: elsewhere NanFeetTalk
NanFeetSome: elsewhere NanFeetSomeTalk
NanBoth: elsewhere NanBothTalk
NanAlone: elsewhere NanAloneTalk
NanAlbum: elsewhere NanAlbumTalk

; What Nan says depends on the song that was played.
NanSpeaks:
    who "Nan", SFX_TALK_LOW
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
    small "Pell sends word:", "NO SWANS AT ALL.", "I'd go and look."
    done
NanPost:
    small "The post is slow.", "Something of yours", "is at Quill's."
    done
NanBoat:
    small "The far boat is in", "next time. There", "is a snail on it."
    done
NanTrail:
    small "There's a trail on", "the path. It is", "nearly here."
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
MACRO pell
    who "Pell", SFX_TALK_LOW
ENDM
MACRO tamsin
    who "Tamsin", SFX_TALK_MID
ENDM
MACRO bram
    who "Bram", SFX_TALK_HIGH
ENDM
MACRO quill
    who "Quill", SFX_TALK_MID
ENDM

PellTalk:
    if_set FL_PELL_HUM, PeopleNod
    if_set FL_PELL, .more
    flag_on FL_PELL
    pell
    if_set FL_AGAIN, .again
    say "Last boat's in.", "Walking home? Hold", "B if you must run."
    say "If something lets", "you, press A. Down", "sits you down."
    say "Your steps sing.", "Hold Up to lift", "them."
    say "START: your song", "so far, or a rest.", "Off you go."
    done
; Another evening: a word about the last one, then how things stand with the
; swans. What was said not long ago is not said again.
.again
    if_told TALE_PELL, 10, .settled
    if_last P_FERRY, 1, .rang
    if_last P_FERRY, 2, .threw
    if_last P_FERRY, 3, .sat
    if_had CARD_BELL, .rang
    if_had CARD_STONES, .threw
    if_had CARD_MOON, .sat
    if_least wLastHurried + P_FERRY, 3, .fast
    goto .hello
.hello
    one_of .hello1, .hello2, .hello3, .hello4, .hello5, .hello6, .hello7
.hello1
    say "You came back. The", "hummers mostly do."
    goto .swans
.hello2
    say "Evening. The lake", "asked who is up. I", "said: a friend."
    goto .swans
.hello3
    say "Mind the third", "plank. It is shy."
    goto .swans
.hello4
    say "I heard you before", "the boat did."
    goto .swans
.hello5
    say "There you are. I", "had the rope ready", "to wave with."
    goto .swans
.hello6
    say "Good evening. One", "passenger, no", "hurry. Perfect."
    goto .swans
.hello7
    say "You again. I keep", "a plank dry for", "you. That one."
    goto .swans
.fast
    rest .hello
    say "You went by rather", "fast last time. My", "bell missed you."
    goto .swans
.rang
    if_had CARD_STONES, .rang2
.rang1
    if_night 2, .ringer
    if_night 4, .ringer
    rest .hello
    say "My bell ringer!", "They still talk of", "it over there."
    goto .swans
.ringer
    rest .hello
    say "You rang last", "time. I have had", "to polish it."
    goto .swans
.rang2
    if_had CARD_MOON, .all
    goto .rang1
.all
    if_night 1, .rang1
    if_night 3, .rang1
    if_night 4, .rang1
    rest .rang1
    say "Bell, bucket and", "bench, last time.", "Full marks."
    goto .swans
.threw
    rest .hello
    say "I counted your", "skips last time.", "I won't say."
    goto .swans
.sat
    rest .hello
    say "You sat with the", "moon last time. It", "asked after you."
.swans
    if_told TALE_PELL, 9, .tickets
    if_told TALE_PELL, 8, .goose
    if_told TALE_PELL, 7, .honk
    if_told TALE_PELL, 6, .geese
    if_told TALE_PELL, 5, .friend
    if_told TALE_PELL, 4, .named
    if_told TALE_PELL, 3, .hush
    if_told TALE_PELL, 2, .bread
    if_told TALE_PELL, 1, .feather
    say "No swans here. I", "did see one. It", "was a bag."
    goto .told
.feather
    say "Found a feather.", "White. Long. Must", "be a big pigeon."
    goto .told
.bread
    say "Somebody ate the", "bread I put out.", "For the pigeons."
    goto .told
.hush
    if_set FL_SWAN, .there
    done
.there
    say "Don't look. Past", "the stones. It may", "hear us."
    goto .told
.named
    say "I call it Swan. I", "considered other", "names. Briefly."
    goto .told
.friend
    say "It seems happy. I", "have started to", "mention geese."
    goto .told
.geese
    say "No geese yet. I", "keep mentioning", "them."
    goto .told
.honk
    if_walks 8, .honked
    done
.honked
    say "Something honked", "in the night. I", "said good evening."
    goto .told
; It came because it was mentioned. That has to be lived with.
.goose
    if_set FL_GOOSE, .came
    done
.came
    say "This is Goose. It", "says I sent for", "it. I did hint."
    goto .told
.tickets
    if_walks 12, .old
    done
.old
    say "Goose does tickets", "now. Mine was old.", "I had to get off."
.told
    tell TALE_PELL
    done
; From then on Pell is the one who helps out.
.settled
    one_of .mate1, .mate2, .mate3, .mate4, .mate5, .mate6, .mate7
.mate1
    say "Goose is in charge", "till morning. Ask", "Goose."
    done
.mate2
    say "Swan and Goose do", "not speak. I carry", "messages."
    done
.mate3
    say "I said no swans. I", "have one. I said", "one goose. Well."
    done
.mate4
    say "Goose had a word", "with the lake. It", "is flatter now."
    done
.mate5
    say "I am learning to", "honk. Goose says:", "from the knees."
    done
.mate6
    say "Ticket? No, no. I", "am not allowed to", "ask any more."
    done
.mate7
    say "Goose slept on the", "rope. So we stay.", "I like it here."
    done
.more
    if_set FL_PELL_TWICE, .last
    flag_on FL_PELL_TWICE
    if_set FL_AGAIN, .evening
    pell
    say "A bell, a bucket", "of stones, a bench", "at the end."
    say "That's the whole", "tour. Mind the", "swans."
    done
.evening
    if_walks 6, .evening2
    if_night 2, .warm
    if_night 3, .wind
    if_night 4, .snow
    if_night 5, .stars
    rest .last
    pell
    say "Rain on the water.", "Only the lake", "going visiting."
    done
.warm
    rest .last
    pell
    say "Warm one. Look at", "them all, out over", "the planks."
    done
.wind
    rest .last
    pell
    say "Leaves everywhere.", "I swept. I have", "stopped sweeping."
    done
.snow
    rest .last
    pell
    say "Snow! I scraped", "the boat. It was", "still cold."
    done
.stars
    rest .last
    pell
    say "Look up now and", "then tonight. One", "fell in my tea."
    done
.evening2
    if_night 2, .warm2
    if_night 3, .wind2
    if_night 4, .snow2
    if_night 5, .stars2
    rest .last
    pell
    say "Rain again. The", "lake says it is", "nobody's fault."
    done
.warm2
    rest .last
    pell
    say "Warm. One of those", "lights asked me", "the time."
    done
.wind2
    rest .last
    pell
    say "I have named some", "of the leaves.", "There goes Colin."
    done
.snow2
    rest .last
    pell
    say "I made a small", "ferryman. Already", "looks tired."
    done
.stars2
    rest .last
    pell
    say "Another star in my", "tea. I drink it", "faster now."
    done
.last
    flag_on FL_PELL_HUM
    if_set FL_AGAIN, .parting
    pell
    say "There aren't any", "swans. I like to", "mention them."
    done
.parting
    if_walks WALK_MOSS, .sailed
    if_walks 7, .boat
.sailed
    if_then FL_BOAT, .paper
.flown
    if_then FL_KITE, .kite
.rope
    rest PeopleNod
    pell
    say "Off you go. I have", "a rope to look at."
    done
.boat
    rest .sailed
    pell
    say "Moss caught the", "boat. By a nose.", "It took all night."
    done
.paper
    rest .flown
    pell
    say "A paper boat went", "by last time. It", "had no ticket."
    done
.kite
    rest .rope
    pell
    say "There's a kite on", "the hill. Yours? I", "waved to be safe."
    done

; It does not say much. It does not have to.
GooseTalk:
    sound SFX_QUACK
    ripple 1
    rest .second
    say "A goose. It looks", "at your ticket.", "You have none."
    done
.second
    rest .third
    say "It honks once. You", "feel you have been", "stamped."
    done
.third
    rest .fourth
    say "HONK, says Goose.", "Pell says it means", "good evening."
    done
.fourth
    rest PeopleNod
    say "Goose is asleep,", "one eye open. It", "is the strict eye."
    done

MoleTalk:
    if_set FL_MOLE_HUM, PeopleNod
    if_set FL_MOLE, .more
    flag_on FL_MOLE
    tamsin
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
    if_told TALE_TAMSIN, 9, .settled
    if_set FL_LAMP, .did
    if_last P_HALT, 2, .knows
    if_had CARD_LAMP, .knows
.hello
    one_of .hello1, .hello2, .hello3, .hello4, .hello5, .hello6, .hello7
.hello1
    say "You came back. The", "trains never do.", "Same ones, I mean."
    goto .cousin
.hello2
    say "Those are your", "feet. I had you at", "the last bend."
    goto .cousin
.hello3
    say "Evening. Two late", "and one early. So", "all on time."
    goto .cousin
.hello4
    say "Shh. There is one", "far off. No. That", "was my stomach."
    goto .cousin
.hello5
    say "Sit if you like.", "The platform does", "the standing."
    goto .cousin
.hello6
    say "Evening. I was", "just telling the", "lever about you."
    goto .cousin
.hello7
    say "I tell the days by", "what you smell of.", "Lake, so far."
    goto .cousin
.did
    rest .hello
    say "I knew that pull.", "Nobody else waits", "for the third."
    goto .cousin
.knows
    if_night 3, .oiled
    if_night 5, .oiled
    rest .hello
    say "My relief is here!", "Lever's where you", "left it."
    goto .cousin
.oiled
    rest .hello
    say "You pulled it well", "last time. I oiled", "it. I think."
.cousin
    if_told TALE_TAMSIN, 8, .below
    if_told TALE_TAMSIN, 7, .here
    if_told TALE_TAMSIN, 6, .knock
    if_told TALE_TAMSIN, 5, .waiting
    if_told TALE_TAMSIN, 4, .coming
    if_told TALE_TAMSIN, 3, .hat
    if_told TALE_TAMSIN, 2, .light
    if_told TALE_TAMSIN, 1, .end
    say "My cousin writes.", "The tunnel's well.", "No other news."
    goto .told
.end
    say "Cousin got to the", "far end. Found it", "was also a start."
    goto .told
.light
    say "Cousin met a light", "in the tunnel. It", "was not a train."
    goto .told
.hat
    say "It was the lamp on", "Cousin's own hat.", "They are friends."
    goto .told
.coming
    say "Cousin is coming", "to see me. By", "tunnel. So: later."
    goto .told
.waiting
    say "No cousin yet. I", "listen at the hole", "most evenings."
    goto .told
.knock
    if_walks 9, .knocked
    done
.knocked
    say "Knocking, under", "the platform. I", "knocked back."
    goto .told
.here
    if_set FL_COUSIN, .came
    done
.came
    say "Cousin came! Up", "through the floor.", "It is a good hole."
    goto .told
.below
    if_walks 15, .nicer
    done
.nicer
    say "Cousin says my", "trains are nicer", "from underneath."
.told
    tell TALE_TAMSIN
    done
.settled
    one_of .two1, .two2, .two3, .two4, .two5, .two6, .two7
.two1
    say "Cousin does the", "deep trains. I do", "these. We meet."
    done
.two2
    say "Two of us listen.", "Now we argue about", "what it was."
    done
.two3
    say "Cousin keeps the", "lamp lit for me. I", "let it. It's warm."
    done
.two4
    say "We had tea in the", "tunnel. It echoed.", "So: two teas."
    done
.two5
    say "Cousin bowed to a", "train. The train", "went very quiet."
    done
.two6
    say "Mind the hole. We", "are proud of it. I", "fell in it twice."
    done
.two7
    say "Evening! We both", "said it. We have", "been practising."
    done
.more
    if_card CARD_TRAIN, .waved
    if_ever CARD_TRAIN, .last ; somebody who has done it needs no telling
    if_set FL_MOLE_TWICE, .last
    flag_on FL_MOLE_TWICE
    rest .last
    tamsin
    say "When one goes by,", "wave. Press A.", "They like that."
    done
.waved
    flag_on FL_MOLE_HUM
    if_night 2, .windows
    if_night 4, .windows
    rest .last
    tamsin
    say "The driver blew", "for you? All I get", "is the draught."
    done
.windows
    rest .last
    tamsin
    say "They waved? I felt", "the windows go by.", "Warm ones."
    done
.last
    flag_on FL_MOLE_HUM
    if_set FL_AGAIN, .evening
    tamsin
    say "My cousin inspects", "tunnels. We are", "very proud."
    done
.evening
    if_night 2, .moths
    if_night 3, .leaves
    if_night 4, .snow
    if_night 5, .stars
    rest PeopleNod
    tamsin
    say "Rain on the rails.", "Each one is tuned", "to something else."
    done
.moths
    rest PeopleNod
    tamsin
    say "Warm rails sing", "flat. I have", "written to them."
    done
.leaves
    rest PeopleNod
    tamsin
    say "Leaves on the line", "they say. I say:", "on my hat."
    done
.snow
    rest PeopleNod
    tamsin
    say "Snow. Trains come", "in on tiptoe. You", "have to listen."
    done
.stars
    rest PeopleNod
    tamsin
    say "Stars falling, are", "they? Nobody asked", "for a signal."
    done

CousinTalk:
    rest .second
    who "Cousin", SFX_TALK_LOW
    say "You walk in four.", "I heard you from", "below. Good feet."
    done
.second
    rest .third
    who "Cousin", SFX_TALK_LOW
    say "I set out in the", "spring. I came the", "long way. Down."
    done
.third
    rest .fourth
    who "Cousin", SFX_TALK_LOW
    say "Lovely dark up", "here. Is it always", "this high?"
    done
.fourth
    rest PeopleNod
    who "Cousin", SFX_TALK_LOW
    say "The hat? It knows", "the way. I only", "hold it up."
    done

BramTalk:
    if_set FL_BRAM_HUM, PeopleNod
    if_set FL_RETURNED, .friends
    if_told TALE_BRAM, 9, .resting
    bram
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
    one_of .purpose, .still3, .still4, .still5, .still6, .still7
.purpose
    say "I lost a mitten", "again. Gran says", "it's on purpose."
    done
.once
    if_told TALE_BRAM, 2, .lend
    say "Don't laugh. It's", "gone again. The", "bench, I think."
    done
.lend
    rest .still2
    say "It was here a walk", "ago. I think it", "misses the bench."
    done
.wink
    one_of .wink1, .wink2, .wink3, .wink4, .wink5, .wink6
.wink1
    say "I've lost my", "mitten. You know", "where I lost it."
    done
.wink2
    say "The bench has it.", "It was the bench's", "turn."
    done
.wink3
    say "Oh no. Gone. I am", "so surprised. Look", "at my face."
    done
.wink4
    say "It is out. It said", "it would be back", "by supper."
    done
.wink5
    say "I was very careful", "tonight. I lost it", "on the first try."
    done
.wink6
    say "One hand. Count", "them. I can do", "this all evening."
    done
.still
    rest .still2
    say "Still looking. It", "is small and red", "and left. Like me."
    done
.still2
    one_of .still3, .still4, .still5, .still6, .still7, .purpose2
.purpose2
    say "No mitten. I have", "asked the apples.", "They fell silent."
    done
.still3
    say "This one is tired.", "It is doing the", "work of two."
    done
.still4
    say "I wave with this", "hand. The other", "one just nods."
    done
.still5
    say "A mole had a look.", "Kind. But, well.", "A mole."
    done
.still6
    say "I looked up, too.", "You never know", "with mittens."
    done
.still7
    say "I called it. It is", "not that sort of", "a mitten."
    done
.waiting
    if_set FL_BRAM_TWICE, .cold
    flag_on FL_BRAM_TWICE
    if_least wScene, P_ORCHARD, .swing
    if_ever CARD_MITTEN, .cold
    say "I looked all round", "it. I didn't look", "on it."
    done
.swing
    if_card CARD_SWING, .swung
    if_ever CARD_SWING, .cold
    say "There's a swing.", "Go on. Press A", "at the bottom."
    done
.swung
    rest .cold
    say "You swung! I saw", "feet over the", "wall. All four."
    done
.cold
    flag_on FL_BRAM_HUM
    if_before FL_BRAM, .pocket
    say "It's fine. I have", "one warm hand and", "one pocket."
    done
.pocket
    one_of .apple, .ghost, .knee, .sleeve, .stone, .hole
.apple
    say "I put an apple in", "the other one. It", "isn't a hand."
    done
.ghost
    say "This hand asked", "where the other", "one goes at night."
    done
.knee
    say "I keep this hand", "under a knee. It", "is a good knee."
    done
.sleeve
    say "If I pull my", "sleeve down, it is", "nearly a mitten."
    done
.stone
    say "I found a warm", "stone. Then it was", "a cold stone."
    done
.hole
    say "My pocket has a", "hole. So that hand", "gets to look out."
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
    one_of .home1, .home2, .home3, .home4, .home5, .home6
.home1
    say "There it is! Hello", "left one. You came", "by turtle."
    goto .home
.home2
    say "Left one! Where", "have you been? No,", "let it rest."
    goto .home
.home3
    say "Two! I count them", "every time. I like", "how it comes out."
    goto .home
.home4
    say "It is warm. You", "walked it here. I", "can tell."
    goto .home
.home5
    say "Hello, hand. Look", "who is back. They", "have missed it."
    goto .home
.home6
    say "Back again! It has", "seen more of the", "world than me."
.home
    sound SFX_CARD
    fx SPR_NOTE, -12, 80, -5, -6, 0, 30, 0
    fx SPR_NOTE, 10, 78, 5, -6, 0, 30, 0
    pause 50
    if_told TALE_BRAM, 8, .small
    if_told TALE_BRAM, 7, .spare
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
    goto .told
.next
    say "Same again next", "time? I'll lose it", "properly."
    goto .told
.spare
    if_walks 9, .started
    goto .over
.started
    say "Gran has started", "a spare spare. I", "had better hurry."
    goto .told
; Nobody can go on losing the same mitten. It has found its own place.
.small
    if_walks 12, .grown
    goto .over
.grown
    say "I tried it on. It", "is too small. Or I", "am too Bram."
    say "Gran says the", "bench can have it.", "It sits the best."
    say "I will put it back", "myself. I know the", "way there now."
.told
    tell TALE_BRAM
.over
    card CARD_PAIR
    done
.friends
    flag_on FL_BRAM_HUM
    if_told TALE_BRAM, 9, PeopleNod
    bram
    if_before FL_RETURNED, .still_two
    say "Look. Two."
    done
.still_two
    one_of .count1, .count2, .count3, .count4, .count5, .count6
.count1
    say "Look. Still two."
    done
.count2
    say "This one is waving", "at that one."
    done
.count3
    say "I clap now. Listen", "to that. Nothing.", "So soft."
    done
.count4
    say "Which one was it?", "They won't tell", "me. They stick."
    done
.count5
    say "I am holding my", "own hand. It was", "my turn."
    done
.count6
    say "I have told this", "one what it", "missed. All of it."
    done
; Two warm hands, and nothing to look for.
.resting
    if_set FL_BRAM, .rested
    flag_on FL_BRAM
    bram
    mood 1
    if_told TALE_BRAM, 10, .settled
    say "Look. Gran made", "new ones. One each", "hand. No spares."
    tell TALE_BRAM
    card CARD_PAIR
    done
.settled
    one_of .rest1, .rest2, .rest3, .rest4, .rest5, .rest6, .rest7
.rest1
    say "Two hands, two", "mittens. It feels", "like a trick."
    goto .both
.rest2
    say "I visit the bench.", "It asks after you.", "I think. It hums."
    goto .both
.rest3
    say "Gran has begun a", "hat. Nobody will", "say for who."
    goto .both
.rest4
    say "I have nothing to", "lose now. It is", "very restful."
    goto .both
.rest5
    say "These are blue. In", "the dark they are", "red. I checked."
    goto .both
.rest6
    say "Hold this apple.", "No. Both hands!", "That is how I do."
    goto .both
.rest7
    say "I lost a button.", "Gran went pale. I", "found it. Phew."
.both
    card CARD_PAIR
    done
.rested
    flag_on FL_BRAM_HUM
    if_card CARD_SWING, .swung2
    goto PeopleNod
.swung2
    rest PeopleNod
    bram
    say "I can hold on with", "both now. I go as", "high as you."
    done

GranTalk:
    mood 1
    rest .second
    who "Gran", SFX_TALK_LOW
    say "So you are the", "turtle. You look", "like a good sit."
    done
.second
    rest .third
    who "Gran", SFX_TALK_LOW
    say "I knit. They lose.", "It keeps us both", "out of trouble."
    done
.third
    rest .fourth
    who "Gran", SFX_TALK_LOW
    say "Sit by that mitten", "now and then. It", "likes the weight."
    done
.fourth
    rest PeopleNod
    who "Gran", SFX_TALK_LOW
    say "This one is for a", "signal post. Don't", "say I said."
    done

OwlTalk:
    if_set FL_OWL_HUM, PeopleNod
    if_set FL_OWL, .more
    flag_on FL_OWL
    quill
    if_card CARD_STARS, .tonight
    if_last P_HILL, 1, .found
    if_had CARD_STARS, .found
    if_before FL_OWL, .again
    say "Careful of the", "charts. Well, no,", "they're wrong."
    say "I lose a figure", "every night. Look,", "and A asks me."
    done
.tonight
    if_before FL_OWL, .hello
    say "Careful of the", "charts. Well, no,", "they're wrong."
    goto .thanked
.again
    if_night 3, .you
    if_night 5, .you
    rest .hello
    say "Ah, a second pair", "of eyes. I've lost", "a figure again."
    goto .news
.you
    rest .hello
    say "You again, good. I", "have looked at it", "too long myself."
    goto .news
.hello
    one_of .hello1, .hello2, .hello3, .hello4, .hello5, .hello6
.hello1
    say "Careful. I have", "just tidied. It is", "worse now."
    goto .news
.hello2
    say "Evening. Up there", "it is all exactly", "as I feared."
    goto .news
.hello3
    say "Mind the tripod.", "It has opinions.", "So has the wind."
    goto .news
.hello4
    say "Oh good. Hold this", "pencil. No. Give", "it back. Thanks."
    goto .news
.hello5
    say "Somebody moved the", "sky. I have not", "accused anybody."
    goto .news
.hello6
    say "I was not asleep.", "I was looking at", "the inside."
    goto .news
.found
    if_night 3, .warm
    if_night 5, .warm
    if_night 2, .arrow
    rest .hello
    say "My best assistant!", "Mine is the only", "sky that wanders."
    goto .news
.arrow
    rest .hello
    say "You found it last", "time. I drew an", "arrow. It's gone."
    goto .news
.warm
    rest .hello
    say "There you are. I", "kept the telescope", "warm for you."
.news
    if_told TALE_QUILL, 4, .thanked
    if_told TALE_QUILL, 3, .taken
    if_told TALE_QUILL, 2, .small
    if_told TALE_QUILL, 1, .still
    if_walks 6, .ten
    goto .thanked
.ten
    say "Chart ten is done.", "It is a chart of", "where I lose them."
    goto .told
.still
    say "I asked the stars", "to hold still. One", "did. Out of spite."
    goto .told
; Somebody else's light, seen from here.
.small
    if_told TALE_WICK, 9, .seen
    goto .thanked
.seen
    if_walks 14, .seen2
    goto .thanked
.seen2
    say "There's a new one.", "Small. I did not", "lose it. It's new."
    goto .told
.taken
    if_walks 17, .reserved
    goto .thanked
.reserved
    say "That small star is", "on chart eleven. I", "wrote: RESERVED."
.told
    tell TALE_QUILL
.thanked
    done
.more
    if_card CARD_STARS, .thanks
    if_set FL_OWL_TWICE, .last
    flag_on FL_OWL_TWICE
    if_card CARD_METEORS, .lay
    if_ever CARD_METEORS, .last
    rest .last
    quill
    say "There's a blanket", "further on, if you", "like them falling."
    done
.lay
    rest .last
    quill
    say "You lay on the", "blanket. I have", "put you on a map."
    done
.thanks
    flag_on FL_OWL_HUM
    if_set FL_AGAIN, .more_thanks
    quill
    say "So THAT is where", "it goes. I'll draw", "a little arrow."
    done
.more_thanks
    quill
    one_of .hid, .sorry, .pin, .glued, .sulk, .thumb
.hid
    say "Found. I told it", "you were coming.", "It hid better."
    done
.sorry
    say "There! It says it", "is sorry. Hm.", "Look at it."
    done
.pin
    say "I shall pin it", "down. Chart ten:", "one sky, one pin."
    done
.glued
    say "You found it. I", "had it under my", "thumb. All day."
    done
.sulk
    say "There. It was not", "lost. It was being", "elsewhere."
    done
.thumb
    say "So that is you and", "me and the sky. I", "call it a team."
    done
.last
    flag_on FL_OWL_HUM
    if_set FL_STILL, .quiet
    if_set FL_AGAIN, .evening
.nine
    rest PeopleNod
    quill
    say "The miller stops", "at nine. You can", "hear it stop."
    done
.quiet
    rest .evening
    quill
    say "You stopped the", "mill. Good. It", "turned my pages."
    done
.evening
    if_night 1, .cloud
    if_night 2, .moon
    if_night 3, .name
    if_night 4, .white
    rest PeopleNod
    quill
    say "Eleven so far. Or", "one, eleven times.", "I must ask it."
    done
.cloud
    rest PeopleNod
    quill
    say "A cloud sat on", "chart six. I have", "drawn the cloud."
    done
.moon
    rest PeopleNod
    quill
    say "The moon is on no", "chart of mine. Too", "easy, I said once."
    done
.name
    rest PeopleNod
    quill
    say "I named a star for", "you. It set early.", "No offence meant."
    done
.white
    rest PeopleNod
    quill
    say "I drew the snow by", "mistake. It is my", "best chart yet."
    done

SECTION "Nan", ROMX
HouseNod: nod
WindowTalk:
    one_of .cups, .steam, .wool, .list, .lamp, .cat
.cups
    say "Two cups on the", "table. One is", "yours."
    done
.steam
    say "The window is all", "steam. Somebody", "drew a turtle."
    done
.wool
    say "A chair with wool", "on it, and a dent", "the size of Nan."
    done
.list
    say "A list: MILK. TEA.", "TURTLE. The last", "one is not ticked."
    done
.lamp
    say "The lamp is turned", "up as far as lamps", "go."
    done
.cat
    say "The cat looks at", "you, then at the", "door. Well?"
    done

DoorTalk:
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
    rest .hello
    say "You are wet right", "through. Good. The", "kettle is on."
    goto .in
.puddle
    rest .hello
    say "You are wet, and", "you sat down in", "it. Of course."
    goto .in
.warm
    rest .hello
    say "Shut, but only for", "show. It is that", "warm. Hello, you."
    goto .in
.hello
    one_of .hello1, .hello2, .hello3, .hello4, .hello5, .hello6
.hello1
    say "There you are. I", "had just thought", "of you. All day."
    goto .in
.hello2
    say "Wipe your feet.", "All four. I shall", "wait."
    goto .in
.hello3
    say "I knew the knock.", "You always knock.", "It is your house."
    goto .in
.hello4
    say "In or out, the cat", "has asked. I said", "you would know."
    goto .in
.hello5
    say "Mind the step. I", "never did, and now", "look at me."
    goto .in
.hello6
    say "You let the whole", "evening in. Good.", "I was all out."
    goto .in
.wind
    rest .hello
    say "Quick, before the", "leaves get in.", "Too late. Hello."
    goto .in
.snow
    rest .hello
    say "Stamp your feet. I", "saw you come down", "the bank."
    goto .in
.stars
    rest .hello
    say "Did you wish? No,", "don't say. Tell", "the kettle."
    goto .in
.second
    if_night 1, .rain2
    if_night 2, .warm2
    if_night 3, .wind2
    if_night 4, .snow2
    rest .hello
    say "I counted nine and", "left the rest for", "you. Hello."
    goto .in
.rain2
    rest .hello
    say "Wet again. I have", "put a towel where", "you drip."
    goto .in
.warm2
    rest .hello
    say "Too warm to knit.", "I have been ready", "since noon."
    goto .in
.wind2
    rest .hello
    say "I swept twice. The", "leaves think it is", "a game."
    goto .in
.snow2
    rest .hello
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
    if_told TALE_BRAM, 9, .rest ; he has given it away
    if_set FL_RETURNED, .waved
.rest
    if_set FL_SLEPT, .slept
    if_set FL_BOAT, .boat
    if_set FL_LAMP, .blew
    if_set FL_STILL, .hushed
    if_night 4, .chair
    if_night 2, .moth
.places
    rest .ready
    say "I have kept our", "places at the end.", "Bring the song."
    done
.ready
    one_of .ready1, .ready2, .ready3, .ready4
.ready1
    say "I tried the jetty", "twice. It holds a", "Nan."
    done
.ready2
    say "Bring it along to", "the end. I carry", "the cups."
    done
.ready3
    say "Out we go. Songs", "go stale indoors."
    done
.ready4
    say "I have my shawl", "on. So you may", "play the long way."
    done
.moth
    rest .places
    say "I have been saving", "my ears all day.", "Come to the water."
    done
.chair
    rest .places
    say "I have blanket and", "cup. You bring the", "song. Come on."
    done
.blew
    rest .places
    say "A train blew, and", "I thought: that's", "a good third bell."
    goto .water
.hushed
    rest .places
    say "The mill stopped.", "I thought: there", "you are, then."
    goto .water
.flying
    rest .places
    say "I can see a kite", "from the sink. Now", "I wash up slowly."
    goto .water
.waved
    rest .places
    say "Word is, somebody", "has two mittens.", "Word is, you."
    goto .water
.slept
    rest .places
    say "You look rested.", "Nodded off on the", "way? Very good."
    goto .water
.boat
    rest .places
    say "A paper boat came", "in first. I gave", "it a biscuit."
.water
    small "Come and sit out", "at the end."
    done
NanDoorTalk:
    if_set FL_NAN_HUM, HouseNod
    flag_on FL_NAN_HUM
    rest HouseNod
    who "Nan", SFX_TALK_LOW
    say "Go on to the end,", "and sit. Songs", "carry best there."
    done

JettyEndTalk:
    if_set FL_NAN_DOOR, .together
    pause 40
    small "You walk past your", "own front door, to", "where the lake is."
    if_card CARD_JETTY, .kept
    card CARD_JETTY
.kept
    flag_on FL_NAN_JETTY
    sound SFX_CREAK
    pause 30
    who "Nan", SFX_TALK_LOW
    rest .early
    say "There you are. I", "was behind the", "door, all ready."
    goto .play
.early
    one_of .early1, .early2, .early3, .early4, .early5
.early1
    say "Straight past. I", "saw your shell go", "by the window."
    goto .play
.early2
    say "No knock! I had my", "hand on the latch", "and everything."
    goto .play
.early3
    say "You sit. I bring", "the cups. That is", "how we do it."
    goto .play
.early4
    say "I can take a hint.", "It is nicer out", "here."
    goto .play
.early5
    say "Move up a bit. No,", "that's a bit much.", "There."
    goto .play
.together
    flag_off FL_NAN_DOOR
    flag_on FL_NAN_JETTY
    pause 30
    who "Nan", SFX_TALK_LOW
.play
    one_of .play1, .play2, .play3, .play4, .play5, .play6
.play1
    say "There. Let's hear", "it, then. All of", "it, ferry first."
    goto .song
.play2
    say "Sit close. From", "the ferry, please.", "No skipping."
    goto .song
.play3
    say "Now. I have hummed", "nothing all day,", "so there is room."
    goto .song
.play4
    say "Ready? The lake is", "listening. So is", "the kettle."
    goto .song
.play5
    say "Let me get my ears", "out. There. From", "the beginning."
    goto .song
.play6
    say "Go on, then. I", "will look at the", "water and listen."
.song
    small "START ends the", "song early. There", "is no hurry."
    native Finale
    native FinaleWords
    done

NanWholeTalk:
    one_of .a1, .a2, .a3, .a4, .a5, .a6
.a1
    say "Six places and not", "one gap. I counted", "on my fingers."
    done
.a2
    say "All of it! I had", "to change hands to", "keep count."
    done
.a3
    say "From the ferry to", "my own door. I saw", "every step."
    done
.a4
    say "Not one hole in it", "to put a mitten", "through."
    done
.a5
    say "Six. I have a", "finger for each,", "and one for tea."
    done
.a6
    say "That was the whole", "way home. My ears", "have sore feet."
    done
NanSameTalk:
    one_of .a1, .a2, .a3, .a4, .a5, .a6
.a1
    say "The same tunes as", "last time. Good.", "They fit you."
    done
.a2
    say "Our old one. I had", "it on the tip of", "my tongue."
    done
.a3
    say "I knew every bend", "of that. I still", "held on."
    done
.a4
    say "Same as last time,", "and last time I", "hummed for days."
    done
.a5
    say "It is worn in now.", "It has my shape."
    done
.a6
    say "I asked the kettle", "for that one. It", "tries."
    done
NanGapsTalk:
    one_of .a1, .a2, .a3, .a4, .a5, .a6
.a1
    say "I like the quiet", "parts. That's you", "looking at things."
    done
.a2
    say "I heard where you", "stopped to look.", "I looked too."
    done
.a3
    say "You left some air", "in it. So it can", "breathe. Good."
    done
.a4
    say "There was a hole", "in it, and I could", "hear the lake."
    done
.a5
    say "That bit with no", "tune? I hummed. I", "hope you heard."
    done
.a6
    say "Not all of it sang", "and all of it was", "you."
    done
NanSilentTalk:
    one_of .a1, .a2, .a3, .a4
.a1
    say "Not one note. What", "a long, lovely", "quiet. Thank you."
    done
.a2
    say "You brought me the", "lake, just as it", "is. I know it."
    done
.a3
    say "Shh. No. That was", "it. That was all", "of it. Lovely."
    done
.a4
    say "I heard a fish. I", "would have missed", "that, with a tune."
    done
; No tunes, but the steps sang.
NanOnlyTalk:
    one_of .a1, .a2, .a3
.a1
    say "No tunes at all.", "Only you, walking.", "I liked that."
    done
.a2
    say "Just feet. I could", "listen to feet all", "night."
    done
.a3
    say "I heard you come", "all the way. One", "foot, then a foot."
    done
NanFeetTalk:
    small "And your own feet,", "high and clear all", "the way through."
    done
NanFeetSomeTalk:
    small "And your own feet,", "singing high in", "places. I heard."
    done
NanBothTalk:
    one_of .a1, .a2, .a3, .a4, .a5, .a6
.a1
    say "And you brought a", "light with you.", "Come in, both."
    done
.a2
    say "Wick too? Good. I", "put out the small", "saucer."
    done
.a3
    say "In, both of you.", "The soup has been", "very patient."
    done
.a4
    say "Bring Wick in. The", "moths have been", "asking."
    done
.a5
    say "Come in, you two.", "One of you glows.", "No, both."
    done
.a6
    say "Light first, then", "turtle. That's how", "we do doors."
    done
NanAloneTalk:
    one_of .a1, .a2, .a3, .a4, .a5, .a6
.a1
    say "Kettle's on. Come", "in and tell me the", "rest."
    done
.a2
    say "Come in. I lit the", "fire an hour ago.", "It wants company."
    done
.a3
    say "You carry the cups", "and I'll carry the", "rest of it."
    done
.a4
    say "In we go. Mind the", "cat. It is being a", "rug."
    done
.a5
    say "Supper. Sit. You", "can tell me with", "your mouth full."
    done
.a6
    say "Good. Now my feet", "are cold, and that", "is your doing."
    done
; The album is full. The last of them may still be in her hand.
NanAlbumTalk:
    sound SFX_CARD
    fx SPR_SPARK, -40, 60, 0, -3, 0, 110, F_TWINKLE
    fx SPR_SPARK, -22, 48, 0, -2, 0, 110, F_TWINKLE
    fx SPR_SPARK, 4, 40, 0, -3, 0, 110, F_TWINKLE
    fx SPR_SPARK, 28, 50, 0, -2, 0, 110, F_TWINKLE
    pause 60
    who "Nan", SFX_TALK_LOW
    say "That is all of", "them. Every card", "there is."
    say "I shall need a", "longer mantelpiece", "and a wider Nan."
    say "Come again anyway.", "I am not done with", "the walking."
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
    rule P_FERRY, C_NTH, 0, T_SAY, PICKED
    rule P_FERRY, C_FLAG, FL_GOOSE, T_SAY, 88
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
    rule P_HILL, C_TALE, 0, T_SAY, PICKED
    ; and where it might have been, since it said no
    rule P_HILL, C_SETTLED, 9, T_SAY, 44
    rule P_HILL, C_SETTLED, 9, T_SAY, 45
    rule P_HILL, C_SETTLED, 9, T_SAY, 46
    rule P_HILL, C_SETTLED, 9, T_SAY, 47
    rule P_HALT, C_SETTLED, 9, T_SAY, 48
    rule P_REEDS, C_SETTLED, 9, T_SAY, 49
    rule P_ORCHARD, C_SETTLED, 9, T_SAY, 77
    rule P_HALT, C_FLAG, FL_COUSIN, T_SAY, 89
    rule P_ORCHARD, C_FLAG, FL_GRAN, T_SAY, 90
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

; By walks finished: the line for that evening, or none.
NthLines:
    db $ff, 33, 50, 51, 52, 30, 53, 54, 55, 56, 78, 79, 80, 81, 57, 82, 83, 84, 85
    db 58, 86, 87
DEF NTH_COUNT EQU @ - NthLines
; By parts of Wick's story told: the walks it takes for the next one.
TaleFrom: db 0, 0, 0, 0, 0, 0, 8, 11

DEF LINES = 0
MACRO line
    ASSERT STRLEN(\1) <= 18 && STRLEN(\2) <= 18
    db \1, 10, \2, 0
    DEF LINES += 1
ENDM
CompanionLines:
    DEF N = 0
    REPT 99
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
Line44: line "That one is mine.", "Nobody is in it."
Line45: line "Hello, up there.", "No. Still no."
Line46: line "My place looks", "good from here."
Line47: line "It blinks at me.", "I blink back."
Line48: line "If I were up there", "who would I tell?"
Line49: line "A letter came. It", "only says: hello."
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
Line77: line "I lit a wasp home.", "It said nothing."
Line78: line "Eleven. I ran out", "of legs to count."
Line79: line "I was early today.", "So was the dark."
Line80: line "Is it far? Good.", "I like it far."
Line81: line "Sit with me a bit", "longer tonight?"
Line82: line "I slept in. Lights", "do not have a bed."
Line83: line "Your left feet are", "louder. Both."
Line84: line "I said hello to a", "lamp. It was shy."
Line85: line "I know this plank.", "It knows you."
Line86: line "Did I say I like", "this part? I do."
Line87: line "Off we go. I will", "count the trees."
Line88: line "That goose stared.", "I felt read."
Line89: line "Two moles. One has", "a lamp. I approve."
Line90: line "Gran knitted at me", "very kindly."
Line91: line "Before you I lit a", "keyhole. Dull job."
Line92: line "I asked to be a", "star. In writing."
Line93: line "They said: too low", "and too chatty."
Line94: line "I still look up.", "Not to check. No."
Line95: line "A star wrote back.", "They have a place."
Line96: line "I said I had one.", "It walks slowly."
Line97: line "Another letter. It", "says: still empty."
Line98: line "The view is good.", "I asked, of what."
DEF LINE_TALE EQU 91    ; its own story, a step each walk
DEF LINE_TALE_END EQU 99
DEF LINE_QUIET EQU 34
DEF LINE_COUNT EQU LINES
ASSERT LINES <= WICK_AGES && SMALLS <= SMALL_AGES
