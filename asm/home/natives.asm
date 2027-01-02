; Small games and staged moments called from the story.
SECTION "Native state", WRAM0
wSkipLoss: db
wSwingOn: db
wSwingLevel: db
wSwingNext: db           ; its reach from the next pass on
wSwingPhase: db
wSwingOff: db            ; signed sideways reach this frame
wAwards: db
wRopeFlip: db
wRopeThird: db           ; pixels each piece leans
wRopePiece: db

; The swing is part of the orchard whenever it is in sight.
SECTION "Swing", ROM0
; The string of a kite that is up, from its post to the knot, in four pieces.
DEF KITE_X EQU 310
DEF KITE_LIFT EQU 66
; The lamp they left on for Wick, over the hill.
WickStar:
    ld a, FL_AWAY
    call FlagTest
    jr nz, .there
    ld a, [wTales + TALE_WICK]
    cp LINE_TALE_END - LINE_TALE + 1
    ret c
.there
    ld bc, 36 << 8 | 28
    ld d, SPR_LAMP
    ld e, 0
    jp PutThin

DrawString:
    call WickStar
    ld a, FL_KITE_UP
    call FlagTest
    ret z
    ld hl, KITE_X - 1
    call ToScreen
    ret c
    ld a, [wActors + 2 * ACTOR_SIZE + 9] ; the kite is the third in its list
    add 15
    ld b, a
    ld e, $20
    ld d, SPR_STRING
    call PutThin
    call .lower
    call .lower
.lower
    ld a, b
    add 16
    ld b, a
    ld a, c
    sub 8
    ret c
    ld c, a
    jp PutThin

DEF SWING_X EQU 752
DrawSwing:
    ; reach = sine * level / 16
    ld a, [wSwingLevel]
    and a
    jr z, .still
    ld b, a
    ld a, [wSwingPhase]
    ld l, a
    ld h, HIGH(SineTable)
    ld e, [hl]
    ld a, e
    rla
    sbc a
    ld d, a
    ld hl, 0
.multiply
    add hl, de
    dec b
    jr nz, .multiply
    REPT 4
        sra h
        rr l
    ENDR
    ld a, l
.still
    ld [wSwingOff], a
    call .ropes
    ld a, [wSwingOff]
    call .lift
    ld a, 99
    sub c
    ld b, a
    push bc
    ld a, [wSwingOff]
    call .at
    pop bc
    ret c
    ld c, a
    ld d, SPR_SWING
    ld e, 0
    push bc
    call PutWide
    pop bc
    ld a, [wSwingOn]
    and a
    ret z
    ld a, b
    sub 4
    ld b, a
    ld d, SPR_SIT
    ld a, [wSwingPhase]
    add 64
    and $80
    ld e, 0
    jr z, .rider
    ld e, $20
.rider
    jp PutWide
; A = reach. Returns A = object column, carry when off screen.
.at
    ld e, a
    rla
    sbc a
    ld d, a
    ld hl, SWING_X
    add hl, de
    call ToScreen
    ld a, c
    ret
; Two ropes of three pieces, each a third of the reach and leaning by as much.
.ropes
    ld a, [wSwingOff]
    ld e, 0
    bit 7, a
    jr z, .outward
    cpl
    inc a
    ld e, $20
.outward
    ld d, a
    ld a, e
    ld [wRopeFlip], a
    ld a, d
    inc a
    ld b, -1
.third
    inc b
    sub 3
    jr nc, .third
    ld a, b
    ld [wRopeThird], a
    ld a, 1              ; the piece above is lost in the leaves
    ld [wRopePiece], a
.piece
    ; column of the piece's upper end
    ld b, a
    ld a, [wRopeThird]
    ld c, a
    xor a
    inc b
    jr .step
.add
    add c
.step
    dec b
    jr nz, .add
    ld b, a
    ld a, [wRopeFlip]
    and a
    ld a, b
    jr z, .signed
    cpl
    inc a
    sub 7                ; a turned piece hangs from its other edge
.signed
    call .at
    jr c, .nextPiece
    ld c, a
    ; row: the pivot is up among the leaves
    push bc
    ld a, [wSwingOff]
    call .lift
    ld a, c
    pop bc
    ld b, a
    ld a, [wRopePiece]
    swap a
    add 50 + 16
    sub b
    ld b, a
    ld a, [wRopeThird]
    inc a
    srl a
    add a
    add SPR_ROPE
    ld d, a
    ld a, [wRopeFlip]
    ld e, a
    push bc
    push de
    call PutThin
    pop de
    pop bc
    ld a, c
    add 14
    ld c, a
    call PutThin
.nextPiece
    ld hl, wRopePiece
    inc [hl]
    ld a, [hl]
    cp 3
    jr nz, .piece
    ret
; A = reach. Returns C = how far the seat rises.
.lift
    bit 7, a
    jr z, .plus
    cpl
    inc a
.plus
    ld c, 0
    ld l, 6
.each
    sub l
    ret c
    inc c
    jr .each

; Everything else here runs from the story and has a bank to itself. Data that
; lives elsewhere is reached through routines in fixed memory.
SECTION "Natives", ROMX
Good:
    xor a
    ld [wResult], a
    ret
Missed:
    ld a, 1
    ld [wResult], a
    ret

; A way to be told what the player's hands are doing. Returns A = 1 once A has
; been pressed, or kept down since the words closed: a short press that only
; turned the page is let go by. 2 for any direction or B, 0 otherwise.
; wGame counts the frames it has been down.
DEF KEPT_DOWN EQU 16
HandsWait:
    call WorldFrame
    ldh a, [hNew]
    bit PadA, a
    jr nz, .yes
    and $f0 | 1 << PadB
    jr nz, .off
    ld hl, wGame
    ldh a, [hHeld]
    bit PadA, a
    jr z, .up
    inc [hl]
    ld a, [hl]
    cp KEPT_DOWN
    jr nc, .yes
    xor a
    ret
.up
    xor a
    ld [hl], a
    ret
.yes
    ld a, 1
    ret
.off
    ld a, 2
    ret
Left:                    ; walked off: no mistake, and nothing to say
    ld a, 2
    ld [wResult], a
    ret

; Throw a flat stone. Holding A leans back, as far as it goes, and the stone
; glints for a third of a second. After that the arm tires and the lean eases
; off again. Three skips or more is a good one.
DEF LEAN_FULL EQU 40
DEF LEAN_GLINT EQU 20    ; more frames at the full reach
SkipStones:
    xor a
    ld [wSkips], a
    ld [wGame], a
.ready
    call HandsWait
    and a
    jr z, .ready
    dec a
    jr nz, Left
    ld [wFace], a
    ld a, SPR_UP
    ld [wPoseFrame], a
    ld c, 0
