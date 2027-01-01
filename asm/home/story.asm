; Words, neighbours and rules. Everything here is data: change a line, a place
; or a rule without touching the engine. Lines hold nineteen letters.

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
DEF FL_AGAIN EQU 31      ; at least one walk finished before this one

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
DEF NO_CARD EQU $ff

SECTION "Story", ROMX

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
    db 4
    actor 152, 0, SPR_HERON, A_WIDE | A_TALL | A_WEST, 0, ScriptPell, NO_CARD
    actor 304, 0, NO_TILE, 0, 0, ScriptStones, CARD_STONES
    actor 440, 0, NO_TILE, 0, 0, ScriptBell, CARD_BELL
    actor 648, 0, NO_TILE, A_SEAT, 0, ScriptMoon, CARD_MOON
AtReeds:
    db SONG_REEDS
    dw 24, 930, ScriptCatchUp
    db 3
    actor 256, 0, NO_TILE, A_SEAT, 0, ScriptLights, CARD_LIGHTS
    actor 430, 5, SPR_FROG, A_WIDE | A_TWO | A_MIRROR, 0, ScriptFrogs, CARD_FROGS
    actor 828, 0, NO_TILE, 0, 0, ScriptBoat, CARD_BOAT
AtHalt:
    db SONG_HALT
    dw 24, 470, ScriptTrain
    db 4
    actor 256, 0, NO_TILE, A_SEAT, 0, ScriptBench, CARD_MITTEN
    actor 404, 0, NO_TILE, 0, 0, ScriptBoard, NO_CARD
    actor 660, 0, SPR_MOLE, A_WIDE | A_TWO | A_WEST, 0, ScriptMole, NO_CARD
    actor 724, 0, SPR_LEVER, A_WIDE, 0, ScriptLever, CARD_LAMP
AtOrchard:
    db SONG_ORCHARD
    dw 24, 0, 0
    db 4
    actor 250, 0, NO_TILE, 0, 0, ScriptApples, CARD_APPLES
    actor 487, 0, NO_TILE, 0, 0, ScriptLetterBox, NO_CARD
    actor 640, 0, SPR_HEDGEHOG, A_WIDE | A_TWO | A_WEST, 0, ScriptBram, CARD_PAIR
    actor 752, 0, NO_TILE, 0, 0, ScriptSwing, CARD_SWING
AtHill:
    db SONG_HILL
    dw 24, 0, 0
    db 5
    actor 276, 0, NO_TILE, 0, 0, ScriptKite, NO_CARD
    actor 548, 0, NO_TILE, 0, 0, ScriptTelescope, CARD_STARS
    actor 613, 10, SPR_OWL, A_WIDE | A_TWO | A_WEST, 0, ScriptOwl, NO_CARD
    actor 804, 0, NO_TILE, A_SEAT, 0, ScriptBlanket, CARD_METEORS
    actor 920, 0, NO_TILE, 0, 0, ScriptWall, CARD_MILL
AtHouse:
    db SONG_HOUSE
    dw 24, 716, ScriptJettyEnd
    db 5
    actor 200, 0, NO_TILE, A_SEAT, 0, ScriptMinute, CARD_MINUTE
    actor 500, 0, NO_TILE, 0, FL_NAN_DOOR, ScriptDoor, CARD_DOOR
    actor 524, 0, SPR_NAN, A_WIDE | A_MIRROR | A_SHOWN_BY, FL_NAN_DOOR, ScriptNanDoor, NO_CARD
    actor 690, 0, SPR_NAN, A_WIDE | A_TWO | A_WEST | A_MIRROR | A_SHOWN_BY, FL_NAN_JETTY, 0, NO_CARD
    actor 460, 0, NO_TILE, 0, 0, ScriptWindow, NO_CARD

PlaceNames: dw .0, .1, .2, .3, .4, .5
.0: db "The Ferry Bridge", 10, "Lamps coming on", 0
.1: db "The Reeds", 10, "Mind the planks", 0
.2: db "The Night Halt", 10, "Trains by request", 0
.3: db "The Orchard", 10, "Please shut gate", 0
.4: db "Windmill Hill", 10, "All of the sky", 0
.5: db "The Lake House", 10, "Somebody is in", 0

