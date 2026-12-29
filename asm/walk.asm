; A Song for the Walk Home. Silent authored edition, SM83, no mapper.
DEF JOYP EQU $ff00
DEF LCDC EQU $ff40
DEF LY EQU $ff44
DEF ObjTable EQU $fe00
DEF Gate EQU $9800 + 8 * 32 + 12

SECTION "State", WRAM0[$c000]
XPos: ds 1
YPos: ds 1
Held: ds 1
Delay: ds 1
Facing: ds 1
Waiting: ds 1
Met: ds 1
Rang: ds 1
Seated: ds 1
Page: ds 1
AwaitRelease: ds 1
StateEnd:

SECTION "Entry", ROM0[$0100]
    nop
    jp Init
    ; Deliberately blank logo. rgbfix writes checksums only.
    ds $150 - @, 0

SECTION "Walk", ROM0[$0150]
Init:
    di
    ld sp, $e000
    ldh a, [LCDC]
    bit 7, a
    jr z, .off
.wait
    ldh a, [LY]
    cp 144
    jr c, .wait
.off
    xor a
    ldh [LCDC], a
    ldh [$ff26], a
    ldh [$ff42], a
    ldh [$ff43], a
    ld hl, ObjTable
    ld b, 160
.clear
    ld [hli], a
    dec b
    jr nz, .clear
    ld de, Tiles
    ld hl, $8000
    ld bc, TilesEnd - Tiles
.load
    ld a, [de]
    inc de
    ld [hli], a
    dec bc
    ld a, b
    or c
    jr nz, .load
    ld de, Map
    ld hl, $9800
    ld b, 14
.row
    ld c, 20
.col
    ld a, [de]
    inc de
    ld [hli], a
    dec c
    jr nz, .col
    ld a, l
    add 12
    ld l, a
    jr nc, .next
    inc h
.next
    dec b
    jr nz, .row
    ld hl, $9c00
    ld b, 128
    xor a
.clearWindow
    ld [hli], a
    dec b
    jr nz, .clearWindow
    ld hl, $9c00
    ld a, Border
    ld b, 20
.rule
    ld [hli], a
    dec b
    jr nz, .rule
    ld a, $e4
    ldh [$ff47], a
    ldh [$ff48], a
    ld a, 7
    ldh [$ff4b], a
    ld a, 112
    ldh [$ff4a], a
    call Reset
    call Draw
    ld a, $f3
    ldh [LCDC], a
Loop:
    ldh a, [LY]
    cp 144
    jr nc, Loop
.wait
    ldh a, [LY]
    cp 144
    jr c, .wait
    call Update
IF DEF(TRAIL)
    call TrailTick
ENDC
    call Draw
IF DEF(LIVING)
    call LivingTick
ENDC
IF DEF(PROBE)
    call TrailProbe
ENDC
IF DEF(LIVING_PROBE)
    call LivingProbe
ENDC
    jr Loop

Reset:
IF DEF(TRAIL)
    call ClearTrail
ResetLive:
ENDC
IF DEF(LIVING)
    call LivingReset
ENDC
    xor a
    ld hl, XPos
    ld b, StateEnd - XPos
.zero
    ld [hli], a
    dec b
    jr nz, .zero
    ld a, 1
    ld [AwaitRelease], a
    inc a
    ld [XPos], a
    ld a, 9
    ld [YPos], a
    ld a, Bell
    ld [Gate], a
    ld a, $ff
    ld [Page], a
    ret

; C holds current buttons. D holds rising edges. Select each active-low
; matrix row and allow the contacts to settle before using the last read.
Update:
    ld a, $20
    call ReadRow
    ld c, a
    ld a, $10
    call ReadRow
    swap a
    or c
    ld c, a
    ld a, $30
    ldh [JOYP], a
    ld a, [Held]
    cpl
    and c
    ld d, a
    ld a, c
    ld [Held], a
    ; Never carry held buttons through power-on or Start.
    ld hl, AwaitRelease
    ld a, [hl]
    and a
    jr z, .ready
    ld a, c
    and a
    ret nz
    ld [hl], a
    ret
.ready
    bit 7, d
    jp nz, Reset
IF DEF(TRAIL)
    ; Select alone. Directions and B still leave the shelter immediately.
    bit 6, d
    jr z, .ordinary
    ld a, c
    cp $40
    jp z, SelectTrail
.ordinary
ENDC
    bit 5, c
    jr nz, .leave
    ld a, c
    and $0f
    jr nz, .leave
    bit 4, d
    jr z, .move
    ld a, [XPos]
    cp 17
    jr nz, .bell
    ld a, 1
    ld [Seated], a
    jr .move
.bell
    cp 12
    jr nz, .move
    ld a, 1
    ld [Rang], a
    ld a, LitBell
    ld [Gate], a
    jr .move
.leave
    xor a
    ld [Seated], a
.move
    ld a, d
    and $0f
    jr nz, .step
    ld hl, Delay
    ld a, [hl]
    and a
    jr z, .step
    dec [hl]
    jr WaitForFriend