.lean
    push bc
    call WorldFrame
    pop bc
    ldh a, [hHeld]
    bit PadA, a
    jr z, .throw
    inc c
    ld a, c
    cp LEAN_FULL
    jr nz, .reached
    push bc
    ld hl, .glint
    call Glint
    pop bc
.reached
    ld a, c
    cp LEAN_FULL * 2 + LEAN_GLINT
    jr c, .lean
    ld c, 0              ; and from the beginning
    jr .lean
.glint: db SPR_SPARK + 1, 0, 0, 2, 0, 0, 24, 0, 0, 0, LEAN_GLINT / 2, F_TWINKLE
.throw
    ; How far back is it now? Up to the full reach, a while there, and down.
    ld a, c
    cp LEAN_FULL + 1
    jr c, .back
    cp LEAN_FULL + LEAN_GLINT
    ld c, LEAN_FULL
    jr c, .back
    ld b, a
    ld a, LEAN_FULL * 2 + LEAN_GLINT
    sub b
    ld c, a
.back
    ; loss per touch: 18 for a flick, 2 for a full lean
    srl c
    ld a, 22
    sub c
    ld [wSkipLoss], a
    ld a, SPR_STAND
    ld [wPoseFrame], a
    ld hl, wTemp
    ld a, SPR_STONE + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wX]
    add 8
    ld [hli], a
    ld a, [wX + 1]
    adc 0
    ld [hli], a
    xor a
    ld [hli], a
    ld a, [wY]
    sub 20
    ld [hli], a
    ld a, 17
    ld [hli], a
    ld a, -14
    ld [hli], a
    ld a, 12
    ld [hli], a
    ld a, 120
    ld [hli], a
    ld [hl], F_SKIM
    call SpawnEffect
    ld a, SFX_RUSTLE
    call SoundEffect
.fly
    call WorldFrame
    call EffectsBusy
    jr nz, .fly
    ld c, 30
    call WaitFrames
    ld a, [wSkips]
    cp 3
    jp c, Missed
    jp Good

; HL = an effect whose place is counted from the walker.
Glint:
    ld de, wTemp
    ld b, 12
.byte
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .byte
    ld hl, wTemp + 3
    ld a, [wX]
    add [hl]
    ld [hli], a
    ld a, [wX + 1]
    adc 0
    ld [hl], a
    ld hl, wTemp + 6
    ld a, [wY]
    sub [hl]
    ld [hl], a
    call SpawnEffect
    ld a, SFX_TICK
    jp SoundEffect

; A tune goes into the pocket: five notes leave the card, one after another.
Flourish:
    ld a, SFX_TWINKLE
    call SoundEffect
    ld c, 5
.note
    push bc
    ld hl, wTemp
    ld a, SPR_NOTE + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, c              ; 24 apart, from the left
    swap a
    srl a
    ld b, a
    ld a, c
    swap a
    add b
    cpl
    add 169
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, 84
    ld [hli], a
    xor a
    ld [hli], a
    ld a, -12
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 22
    ld [hli], a
    ld [hl], F_SCREEN
    call SpawnEffect
    ld c, 6
    call WaitFrames
    pop bc
    dec c
    jr nz, .note
    ld a, SFX_LIGHT
    call SoundEffect
    ld c, 34
    call WaitFrames
    jp ClearEffects

; ---- the evening Wick goes up -------------------------------------------------

WickReady:
    ld a, [wWick]
    and a
    jp z, Missed
    ld a, [wWickHome]
    and a
    jp nz, Missed
    jp Good

; Up, and out over the top of the screen. The walker looks after it.
WickGoes:
    ld a, SPR_UP
    ld [wPoseFrame], a
    xor a
    call SoundHum
    ld a, 255
    ld [wWickGlow], a
    ld a, WICK_RISING
    ld [wWick], a
    ld a, SFX_TWINKLE
    call SoundEffect
.rise
    call WorldFrame
    ldh a, [hFrame]
    rra
    jr c, .rise
    ld hl, wWickY
    dec [hl]
    ld a, [hl]
    add 16               ; gone when its foot is over the edge
    jr nz, .rise
    ld [wWick], a
    ld a, FL_AWAY
    call FlagSet
    ld a, SFX_LIGHT
    call SoundEffect
    ld c, 120
    call WaitFrames
    ld a, SPR_STAND
    ld [wPoseFrame], a
    jp Good

; A star falls, and it is not a star.
WickComesBack:
    call FallingStar
    ld c, 40
    call WaitFrames
    ld a, FL_AWAY
    call FlagAt
    ld a, b
    cpl
    and [hl]
    ld [hl], a
    call CompanionArrive
    ld a, [wX]
    add 24
    ld [wWickX], a
    ld a, [wX + 1]
    adc 0
    ld [wWickX + 1], a
    xor a
    ld [wWickY], a
    ld a, 160
    ld [wWickGlow], a
    ld a, SFX_TWINKLE
    call SoundEffect
    ld c, 100
    call WaitFrames
    ; the sign by the last seat is still to come
    ld a, LOW(JETTY_SIGN)
    ld [wGateAt], a
    ld a, HIGH(JETTY_SIGN)
    ld [wGateAt + 1], a
    ld a, LOW(JettySign)
    ld [wGateScript], a
    ld a, HIGH(JettySign)
    ld [wGateScript + 1], a
    xor a
    ld [wGateDone], a
    jp Good

; Zero clear while any effect is alive.
EffectsBusy:
    ld hl, wFx
    ld de, FX_SIZE
    ld b, FX_COUNT
.each
    ld a, [hl]
    and a
    ret nz
    add hl, de
    dec b
    jr nz, .each
    ret

WickMissing:
    ld a, [wMet]
    and a
    jp nz, Missed
    jp Good

; Wick arrives. Fails when already travelling together.
WickJoins:
    ld a, [wMet]
    and a
    jp nz, Missed
    ld a, [wX + 1]
    cp 3
    ld a, 1
    jr c, .how
    inc a
.how
    ld [wMet], a
    call CompanionArrive
    ld a, [wX]
    add 90
    ld [wWickX], a
    ld a, [wX + 1]
    adc 0
    ld [wWickX + 1], a
    xor a
    ld [wWickHome], a
    ld a, 100
    ld [wWickGlow], a
    ld a, SFX_TWINKLE
    call SoundEffect
    ld c, 70
    call WaitFrames
    jp Good

