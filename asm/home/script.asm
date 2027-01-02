; The paper (a window for words) and the small script language behind every
; conversation and discovery. Scripts are only data. They begin in one bank
; and may go on in another.

DEF OP_END EQU 0
DEF OP_SAY EQU 1
DEF OP_WHO EQU 2
DEF OP_SET EQU 3
DEF OP_IF EQU 4
DEF OP_IFNOT EQU 5
DEF OP_GOTO EQU 6
DEF OP_CARD EQU 7
DEF OP_SFX EQU 8
DEF OP_WAIT EQU 9
DEF OP_ASK EQU 10
DEF OP_FX EQU 11
DEF OP_NATIVE EQU 12
DEF OP_MOOD EQU 13
DEF OP_RIPPLE EQU 14
DEF OP_CLOSE EQU 15
DEF OP_IFCARD EQU 16
DEF OP_IFEVER EQU 17
DEF OP_IFFAIL EQU 18
DEF OP_CLEAR EQU 19
DEF OP_IFLAST EQU 20
DEF OP_IFLATE EQU 21
DEF OP_IFNIGHT EQU 22
DEF OP_IFWALKS EQU 23
DEF OP_RESULT EQU 24
DEF OP_IFLEAST EQU 25
DEF OP_IFBIT EQU 26
DEF OP_IFANY EQU 27
DEF OP_TELL EQU 28
DEF OP_FAR EQU 29
DEF OP_SMALL EQU 30
DEF OP_REST EQU 31
DEF OP_ONEOF EQU 32

DEF SMALLS = 0           ; lines with a memory of when they were said
MACRO say_rows
    REPT _NARG
        ASSERT STRLEN(\1) <= 18, "line too long: \1"
        db \1, 10
        SHIFT
    ENDR
    db 0
ENDM
; A small thing to say. Once said it is left out for several evenings.
MACRO small
    db OP_SMALL
    dw wSmallAge + SMALLS
    DEF SMALLS += 1
    say_rows \#
ENDM
; Go on here, unless this was said not long ago: then go to the label.
MACRO rest
    db OP_REST
    dw wSmallAge + SMALLS, \1
    DEF SMALLS += 1
ENDM
; Go to the one of these that has rested longest.
MACRO one_of
    db OP_ONEOF, _NARG
    dw wSmallAge + SMALLS
    DEF SMALLS += _NARG
    REPT _NARG
        dw \1
        SHIFT
    ENDR
ENDM

MACRO say
    db OP_SAY
    REPT _NARG
        ASSERT STRLEN(\1) <= 18, "line too long: \1"
        db \1, 10
        SHIFT
    ENDR
    db 0
ENDM
MACRO who ; name, voice
    db OP_WHO, \2, \1, 0
ENDM
MACRO flag_on
    db OP_SET, \1
ENDM
MACRO flag_off
    db OP_CLEAR, \1
ENDM
MACRO if_set
    db OP_IF, \1
    dw \2
ENDM
MACRO if_not
    db OP_IFNOT, \1
    dw \2
ENDM
MACRO goto
    db OP_GOTO
    dw \1
ENDM
MACRO card
    db OP_CARD, \1
ENDM
MACRO sound
    db OP_SFX, \1
ENDM
MACRO pause
    db OP_WAIT, \1
ENDM
MACRO ask ; A words, B words, where B goes
    ASSERT STRLEN(\1) <= 15 && STRLEN(\2) <= 15
    db OP_ASK
    dw \3
    db \1, 0, \2, 0
ENDM
; tile, dx, y, vx, vy, weight, life in pairs of frames, kind
MACRO fx
    db OP_FX, \1 + 1
    dw \2
    db \3, \4, \5, \6, \7, \8
ENDM
MACRO native
    db OP_NATIVE, BANK(\1)
    dw \1
ENDM
MACRO mood
    db OP_MOOD, \1
ENDM
MACRO ripple
    db OP_RIPPLE, \1
ENDM
MACRO close_paper
    db OP_CLOSE
