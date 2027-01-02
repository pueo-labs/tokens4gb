; The quiet rooms around the walk: title, menus, postcards and the song page.
; This code shares a bank with the words it shows.
SECTION "Rooms", ROMX

PlaceNames: dw .0, .1, .2, .3, .4, .5
.0: db "The Ferry Bridge", 10, "Lamps coming on", 0
.1: db "The Reeds", 10, "Mind the planks", 0
.2: db "The Night Halt", 10, "Trains by request", 0
.3: db "The Orchard", 10, "Please shut gate", 0
.4: db "Windmill Hill", 10, "All of the sky", 0
.5: db "The Lake House", 10, "Somebody is in", 0

; Instead of the first name on the first walk: the first thing to know.
FirstPlate: db "The Ferry Bridge", 10, "Right: walk home", 0

; ---- title ------------------------------------------------------------------

TitleScreen:
    ld a, P_TITLE
    call LoadPlace
    xor a
    ld [wActorCount], a
    ld [wFrozen], a
    ld [wWick], a
    ld hl, 30
    call PlaceWalker
    ld a, POSE_SIT
    ld [wPose], a
    ld a, SPR_SIT
    ld [wPoseFrame], a
    ld a, [wWalks]
    and a
    jr z, .alone
    call CompanionArrive
    ld a, WICK_HERE
    ld [wWick], a
.alone
    ld a, SONG_TITLE
    call SoundPlay
    xor a
    call SoundSeat
    call FadeIn
    ; Back from the postcards: the list is where it was left.
    ld hl, wMenuNow
    ld a, [hl]
    ld [hl], 0
    and a
    jr nz, .menu
.wait
    call TitlePrompt
    call WorldFrame
    call SitFrames
    ldh a, [hNew]
    and (1 << PadStart) | (1 << PadA)
    jr z, .wait
    call ClearEffects    ; the prompt leaves at once
    ld a, SFX_TURN
    call SoundEffect
    xor a
    ld [wChoice], a
    ld [wSpeakX], a
    ld [wSpeakX + 1], a
    ; A damaged save is said before anything can be opened and found empty.
    ld hl, wSaveState
    ld a, [hl]
    cp 4
    jr nz, .menu
    ld [hl], 0
    ld hl, ScriptLost
    call RunScript
.menu
    ld a, [wUnderway]
    and a
    jr nz, .resume
    ld de, MenuFresh
    ld b, 3
    call MenuRun
    cp $ff
    jr z, .shut
    inc a                ; the same numbers as the longer list
    jr .chosen
.resume
    ld de, MenuUnderway
    ld b, 4
    call MenuRun
    cp $ff
    jr z, .shut
    and a
    jr z, .begin
.chosen
    push af
    call PaperClose
    pop af
    dec a
    jr z, .fresh
    dec a
    jr z, .album
    call SongBook
    jr .menu
.album
    call Album
    ld a, 1
    ld [wMenuNow], a
    jp TitleScreen
.shut
    call PaperClose
    jr .wait
.fresh
    ld a, [wUnderway]
    and a
    jr z, .clear
    ld hl, ScriptReplace
    call RunScript
    ld a, [wResult]
    and a
    jr nz, .menu
.clear
    call WalkClear
    ld hl, ScriptLetter
    ld a, [wWalks]
    and a
    jr z, .letter
    ld hl, ScriptAgain
.letter
    call RunScript
.begin
    call PaperClose
    jp FadeOut

; "Press start" drawn with objects, so the lake keeps its reflection.
TitlePrompt:
    ldh a, [hFrame]
    and 63
    ret nz
    ld b, 6
    ld c, 56
    ld d, SPR_PRESS + 1
.cell
    push bc
    push de
    ld hl, wTemp
    ld a, d
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, c
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, 64
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ld a, 22
    ld [hli], a
    ld [hl], F_SCREEN
    call SpawnEffect
    pop de
    pop bc
    inc d
    inc d
    ld a, c
    add 8
    ld c, a
    dec b
    jr nz, .cell
    ret

SitFrames:
    ld a, POSE_SIT
    ld [wPose], a
    jp PoseFrame

; ---- pause ------------------------------------------------------------------

PauseMenu:
    xor a
    ldh [hCount], a
    call CaptionDrop
    xor a
    ld [wPrompt], a      ; no bubble over the list or the page
    ld [wChoice], a
    ld de, MenuPause
    ld b, 3
    call MenuRun
    push af
    call PaperClose
    pop af
    cp 1
    jr z, .hear
    cp 2
    jr z, .rest