.step
    ld a, c
    and $0f
    jr z, WaitForFriend
    ld a, 7
    ld [Delay], a
    ld a, [XPos]
    ld b, a
    ld a, [YPos]
    ld e, a
    bit 2, c
    jr nz, .up
    bit 3, c
    jr nz, .down
    ld a, e
    cp 9
    jr z, .main
    cp 12
    jr nz, WaitForFriend
    ld de, $040a
    jr .horizontal
.main
    ld de, $0211
.horizontal
    ld a, b
    bit 1, c
    jr nz, .left
    cp e
    jr z, WaitForFriend
    inc b
    xor a
    jr .store
.left
    cp d
    jr z, WaitForFriend
    dec b
    ld a, $20
.store
    ld [Facing], a
    ld a, b
    ld [XPos], a
    jr WaitForFriend
.up
    ld a, e
    cp 9
    jr z, WaitForFriend
    dec e
    jr .branch
.down
    ld a, e
    cp 12
    jr z, WaitForFriend
    inc e
.branch
    ld a, b
    cp 4
    jr z, .vertical
    cp 10
    jr nz, WaitForFriend
.vertical
    ld a, e
    ld [YPos], a

WaitForFriend:
    ld a, [Met]
    and a
    ret nz
    ld a, [XPos]
    cp 7
    jr nz, .clear
    ld a, [YPos]
    cp 12
    jr nz, .clear
    ld hl, Waiting
    inc [hl]
    ld a, [hl]
    cp 30
    ret c
    ld a, 1
    ld [Met], a
    ret
.clear
    xor a
    ld [Waiting], a
    ret

ReadRow:
    ldh [JOYP], a
    REPT 4
        ldh a, [JOYP]
    ENDR
    cpl
    and $0f
    ret

Draw:
    ld hl, ObjTable
    ld a, [YPos]
    add a
    add a
    add a
    add 16
    ld b, a
    ld [hli], a
    ld a, [XPos]
    add a
    add a
    add a
    add 8
    ld c, a
    ld [hli], a
    ld a, [Seated]
    add Turtle
    ld [hli], a
    ld a, [Facing]
    ld [hli], a
    ld a, [Met]
    and a
    jr z, .hidden
    ld a, b
    sub 7
.hidden
    ld [hli], a
    ld a, c
    sub 6
    ld [hli], a
    ld a, Friend
    ld [hl], a
    call Message
    ld hl, Page
    cp [hl]
    ret z
    ld [hl], a
    ; Two 18-tile rows on the Window. Only copy a changed message.
    ld hl, $9c21
    call WriteLine
    ld hl, $9c41
WriteLine:
    REPT 18
        ld a, [de]
        inc de
        ld [hli], a
    ENDR
    ret

Message:
    ld a, [Seated]
    and a
    jr z, .walking
IF DEF(TRAIL)
    ld a, [Mode]
    cp ReportFull
    ld de, FullCard
    ld a, 9
    ret z
ENDC
    ld a, [Met]
    and a
    ld de, Together
    ld a, 1
    ret nz
    ld a, [Rang]
    and a
    ld de, Echo
    ld a, 2
    ret nz
    ld de, Alone
    ld a, 3
    ret
.walking
    ld a, [XPos]
    cp 17
    ld de, Sit
    ld a, 4
    ret z
    ld a, [XPos]
    cp 12
    jr nz, .offGate
    ld a, [Rang]
    and a
    ld de, Sway
    ld a, 8
    ret nz
    ld de, Chime
    ld a, 5
    ret
.offGate
    ld a, [Met]
    and a
    ld de, Follow
    ld a, 6
    ret nz
    ld a, [Waiting]
    and a
    ld de, Pause
    ld a, 7
    ret nz
    ld de, Intro
    xor a
    ret

MACRO card
    ASSERT STRLEN(\1) <= 18 && STRLEN(\2) <= 18
    db \1
    ds 18 - STRLEN(\1), 32
    db \2
    ds 18 - STRLEN(\2), 32
ENDM
Intro:    card "WALK HOME", "WAIT BY THE REEDS"
Pause:    card "A LIGHT IN REEDS", "STAY A MOMENT"
Follow:   card "TWO ON THE BRIDGE", "WALK EAST TOGETHER"
Chime:    card "A  TAP THE BELL", "EAST TO SHELTER"
Sway:     card "THE BELL SWAYS", "EAST TO SHELTER"
Sit:      card "A  SIT AT SHELTER", "B  LEAVE"
Alone:    card "MOON ON WATER", "A LONG WAY HOME"
Echo:     card "THE BELL SWAYED", "THE LAKE ANSWERED"
Together: card "YOU WAITED FOR ME", "WE CAME HOME"
IF DEF(TRAIL)
FullCard: card "WALK TOO LONG", "START  NEW WALK"
ENDC

INCLUDE "asm/tiles.inc"
INCLUDE "asm/map.inc"
IF DEF(TRAIL)
    INCLUDE "asm/trail.inc"
ENDC
IF DEF(LIVING)
    INCLUDE "asm/living.inc"
ENDC