ENDM
MACRO if_card ; found on this walk
    db OP_IFCARD, \1
    dw \2
ENDM
MACRO if_ever ; already in the album
    db OP_IFEVER, \1
    dw \2
ENDM
MACRO if_fail ; the last native game was not finished
    db OP_IFFAIL
    dw \1
ENDM
MACRO if_last ; place, tune 1 to 3 kept there on the walk before
    db OP_IFLAST, \1, \2
    dw \3
ENDM
MACRO if_late ; the last native game was missed by being too late
    db OP_IFLATE
    dw \1
ENDM
MACRO if_night ; which kind of evening this is, 1 to 5
    db OP_IFNIGHT, \1
    dw \2
ENDM
MACRO if_walks ; at least so many walks finished
    db OP_IFWALKS, \1
    dw \2
ENDM
MACRO if_least ; byte in work RAM, the least it must be
    db OP_IFLEAST, LOW(\1), HIGH(\1), \2
    dw \3
ENDM
MACRO if_any ; bytes in work RAM, how many: is one of them not zero?
    db OP_IFANY, LOW(\1), HIGH(\1), \2
    dw \3
ENDM
MACRO if_then ; flag, as the previous walk left it
    IF \1 < FLAGS_FIRST
        db OP_IFBIT, LOW(wLastFlags), HIGH(wLastFlags), \1
    ELSE
        db OP_IFBIT, LOW(wLastMore), HIGH(wLastMore), \1 - FLAGS_FIRST
    ENDC
    dw \2
ENDM
MACRO if_before ; flag, set on any walk finished so far
    IF \1 < FLAGS_FIRST
        db OP_IFBIT, LOW(wEverFlags), HIGH(wEverFlags), \1
    ELSE
        db OP_IFBIT, LOW(wEverMore), HIGH(wEverMore), \1 - FLAGS_FIRST
    ENDC
    dw \2
ENDM
MACRO if_had ; card, found on the previous walk
    db OP_IFBIT, LOW(wLastCards), HIGH(wLastCards), \1
    dw \2
ENDM
MACRO elsewhere ; go on at a script in another bank
    db OP_FAR, BANK(\1)
    dw \1
ENDM
MACRO tell ; story: one more step of it has been told
    db OP_TELL, \1
ENDM
MACRO if_told ; story, at least so many steps told
    if_least wTales + \1, \2, \3
ENDM
MACRO result ; an answer for the code that ran the script
    db OP_RESULT, \1
ENDM
MACRO done
    db OP_END
ENDM

SECTION "Script state", WRAM0
wPC: dw
wVoice: db
wPaperGoal: db
wPaperRow: dw
wSpeakX: dw
wCaption: db             ; frames left for a caption, 0 when none
wResult: db              ; 0 when the last native game went well
wChoice: db
wMenuTop: db
wLater: db               ; rows still to write for a caption
wLaterText: dw
wLaterBank: db
wLaterRow: db            ; low byte of the next cell
wPatience: db            ; 1 when words turn by themselves
wPatienceLeft: dw
wNative: dw              ; routine running for the story, 0 when none

SECTION "Script code", ROM0
; HL = script. Runs to its end while the world keeps moving.
RunScript:
    ld a, l
    ld [wPC], a
    ld a, h
    ld [wPC + 1], a
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    ld a, 1
    ld [wFrozen], a
    xor a
    ldh [hCount], a
    ld [wPrompt], a
    call CaptionDrop
    call ScriptLoop
    call PaperClose
    far_call PromptsSettle
    xor a
    ld [wFrozen], a
    ld [wMood], a
    ; The press that ended a talk must not start the next one.
    ldh [hNew], a
    pop af
    jp SetBank

; HL = a script to run inside another one, from any bank.
SubScript:
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    ld a, [wPC]
    ld e, a
    ld a, [wPC + 1]
    ld d, a
    push de
    ld a, l
    ld [wPC], a
    ld a, h
    ld [wPC + 1], a
    call ScriptLoop
    pop de
    call SavePC
    pop af
    jp SetBank