.back
    xor a
    ldh [hNew], a
    ld [wStarAge], a     ; nor after a rest
    ret
.hear
    ld hl, TextTonight
    ld de, wText
    call CopyText
    ld a, LOW(wKept)
    ld [wPageKept], a
    ld a, HIGH(wKept)
    ld [wPageKept + 1], a
    ld a, LOW(wLifts)
    ld [wPageLifts], a
    ld a, HIGH(wLifts)
    ld [wPageLifts + 1], a
    ld a, 1
    ld [wPageTonight], a
.page
    call SongPage
    and a
    jr nz, .page         ; there is only tonight here
    call PaperClose
    call SongHere
    jr .back
.rest
    call SaveStore
    ld a, [wSaveState]
    cp 3
    jr nz, .kept
    ld hl, ScriptNoSave
    call RunScript
    jr .leave
.kept
    call PaperBlank
    ld de, TextKept
    ld hl, MapPaper + 33
    call PrintLine
    ld hl, MapPaper + 65
    call PrintLine
    ld hl, PlaceNames
    call SceneWord
    ld d, h
    ld e, l
    ld hl, MapPaper + 97
    call PrintLine
    ld a, TILE_MORE
    ld hl, MapPaper + 18
    call PokeVideo
    ld a, 4
    call PaperOpenSoft
    call WaitChoice
    call PaperClose
.leave
    call FadeOut
    ld a, 1
    ld [wOver], a
    ret

; HL = table of addresses. Returns HL = the one for this place.
SceneWord:
    ld a, [wScene]
WordAt:
    add a
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ret

; HL to DE, with its final 0.
CopyText:
    ld a, [hli]
    ld [de], a
    inc de
    and a
    jr nz, CopyText
    ret

PaperOpenSoft:           ; A = rows
    call PaperRaise
.rise
    call WorldFrame
    ld a, [wPaperY]
    ld b, a
    ld a, [wPaperGoal]
    cp b
    jr nz, .rise
    ret

; ---- the song page ------------------------------------------------------------

; One page shows a song by name: what came home from each place, which of them
; can be heard alone, and a quaver beside the one that is sounding.
;   wText       title
;   wPageKept   six choices
;   wPageLifts  twelve bytes of lifted steps
; Returns A = 0 to leave, 1 for the page before, 2 for the page after.
SongPage:
    call PaperBlank
    ld de, wText
    ld hl, MapPaper + 1
    call PrintLine
    ld de, TextWhole
    ld hl, MapPaper + 32 + 3
    call PrintLine
    xor a
    ld [wPageRow], a
.row
    ld a, [wPageRow]
    ld hl, PlaceShort
    call WordAt
    ld d, h
    ld e, l
    ld a, 3
    call .cell
    call PrintLine
    call PageTune
    ld hl, TuneNames
    jr nz, .named
    ld hl, TextQuiet
    ld a, [wPageTonight]
    and a
    jr z, .bare
    call PlaceAhead
    ld hl, TextQuiet
    jr nc, .bare
    ld hl, TextAhead
.bare
    ld d, h
    ld e, l
    jr .write
.named
    call WordAt
    ld d, h
    ld e, l
.write
    ld a, 9
    call .cell
    call PrintLine
    ld hl, wPageRow
    inc [hl]
    ld a, [hl]
    cp 6
    jr nz, .row
    ld de, TextKeys
    ld a, [wPageTonight]
    and a
    jr nz, .keys
    ld de, TextKeysBook
.keys
    ld hl, MapPaper + 32 * 8 + 1
    call PrintLine
    ld a, 9
    call PaperRaise
    xor a
    ld [wChoice], a
    ld [wPageMark], a
    call .whole
.pick
    ld a, [wChoice]
    call MenuMark
    ld a, TILE_CURSOR
    call PokeVideo
.idle
    call WorldFrame
    call .mark
    ldh a, [hNew]
    ld b, a
    xor a
    bit PadB, b
    jr nz, .leave
    bit PadStart, b
    jr nz, .leave
    inc a
    bit PadLeft, b
    jr nz, .leave
    inc a
    bit PadRight, b
    jr nz, .leave
    bit PadA, b
    jr nz, .play
    ld a, b
    and (1 << PadUp) | (1 << PadDown)
    jr z, .idle
    push bc
    ld a, [wChoice]
    call MenuMark
    ld a, TILE_SPACE
    call PokeVideo
    ld a, SFX_TICK
    call SoundEffect
    pop bc
    ld hl, wChoice
    ld a, [hl]
    bit PadDown, b
    jr nz, .down
    and a
    jr nz, .up
    ld a, 7
