; Screen engine. The background has six depths and a real-time mirror, all from
; three bytes per scanline: column scroll, row scroll and palette.

SECTION "Interrupts", ROM0[$0040]
    jp VBlank
    ds $48 - @, 0
; Horizontal blank. Timer, serial and joypad interrupts are never enabled, so
; this handler runs straight through their vectors. 49 cycles with dispatch.
LineBlank:
    push af
    push hl
    ldh a, [rLY]
    ld l, a
    inc l
    ldh a, [hTab]
    ld h, a
    ld a, [hl]
    ldh [rSCX], a
    inc h
    ld a, [hl]
    ldh [rSCY], a
    inc h
    ld a, [hl]
    ldh [rBGP], a
    pop hl
    pop af
    reti

SECTION "Video", ROM0
VBlank:
    push af
    push bc
    push de
    push hl
    ldh a, [hReady]
    and a
    jr z, .late
    call hDma
    ldh a, [hBack]
    ldh [hTab], a
    ldh a, [hPaperY]
    ldh [rWY], a
    ldh a, [hLight]
    ldh [rOBP0], a
    ldh a, [hLight + 1]
    ldh [rOBP1], a
    call FlushQueue
    call FlushTiles
    xor a
    ldh [hReady], a
    jr .line0
.late
    ldh a, [hCount]
    and a
    jr z, .line0
    ld hl, wLate
    inc [hl]
    jr nz, .line0
    inc hl
    inc [hl]
.line0
    ldh a, [hTab]
    ld h, a
    ld l, 0
    ld a, [hl]
    ldh [rSCX], a
    inc h
    ld a, [hl]
    ldh [rSCY], a
    inc h
    ld a, [hl]
    ldh [rBGP], a
    ld hl, hFrame
    inc [hl]
    ldh a, [rLY]
    ld hl, wMaxVBlank
    cp 144
    jr c, .wrapped
    cp [hl]
    jr c, .measured
    ld [hl], a
    jr .measured
.wrapped
    ld [hl], 200
.measured
    ei
    call SoundFrame
    pop hl
    pop de
    pop bc
    pop af
    ret

; Entries: length with bit 7 for a column, address high, low, then data.
FlushQueue:
    ldh a, [hQueue]
    and a
    ret z
    ld e, a
    ld d, HIGH(wQueue)
    xor a
    ld [de], a
    ldh [hQueue], a
    ld e, a
.entry
    ld a, [de]
    and a
    ret z
    inc e
    ld b, a
    ld a, [de]
    inc e
    ld h, a
    ld a, [de]
    inc e
    ld l, a
    bit 7, b
    jr nz, .column
.row
    ld a, [de]
    inc e
    ld [hli], a
    dec b
    jr nz, .row
    jr .entry
.column
    res 7, b
    ld c, b
    ld b, 32
.down
    ld a, [de]
    inc e
    ld [hl], a
    ld a, l
    add b
    ld l, a
    jr nc, .same
    inc h
.same
    dec c
    jr nz, .down
    jr .entry

FlushTiles:
    ld a, [wCopyTiles]
    and a
    ret z
    ; A full queue and tiles do not fit one blank. Tiles wait.
    ldh a, [rLY]
    cp 148
    ret nc
    ld a, [wCopyBank]
    ld [RomBank], a
    ld hl, wCopySource
    ld a, [hli]
    ld e, a
    ld d, [hl]
    ld hl, wCopyTarget
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld c, 3
.tile
    REPT 16
        ld a, [de]
        inc de
        ld [hli], a
    ENDR
    ld a, [wCopyTiles]
    dec a
    ld [wCopyTiles], a
    jr z, .done
    dec c
    jr nz, .tile
.done
    ld a, l
    ld [wCopyTarget], a
    ld a, h
    ld [wCopyTarget + 1], a
    ld a, e
    ld [wCopySource], a
    ld a, d
    ld [wCopySource + 1], a
    ldh a, [hBank]
    ld [RomBank], a
    ret

; Hand the finished frame over and sleep until it is shown.
Frame:
    ld a, 1
    ldh [hReady], a
.sleep
    halt
    nop
    ldh a, [hReady]
    and a
    jr nz, .sleep
    ldh a, [hBack]
    xor TableA ^ TableB
    ldh [hBack], a
    ; fall through
ReadPad:
    ld a, $20
    ldh [rP1], a
    REPT 4
        ldh a, [rP1]
    ENDR
    cpl
    and $0f
    swap a
    ld b, a
    ld a, $10
    ldh [rP1], a
    REPT 6
        ldh a, [rP1]
    ENDR
    cpl
    and $0f
    or b
    ld b, a
    ld a, $30
    ldh [rP1], a
    ldh a, [hHeld]
    cpl
    and b
    ldh [hNew], a
    ld a, b
    ldh [hHeld], a
    ret