; The choir can be read as well as heard. Each note has its own place in the
; air over the log: low to the left, middle above, high to the right, with the
; button that sings it drawn there.
; A = 0 low, 1 middle, 2 high. Sings it.
FrogNote:
    push de
    ld e, a
    add SFX_FROG_LOW
    call SoundEffect
    ld d, SPR_NOTE + 1
    ld bc, $f00a         ; sixteen lines above the button, for twenty frames
    call FrogMark
    pop de
    ret
; E = note, D = tile plus one, C = life, B = lines further down.
FrogMark:
    ld hl, wTemp
    ld a, d
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    push hl
    ld d, 0
    ld hl, .spots
    add hl, de
    add hl, de
    add hl, de
    ld a, [hli]
    ldh [hTmp + 2], a
    ld a, [hli]
    ldh [hTmp + 3], a
    ld d, [hl]
    pop hl
    ld a, [wSpeakX]
    ld e, a
    ldh a, [hTmp + 2]
    add e
    ld [hli], a
    ld a, [wSpeakX + 1]
    ld e, a
    ldh a, [hTmp + 3]
    adc e
    ld [hli], a
    xor a
    ld [hli], a
    ld a, d
    add b
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ld a, c
    ld [hli], a
    ld [hl], 0
    jp SpawnEffect
.spots
    dw -26
    db 68
    dw 0
    db 52
    dw 26
    db 36

; The song is four notes long at first, and grows with the evenings to seven.
; It is always learned in three rounds.
FrogLong:                ; A = its length
    ld a, [wWalks]
    ld b, 4
    cp 2
    jr c, .so
    inc b
    cp 7
    jr c, .so
    inc b
    cp 14
    jr c, .so
    inc b
.so
    ld a, b
    ret
FrogChoir:
    call FrogLong
    sub 2
    ld [wGameRound], a
    ld hl, wGame
    ld c, 7
.compose
    push bc
    push hl
    call Random
    pop hl
    pop bc
.third
    cp 3
    jr c, .note
    sub 3
    jr .third
.note
    ld [hli], a
    dec c
    jr nz, .compose
    ld e, 2
.button
    push de
    ld a, e
    add a
    add SPR_KEY_LEFT + 1
    ld d, a
    ld bc, 0
    call FrogMark
    pop de
    dec e
    bit 7, e
    jr z, .button
.round
    xor a
    ld [wGamePhase], a
    ld hl, TextListen
    call CaptionShow
    ld c, 40
    call WaitFrames
    xor a
    ld [wGameAt], a
.sing
    call GameNote
    call FrogNote
    ld c, 30
    call WaitFrames
    ld hl, wGameAt
    inc [hl]
    ld a, [wGameRound]
    cp [hl]
    jr nz, .sing
    ld hl, TextSing
    call CaptionShow
    xor a
    ld [wGameAt], a
    inc a
    ld [wGamePhase], a
.answer
    call WorldFrame
    ldh a, [hNew]
    bit PadB, a
    jr nz, .leave
    bit PadA, a
    jp nz, .round        ; the same phrase once more, as often as you like
    ld b, 0
    bit PadLeft, a
    jr nz, .heard
    inc b
    bit PadUp, a
    jr nz, .heard
    inc b
    bit PadRight, a
    jr z, .answer
.heard
    push bc
    ld a, b
    call FrogNote
    pop bc
    call GameNote
    cp b
    jr nz, .wrong
    ld c, 10
    call WaitFrames
    ld hl, wGameAt
    inc [hl]
    ld a, [wGameRound]
    cp [hl]
    jr nz, .answer
    ld c, 30
    call WaitFrames
    ld hl, wGameRound
    inc [hl]
    call FrogLong
    ld hl, wGameRound
    cp [hl]
    jp nc, .round
    ld a, SFX_CARD
    call SoundEffect
    ld c, 30
    call WaitFrames
    call ClearEffects
    jp Good
.wrong
    ld c, 12
    call WaitFrames
    ld a, SFX_WRONG
    call SoundEffect
    ld c, 20
    call WaitFrames
    call ClearEffects
    jp Missed
.leave                   ; to stop is not to be wrong
    call ClearEffects
    ld a, 2
    ld [wResult], a
    ret
GameNote:
    ld a, [wGameAt]
    ld e, a
    ld d, 0
    ld hl, wGame
    add hl, de
    ld a, [hl]
    ret
TextListen: db "Listen and watch", 10, 0
TextSing: db "You sing. A: again", 10, "Left   Up   Right", 0

; Three bells, evenly spaced, in a time of their own on each try. A must land
; after the third, within a second.
; Too early is 1 and too late is 2, because they need different advice.
SignalBells:
    ld hl, TextBells
    call CaptionShow
    call Random
    and 31
    add 56               ; about a second apart, or a little more
    ld [wGame + 1], a
    ld d, 3
.bell
    push de
    ld a, d
    ld [wGame], a        ; bells still to come
    ld a, [wGame + 1]
    ld c, a
    call .listen
    pop de
    jr c, .early
    push de
    ld a, SFX_BELL
    call SoundEffect
    ld a, 30
    ld [wWickGlow], a
    pop de
    dec d
    jr nz, .bell
    xor a
    ld [wGame], a
    ld c, 60
    call .listen
    jp c, Good
    ld a, 2
    ld [wResult], a
    ret
.early
    ld a, SFX_WRONG
    call SoundEffect
    jp Missed
.listen                  ; C frames, carry when A was pressed
    push bc
    call WorldFrame
    pop bc
    ldh a, [hNew]
    rra
    ret c
    dec c
    jr nz, .listen
    and a
    ret
TextBells: db "Listen for three", 10, "bells, then A", 0

; Every press counts, however fast they come.
ShakeTree:
    ld c, 5
    xor a
    ld [wGame], a        ; frames until the last apple lands
.wait
    push bc
    call CrownTick
    call WorldFrame
    pop bc
    ld hl, wGame
    ld a, [hl]
    and a
    jr z, .still
    dec [hl]
    ld a, SFX_THUD
    call z, SoundEffect
    ld a, [hl]
    cp 15
    ld a, SPR_STEP1
    jr nc, .lean
.still
    ld a, SPR_STAND
.lean
    ld [wPoseFrame], a
    ld a, c
    and a
    jr z, .falling
    ldh a, [hNew]
    bit PadA, a
    jr z, .wait
    ld [hl], 24
    push bc
    ld hl, .drops - 1
    ld b, 0
    add hl, bc
    ld b, [hl]
    ld hl, wTemp
    ld a, SPR_APPLE + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, b
    rla
    sbc a
    ld c, a
    ld a, [wSpeakX]
    add b
    ld [hli], a
    ld a, [wSpeakX + 1]
    adc c
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 62
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, 10
    ld [hli], a
    ld a, 11
    ld [hli], a
    ld [hl], 0
    call SpawnEffect     ; the apple first: leaves only fill what is free
    call TreeShakes
    pop bc
    dec c
    jr .wait