.up
    dec a
    jr .moved
.down
    inc a
    cp 7
    jr c, .moved
    xor a
.moved
    ld [hl], a
    jr .pick
.leave
    push af
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, SFX_TURN
    call SoundEffect
    pop af
    ret
.play
    ld a, [wChoice]
    and a
    jr z, .again
    dec a
    ld [wPageRow], a
    call PageTune
    jr z, .nothing
    push af
    ld a, [wChoice]
    inc a
    ld [wPageSolo], a
    pop af
    call PhraseSolo
    jr .idle
.nothing
    ld a, SFX_HUSH       ; the row already says it is quiet
    call SoundEffect
    jp .idle
.again
    call .whole
    jp .idle
.whole
    ld hl, wPageKept
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call TuneBuild
    ld hl, wPageLifts
    ld a, [hli]
    ld b, [hl]
    ld hl, wHomeLifts
    ld [hli], a
    ld [hl], b
    xor a
    ld [wPageSolo], a
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, SONG_HOME
    jp SoundPlay
; A = column. Returns HL = that cell in the row of wPageRow. Keeps DE.
.cell
    ld b, a
    ld a, [wPageRow]
    add 2
    swap a
    add a
    add b
    ld l, a
    ld h, HIGH(MapPaper)
    ret nc
    inc h
    ret
; Put the quaver by the place that is sounding.
.mark
    ld a, [wPageSolo]
    and a
    jr z, .all
    ld b, a
    ld a, [wTicks]
    cp 192
    jr c, .at
    jr .none
.all
    ld a, [wHomeStep]
    cp 192
    jr nc, .none
    cp 96
    jr c, .verse
    sub 96
.verse
    swap a
    and 15
    add 2
    ld b, a
    jr .at
.none
    ld b, 0
.at
    ld hl, wPageMark
    ld a, [hl]
    cp b
    ret z
    ld [hl], b
    push bc
    ld c, TILE_SPACE
    call .poke
    pop bc
    ld a, b
    ld c, "\{" + 96
.poke
    and a
    ret z
    swap a
    add a
    add 2
    ld l, a
    ld h, HIGH(MapPaper)
    jr nc, .near
    inc h
.near
    ld a, c
    jp PokeVideo

; The tune on row wPageRow. Zero set when there is none, else A = 0 to 17.
PageTune:
    ld hl, wPageKept
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wPageRow]
    ld c, a
    ld b, 0
    add hl, bc
    ld a, [hl]
    and a
    ret z
    add c
    add c
    add c
    dec a
    ld b, a
    or 1                 ; zero clear
    ld a, b
    ret

; Carry when place wPageRow is still to come tonight.
PlaceAhead:
    ld a, [wPageRow]
    call PlaceTurn
    ld b, a
    ld a, [wScene]
    call PlaceTurn
    cp b
    ret

; Leaf through the last eight songs over the title lake.
SongBook:
    ld a, [wSongCount]
    and a
    jr z, .none
    xor a
    ld [wPage], a
    ld [wPageTonight], a
.page
    ld hl, TextWalk
    ld de, wText
    call CopyText
    dec de
    ld h, d
    ld l, e
    ld a, [wPage]
    ld b, a
    ld a, [wWalks]
    sub b
    call PutNumber
    ld [hl], 0
    ; six bytes of tunes and twelve of steps for each
    ld a, [wPage]
    add a
    ld c, a
    add a
    add c
    ld c, a
    ld b, 0
    ld hl, wSongs
    add hl, bc
    ld a, l
    ld [wPageKept], a
    ld a, h
    ld [wPageKept + 1], a
    ld hl, wSongLifts
    add hl, bc
    add hl, bc
    ld a, l
    ld [wPageLifts], a
    ld a, h
    ld [wPageLifts + 1], a
    call SongPage
    and a
    jr z, .leave
    ld b, a
    ld a, [wPage]
    dec b
    jr z, .newer
    inc a
    ld b, a
    ld a, [wSongCount]
    ld c, a
    ld a, b
    cp c
    jr c, .turn
    dec a
    jr .turn
.newer
    and a
    jr z, .turn
    dec a
