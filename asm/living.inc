; Optional living four-shade shelter postcard with a bounded native reply window.
; Runs only while Seated != 0. Every VRAM write stays inside VBlank, leaves the
; Window postcard text untouched, and restores all changed cells in one frame
; when the player presses B, a direction, or Start.

DEF LivingCellCount EQU 13
DEF LivingCelCount EQU 8
DEF LivingCelFrames EQU 8
DEF ReplyWindowFrames EQU 48
DEF ReplyIdle EQU 0
DEF ReplyPending EQU 1
DEF ReplySettled EQU 2
DEF ReplyPaneAddr EQU $9800 + 8 * 32 + 18

SECTION "Living state", WRAM0[$c020]
LivingActive: ds 1
LivingCel: ds 1
LivingStep: ds 1
ReplyState: ds 1
ReplyTimer: ds 1
LivingStateEnd:

SECTION "Living code", ROM0
LivingReset:
    xor a
    ld hl, LivingActive
    ld b, LivingStateEnd - LivingActive
.zero
    ld [hli], a
    dec b
    jr nz, .zero
    ; Restore all animated background cells and shelter window pane immediately.
    ld de, LivingBaseTiles
    call ApplyLivingCells
    ld a, Wall
    ld [ReplyPaneAddr], a
    ret

LivingTick:
    ld a, [Seated]
    and a
    jr nz, .seated
    ld a, [LivingActive]
    and a
    ret z
    jr LivingReset
.seated
    ld a, [LivingActive]
    and a
    jr nz, .running
    inc a
    ld [LivingActive], a
    ld [ReplyState], a
    xor a
    ld [LivingCel], a
    ld [LivingStep], a
    ld a, ReplyWindowFrames
    ld [ReplyTimer], a
    ld de, LivingCels
    call ApplyLivingCells
    ld a, WallDim
    ld [ReplyPaneAddr], a
    ret
.running
    ld a, [ReplyState]
    cp ReplyPending
    jr nz, .stepCel
    ld hl, ReplyTimer
    dec [hl]
    jr nz, .stepCel
    ld a, ReplySettled
    ld [ReplyState], a
    ld a, WallWarm
    ld [ReplyPaneAddr], a
.stepCel
    ld hl, LivingStep
    inc [hl]
    ld a, [hl]
    cp LivingCelFrames
    ret c
    xor a
    ld [hl], a
    ld a, [LivingCel]
    inc a
    and LivingCelCount - 1
    ld [LivingCel], a
    ; Multiply cel index (0..7) by LivingCellCount (13): cel * 13 = cel * 8 + cel * 4 + cel.
    ld b, a
    add a
    add a
    ld c, a
    add a
    add c
    add b
    ld e, a
    ld d, 0
    ld hl, LivingCels
    add hl, de
    ld d, h
    ld e, l
    call ApplyLivingCells
    ld a, [ReplyState]
    cp ReplySettled
    jr z, .warm
    ld a, [LivingCel]
    and 1
    ld a, WallDim
    jr z, .writePane
    ld a, Wall
    jr .writePane
.warm
    ld a, WallWarm
.writePane
    ld [ReplyPaneAddr], a
    ret

; Copy 13 changing-region tiles from [de] directly into contiguous BG runs
; during VBlank without touching the stack (364 T-cycles, under one scanline).
MACRO copy_run
    REPT \1
        ld a, [de]
        inc de
        ld [hli], a
    ENDR
ENDM

ApplyLivingCells:
    ld hl, $9800 + 6 * 32 + 16
    copy_run 3
    ld l, LOW($9800 + 7 * 32 + 16)
    copy_run 3
    ld hl, $9800 + 11 * 32 + 17
    copy_run 1
    ld l, LOW($9800 + 12 * 32 + 17)
    copy_run 1
    ld l, LOW($9800 + 12 * 32 + 19)
    copy_run 1
    ld l, LOW($9800 + 13 * 32 + 16)
    copy_run 4
    ret

; 13 changed background cells in scan order:
; row 6 (16..18), row 7 (16..18), row 11 (17), row 12 (17, 19), row 13 (16..19).
LivingBaseTiles:
    db Shore, Shore, Shore
    db West, Roof, East
    db Shine
    db Shine, Reeds
    db Reeds, Shine, Reeds, Reeds
ASSERT (@ - LivingBaseTiles) == LivingCellCount

LivingCels:
    ; Cel 0
    db Shore, Shore, ShoreRainA
    db West, Roof, East
    db ShineAlt
    db Shine, Reeds
    db Reeds, Shine, Reeds, Reeds
    ; Cel 1
    db Shore, ShoreRainA, ShoreRainB
    db West, Roof, East
    db Shine
    db ShineAlt, Reeds
    db ReedLeft, Shine, Reeds, ReedLeft
    ; Cel 2
    db ShoreRainA, ShoreRainB, Shore
    db West, Roof, EastRain
    db Shine
    db Shine, ReedLeft
    db ReedLeft, ShineAlt, ReedLeft, Reeds
    ; Cel 3
    db ShoreRainB, Shore, Shore
    db West, RoofRain, East
    db ShineAlt
    db Shine, ReedLeft
    db Reeds, ShineAlt, ReedLeft, ReedLeft
    ; Cel 4
    db Shore, Shore, ShoreRainA
    db WestRain, Roof, East
    db Shine
    db ShineAlt, Reeds
    db Reeds, Shine, Reeds, Reeds
    ; Cel 5
    db Shore, Shore, ShoreRainB
    db West, RoofRain, East
    db Shine
    db Shine, Reeds
    db ReedRight, ShineAlt, Reeds, ReedRight
    ; Cel 6
    db Shore, Shore, Shore
    db WestRain, Roof, EastRain
    db ShineAlt
    db Shine, ReedRight
    db ReedRight, Shine, ReedRight, Reeds
    ; Cel 7
    db Shore, Shore, Shore
    db West, Roof, East
    db Shine
    db ShineAlt, ReedRight
    db Reeds, ShineAlt, ReedRight, ReedRight
ASSERT (@ - LivingCels) == LivingCelCount * LivingCellCount
LivingDataEnd::
ASSERT (LivingDataEnd - LivingBaseTiles) == LivingCellCount + LivingCelCount * LivingCellCount

IF DEF(LIVING_PROBE)
; Diagnostic build only. Report post-draw LY offset, living active flag,
; current cel, reply state, and reply timer nibbles in six sky tiles.
LivingProbe:
    ldh a, [LY]
    sub 144
    cp 9
    jr c, .inTime
    xor a
    ldh [LCDC], a
    jr @
.inTime
    add 'A'
    ld hl, $9800
    ld [hli], a
    ld a, [LivingActive]
    add 'A'
    ld [hli], a
    ld a, [LivingCel]
    add 'A'
    ld [hli], a
    ld a, [ReplyState]
    add 'A'
    ld [hli], a
    ld a, [ReplyTimer]
    ld b, a
    and 15
    add 'A'
    ld [hli], a
    ld a, b
    swap a
    and 15
    add 'A'
    ld [hl], a
    ret
ENDC