.falling
    ld a, [hli]          ; the last apple down, and the crown at rest
    or [hl]
    jr nz, .wait
    jp Good
.drops: db 2, 14, -14, 8, -6

; The crown gives a jerk: two tufts of it jump aside and back, and leaves come
; loose. The three rows the crowns are in rock to and fro for a moment: in the
; orchard the train's layer is free, so they borrow that.
DEF CROWN_ROW EQU 8
DEF CROWN_TIME EQU 20
CrownTick:
    ld hl, wGame + 1
    ld a, [hl]
    and a
    ret z
    dec [hl]
    ld a, RATE_MAIN
    jr z, CrownRows
    ld a, [hl]
    ld b, 1
    bit 2, a             ; four frames each way
    jr nz, .over
    ld b, -1
.over
    ld a, [wRates + RATE_MAIN]
    add b
    ld [wRates + RATE_TRAIN], a
    ret
CrownRows:
    ld hl, wRowRate + CROWN_ROW
    ld [hli], a
    ld [hli], a
    ld [hl], a
    ret
TreeShakes:
    ld a, [wRates + RATE_MAIN]
    ld [wRates + RATE_TRAIN], a
    ld a, CROWN_TIME
    ld [wGame + 1], a
    ld a, RATE_TRAIN
    call CrownRows
    ld a, SFX_RUSTLE
    call SoundEffect
    ld hl, .leaves
    ld b, 4
.each
    push bc
    ld de, wTemp
    ld a, SPR_LEAF + 1
    ld [de], a
    inc de
    ld a, [hli]
    ld [de], a           ; which way it lies
    inc de
    xor a
    ld [de], a
    inc de
    ld a, [hli]
    ld c, a
    rla
    sbc a
    ld b, a
    ld a, [wSpeakX]
    add c
    ld [de], a
    inc de
    ld a, [wSpeakX + 1]
    adc b
    ld [de], a
    inc de
    xor a
    ld [de], a
    inc de
    ld b, 6
.byte
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .byte
    push hl
    call SpawnEffect
    pop hl
    pop bc
    dec b
    jr nz, .each
    ret
; attributes, dx, y, vx, vy, weight, life in pairs of frames, kind
.leaves
    db $00, -20, 50, 14, 0, 0, 7, 0
    db $20, 16, 44, -14, 0, 0, 7, 0
    db $00, -8, 64, -5, 4, 0, 44, 0
    db $20, 10, 58, 4, 5, 0, 40, 0

; A bare tree can be shaken too, as often as somebody wants to.
ShakeBare:
    ld a, SPR_STEP1
    ld [wPoseFrame], a
    call TreeShakes
.rock
    call CrownTick
    call WorldFrame
    ld a, [wGame + 1]
    and a
    jr nz, .rock
    ld a, SPR_STAND
    ld [wPoseFrame], a
    jp Good

; ---- the swing --------------------------------------------------------------

SwingRide:
    ld a, 1
    ld [wSwingOn], a
    ld [wHideWalker], a
    ld [wSwingLevel], a
    ld [wSwingNext], a
    xor a
    ld [wSwingPhase], a
    ld [wGame], a        ; misses
    ld [wGame + 1], a    ; passes without a push
.ride
    call SwingStep
    ldh a, [hNew]
    bit PadB, a
    jr nz, .off
    bit PadA, a
    jr z, .glide
    xor a
    ld [wGame + 1], a
    ld a, [wSwingPhase]
    add 24
    and 127
    cp 48
    jr nc, .miss
    ld hl, wSwingNext
    inc [hl]
    ld a, SFX_LIGHT
    call SoundEffect
    ld a, [wSwingNext]
    cp 6
    jr nz, .ride
    ; Two full swings at the top.
    ld c, 170
.soar
    push bc
    call SwingStep
    pop bc
    dec c
    jr nz, .soar
    call .down
    jp Good
.miss
    ld a, SFX_CREAK
    call SoundEffect
    ld hl, wSwingNext
    dec [hl]
    jr nz, .ride
.off
    call .down
    jp Missed
.glide
    ; Coasting for long enough ends the ride.
    ld a, [wSwingPhase]
    cp 3
    jr nc, .ride
    ld hl, wGame + 1
    inc [hl]
    ld a, [hl]
    cp 8
    jr c, .ride
    jr .off
.down
    ; It runs down by itself, a little less each time past the bottom, and
    ; the walker climbs off when it hangs still.
    ld hl, wSwingNext
    ld a, [hl]
    sub 2
    jr nc, .less
    xor a
.less
    ld [hl], a
.pass
    call SwingStep
    jr nz, .pass
    ld a, [wSwingLevel]
    and a
    jr nz, .down
    ld [wSwingOn], a
    ld [wSwingLevel], a
    ld [wSwingOff], a
    ld [wHideWalker], a
    ld a, SPR_STAND
    ld [wPoseFrame], a
    ret

; One frame of the swing. Its reach only changes as it passes the bottom,
; where every reach is the same place, so it never jumps. Zero set then.
SwingStep:
    call WorldFrame
    ld hl, wSwingPhase
    ld a, [hl]
    add 3
    ld [hl], a
    and 127
    cp 3
    jr c, .bottom
    or 1
    ret
.bottom
    ld a, [wSwingNext]
    ld [wSwingLevel], a
    xor a
    ret

; ---- the telescope ------------------------------------------------------------

StarSearch:
    call LeaveWorld
    call FlatScreen
    ld de, SkyTiles
    ld hl, $9000
    ld bc, 128 * 16
    ld a, BANK(SkyTiles)
    call CopyFrom
    ld hl, $8e00
    ld bc, 32 * 16
    ld a, BANK(SkyTiles)
    call CopyFrom
    ld de, SkyMap
    ld hl, MapBack
    ld bc, 1024
    ld a, BANK(SkyMap)
    call CopyFrom
    call SkySeen
    ld a, $7c            ; lines between the stars are invisible
    jr z, .unseen
    ld a, $6c            ; but not once it has been found
.unseen
    ld [wFlatShade], a
    call MarkShades
    ld hl, .sight
    ld de, wTemp
    ld b, 12
.copy
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .copy
    call SpawnEffect
    ; which figure wandered off tonight
    ld a, [wWalks]
    and 3
    ld [wGame], a
    add a
    ld e, a
    ld d, 0
    call SkySeen
    ld hl, SkyNames
    jr z, .name
    ld hl, SkyStays