.turn
    ld [wPage], a
    jr .page
.leave
    ld a, 2              ; the cursor waits on "Songs"
    ld hl, wUnderway
    add [hl]
    ld [wChoice], a
    ld a, SONG_TITLE
    call SoundPlay
    jp PaperClose
.none
    ld hl, ScriptNoSongs
    jp RunScript

; ---- album --------------------------------------------------------------------

Album:
    call FadeOut
    xor a
    ld [wPage], a
.page
    ld a, [wPage]
    call AlbumAt
    call BitTest
    jr z, .missing
    ld a, [wPage]
    call CardLoad
    call CardWords
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, [wPage]
    cp 18
    call c, PhraseSolo
    jr .foot
.missing
    call FlatScreen
    call AlbumFrame
    call AlbumHint
.foot
    call AlbumCount
    call FadeIn
.idle
    call WorldFrame
    ldh a, [hNew]
    bit PadB, a
    jp nz, FadeOut
    bit PadStart, a
    jp nz, FadeOut
    bit PadRight, a
    jr nz, .next
    bit PadLeft, a
    jr nz, .back
    bit PadA, a
    jr z, .idle
    ld a, [wPage]
    cp 18
    jr nc, .idle
    ld b, a
    ld hl, wAlbum
    push bc
    call BitTest
    pop bc
    jr z, .idle
    ld a, b
    call PhraseSolo
    jr .idle
.next
    ld a, [wPage]
    inc a
    cp CARD_COUNT
    jr c, .turn
    xor a
    jr .turn
.back
    ld a, [wPage]
    and a
    jr nz, .less
    ld a, CARD_COUNT
.less
    dec a
.turn
    ld [wPage], a
    ld a, SFX_TURN
    call SoundEffect
    call FadeOut
    jp .page

; An empty mount for a card that is still out there.
AlbumFrame:
    ld hl, MapBack + 32 + 2
    ld a, TILE_RULE
    ld bc, 16
    call FillVideo
    ld hl, MapBack + 32 * 11 + 2
    ld a, TILE_RULE
    ld bc, 16
    jp FillVideo

; The hint for the missing card on wPage.
AlbumHint:
    ld a, [wPage]
    cp 18
    jr nc, .keepsake
    ld b, 0
.third
    cp 3
    jr c, .place
    sub 3
    inc b
    jr .third
.place
    ld a, b
    jr .show
.keepsake
    sub 12
.show
    jp HintWords

; "No 7 of 27" along the bottom.
AlbumCount:
    ld hl, wText
    ld [hl], "N"
    inc hl
    ld [hl], "o"
    inc hl
    ld [hl], " "
    inc hl
    ld a, [wPage]
    inc a
    call PutNumber
    ld d, h
    ld e, l
    ld hl, TextOf
    call CopyText
    ld de, wText
    ld hl, MapBack + 32 * 16 + 1
    call PrintLine
    ld de, TextBack
    ld hl, MapBack + 32 * 16 + 13
    jp PrintLine

MenuFresh: db "Walk home", 10, "Postcards", 10, "Songs", 10
MenuUnderway: db "Walk on", 10, "New walk", 10, "Postcards", 10, "Songs", 10
MenuPause: db "Walk on", 10, "My song so far", 10, "Save and rest", 10
TextTonight: db "My song so far", 0
TextWalk: db "Walk ", 0
TextWhole: db "All of it", 0
TextQuiet: db "quiet", 0
TextAhead: db "...", 0
TextKeys: db "A Hear it  B Back", 0
TextKeysBook: db "A Hear B Back < >", 0
TextKept: db "All kept. You walk", 10, "on next time from", 10
TextOf: db " of 27 ", 0
TextBack: db "B Back", 0

; Rows of the song page: five letters, then up to eleven.
PlaceShort: dw .0, .1, .2, .3, .4, .5
.0: db "Ferry", 0
.1: db "Reeds", 0
.2: db "Halt", 0
.3: db "Trees", 0
.4: db "Hill", 0
.5: db "House", 0
MACRO tune
    ASSERT STRLEN(\1) <= 11
    db \1, 0
ENDM
TuneNames:
    DEF N = 0
    REPT 18
        dw Tune{d:N}
        DEF N += 1
    ENDR