ScriptLoop:
.step
    call ScriptByte
    and a
    ret z
    ld hl, .next
    push hl
    add a
    ld e, a
    ld d, 0
    ld hl, ScriptOps
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    jp hl
.next
    jr .step

ScriptByte:
    ld hl, wPC
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld b, [hl]
    inc hl
    ld a, l
    ld [wPC], a
    ld a, h
    ld [wPC + 1], a
    ld a, b
    ret
ScriptWord:              ; returns HL
    call ScriptByte
    push af
    call ScriptByte
    ld h, a
    pop af
    ld l, a
    ret

ScriptOps:
    dw 0, OpSay, OpWho, OpSet, OpIf, OpIfNot, OpGoto, OpCard, OpSfx, OpWait
    dw OpAsk, OpFx, OpNative, OpMood, OpRipple, PaperClose, OpIfCard, OpIfEver
    dw OpIfFail, OpClear, OpIfLast, OpIfLate, OpIfNight, OpIfWalks, OpResult
    dw OpIfLeast, OpIfBit, OpIfAny, OpTell, OpFar, OpSmall, OpRest, OpOneOf

OpSet:
    call ScriptByte
    jp FlagSet
OpClear:
    call ScriptByte
    call FlagAt
    ld a, b
    cpl
    and [hl]
    ld [hl], a
    ret
OpIf:
    call ScriptByte
    call FlagTest
    jr nz, OpGoto
SkipWord:
    call ScriptByte
    jp ScriptByte
OpIfNot:
    call ScriptByte
    call FlagTest
    jr nz, SkipWord
OpGoto:
    call ScriptWord
    ld a, l
    ld [wPC], a
    ld a, h
    ld [wPC + 1], a
    ret
OpIfFail:
    ld a, [wResult]
    and a
    jr nz, OpGoto
    jr SkipWord
OpIfLast:
    call ScriptByte
    ld e, a
    ld d, 0
    ld hl, wLastKept
    add hl, de
    ld d, [hl]
    push de
    call ScriptByte
    pop de
    cp d
    jr z, OpGoto
    jr SkipWord
OpIfLate:
    ld a, [wResult]
    cp 2
    jr z, OpGoto
    jr SkipWord
OpIfNight:
    call ScriptByte
    ld hl, wNight
    cp [hl]
    jr z, OpGoto
    jr SkipWord
OpIfWalks:
    call ScriptByte
    ld b, a
    ld a, [wWalks]
    cp b
    jr nc, OpGoto
    jr SkipWord
; HL = address and A = number after the command.
WordAndByte:
    call ScriptWord
    push hl
    call ScriptByte
    pop hl
    ret
OpIfLeast:
    call WordAndByte
    ld b, a
    ld a, [hl]
    cp b
    jr nc, OpIfTrue
    jp SkipWord
OpIfBit:
    call WordAndByte
    call BitTest
    jr nz, OpIfTrue
    jp SkipWord
OpIfAny:
    call WordAndByte
    ld b, a
    xor a
.byte
    or [hl]
    inc hl
    dec b
    jr nz, .byte
    and a
    jp z, SkipWord
OpIfTrue:
    jp OpGoto
; The bank stays until the script ends. Whoever ran it puts the old one back.
OpFar:
    call ScriptByte
    push af
    call OpGoto
    pop af
    jp SetBank
OpTell:
    call ScriptByte
    ld hl, wTales
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    jp Bump
; HL + A = when something was last said. Returns A = evenings since, 255 for
; never, and B = tonight. Carry set when that is too soon to say it again.
AgeIn:
    add l
    ld l, a
    jr nc, AgeAt
    inc h
AgeAt:
    ld a, [wEvening]
    ld b, a
    ld a, [hl]
    and a
    ld a, 255
    ret z
    ld a, b
    sub [hl]
    cp REST
    ret
OpSmall:
    call ScriptWord
    call AgeAt
    jr c, .pass
    ld [hl], b
    jp OpSay
.pass
    call ScriptByte
    and a
    jr nz, .pass
    ret