MenuFresh: db "Walk home", 10, "Postcards", 10, "Songs", 10
MenuUnderway: db "Walk on", 10, "New walk", 10, "Postcards", 10, "Songs", 10
MenuPause: db "Walk on", 10, "My song so far", 10, "Save and rest", 10

; ---- beginnings -----------------------------------------------------------------

ScriptLetter:
    who "A card from Nan", SFX_TALK_LOW
    say "The lake house is", "warm and the kettle", "is on."
    say "Take the long way.", "Every walk home has", "a song in it."
    say "Keep one tune from", "each place, and", "bring me yours."
    done
ScriptAgain:
    flag_on FL_AGAIN
    who "A card from Nan", SFX_TALK_LOW
    say "I have been humming", "your last one all", "week."
    say "Come again. It is", "never the same walk", "twice."
    say "Where you sang high", "last time, the path", "still hums it."
    done
; Both copies of the save were damaged.
ScriptLost:
    say "Your old walks got", "wet and cannot be", "read. I am sorry."
    say "This is a fresh", "start. All the rest", "is as it was."
    done
; The cartridge did not hold what was written to it.
ScriptNoSave:
    say "This cartridge did", "not keep the walk.", "Check its battery."
    done
ScriptNoSongs:
    say "No songs yet.", "Walk home once and", "one will be here."
    done

; ---- the ferry bridge -------------------------------------------------------------

ScriptPell:
    who "Pell", SFX_TALK_LOW
    if_set FL_PELL, .more
    flag_on FL_PELL
    if_set FL_AGAIN, .again
    say "Last boat's in.", "You are walking", "home from here?"
    say "Left and Right to", "walk. Hold B if you", "must hurry."
    say "Down sits. I would", "do more of that", "than most."
    say "And when something", "lets you, press A", "and say hello."
    say "Your steps sing.", "Hold Up as you walk", "to lift the note."
    done
.again
    if_last P_FERRY, 1, .rang
    if_last P_FERRY, 2, .threw
    if_last P_FERRY, 3, .sat
    say "You again. Good.", "You went by rather", "fast last time."
    done
.rang
    say "My bell ringer!", "They still talk", "about it over there"
    done
.threw
    say "I counted your", "skips last time.", "I won't say."
    done
.sat
    say "You sat with the", "moon last time. It", "asked after you."
    done
.more
    if_set FL_PELL_TWICE, .last
    flag_on FL_PELL_TWICE
    say "Bell in the middle.", "Stones in a bucket.", "Bench at the end."
    say "That's the whole", "tour. Mind the", "swans."
    done
.last
    say "There aren't any", "swans. I like to", "mention them."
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

ScriptMoon:
    pause 60
    fx SPR_SPLASH, 60, 104, 0, 0, 0, 12, F_MIRROR
    sound SFX_PLOP
    ripple 2
    pause 60
    if_card CARD_MOON, .over
    say "A fish jumps, and", "for a moment there", "are two moons."
    close_paper
    pause 60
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
    say "I'm Wick. I am very", "small, but I go a", "long way."
    say "May I come? Press", "Select if you want", "me to hush."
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
    say "Wait! You walk", "faster than you", "look."
    say "I'm Wick. You went", "right past me. I", "came anyway."
    say "Press Select if you", "want me to hush."
.over
    done

ScriptFrogs:
    who "Ollo", SFX_FROG
    if_set FL_FROGS, .again
    flag_on FL_FROGS
    say "Shh. We are one", "voice short, and", "the moon is up."
    say "Left is low. Up is", "middle. Right is", "high."
    say "We sing, then you", "sing it back. Yes?"
    goto .sing
.again
    say "From the top, then.", "Left low, Up middle", "Right high."
.sing
    mood 1
    native FrogChoir
    if_fail .wrong
    who "Ollo", SFX_FROG
    if_card CARD_FROGS, .encore
    say "That was it! That", "was the bit we", "could never get."
    card CARD_FROGS
    done
.encore
    say "Better every time.", "Don't tell the", "others I said so."
    done
.wrong
    mood 0
    who "Ollo", SFX_FROG
    say "Hm. Brave, though."
    ask "Once more", "Another night", .over
    goto .sing