.name
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call CaptionShow
    xor a
    ld [wGame + 1], a    ; frames on target
    ld [wGame + 2], a    ; time without advice
    ld a, [wGame]
    add a
    ld e, a
    ld d, 0
    ld hl, .starts
    add hl, de
    ld a, [hli]
    ld [wRates], a
    ld a, [hl]
    ld [wFlatRow], a
    ; Found already tonight: there it is, in the sight.
    call SkySeen
    jr z, .hidden
    ld hl, SkyTargets
    add hl, de
    ld a, [hli]
    sub 80
    ld [wRates], a
    ld a, [hl]
    sub 64
    ld [wFlatRow], a
.hidden
    ld a, 2
    ld [wDirtyRow], a
    call FadeIn
    ld a, 240
    ld [wCaption], a
.look
    call WorldFrame
    call CaptionTick
    ldh a, [hNew]
    bit PadB, a
    jp nz, .leave
    call SkySeen
    ldh a, [hNew]
    jr nz, .seen
    bit PadA, a
    jr nz, .ask
    ldh a, [hFrame]
    and a
    jr nz, .steer
    ; Quill cannot watch this for long without saying something.
    ld hl, wGame + 2
    inc [hl]
    ld a, [hl]
    cp 3
    jr c, .steer
.ask
    call .advise
    jr .steer
.seen                    ; nothing left to ask for: A goes back too
    bit PadA, a
    jr nz, .leave
.steer
    ldh a, [hHeld]
    ld b, a
    and $f0
    call nz, .move
    call SkySeen
    jr nz, .look
    ld a, [wGame]
    call .aim
    jr nc, .lost
    ld hl, wGame + 1
    inc [hl]
    ld a, [hl]
    cp 30
    jr c, .look
    ; There it is.
    ld a, $6c
    ld [wFlatShade], a
    call MarkShades
    ld a, SFX_CARD
    call SoundEffect
    ld hl, SkyFound
    call CaptionShow
    ld c, 150
    call WaitFrames
    call .back
    jp Good
.lost
    xor a
    ld [wGame + 1], a
    jr .look
.leave
    call .back
    jp Missed
.back
    xor a
    ld [wCaption], a
    call PaperClose
    jp ReturnWorld
.move
    ld hl, wRates
    bit PadRight, b
    jr z, .notRight
    inc [hl]
.notRight
    bit PadLeft, b
    jr z, .notLeft
    dec [hl]
.notLeft
    ld hl, wFlatRow
    bit PadDown, b
    jr z, .notDown
    inc [hl]
.notDown
    bit PadUp, b
    jr z, .notUp
    dec [hl]
.notUp
    ld a, 2
    ld [wDirtyRow], a
    ret
; Name the figure in the sight if it is another one, or else say which way.
.advise
    xor a
    ld [wGame + 2], a
    ld e, 4
.other
    dec e
    bit 7, e
    jr nz, .way
    push de
    ld a, e
    call .aim
    pop de
    jr nc, .other
    ld a, [wGame]
    cp e
    ld hl, SkyOthers
    jr nz, .named
    call SkySeen
    ret z                ; that is the one: hold still
    ld hl, SkyStays
.named
    ld a, e
    jr .say
.way
    call SkySeen
    ret nz
    ld a, [wGame]
    add a
    ld e, a
    ld d, 0
    ld hl, SkyTargets
    add hl, de
    ld a, [wRates]
    add 80
    ld b, a
    ld a, [hli]
    sub b
    ld b, a              ; signed way to go, the sky being round
    ld a, [wFlatRow]
    add 64
    ld c, a
    ld a, [hl]
    sub c
    ld c, a
    call .size
    ld d, a
    ld a, b
    call .size
    cp d
    ld a, 0
    jr nc, .across
    ld a, 2
    bit 7, c
    jr .sign
.across
    bit 7, b
.sign
    jr z, .onward
    inc a
.onward
    ld hl, SkyWays
.say
    add a
    ld e, a
    ld d, 0
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    jp CaptionShow
.size
    bit 7, a
    ret z
    cpl
    inc a
    ret
; Carry when the sight is on figure A.
.aim
    add a
    ld e, a
    ld d, 0
    ld hl, SkyTargets
    add hl, de
    ld a, [wRates]
    add 80 + 9
    sub [hl]
    cp 19
    ret nc
    inc hl
    ld a, [wFlatRow]
    add 64 + 9
    sub [hl]
    cp 19
    ret
.sight: db SPR_SIGHT + 1, 0, 0, 80, 0, 0, 56, 0, 0, 0, 0, F_SCREEN | F_WIDE
.starts: db 90, 100, 10, 20, 110, 30, 200, 120

; Zero clear when tonight's figure has been found. Keeps DE.
SkySeen:
    push de
    ld a, CARD_STARS
    ld hl, wCards
    call BitTest
    pop de
    ret

; ---- falling lights -------------------------------------------------------------

CountMeteors:
    call Random
    and 3
    ld [wGame], a
    add 3
    ld c, a
.each
    push bc
    call Random
    and 63
    add 34
    ld c, a
    call WaitFrames
    ld hl, wTemp
    ld a, SPR_METEOR + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    call Random
    and 63
    add 90
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    call Random
    and 15
    add 4
    ld [hli], a
    ld a, -46
    ld [hli], a
    ld a, 27
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 9
    ld [hli], a
    ld [hl], F_SCREEN | F_WIDE
    call SpawnEffect
    ld a, SFX_METEOR
    call SoundEffect
    pop bc
    dec c
    jr nz, .each
    ld c, 50
    call WaitFrames
    xor a
    ld [wChoice], a
    ld de, MenuCount
    ld b, 4
    call MenuRun
    ld b, a
    ld a, [wGame]
    cp b
    push af
    call PaperClose
    pop af
    jp z, Good
    jp Missed

; ---- the mill -------------------------------------------------------------------

HushMill:
    xor a
    ld [wGame], a
    ld c, 250
.wait                    ; A pressed, or kept down since the words closed
    push bc
    call HandsWait
    pop bc
    cp 1
    jr z, .hold
    jp nc, Left          ; a step in any direction goes on with the walk
    dec c
    jr nz, .wait
    jp Missed
.hold
    ld c, 0
.still
    push bc
    call WorldFrame
    pop bc
    ldh a, [hHeld]
    ld b, a
    and $f0
    jr nz, .gone
    bit PadA, b
    jr z, .stirred
    inc c
    ld a, c
    cp 50
    jr nz, .notYet
    ld [wSailStill], a
    push bc
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, SFX_CREAK
    call SoundEffect
    pop bc