OpRest:
    call ScriptWord
    call AgeAt
    jp c, OpGoto
    ld [hl], b
    jp SkipWord
OpOneOf:
    call ScriptByte
    ld c, a
    push bc
    call ScriptWord
    pop bc
    ld b, c
    push bc              ; B = how many
    ld a, c
    ldh [hTmp], a        ; the first, should all of them be equal
    ld d, 0              ; C = left, D = longest rest so far
.each
    call AgeAt
    and a
    jr z, .mine          ; it is the one for this evening already
    cp d
    jr c, .next
    jr z, .next
    ld d, a
.mine
    push af
    ld a, c
    ldh [hTmp], a
    pop af
    jr z, .chosen
.next
    inc hl
    dec c
    jr nz, .each
.chosen                  ; HL is C places before the end of the list
    ldh a, [hTmp]
    cpl
    inc a
    add c
    jr z, .mark
    ld e, a              ; the chosen one is so many back
    ld d, $ff
    add hl, de
.mark
    ld a, [wEvening]
    ld [hl], a
    pop bc
.skip
    ldh a, [hTmp]
    cp b
    jp z, OpGoto
    dec b
    push bc
    call SkipWord
    pop bc
    jr .skip
OpResult:
    call ScriptByte
    ld [wResult], a
    ret
OpIfCard:
    call ScriptByte
    ld hl, wCards
    call BitTest
    jp nz, OpGoto
    jp SkipWord
OpIfEver:
    call ScriptByte
    call AlbumAt
    call BitTest
    jp nz, OpGoto
    jp SkipWord
OpCard:
    call ScriptByte
    push af
    call PaperClose
    pop af
    jp CardFound
OpSfx:
    call ScriptByte
    jp SoundEffect
OpWait:
    call ScriptByte
    ld c, a
WaitFrames:
    push bc
    call WorldFrame
    pop bc
    dec c
    jr nz, WaitFrames
    ret
OpNative:
    call ScriptByte
    push af
    call ScriptWord
    push hl
    call PaperClose
    pop hl
    ld a, l
    ld [wNative], a
    ld a, h
    ld [wNative + 1], a
    pop af
    call FarCall
    xor a
    ld [wNative], a
    ld [wNative + 1], a
    ret
OpMood:
    call ScriptByte
    ld [wMood], a
    ret
OpRipple:
    call ScriptByte
    ld [wRipple], a
    ret
OpFx:
    ld hl, wTemp
    call ScriptByte
    ld [wTemp], a
    xor a
    ld [wTemp + 1], a
    ld [wTemp + 2], a
    ld [wTemp + 5], a
    call ScriptWord
    ld a, [wSpeakX]
    add l
    ld [wTemp + 3], a
    ld a, [wSpeakX + 1]
    adc h
    ld [wTemp + 4], a
    ld c, 6
.byte
    push bc
    call ScriptByte
    pop bc
    ld b, a
    ld a, c
    add LOW(wTemp)
    ld l, a
    ld h, HIGH(wTemp)
    ld [hl], b
    inc c
    ld a, c
    cp 12
    jr nz, .byte
    jp SpawnEffect

; ---- paper ----------------------------------------------------------------

; A = rows including the top edge. Blank sheet, then slide it up.
PaperOpen:
    ld b, a
    push bc
    call PaperBlank
    pop bc
    ld a, b
PaperLift:
    call PaperRaise
.rise
    call WorldFrame
    ld a, [wPaperY]
    ld b, a
    ld a, [wPaperGoal]
    cp b
    jr nz, .rise
    ret
PaperRaise:
    add a
    add a
    add a
    ld b, a
    ld a, 140            ; four lines of margin under the last words
    sub b
    ld [wPaperGoal], a
    ret

PaperBlank:
    ld hl, MapPaper
    ld bc, 20
    ld a, TILE_RULE
    call FillVideo
    ld hl, MapPaper + 32
    ld bc, 32 * 8
    ld a, TILE_SPACE
    jp FillVideo

PaperClose:
    ld a, [wPaperY]
    cp 144
    ret nc
    ld a, 144
    ld [wPaperGoal], a