.over
    done

ScriptBoat:
    if_set FL_BOAT, .gone
    say "An old boat. On the", "seat, a page from", "somebody's letter."
    ask "Fold it", "Leave it", .over
    flag_on FL_BOAT
    say "You fold it twice,", "and twice again."
    close_paper
    sound SFX_TURN
    fx SPR_BOAT, 30, 88, 5, 0, 0, 0, F_WIDE | F_MIRROR
    ripple 1
    pause 120
    say "It sits up straight", "and sails. It knows", "where it is going."
    card CARD_BOAT
    done
.gone
    say "Only the boat now,", "going nowhere very", "peacefully."
.over
    done

; ---- the night halt -----------------------------------------------------------------

ScriptBench:
    pause 30
    if_set FL_MITTEN, .over
    if_set FL_RETURNED, .over
    say "Something soft is", "under you.", "A mitten."
    say "Small. Red, you", "think. It smells of", "apples."
    flag_on FL_MITTEN
    card CARD_MITTEN
.over
    done

ScriptBoard:
    if_set FL_TRAIN, .gone
    say "NEXT TRAIN", "through, not", "stopping."
    done
.gone
    say "NEXT TRAIN", "tomorrow."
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
    say "You wave at every", "window. In the last", "one, a hand."
    close_paper
    pause 40
    card CARD_TRAIN
.over
    done

ScriptMole:
    who "Tamsin", SFX_TALK_MID
    if_set FL_MOLE, .more
    flag_on FL_MOLE
    if_set FL_AGAIN, .again
    say "Evening. I keep the", "signals. I can't", "see them, mind."
    say "I go by the bell.", "One, two, and pull", "on the third."
    say "Want a go? It's the", "lever there. Wait", "for the third one."
    done
.again
    if_last P_HALT, 2, .knows
    say "You came back. The", "trains never do.", "Same ones, I mean."
    done
.knows
    say "My relief signaller", "is here! Lever's", "where you left it."
    done
.more
    if_card CARD_TRAIN, .waved
    if_set FL_MOLE_TWICE, .last
    flag_on FL_MOLE_TWICE
    say "When one goes past,", "wave. Press A. They", "never expect it."
    done
.waved
    say "The driver whistled", "at you? He's never", "whistled at me."
    done
.last
    say "I had a cousin who", "was a tunnel", "inspector. Proud."
    done

ScriptLever:
    if_set FL_LAMP, .done_lamp
    say "A signal lever.", "Listen for three", "bells, then A."
    native SignalBells
    if_fail .early
    sound SFX_LEVER
    flag_on FL_LAMP
    pause 20
    sound SFX_LIGHT
    fx SPR_SPARK, 31, 72, 0, 0, 0, 90, F_TWINKLE
    say "Down the line a", "lamp turns over.", "All clear."
    card CARD_LAMP
    done
.early
    who "Tamsin", SFX_TALK_MID
    say "On the third!", "Everyone is early", "at first."
    ask "Again", "Leave it", .over
    goto .retry
.retry
    native SignalBells
    if_fail .early
    sound SFX_LEVER
    flag_on FL_LAMP
    say "Clunk. Down the", "line, a lamp turns", "over. All clear."
    card CARD_LAMP
.over
    done
.done_lamp
    say "It points at clear.", "Nothing is coming,", "very safely."
    done

; ---- the orchard ----------------------------------------------------------------------

ScriptApples:
    if_card CARD_APPLES, .bare
    say "The last apples are", "holding on. Press A", "to lean on it."
    native ShakeTree
    say "You keep the small", "one. The small ones", "are always best."
    card CARD_APPLES
    done
.bare
    sound SFX_RUSTLE
    fx SPR_LEAF, -6, 66, -4, 3, 0, 70, 0
    pause 40
    say "One leaf. The tree", "would like a rest."
    done

ScriptLetterBox:
    if_set FL_LETTER, .empty
    flag_on FL_LETTER
    sound SFX_CREAK
    if_set FL_AGAIN, .again
    say "A note: GONE UP THE", "HILL. SUPPER IS IN", "THE OVEN. Q."
    done