.notYet
    ld a, c
    cp 220
    jr nz, .still
    ld a, FL_STILL       ; and so it stays, for tonight
    call FlagSet
    call SongHere
    jp Good
.stirred
    ld a, c
    cp 50
    ld c, 250
    jr c, .wait          ; a tap is not a hush, and costs nothing
    call .wake
    jp Missed
.gone
    ld a, c
    cp 50
    call nc, .wake
    jp Left
.wake
    xor a
    ld [wSailStill], a
    jp SongHere

; ---- the song -------------------------------------------------------------------

Finale:
    ld a, 1
    ld [wFrozen], a
    ld a, [wPose]
    cp POSE_SIT          ; as a rule the walker sat down to hear it
    jr z, .sit
.step                    ; to the end of the jetty
    ld a, [wX]
    cp LOW(728)
    jr nc, .sit
    inc a
    ld [wX], a
    xor a
    ld [wFace], a
    ld a, POSE_WALK
    ld [wPose], a
    ld hl, wStride
    inc [hl]
    inc [hl]
    call PoseFrame
    call WorldFrame
    jr .step
.sit
    ld a, POSE_SIT
    ld [wPose], a
    ld a, SONG_SILENCE
    call SoundPlay
    xor a
    call SoundSeat
    call SoundHum
    ld [wGame], a        ; places heard
    ld [wGame + 1], a    ; lanterns risen
    ld a, T_SETTLE
    ld [wWickTool], a
    ld c, 90
.hush
    push bc
    call PoseFrame
    call WorldFrame
    pop bc
    dec c
    jr nz, .hush
    ; The evening goes one shade deeper, so that lanterns are the light.
    ld a, 1
    call Dusk
    ld c, 40
    call WaitFrames
    ld hl, wKept
    call TuneBuild
    ld a, LOW(wLifts)
    ld [wHomeLifts], a
    ld a, HIGH(wLifts)
    ld [wHomeLifts + 1], a
    xor a
    ld [wHomeSang], a
    ld [wGame + 2], a
    ld a, SONG_HOME
    call SoundPlay
.play
    call PoseFrame
    call WorldFrame
    call StepSeen
    ldh a, [hNew]
    bit PadStart, a
    jr nz, .end
    ; a lantern for each tune, as it begins
    ld a, [wGame]
    cp 6
    jr nc, .lit
    call .due
    jr c, .lit
    ld a, [wGame]
    ld e, a
    ld d, 0
    inc a
    ld [wGame], a
    ld hl, wKept
    add hl, de
    ld a, [hl]
    and a
    jr z, .lit           ; a place passed by leaves the water dark
    ld a, e
    swap a
    add a
    ld b, a
    srl a
    srl a
    srl a
    ld c, a
    ld a, b
    sub c
    add 12               ; 12 + 28 * place
    call Lantern
    ld a, SFX_LIGHT
    call SoundEffect
.lit
    ; second time through, everyone joins in
    ld a, [wTicks + 1]
    cp HIGH(1152)
    jr c, .play
    jr nz, .all
    ld a, [wTicks]
    cp LOW(1152)
    jr c, .play
.all
    ld a, 1
    ld [wMood], a
    call LanternsRise
    ld a, [wTicks + 1]
    cp HIGH(2496)
    jr c, .glow
    ld a, [wTicks]
    cp LOW(2496)
    jr nc, .end
.glow
    ldh a, [hFrame]
    and 127
    jr nz, .play
    ld a, 1
    ld [wRipple], a
    ld a, 60
    ld [wWickGlow], a
    ldh a, [hFrame]
    and a
    jr nz, .play
    call FallingStar
    jp .play
.end
    xor a
    ld [wMood], a
    call ClearEffects
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, SONG_HOUSE
    jp SoundPlay
; Carry clear once wGame * 192 ticks have passed.
.due
    ld a, [wGame]
    ld h, 0
    ld l, a
    ld d, h
    ld e, a
    add hl, hl
    add hl, de           ; * 3
    REPT 6
        add hl, hl
    ENDR
    ld a, [wTicks]
    sub l
    ld a, [wTicks + 1]
    sbc h
    ret

; A lifted step has just sounded: draw it in the sky, as far along as it was on
; the walk and as high as it was sung.
StepSeen:
    ld a, [wHomeSang]
    ld hl, wGame + 2
    cp [hl]
    ret z
    ld [hl], a
    ld hl, wTemp
    ld a, SPR_NOTE_LIT + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wHomeStep]
    cp 96
    jr c, .verse
    sub 96
.verse
    ld b, a
    srl a
    add b
    add 8
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wHomeNote]
    ld b, a
    ld a, 84
    sub b
    ld [hli], a
    xor a
    ld [hli], a
    ld a, -3
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 26
    ld [hli], a
    ld [hl], F_SCREEN | F_MIRROR
    jp SpawnEffect

; In the second verse one lantern lifts off the water every bar.
LanternsRise:
    ld a, [wGame + 1]    ; lanterns already up
    cp 6
    ret nc
    ld e, a
    inc a
    add a                ; bar * 96 ticks = bar * 3 << 5
    add a
    add a
    ld l, a
    ld h, 0
    ld b, h
    ld c, l
    add hl, hl
    add hl, bc
    add hl, hl
    add hl, hl
    ld bc, 1152 - 96
    add hl, bc
    ld a, [wTicks]
    sub l
    ld a, [wTicks + 1]
    sbc h
    ret c
    ld a, e
    inc a
    ld [wGame + 1], a
    ; effects fill from the first slot, so lantern e is the e-th float
    ld hl, wFx
    ld c, FX_COUNT
.find
    ld a, [hl]
    cp SPR_FLOAT + 1
    jr nz, .next
    ld a, e
    and a
    jr z, .lift
    dec e
.next
    ld a, l
    add FX_SIZE
    ld l, a
    jr nc, .near
    inc h
.near
    dec c
    jr nz, .find
    ret
.lift
    ld a, l
    add 8
    ld l, a
    jr nc, .same
    inc h
.same
    ld [hl], -1
    ret

; A = screen column. A paper lantern on the far water.
Lantern:
    ld b, a
    ld hl, wTemp
    ld a, SPR_FLOAT + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wCam]
    add b
    ld [hli], a
    ld a, [wCam + 1]
    adc 0
    ld [hli], a
    xor a
    ld [hli], a
    ld a, b
    and 8
    add 66
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ld [hl], F_MIRROR
    jp SpawnEffect

; A = how many. BC and DE are as they were.
TunesKept:
    push bc
    ld hl, wKept
    ld bc, 6 << 8
.each
    ld a, [hli]
    and a
    jr z, .next
    inc c
.next
    dec b
    jr nz, .each
    ld a, c
    pop bc
    ret