.fall
    call WorldFrame
    ld a, [wPaperY]
    cp 144
    jr c, .fall
    ret

; Called once a frame by the game loop and by every blocking wait.
PaperTick:
    ld a, [wPaperGoal]
    ld b, a
    ld hl, wPaperY
    ld a, [hl]
    cp b
    ret z
    jr c, .down
    sub 4
    jr .store
.down
    add 4
.store
    ld [hl], a
    ld a, 2
    ld [wDirtyPaper], a
    ld a, [wFlat]
    and a
    ret z
    jp MarkShades

; Write one character tile at HL.
PokeVideo:
    push af
    di
.wait
    ldh a, [rSTAT]
    and 2
    jr nz, .wait
    pop af
    ld [hl], a
    ei
    ret

; DE = text, HL = map. Stops on 0 or newline, leaving DE after it. A = stopper.
PrintLine:
    ld a, [de]
    inc de
    cp 32
    ret c
    add 96
    call PokeVideo
    inc hl
    jr PrintLine

OpWho:
    call ScriptByte
    ld [wVoice], a
    ld a, [wPaperY]
    cp 108
    jr z, .name
    call PaperBlank      ; the name is on the sheet before it comes up
.name
    ld hl, MapPaper
    ld bc, 20
    ld a, TILE_RULE
    call FillVideo
    ld hl, wPC
    ld a, [hli]
    ld d, [hl]
    ld e, a
    ld hl, MapPaper + 1
    call PrintLine
    call SavePC
    ld a, [wPaperY]
    cp 108
    ret z
    ld a, 4
    jp PaperLift
EnsurePaper:
    ld a, [wPaperY]
    cp 108
    ret z
    ld a, 4
    jp PaperOpen
SavePC:
    ld a, e
    ld [wPC], a
    ld a, d
    ld [wPC + 1], a
    ret

OpSay:
    call EnsurePaper
    ld hl, MapPaper + 32
    ld bc, 32 * 3
    ld a, TILE_SPACE
    call FillVideo
    ld hl, MapPaper + 33
.line
    ld a, l
    ld [wPaperRow], a
    ld a, h
    ld [wPaperRow + 1], a
.letter
    call ScriptByte
    and a
    jr z, .said
    cp 10
    jr z, .newline
    push af
    add 96
    ld hl, wPaperRow
    ld e, [hl]
    inc hl
    ld d, [hl]
    ld h, d
    ld l, e
    call PokeVideo
    ld hl, wPaperRow
    inc [hl]
    pop af
    ; a soft tick on every other letter
    cp 32
    jr z, .quiet
    ldh a, [hFrame]
    and 2
    ld a, [wVoice]
    call nz, SoundEffect
.quiet
    call WorldFrame
    ldh a, [hHeld]
    and (1 << PadA) | (1 << PadB)
    jr nz, .letter
    call WorldFrame
    jr .letter
.newline
    ld a, [wPaperRow]
    and $e0
    add 33
    ld l, a
    ld a, [wPaperRow + 1]
    ld h, a
    jr .line
.said
    call PatienceStart
.wait
    ; A small mark says the page is finished.
    call WorldFrame
    ldh a, [hFrame]
    and 16
    ld a, TILE_RULE
    jr z, .mark
    ld a, TILE_MORE
.mark
    ld hl, MapPaper + 18
    call PokeVideo
    call PatienceTick
    jr z, .turned
    ldh a, [hNew]        ; A, B, or a step in any direction
    and $f0 | (1 << PadA) | (1 << PadB)
    jr z, .wait
.turned
    ld a, TILE_RULE
    ld hl, MapPaper + 18
    call PokeVideo
    ld a, SFX_TURN
    jp SoundEffect