.again
    say "A note: HAVE WE MET", "THIS STAR BEFORE?", "BACK LATE. Q."
    done
.empty
    say "You put the note", "back just as it", "was."
    done

ScriptBram:
    who "Bram", SFX_TALK_HIGH
    if_set FL_RETURNED, .friends
    if_set FL_MITTEN, .found
    if_set FL_BRAM, .waiting
    flag_on FL_BRAM
    if_set FL_AGAIN, .again
    say "Have you seen a", "mitten? It's like", "this one. But left."
    say "I had it at the", "station. I had it", "on the bench."
    done
.again
    if_last P_ORCHARD, 2, .once
    say "I lost a mitten", "again. Gran says I", "do it on purpose."
    done
.once
    say "Don't laugh. It's", "gone again. The", "bench, I think."
    done
.waiting
    if_set FL_BRAM_TWICE, .cold
    flag_on FL_BRAM_TWICE
    say "There's a swing. I", "can show you. Press", "A at the bottom."
    done
.cold
    say "It's fine. I have", "one warm hand and", "one pocket."
    done
.found
    say "That's it! That's", "the one! It's still", "warm!"
    flag_off FL_MITTEN
    flag_on FL_RETURNED
    mood 1
    sound SFX_CARD
    fx SPR_NOTE, -12, 80, -5, -6, 0, 30, 0
    fx SPR_NOTE, 10, 78, 5, -6, 0, 30, 0
    pause 50
    say "I kept this one on", "so it would know", "what to match."
    card CARD_PAIR
    done
.friends
    say "Look. Two."
    done

ScriptSwing:
    if_card CARD_SWING, .ride
    say "A plank, two ropes,", "and a branch that", "has done this ages."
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
    say "You sway to a stop.", "That was nice too."
    ask "Again", "Climb down", .over
    goto .ride

; ---- windmill hill ------------------------------------------------------------------------

ScriptKite:
    if_set FL_KITE, .gone
    say "A kite, tied to the", "post. Its tail is", "asleep."
    ask "Let it up", "Let it sleep", .over
    flag_on FL_KITE
    sound SFX_RUSTLE
    fx SPR_KITE, 4, 72, 3, -3, 0, 0, F_WIDE
    pause 110
    say "It climbs until it", "is only a place", "with no stars."
    done
.gone
    say "The string hums in", "your hand. All", "well up there."
.over
    done

ScriptOwl:
    who "Quill", SFX_TALK_MID
    if_set FL_OWL, .more
    flag_on FL_OWL
    if_set FL_AGAIN, .again
    say "Careful of the", "charts. Well, no,", "they're wrong."
    say "I lose a figure", "every night. Would", "you look for it?"
    done
.again
    if_last P_HILL, 1, .found
    say "Ah, a second pair", "of eyes. I've lost", "a different one."
    done
.found
    say "My best assistant!", "Mine is the only", "sky that wanders."
    done
.more
    if_card CARD_STARS, .thanks
    if_set FL_OWL_TWICE, .last
    flag_on FL_OWL_TWICE
    say "There's a blanket", "further on, if you", "like them falling."
    done
.thanks
    say "So THAT is where it", "goes. I shall draw", "a little arrow."
    done
.last
    say "The miller sets the", "brake at nine. You", "can hear it stop."
    done

ScriptTelescope:
    native StarSearch
    if_fail .later
    if_card CARD_STARS, .over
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
    say "The sails stop.", "You can hear the", "grass thinking."
    card CARD_MILL
    done
.moved
    say "The mill creaks on.", "Hold A until it", "forgets you."
    done
.over
    say "Still. Stiller than", "a picture of it."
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
    say "I heard you on the", "jetty. Nobody else", "walks like that."
    if_card CARD_DOOR, .kept
    card CARD_DOOR
.kept
    who "Nan", SFX_TALK_LOW
    say "Now then. Did you", "bring me one? Come", "to the water."
    done
ScriptNanDoor:
    who "Nan", SFX_TALK_LOW
    say "Go on to the end of", "the jetty. Songs", "carry better there."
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
    say "Sit. Let's hear it,", "then. All of it,", "from the ferry."
    native Finale
    who "Nan", SFX_TALK_LOW
    native FinaleWords
    done