; Zero set when tonight's song is already in the book, on any of its pages.
; An empty one does not count.
BookSong:
    call TunesKept
    and a
    jr z, .no
    ld a, [wSongCount]
    and a
    jr z, .no
    ld c, a
    ld de, wSongs
.page
    ld hl, wKept
    ld b, 6
    push de
.each
    ld a, [de]
    inc de
    cp [hl]
    jr nz, .other
    inc hl
    dec b
    jr nz, .each
    pop de
    xor a
    ret
.other
    pop de
    ld a, e
    add 6
    ld e, a
    jr nc, .near
    inc d
.near
    dec c
    jr nz, .page
.no
    or 1
    ret

; Zero set when tonight's song matches the last one and is not empty.
SameSong:
    ld a, [wWalks]
    and a
    jr z, .no
    call TunesKept
    and a
    jr z, .no
    ld hl, wKept
    ld de, wLastKept
    ld b, 6
.each
    ld a, [de]
    inc de
    cp [hl]
    ret nz
    inc hl
    dec b
    jr nz, .each
    ret
.no
    or 1
    ret

; Nan answers what was actually played. Then the walk goes into memory.
FinaleWords:
    ld hl, NanSpeaks
    call SubScript
    call SameSong
    ld hl, NanSame
    jr z, .say
    call StepsSung
    ld b, a
    call TunesKept
    ld hl, NanSilent
    or b
    jr z, .say
    call TunesKept
    ld hl, NanOnly       ; no tune, but the steps were sung
    and a
    jr z, .say
    ld hl, NanWhole
    cp 6
    jr z, .say
    ld hl, NanGaps
.say
    call SubScript
    ; Steps sung high were in the song too. She says how much of it they were.
    call StepsSung
    ld hl, NanFeet
    cp SUNG_ALL
    jr nc, .feet
    ld hl, NanFeetSome
.feet
    and a
    call nz, SubScript
    ld hl, NanBoth
    ld a, [wMet]
    and a
    jr z, .alone
    ld a, [wWickHome]
    and a
    jr z, .both
.alone
    ld hl, NanAlone
.both
    call SubScript
    ; Everything is written down before she says that it is.
    call Awards
    call WalkRecord
    call NewAwards
    xor a
    ld [wUnderway], a
    ld [wGame + 3], a    ; 1 when the album is full, and was not before
    ld hl, wAlbum
    ld a, [hli]
    and [hl]
    inc hl
    and [hl]
    inc a
    jr nz, .gaps
    ld a, [wAlbumMore]
    cp 7
    jr c, .gaps
    ld hl, wTaleAlbum
    ld a, [hl]
    and a
    jr nz, .gaps
    inc a
    ld [hl], a
    ld [wGame + 3], a
.gaps
    call SaveStore
    ld hl, ScriptHeld
    ld a, [wSaveState]
    cp 2
    jr nz, .end
    call Tomorrow
    call StepsSung
    ld b, a
    call TunesKept
    ld hl, ScriptEndQuiet
    or b
    jr z, .end
    ld hl, ScriptEnd
.end
    push hl
    ld a, [wGame + 3]
    and a
    ld hl, NanAlbum
    call nz, SubScript
    pop hl
    call SubScript
    call PaperClose
    call GiveAwards
    call EndPage
    call FadeOut
    ld a, $ff
    ld [wOver], a
    ret

; What to come back for. The long memory already counts tonight.
Tomorrow:
    ld a, CARD_SWAN
    call .held
    jr nz, .post
    ld a, [wWalks]
    cp WALK_SWAN
    jr c, .post
    ld a, [wTales + TALE_PELL]
    cp 3
    ld hl, NanSwan
    jr nc, .say
.post
    ld a, CARD_POST
    call .held
    jr nz, .snail
    ld a, [wWalks]
    cp WALK_POST
    ld hl, NanPost
    jr nc, .say
.snail
    ld a, [wWalks]
    cp WALK_MOSS
    ld hl, NanBoat
    jr z, .say
    ld a, CARD_BACK
    call .held
    jr nz, .sky
    ld a, [wWalks]
    cp WALK_HOME - 1
    ld hl, NanTrail
    jr nc, .say
.sky
    ; the kind of evening that comes next, until each has been seen
    ld a, [wWalks]
    dec a
    cp 5
    ret nc
    add a
    ld e, a
    ld d, 0
    ld hl, NanSky
    add hl, de
    ld a, BANK(NanSky)
    call ReadWord        ; HL = the words for it
.say
    jp SubScript
; A = card. Zero clear when the album has it.
.held
    call AlbumAt
    jp BitTest

; Returns A = eighths of the song that were sung high, of 96.
DEF SUNG_ALL EQU 72      ; "all the way through" means three quarters
StepsSung:
    ld hl, wLifts
    ld bc, 12 << 8       ; B = bytes, C = sum
.byte
    ld a, [hli]
.bit
    srl a
    jr nc, .clear
    inc c
.clear
    and a
    jr nz, .bit
    dec b
    jr nz, .byte
    ld a, c
    ret

; Keep only the keepsakes the album lacks, and put those in.
NewAwards:
    ld e, 23
.each
    ld hl, wAwards
    ld a, e
    sub 18
    push de
    push af
    ld a, e
    ld hl, wAlbum
    call BitTest
    pop bc
    ld a, b
    ld hl, wAwards
    jr z, .new
    call BitAt           ; known already
    ld a, b
    cpl
    and [hl]
    ld [hl], a
    jr .next
.new
    call BitTest
    jr z, .next
    pop de
    push de
    ld a, e
    ld hl, wAlbum
    call BitSet
.next
    pop de
    dec e
    ld a, e
    cp 17
    jr nz, .each
    ret

; Decide the six keepsakes from what happened, before memory is updated.
Awards:
    xor a
    ld [wAwards], a
    ld a, [wMet]
    and a
    jr z, .noLight
    ld a, [wWickHome]
    and a
    ld b, 1
    call z, .give
.noLight
    ; every card in any one place
    ld e, 0
.place
    ld a, e
    call CardsHere
    cp 7
    ld b, 2
    call z, .give
    inc e
    ld a, e
    cp 5
    jr nz, .place
    ; the five seats themselves, not the ground beside them
    ld e, 0
.seat
    ld a, e
    cp P_ORCHARD         ; has none
    jr z, .sat
    add FL_SEATED
    call FlagTest
    jr z, .stood
.sat
    inc e
    ld a, e
    cp 6
    jr nz, .seat
    ld b, 4
    call .give