SetBank:
    ldh [hBank], a
    ld [RomBank], a
    ret

; A = bank. Returns HL = the word at HL there. In fixed memory, because the
; code that asks may itself be in a bank.
ReadWord:
    ld b, a
    ldh a, [hBank]
    push af
    ld a, b
    call SetBank
    ld a, [hli]
    ld h, [hl]
    ld l, a
    pop af
    jp SetBank

; A bank, HL routine. Restores the caller's bank. Flags and A return intact.
FarCall:
    ld b, a
    ldh a, [hBank]
    push af
    ld a, b
    call SetBank
    call JumpHL
    ldh [hTmp], a
    pop bc
    ld a, b
    call SetBank
    ldh a, [hTmp]
    ret
JumpHL:
    jp hl

; Copy BC bytes from DE to video memory at HL with the screen running. Two
; bytes fit after any moment that is not pixel transfer.
CopyVideo:
    inc bc
    srl b
    rr c
    inc b
    inc c
    jr .next
.pair
    di
.wait
    ldh a, [rSTAT]
    and 2
    jr nz, .wait
    ld a, [de]
    ld [hli], a
    inc de
    ld a, [de]
    ld [hli], a
    ei
    inc de
.next
    dec c
    jr nz, .pair
    dec b
    jr nz, .pair
    ret

; The same from another bank, A.
CopyFrom:
    ldh [hTmp], a
    ldh a, [hBank]
    push af
    ldh a, [hTmp]
    call SetBank
    call CopyVideo
    pop af
    jp SetBank

; Fill BC bytes at HL in video memory with A.
FillVideo:
    ld d, a
.byte
    di
.wait
    ldh a, [rSTAT]
    and 2
    jr nz, .wait
    ld a, d
    ld [hli], a
    ei
    dec bc
    ld a, b
    or c
    jr nz, .byte
    ret

; Fill one row of the paper, four tiles for each time the screen lets us in.
FillRow:
    ld c, 5
    ld d, a
.four
    di
.wait
    ldh a, [rSTAT]
    and 2
    jr nz, .wait
    ld a, d
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ei
    dec c
    jr nz, .four
    ret

; Begin a queue entry. A = length and direction, HL = address. Returns DE.
QueueEntry:
    ld b, a
    ldh a, [hQueue]
    ld e, a
    ld d, HIGH(wQueue)
    ld a, b
    ld [de], a
    inc e
    ld a, h
    ld [de], a
    inc e
    ld a, l
    ld [de], a
    inc e
    ret
QueueEnd:
    ld a, e
    ldh [hQueue], a
    ret

; ---- line tables ----------------------------------------------------------

BuildLines:
    ldh a, [hBack]
    ld h, a
    ld l, 0
    ld de, wRowRate
    ld b, HIGH(wRates)
    ld a, [wWater]
    and a
    jr nz, .wet
    call FillFour
.wet
    DEF ROW = 0
    REPT 14
        ld a, [de]
        inc e
        ld c, a
        ld a, [bc]
        REPT 8
            ld [hli], a
        ENDR
        DEF ROW += 1
    ENDR
    ld a, [wWater]
    and a
    jp z, .closing
    ; Mirror. Each water line borrows the scroll of the line it reflects, then
    ; sways. The near half sways one step harder.
    ld a, [wRipple]
    add HIGH(SwayTables)
    ld b, a
    ld a, [wRipplePhase]
    ld c, a
    DEF K = 0
    REPT 32
        ld l, MIRROR_{d:K}
        ld a, [bc]
        add [hl]
        ld l, WATERLINE + K
        ld [hl], a
        ld a, c
        add 9 + K / 8
        ld c, a
        IF K == 11
            inc b
        ENDC
        DEF K += 1
    ENDR
.closing
    ldh a, [hBack]
    ld h, a
    ld l, 0
    ld a, [hl]
    ld l, 144
    ld [hl], a
    ld a, [wDirtyRow]
    and a
    call nz, BuildRows
    ld a, [wDirtyShade]
    and a
    jp nz, BuildShades
    ld a, [wDirtyPaper]
    and a
    jp nz, BuildEdge
    ret

; Foreground rows 14 to 17 of a dry place, written before the rest.
FillFour:
    ld l, 112
    ld a, [wRates + RATE_FRONT]
    ld c, 4
.row
    REPT 8
        ld [hli], a
    ENDR
    dec c
    jr nz, .row
    ld a, [wFlat]
    and a
    jr z, .done
    xor a
    ld l, 112
    ld c, 32
.flat
    ld [hli], a
    dec c
    jr nz, .flat
.done
    ld l, 0
    ret

BuildRows:
    dec a
    ld [wDirtyRow], a
    ldh a, [hBack]
    inc a
    ld h, a
    ld l, 0
    ld a, [wFlatRow]
    ld c, 145