; What Nan says depends on the song that was played.
NanWhole:
    say "Six places and not", "one gap. You took", "the long way."
    done
NanSame:
    say "The same as last", "time, note for", "note. Good."
    done
NanGaps:
    say "I like the quiet", "parts. That's you", "looking at things."
    done
NanSilent:
    say "Not one note. What", "a lovely long", "silence. Thank you."
    done
NanBoth:
    say "And you brought a", "light with you.", "Come in, both."
    done
NanAlone:
    say "Kettle's on. Come", "in and tell me the", "rest."
    done
ScriptEnd:
    say "Your song is in the", "book. Good night."
    done

; ---- postcards -------------------------------------------------------------------------------------

MACRO words
    ASSERT STRLEN(\1) <= 19 && STRLEN(\2) <= 19 && STRLEN(\3) <= 19
    db \1, 10, \2, 10, \3, 0
ENDM
CardTexts:
    DEF N = 0
    REPT CARD_COUNT
        dw Words{d:N}
        DEF N += 1
    ENDR
Words0: words "The far shore", "You rang. Somebody", "rang back."
Words1: words "Skipping home", "Flat stones know a", "little of flying."
Words2: words "Two moons", "You stopped, so", "you saw the other."
Words3: words "Small lights", "They only come to", "people who sit."
Words4: words "Choir practice", "Low, middle, high,", "and one turtle."
Words5: words "Night ferry", "Folded small and", "bound for anywhere"
Words6: words "A hand in a window", "They waved first,", "or you did."
Words7: words "All clear", "Pulled on the", "third bell."
Words8: words "Left behind", "One mitten, still", "warm somehow."
Words9: words "Windfalls", "One for you, and", "the rest for wasps"
Words10: words "A matching pair", "Bram had kept the", "other one on."
Words11: words "Higher", "The branch held.", "It always has."
Words12: words "Lost and found", "It was there all", "along, up there."
Words13: words "The mill at rest", "So quiet you could", "hear the grass."
Words14: words "Falling lights", "Nobody agrees on", "how many."
Words15: words "The front door", "Open before the", "second knock."
Words16: words "The long way round", "Past the door, to", "where the lake is."
Words17: words "One more minute", "Nearly home. Not", "quite yet."
Words18: words "Company", "A small light, and", "a long way to go."
Words19: words "Every corner", "One place, and you", "missed nothing."
Words20: words "Five good seats", "You sat in every", "one of them."
Words21: words "The same song", "Two evenings, one", "tune. It is yours."
Words22: words "Running late", "You ran, and the", "lamp was still lit"
Words23: words "A whole song", "Six places, and no", "quiet between."

; For an empty mount: where to look.
AlbumHints:
    dw HintFerry, HintReeds, HintHalt, HintOrchard, HintHill, HintHouse
    dw Hint18, Hint19, Hint20, Hint21, Hint22, Hint23
HintFerry: words "An empty mount", "Something on the", "ferry bridge."
HintReeds: words "An empty mount", "Something among", "the reeds."
HintHalt: words "An empty mount", "Something at the", "night halt."
HintOrchard: words "An empty mount", "Something in the", "orchard."
HintHill: words "An empty mount", "Something on", "windmill hill."
HintHouse: words "An empty mount", "Something by the", "lake house."
Hint18: words "An empty mount", "Don't walk home", "alone."
Hint19: words "An empty mount", "Find all a place", "has in one walk."
Hint20: words "An empty mount", "Sit everywhere you", "can in one walk."
Hint21: words "An empty mount", "Bring home the", "same song twice."
Hint22: words "An empty mount", "Be home before the", "kettle boils."
Hint23: words "An empty mount", "Bring Nan a tune", "from every place."

; ---- Wick --------------------------------------------------------------------------------------------