; Two answers, one for each button.
OpAsk:
    call ScriptWord
    push hl
    call EnsurePaper
    call PaperBlank
    ld hl, wPC
    ld a, [hli]
    ld d, [hl]
    ld e, a
    ld a, "A" + 96
    ld hl, MapPaper + 32 + 1
    call PokeVideo
    ld hl, MapPaper + 32 + 3
    call PrintLine
    ld a, "B" + 96
    ld hl, MapPaper + 96 + 1
    call PokeVideo
    ld hl, MapPaper + 96 + 3
    call PrintLine
    call SavePC
    call WaitChoice
    pop hl
    and a
    ret z
    ld a, l
    ld [wPC], a
    ld a, h
    ld [wPC + 1], a
    ret
; Words that come to somebody sitting still do not wait for ever: nobody may be
; there. After twenty seconds with no button they turn by themselves, and the
; evening goes on. wPatience is 1 while such words are up, and 0 otherwise.
DEF PATIENCE EQU 1200
PatienceStart:
    ld a, LOW(PATIENCE)
    ld [wPatienceLeft], a
    ld a, HIGH(PATIENCE)
    ld [wPatienceLeft + 1], a
    ret
; Zero set when nobody has pressed anything for too long.
PatienceTick:
    ld a, [wPatience]
    and a
    jr z, .wait
    ldh a, [hHeld]
    and a
    jr nz, .again
    ld hl, wPatienceLeft
    ld a, [hl]
    sub 1
    ld [hli], a
    ld a, [hl]
    sbc 0
    ld [hld], a
    or [hl]
    ret
.again
    call PatienceStart
.wait
    or 1
    ret

; A = 0 for the A button, 1 for B, and 2 when nobody was there to choose.
WaitChoice:
    call PatienceStart
.wait
    call WorldFrame
    call PatienceTick
    ld a, 2
    ret z
    ldh a, [hNew]
    bit PadA, a
    jr nz, .yes
    bit PadB, a
    jr z, .wait
    ld a, SFX_TURN
    call SoundEffect
    ld a, 1
    ret
.yes
    ld a, SFX_TURN
    call SoundEffect
    xor a
    ret

; A caption does not stop the walk. HL = text with two lines, in the bank that
; is mapped now.
CaptionShow:
    push hl
    call PaperBlank
    pop de
    ld hl, MapPaper + 33
    call PrintLine
    cp 10
    jr nz, .up
    ld hl, MapPaper + 65
    call PrintLine
.up
    ld a, 3
    call PaperRaise
    ld a, 200
    ld [wCaption], a
    ret
; The same while the world is moving: a row a frame, so no frame is missed.
CaptionSoon:
    ld a, l
    ld [wLaterText], a
    ld a, h
    ld [wLaterText + 1], a
    ldh a, [hBank]
    ld [wLaterBank], a
    ld a, LOW(MapPaper + 33)
    ld [wLaterRow], a
    ld a, 6
    ld [wLater], a
    ret
; 6 draws the edge, 5 to 3 clear the rows, 2 writes six letters at a time
; until the words end, and 1 slides the paper up.
CaptionWrite:
    ld hl, wLater
    ld a, [hl]
    cp 2
    jr z, .letters
    dec [hl]
    jr c, .raise
    sub 2
    cp 4
    jr z, .rule
    swap a
    add a
    ld l, a
    ld h, HIGH(MapPaper)
    ld a, TILE_SPACE
    jp FillRow
.rule
    ld hl, MapPaper
    ld a, TILE_RULE
    jp FillRow
.letters
    ldh a, [hBank]
    push af
    ld a, [wLaterBank]
    call SetBank
    ld hl, wLaterText
    ld a, [hli]
    ld d, [hl]
    ld e, a
    ld a, [wLaterRow]
    ld l, a
    ld h, HIGH(MapPaper)
    ld c, 6
.letter
    ld a, [de]
    inc de
    cp 32
    jr c, .stop
    add 96
    call PokeVideo
    inc hl
    dec c
    jr nz, .letter
    jr .pause
.stop
    ld l, LOW(MapPaper + 65)
    and a
    jr nz, .pause
    ld a, 1
    ld [wLater], a
.pause
    ld a, l
    ld [wLaterRow], a
    ld a, e
    ld [wLaterText], a
    ld a, d
    ld [wLaterText + 1], a
    pop af
    jp SetBank