.stood
    call BookSong
    ld b, 8
    call z, .give
    ld a, [wSeconds + 1]
    and a
    jr nz, .slow
    ld a, [wSeconds]
    cp 180
    jr nc, .slow
    ld hl, wHurried      ; quick, and by running: twelve seconds of it
    ld b, 6
    xor a
.ran
    add [hl]
    jr c, .raced
    inc hl
    dec b
    jr nz, .ran
    cp 12
    jr c, .slow
.raced
    ld b, 16
    call .give
.slow
    call TunesKept
    cp 6
    ld b, 32
    ret nz
.give
    ld a, [wAwards]
    or b
    ld [wAwards], a
    ret

; Show each new keepsake. The album holds them already.
GiveAwards:
    ld c, 18
.each
    ld a, [wAwards]
    srl a
    ld [wAwards], a
    jr nc, .next
    push bc
    ld a, c
    call CardFound
    pop bc
.next
    inc c
    ld a, c
    cp 24
    jr nz, .each
    ret

; Tonight becomes "last time".
WalkRecord:
    ld hl, wWalks
    call Bump
    ld hl, wEvening      ; round and round, and never 0
    inc [hl]
    jr nz, .evening
    inc [hl]
.evening
    ; songs move down one
    ld hl, wSongs + 7 * 6 - 1
    ld de, wSongs + 8 * 6 - 1
    ld b, 7 * 6
.older
    ld a, [hld]
    ld [de], a
    dec de
    dec b
    jr nz, .older
    ld hl, wSongLifts + 7 * 12 - 1
    ld de, wSongLifts + 8 * 12 - 1
    ld b, 7 * 12
.olderLifts
    ld a, [hld]
    ld [de], a
    dec de
    dec b
    jr nz, .olderLifts
    ld hl, wLifts
    ld de, wSongLifts
    call .six
    call .six
    ; what was set loose tonight will still be about next time
    ld a, FL_BOAT
    call FlagTest
    ld c, 0
    jr z, .moored
    inc c
.moored
    push bc
    ld a, FL_KITE_UP     ; whether or not anybody touched the string
    call FlagTest
    pop bc
    jr z, .tied
    set 1, c
.tied
    ld a, [wDeeds]
    and 1 << 1           ; nobody takes it down
    or c
    ld [wDeeds], a
    ld hl, wCards
    ld de, wLastCards
    ld b, 3
    call .byte
    ld hl, wFlags
    ld de, wLastFlags
    ld b, 5
    call .byte
    ld hl, wFlags
    ld de, wEverFlags
    ld b, 5
    call .ever
    ld hl, wMore
    ld de, wLastMore
    ld b, MORE_SIZE
    call .byte
    ld hl, wMore
    ld de, wEverMore
    ld b, MORE_SIZE
    call .ever
    ld a, [wMet]
    cp 3                 ; an old friend
    jr nc, .met
    ld [wOrigin], a
.met
    ld hl, wKept
    ld de, wSongs
    call .six
    ld hl, wKept
    ld de, wLastKept
    call .six
    ld hl, wSat
    ld de, wLastSat
    call .six
    ld hl, wHurried
    ld de, wLastHurried
    call .six
    ld hl, wLifts
    ld de, wLastLifts
    call .six
    call .six
    ld hl, wSongCount
    ld a, [hl]
    cp 8
    jr nc, .full
    inc [hl]
.full
    ; habits
    ld b, 0
    ld de, wKept
.habit
    ld a, [de]
    inc de
    and a
    jr z, .none
    dec a
    add b
    add b
    add b
    ld hl, wTimes
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    call Bump
.none
    inc b
    ld a, b
    cp 6
    jr nz, .habit
    ret
.ever
    ld a, [de]
    or [hl]
    ld [de], a
    inc de
    inc hl
    dec b
    jr nz, .ever
    ret
.six
    ld b, 6
.byte
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .byte
    ret

; The last page.
EndPage:
    call FadeOut
    call FlatScreen
    ld de, EndText
    ld hl, MapBack + 32 * 3 + 1
    ld b, 5
.line
    push hl
    call PrintLine
    pop hl
    push de
    ld de, 64
    add hl, de
    pop de
    dec b
    jr nz, .line
    ld a, [wWalks]
    ld hl, wText
    call PutNumber
    ld [hl], 0
    ld de, wText
    ld hl, MapBack + 32 * 7 + 14
    call PrintLine
    ; cards held
    ld c, 0
    ld b, CARD_COUNT
.count
    push bc
    ld a, b
    dec a
    call AlbumAt
    call BitTest
    pop bc
    jr z, .not
    inc c
.not
    dec b
    jr nz, .count
    ld a, c
    ld hl, wText
    call PutNumber
    ld [hl], 0
    ld de, wText
    ld hl, MapBack + 32 * 9 + 14
    call PrintLine
    ld a, SONG_TITLE
    call SoundPlay
    call FadeIn
    ld c, 60
    call WaitFrames
.wait
    call WorldFrame
    ldh a, [hNew]
    and $0f
    jr z, .wait
    ret
EndText:
    db "\{\{\{ Home \{\{\{", 10
    db " ", 10
    db "Walks home", 10
    db "Cards of 27", 10
    db "Good night.", 10

MenuCount: db "Three", 10, "Four", 10, "Five", 10, "Six", 10

; The figures Quill misplaces, one for each night in turn.
SkyNames: dw .0, .1, .2, .3
.0: db "Quill lost the", 10, "Turtle. Look about", 0
.1: db "Tonight the Heron", 10, "has wandered off.", 0
.2: db "Tonight the Kettle", 10, "is nowhere at all.", 0
.3: db "Tonight the Boat", 10, "has slipped away.", 0
SkyStays: dw .0, .1, .2, .3
.0: db "The Turtle. Found,", 10, "and staying put.", 0
.1: db "The Heron. Found,", 10, "and less sulky.", 0
.2: db "The Kettle. Found,", 10, "and on the boil.", 0
.3: db "The Boat. Found,", 10, "and tied up well.", 0
SkyFound: db "There. Exactly", 10, "where it is.", 0
SkyOthers: dw .0, .1, .2, .3
.0: db "Quill: The Turtle.", 10, "That one behaves.", 0
.1: db "Quill: The Heron.", 10, "Not lost, sulking.", 0
.2: db "Quill: The Kettle.", 10, "Always there.", 0
.3: db "Quill: The Boat.", 10, "Moored as usual.", 0
SkyWays: dw .0, .1, .2, .3
.0: db "Quill: Try further", 10, "to the right.", 0
.1: db "Quill: Try further", 10, "to the left.", 0
.2: db "Quill: Lower, I", 10, "should think.", 0
.3: db "Quill: Higher. It", 10, "likes a climb.", 0
