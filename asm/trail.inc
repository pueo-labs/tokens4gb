; One walk per session. Only the recorder writes the five-byte header
; and frame/direction pairs. The reader writes a separate object in OAM.
DEF Visible EQU 1
DEF Hidden EQU 2
DEF TooLong EQU 3
DEF Finished EQU 4
DEF ReportFull EQU 5
DEF MaxMoves EQU 87
DEF MaxFrames EQU 1800

SECTION "Previous walk", WRAM0[$c100]
Origin: ds 2
Duration: ds 2
Moves: ds 1
Events: ds MaxMoves * 2
RecordEnd:
ASSERT RecordEnd - Origin <= 180
ASSERT HIGH(Events) == HIGH(RecordEnd - 1)
Mode: ds 1
ShadowX: ds 1
ShadowY: ds 1
Cursor: ds 1
Frame: ds 2

SECTION "Trail code", ROM0
ClearTrail:
    ; Invalidate all events at once, including any stale data beyond Moves.
    xor a
    ld [Mode], a
    ld [Moves], a
    ld [Duration + 1], a
    inc a
    ld [Duration], a
    inc a
    ld [Origin], a
    ld [ShadowX], a
    ld a, 9
    ld [Origin + 1], a
    ld [ShadowY], a
    ret

SelectTrail:
    ld a, [Mode]
    and a
    jr z, .offer
    cp TooLong
    jr nz, .toggle
    ld a, [Seated]
    and a
    ret z
    ld a, ReportFull
    ld [Mode], a
    ret
.toggle
    cp TooLong
    ret nc
    xor 3
    ld [Mode], a
    ret
.offer
    ld a, [Seated]
    and a
    ret z
    xor a
    ld [Frame], a
    ld [Frame + 1], a
    ld [Cursor], a
    inc a
    ld [Mode], a
    ld a, [Origin]
    ld [ShadowX], a
    ld a, [Origin + 1]
    ld [ShadowY], a
    jp ResetLive

TrailTick:
    xor a
    ld [ObjTable + 8], a
    ld a, [Mode]
    cp TooLong
    ret nc
    and a
    jp nz, PlayTrail
    ; The walk starts on the first committed move, however long the
    ; player reads the opening card. Frame zero is the starting tile.
    ld a, [Moves]
    and a
    jr nz, .count
    ld a, [XPos]
    cp 2
    ret z
.count
    ld a, [Duration]
    ld l, a
    ld a, [Duration + 1]
    ld h, a
    cp HIGH(MaxFrames)
    jr nz, .room
    ld a, l
    cp LOW(MaxFrames)
    jr nc, .overflow
.room
    inc hl
    ld a, h
    ld [Duration + 1], a
    ld a, l
    ld [Duration], a
    dec hl
    add hl, hl
    add hl, hl
    ld b, h
    ld c, l
    ld hl, ShadowX
    ld a, [XPos]
    cp [hl]
    jr nz, .move
    inc hl
    ld a, [YPos]
    cp [hl]
    ret z
    set 1, c
.move
    ld [hl], a
    jr nc, .positive
    set 0, c
.positive
    ld hl, Moves
    ld a, [hl]
    cp MaxMoves
    jr nc, .overflow
    inc [hl]
    add a
    add LOW(Events)
    ld l, a
    ld [hl], c
    inc l
    ld [hl], b
    ret
.overflow
    ld a, TooLong
    ld [Mode], a
    ret

PlayTrail:
    ld a, [AwaitRelease]
    and a
    ret nz
    ld a, [Frame]
    ld l, a
    ld a, [Frame + 1]
    ld h, a
    inc hl
    ld a, [Duration]
    cp l
    jr nz, .advance
    ld a, [Duration + 1]
    cp h
    jr nz, .advance
    ld a, Finished
    ld [Mode], a
    ret
.advance
    ld a, h
    ld [Frame + 1], a
    ld a, l
    ld [Frame], a
    ld a, [Moves]
    ld b, a
    ld a, [Cursor]
    cp b
    jr z, .draw
    add a
    add LOW(Events)
    ld e, a
    ld d, HIGH(Events)
    add hl, hl
    add hl, hl
    ld a, [de]
    ld c, a
    and $fc
    cp l
    jr nz, .draw
    inc de
    ld a, [de]
    cp h
    jr nz, .draw
    ld hl, Cursor
    inc [hl]
    ld l, LOW(ShadowX)
    bit 1, c
    jr z, .axis
    inc l
.axis
    bit 0, c
    jr nz, .negative
    inc [hl]
    jr .draw
.negative
    dec [hl]
.draw
    ld a, [Mode]
    cp Visible
    ret nz
    ; Yield to the turtle and to the companion above and left of it.
    ld a, [ShadowX]
    ld b, a
    ld a, [ShadowY]
    ld c, a
    ld a, [XPos]
    cp b
    jr nz, .friend
    ld a, [YPos]
    cp c
    ret z
.friend
    ld a, [Met]
    and a
    jr z, .show
    ld a, [XPos]
    sub b
    cp 2
    jr nc, .show
    ld a, [YPos]
    sub c
    cp 2
    ret c
.show
    ld hl, ObjTable + 8
    ld a, c
    add a
    add a
    add a
    add 16
    ld [hli], a
    ld a, b
    add a
    add a
    add a
    add 8
    ld [hli], a
    ld [hl], Ring
    ret

IF DEF(PROBE)
; Diagnostic build only. Report the scanline just after the final draw,
; position, mode, move count, wait and companion through nine sky tiles.
TrailProbe:
    ldh a, [LY]
    sub 144
    cp 9
    jr c, .inTime
    ; A late sample must never alias an on-time marker.
    xor a
    ldh [LCDC], a
    jr @
.inTime
    add 'A'
    ld hl, $9800
    ld [hli], a
    ld a, [ShadowX]
    add 'A'
    ld [hli], a
    ld a, [ShadowY]
    add 'A'
    ld [hli], a
    ld a, [Mode]
    add 'A'
    ld [hli], a
    ld a, [Moves]
    call .number
    ld a, [Waiting]
    call .number
    ld a, [Met]
    add 'A'
    ld [hl], a
    ret
.number
    ld b, a
    and 15
    add 'A'
    ld [hli], a
    ld a, b
    swap a
    and 15
    add 'A'
    ld [hli], a
    ret
ENDC