; Rules are read from the top. The first one that holds, and still has
; something to do, is the tool call. Order is the whole personality.
CompanionRules:
    ; resting together
    rule ANY, C_SAT, 8, T_REMEMBER, FACT_SITTER
    rule P_FERRY, C_SAT_AGAIN, 3, T_SAY, 0
    rule P_REEDS, C_SAT_AGAIN, 3, T_SAY, 1
    rule P_HILL, C_SAT_AGAIN, 3, T_SAY, 2
    rule ANY, C_SAT_NEW, 3, T_SAY, 3
    rule ANY, C_SEATED, 0, T_HUM, 0
    ; arriving, with last time in mind
    rule P_FERRY, C_WALKS, 5, T_SAY, 30
    rule P_FERRY, C_NOTED, FACT_RUNNER, T_SAY, 31
    rule P_FERRY, C_NOTED, FACT_SITTER, T_SAY, 32
    rule P_FERRY, C_WALKS, 1, T_SAY, 33
    rule P_REEDS, C_MET, 1, T_SAY, 4
    rule P_REEDS, C_MET, 3, T_SAY, 5
    rule P_HALT, C_MET, 2, T_SAY, 6
    ; the tune just kept, against the one before
    rule P_FERRY, C_HABIT, 3, T_SAY, 7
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
    ; what the walker carries and has done tonight
    rule P_ORCHARD, C_FLAG, FL_MITTEN, T_SAY, 19
    rule P_HILL, C_FLAG, FL_RETURNED, T_SAY, 20
    rule P_HOUSE, C_FLAG, FL_BOAT, T_SAY, 21
    ; pace
    rule ANY, C_SLOWED, 5, T_SAY, 22
    rule ANY, C_HURRY, 9, T_REMEMBER, FACT_RUNNER
    rule ANY, C_HURRY, 6, T_SAY, 23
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
    ASSERT STRLEN(\1) <= 19 && STRLEN(\2) <= 19
    db \1, 10, \2, 0
    DEF LINES += 1
ENDM
CompanionLines:
    DEF N = 0
    REPT 35
        dw Line{d:N}
        DEF N += 1
    ENDR
Line0: line "The bench again.", "It is ours now."
Line1: line "This is where I", "found you sitting."
Line2: line "Same blanket. Same", "sky. Nearly."
Line3: line "You never stopped", "here last time."
Line4: line "You sat down. That", "is how I knew."
Line5: line "I still live here,", "on paper."
Line6: line "You don't stop", "much, do you?"
Line7: line "You always bring", "this one from here"
Line8: line "That tune again!", "I hoped so."
Line9: line "A new one. Last", "time was different."
Line10: line "The same reeds,", "the same tune."
Line11: line "You chose another", "one here before."
Line12: line "Our old halt tune.", "It still fits."
Line13: line "Not the one you", "kept last time."
Line14: line "Orchard song, same", "as ever. Good."
Line15: line "You swapped the", "orchard tune."
Line16: line "That hill tune", "twice! It's yours."
Line17: line "Another hill tune.", "Same hill, though."
Line18: line "We found all there", "is. I looked too."
Line19: line "That mitten is", "small. Whose is it?"
Line20: line "Bram had two warm", "hands. Your doing."
Line21: line "I think your boat", "beat us home."
Line22: line "You ran through", "here last time."
Line23: line "We are going very", "fast. I am small."
Line24: line "You went back for", "a look. I like that"
Line25: line "You find your own", "way. I'll follow."
Line26: line "I won't point. You", "like to find it."
Line27: line "We hardly saw the", "halt. Next time."
Line28: line "All that sky, and", "we kept walking."
Line29: line "We brought nothing", "from here before."
Line30: line "I know all your", "footsteps now."
Line31: line "Slowly tonight? Or", "the fast way?"
Line32: line "We could sit first.", "You like sitting."
Line33: line "You came back! I", "practised the tune."
Line34: line "There's the lamp.", "I'll be quiet now."
DEF LINE_COUNT EQU LINES

MenuCount: db "Three", 10, "Four", 10, "Five", 10, "Six", 10

; The figures Quill misplaces, one for each night in turn.
SkyNames: dw .0, .1, .2, .3
.0: db "Quill lost the", 10, "Turtle. Look about", 0
.1: db "Tonight the Heron", 10, "has wandered off.", 0
.2: db "Tonight the Kettle", 10, "is nowhere at all.", 0
.3: db "Tonight the Boat", 10, "has slipped away.", 0
SkyFound: db "There. Exactly", 10, "where it is.", 0