.zero
    ld [hli], a
    dec c
    jr nz, .zero
    ; The train lives in map rows the walker never sees. Point three rows at it.
    ld a, [wTrainOn]
    and a
    jr z, .track
    ld l, 48
    ld a, 96
    ld c, 24
.train
    ld [hli], a
    dec c
    jr nz, .train
.track
    ld a, [wWater]
    and a
    ret z
    ld l, WATERLINE
    ld de, MirrorRows
    ld c, 32
.water
    ld a, [de]
    inc de
    ld [hli], a
    dec c
    jr nz, .water
    ret

BuildShades:
    dec a
    ld [wDirtyShade], a
    ldh a, [hBank]
    push af
    ld a, [wPlaceBank]
    call SetBank
    ldh a, [hBack]
    add 2
    ld b, a
    ld c, 0
    ld a, [wDusk]
    ld h, a
    ld a, [wFade]
    add h
    cp 4
    jr c, .depth
    ld a, 3
.depth
    add HIGH(FadeTables)
    ld h, a
    ld a, [wFlat]
    and a
    jr nz, .flat
    ld a, [wHourSource]
    ld e, a
    ld a, [wHourSource + 1]
    ld d, a
    ld a, h
    cp HIGH(FadeTables)
    jr nz, .line
    ; Full light, as in nearly every frame of a walk: a plain copy.
    ld h, d
    ld l, e
.plain
    REPT 8
        ld a, [hli]
        ld [bc], a
        inc c
    ENDR
    ld a, c
    cp 144
    jr c, .plain
    jr .paper
.line
    REPT 4
        ld a, [de]
        inc de
        ld l, a
        ld a, [hl]
        ld [bc], a
        inc c
    ENDR
    ld a, c
    cp 144
    jr c, .line
    jr .paper
.flat
    ld a, [wFlatShade]
    ld l, a
    ld a, [hl]
.same
    ld [bc], a
    inc c
    ld d, a
    ld a, c
    cp 144
    ld a, d
    jr c, .same
.paper
    ; The paper keeps its own contrast at any hour.
    ld a, [wFade]
    add HIGH(FadeTables)
    ld h, a
    ld a, [wPaperY]
    cp 144
    jr nc, .ends
    ld c, a
    ld l, $e4
    ld a, [hl]
    ld d, a
.sheet
    ld a, d
    ld [bc], a
    inc c
    ld a, c
    cp 144
    jr c, .sheet
.ends
    ld c, 0
    ld a, [bc]
    ld c, 144
    ld [bc], a
    ; Objects fade with the scene.
    ; The lightest paint is white, so things glow.
    ld l, $e0
    ld a, [hl]
    ldh [hLight], a
    ld l, $f9
    ld a, [hl]
    ldh [hLight + 1], a
    pop af
    jp SetBank

; Only the paper moved, by four lines a frame at most. Two sets of tables take
; turns, so eight lines on each side of its edge put this one right.
BuildEdge:
    dec a
    ld [wDirtyPaper], a
    ld a, [wFlat]        ; one shade all over is always built whole
    and a
    ret nz
    ldh a, [hBank]
    push af
    ld a, [wPlaceBank]
    call SetBank
    ldh a, [hBack]
    add 2
    ld b, a
    ld a, [wPaperY]
    sub 8
    ld c, a
    ld hl, wHourSource
    add [hl]
    ld e, a
    inc hl
    ld a, [hl]
    adc 0
    ld d, a
    ld a, [wDusk]
    ld h, a
    ld a, [wFade]
    add h
    cp 4
    jr c, .depth
    ld a, 3
.depth
    add HIGH(FadeTables)
    ld h, a
    REPT 8
        ld a, [de]
        inc de
        ld l, a
        ld a, [hl]
        ld [bc], a
        inc c
    ENDR
    ld a, 144
    sub c
    jr z, .done
    cp 8
    jr c, .few
    ld a, 8
.few
    ld d, a
    ld a, [wFade]
    add HIGH(FadeTables)
    ld h, a
    ld l, $e4
    ld a, [hl]
.sheet
    ld [bc], a
    inc c
    dec d
    jr nz, .sheet
.done
    pop af
    jp SetBank

MarkShades:
    ld a, 2
    ld [wDirtyShade], a
    ret

; Step the fade toward black or clear. World keeps moving underneath.
FadeOut:
    ld b, 3
.step
    push bc
    ld hl, wFade
    ld a, [hl]
    cp 3
    jr z, .hold
    inc [hl]
.hold
    call MarkShades
    ld c, 5
    call FadeWait
    pop bc
    dec b
    jr nz, .step
    ret
FadeIn:
    ld hl, wFade
    ld a, [hl]
    and a
    ret z
    dec [hl]
    call MarkShades
    ld c, 5
    call FadeWait
    jr FadeIn
FadeWait:
    push bc
    call WorldFrame
    pop bc
    dec c
    jr nz, FadeWait
    ret