Tune0: tune "The bell"
Tune1: tune "Flat stones"
Tune2: tune "Two moons"
Tune3: tune "Lights"
Tune4: tune "The choir"
Tune5: tune "Paper boat"
Tune6: tune "The train"
Tune7: tune "All clear"
Tune8: tune "A mitten"
Tune9: tune "Windfalls"
Tune10: tune "A pair"
Tune11: tune "The swing"
Tune12: tune "The stars"
Tune13: tune "Still mill"
Tune14: tune "Meteors"
Tune15: tune "Front door"
Tune16: tune "The jetty"
Tune17: tune "One minute"

; ---- a tune for a tune --------------------------------------------------------

; The tune kept here so far against the one on the card. Both by name, and both
; can be heard again. Returns A = 0 to take the new one.
SwapAsk:
    ld de, TextTake
    ld hl, MapBack + 32 * 15 + 1
    call PrintLine
    ld a, [wCardNow]
    call .name
    call CardPlace
    push hl
    ld hl, wKept
    add hl, de
    ld b, [hl]
    pop hl
    ld a, e
    add a
    add e
    add b
    dec a
    ld [wGame], a        ; the old tune, 0 to 17
    ld de, TextStay
    ld hl, MapBack + 32 * 16 + 1
    call PrintLine
    ld a, [wGame]
    call .name
    ld de, TextBoth
    ld hl, MapBack + 32 * 17 + 1
    call PrintLine
    ld b, 15
    call .mark
    call PatienceStart
.wait
    call WorldFrame
    call PatienceTick
    jr z, .stay
    ldh a, [hNew]
    bit PadA, a
    jr nz, .take
    bit PadB, a
    jr nz, .stay
    bit PadLeft, a
    jr nz, .old
    bit PadRight, a
    jr z, .wait
    ld a, [wCardNow]
    ld b, 15
    jr .hear
.old
    ld a, [wGame]
    ld b, 16
.hear
    push af
    call .mark
    pop af
    call PhraseSolo
    jr .wait
.take
    ld a, SFX_TURN
    call SoundEffect
    xor a
    ret
.stay
    ld a, SFX_TURN
    call SoundEffect
    ld a, 1
    ret
; A = tune. Writes its name at HL.
.name
    push hl
    ld hl, TuneNames
    call WordAt
    ld d, h
    ld e, l
    pop hl
    jp PrintLine
; B = row of the one that sounds, 15 or 16.
.mark
    push bc
    ld hl, MapBack + 32 * 15
    ld a, TILE_SPACE
    call PokeVideo
    ld hl, MapBack + 32 * 16
    ld a, TILE_SPACE
    call PokeVideo
    pop bc
    ld hl, MapBack + 32 * 15
    ld a, b
    cp 15
    jr z, .here
    ld hl, MapBack + 32 * 16
.here
    ld a, TILE_CURSOR
    jp PokeVideo
TextTake: db "A Take ", 0
TextStay: db "B Keep ", 0
TextBoth: db "Hear < old  new >", 0

; At the end of the jetty: what sitting down there means.
JettySign:
    ld hl, TextJetty
    jp CaptionSoon
TextJetty: db "The last seat. Sit", 10, "to end the walk.", 0

; Somebody who has said everything nods, and shows no button for it.
PromptsSettle:
    xor a
    ld [wStarAge], a     ; talk takes time: what fell before it is no news
    ld [wSpent], a
    ld a, [wActorCount]
    and a
    ret z
    ld b, a
    ld c, 1
    ld hl, wActors + 6
.actor
    push bc
    push hl
    ld a, [hli]
    ld d, [hl]
    ld e, a              ; DE = script
    ld hl, .talkers
    ld b, 6
.look
    ld a, [hli]
    cp e
    ld a, [hli]
    jr nz, .other
    cp d
    jr nz, .other
    ld a, [hl]
    call FlagTest
    jr z, .next
    pop hl
    pop bc
    ld a, [wSpent]
    or c
    ld [wSpent], a
    push bc
    push hl
    jr .next
.other
    inc hl
    dec b
    jr nz, .look
.next
    pop hl
    ld de, ACTOR_SIZE
    add hl, de
    pop bc
    sla c
    dec b
    jr nz, .actor
    ret
MACRO talker
    dw \1
    db \2
ENDM
.talkers
    talker ScriptPell, FL_PELL_HUM
    talker ScriptMoss, FL_MOSS_HUM
    talker ScriptMole, FL_MOLE_HUM
    talker ScriptBram, FL_BRAM_HUM
    talker ScriptOwl, FL_OWL_HUM
    talker ScriptNanDoor, FL_NAN_HUM