.raise
    ld a, 3
    call PaperRaise
    ld a, 200
    ld [wCaption], a
    ret
CaptionTick:
    ld a, [wLater]
    and a
    jr nz, CaptionWrite
    ld hl, wCaption
    ld a, [hl]
    and a
    ret z
    dec [hl]
    ret nz
    ld a, 144
    ld [wPaperGoal], a
    ret
CaptionDrop:
    ld a, $ff            ; what Wick saw before these words is out of date
    ld [wObsPlace], a
    xor a
    ld [wRuleAt + 1], a
    ld [wLater], a
    ld hl, wCaption
    cp [hl]
    ret z
    ld [hl], a
    ld a, 144
    ld [wPaperGoal], a
.fall
    call WorldFrame
    ld a, [wPaperY]
    cp 144
    jr c, .fall
    ret

; A paper list. DE = items ending in newlines and a final 0, B = count.
; Returns A = item, or $ff for B.
MenuRun:
    ld a, b
    ld [wMenuTop], a
    push de
    push bc
    call PaperBlank
    pop bc
    pop de
    ld hl, MapPaper + 32 + 3
.item
    push hl
    call PrintLine
    pop hl
    push de
    ld de, 32
    add hl, de
    pop de
    dec b
    jr nz, .item
    ld a, [wMenuTop]
    inc a
    call PaperRaise
    call PatienceStart
.pick
    ld a, [wChoice]
    call MenuMark
    ld a, TILE_CURSOR
    call PokeVideo
.idle
    call WorldFrame
    call PatienceTick
    jr z, .back
    ldh a, [hNew]
    bit PadA, a
    jr nz, .take
    bit PadStart, a
    jr nz, .take
    bit PadB, a
    jr nz, .back
    and (1 << PadUp) | (1 << PadDown)
    jr z, .idle
    ld b, a
    ld a, [wChoice]
    push bc
    call MenuMark
    ld a, TILE_SPACE
    call PokeVideo
    pop bc
    ld a, [wMenuTop]
    ld c, a
    ld hl, wChoice
    ld a, [hl]
    bit PadDown, b
    jr nz, .down
    and a
    jr nz, .up
    ld a, c
.up
    dec a
    jr .moved
.down
    inc a
    cp c
    jr c, .moved
    xor a
.moved
    ld [hl], a
    ld a, SFX_TICK
    call SoundEffect
    jr .pick
.take
    ld a, SFX_TURN
    call SoundEffect
    ld a, [wChoice]
    ret
.back
    ld a, SFX_TURN
    call SoundEffect
    ld a, $ff
    ret
; A = item. Returns HL = its cursor cell.
MenuMark:
    swap a
    add a
    add LOW(MapPaper + 32 + 1)
    ld l, a
    ld h, HIGH(MapPaper)
    ret nc
    inc h
    ret

; ---- flags ------------------------------------------------------------------

; A = flag. HL = byte, B = mask. Flags from 40 on have a place of their own,
; because a save may only grow at its end.
DEF FLAGS_FIRST EQU 40
MoreFlags:
    sub FLAGS_FIRST
    ld hl, wMore
    jr BitAt
FlagAt:
    cp FLAGS_FIRST
    jr nc, MoreFlags
    ld hl, wFlags
BitAt:
    push de
    ld e, a
    and 7
    ld d, a
    ld a, e
    rrca
    rrca
    rrca
    and $1f
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    push hl
    ld a, d
    add LOW(.masks)
    ld l, a
    ld a, 0
    adc HIGH(.masks)
    ld h, a
    ld b, [hl]
    pop hl
    pop de
    ret
.masks: db 1, 2, 4, 8, 16, 32, 64, 128
FlagTest:                ; not zero when set
    call FlagAt
    ld a, [hl]
    and b
    ret
BitTest:
    call BitAt
    ld a, [hl]
    and b
    ret
FlagSet:
    call FlagAt
    jr SetIt
BitSet:
    call BitAt
SetIt:
    ld a, [hl]
    or b
    ld [hl], a
    ret
