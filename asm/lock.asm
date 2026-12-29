; Low Water DMG: four-shade baked-camera clue prototype (#6).
; Silent, authored SM83 build, 32 KiB ROM ONLY, no mapper, no CGB extensions.
; Assemble default four-shade ordered-dither build, or pass -D SILHOUETTE for
; the high-contrast silhouette variant, or -D LOCK_PROBE for VBlank LY probe.

DEF JOYP EQU $ff00
DEF LCDC EQU $ff40
DEF LY EQU $ff44
DEF ObjTable EQU $fe00

DEF ModeOutside EQU 0
DEF ModeLock EQU 1

DEF ViewApproach EQU 0
DEF ViewRailing EQU 1
DEF ViewNeighbor EQU 2
DEF ViewSluice EQU 3

DEF ChoiceNone EQU 0
DEF ChoiceEast EQU 1
DEF ChoiceWest EQU 2

DEF PathEast EQU 0
DEF PathWest EQU 1

DEF ViewportOrigin EQU $9800 + 2 * 32 + 4
DEF CompassOrigin EQU $9800 + 12 * 32 + 7
DEF FontBase EQU 32

SECTION "LockState", WRAM0[$c000]
Held: ds 1
AwaitRelease: ds 1
Mode: ds 1
View: ds 1
ClueFound: ds 1
ClueCount: ds 1
Choice: ds 1
SelectedPath: ds 1
LeaveCount: ds 1
DirtyView: ds 1
Page: ds 1
SavedSP: ds 2
LockStateEnd:

SECTION "Entry", ROM0[$0100]
    nop
    jp Init
    ; Deliberately blank logo. rgbfix writes checksums only.
    ds $150 - @, 0

SECTION "LockCode", ROM0[$0150]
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
.clearOam
    ld [hli], a
    dec b
    jr nz, .clearOam
    ld de, Tiles
    ld hl, $8000
    ld bc, TilesEnd - Tiles
.loadTiles
    ld a, [de]
    inc de
    ld [hli], a
    dec bc
    ld a, b
    or c
    jr nz, .loadTiles
    ; Fill static outer viewport frame on BG map ($9800, 14 rows x 20 cols).
    ld hl, $9800
    ld b, 14
.frameRow
    ld c, 20
    ld a, FrameFill
.frameCol
    ld [hli], a
    dec c
    jr nz, .frameCol
    ld a, l
    add 12
    ld l, a
    jr nc, .frameNext
    inc h
.frameNext
    dec b
    jr nz, .frameRow
    ; Top and bottom viewport bevels (rows 1 and 10, cols 4..15).
    ld hl, $9800 + 1 * 32 + 4
    ld b, 12
    ld a, FrameTop
.topBevel
    ld [hli], a
    dec b
    jr nz, .topBevel
    ld hl, $9800 + 10 * 32 + 4
    ld b, 12
    ld a, FrameBot
.botBevel
    ld [hli], a
    dec b
    jr nz, .botBevel
    ; Clear Window map ($9c00, 4 rows) and draw top rule.
    ld hl, $9c00
    ld b, 128
    xor a
.clearWin
    ld [hli], a
    dec b
    jr nz, .clearWin
    ld hl, $9c00
    ld a, Border
    ld b, 20
.rule
    ld [hli], a
    dec b
    jr nz, .rule
    ; Standard four-shade DMG palette: 0 lightest .. 3 darkest.
    ld a, $e4
    ldh [$ff47], a
    ldh [$ff48], a
    ld a, 7
    ldh [$ff4b], a
    ld a, 112
    ldh [$ff4a], a
    call Reset
    xor a
    ld [DirtyView], a
    call BlitView
    call DrawHudAndCard
    ; LCD on, Window at $9c00, Window on, BG/Window tiles $8000, BG map $9800, BG on.
    ld a, $f1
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
    call Draw
IF DEF(LOCK_PROBE)
    call LockProbe
ENDC
    jr Loop

Reset:
    xor a
    ld hl, Held
    ld b, LockStateEnd - Held
.zero
    ld [hli], a
    dec b
    jr nz, .zero
    ld a, 1
    ld [AwaitRelease], a
    ld [DirtyView], a
    ld a, $ff
    ld [Page], a
    ret

; C holds current buttons (bit 0=R, 1=L, 2=U, 3=D, 4=A, 5=B, 6=Sel, 7=Start).
; D holds rising edges. Active-low joypad matrix settled with 4 reads per row.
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
    ; Never carry held buttons across power-on or Start reset.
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
    ld a, [Mode]
    and a
    jr nz, .inLock
    ; ModeOutside: A enters (or reopens) the lock without clearing ClueFound/Choice.
    bit 4, d
    ret z
    ld a, ModeLock
    ld [Mode], a
    xor a
    ld [View], a
    inc a
    ld [DirtyView], a
    ret
.inLock
    ; B leaves the lock cleanly, preserving discovered clue and neighbor choice.
    bit 5, d
    jr z, .checkTurn
    xor a
    ld [Mode], a
    ld [View], a
    inc a
    ld [DirtyView], a
    ld a, [LeaveCount]
    cp 15
    ret nc
    inc a
    ld [LeaveCount], a
    ret
.checkTurn
    ; Left / Right turns between the 4 baked camera views (0..3).
    bit 0, d
    jr z, .checkLeft
    ld a, [View]
    inc a
    and 3
    ld [View], a
    ld a, 1
    ld [DirtyView], a
    ret
.checkLeft
    bit 1, d
    jr z, .checkPathToggle
    ld a, [View]
    dec a
    and 3
    ld [View], a
    ld a, 1
    ld [DirtyView], a
    ret
.checkPathToggle
    ; Up / Down toggles East vs West choice only at Neighbor view once clue is found.
    ld a, d
    and $0c
    jr z, .checkAction
    ld a, [View]
    cp ViewNeighbor
    ret nz
    ld a, [ClueFound]
    and a
    ret z
    ld a, [Choice]
    and a
    ret nz
    ld a, [SelectedPath]
    xor 1
    ld [SelectedPath], a
    ret
.checkAction
    bit 4, d
    ret z
    ld a, [View]
    cp ViewRailing
    jr z, .inspectRailing
    cp ViewNeighbor
    ret nz
    ; Neighbor dialogue gate: refuse choice until the dark mark is discovered.
    ld a, [ClueFound]
    and a
    ret z
    ld a, [Choice]
    and a
    ret nz
    ld a, [SelectedPath]
    and a
    jr z, .tellEast
    ld a, ChoiceWest
    ld [Choice], a
    ret
.tellEast
    ld a, ChoiceEast
    ld [Choice], a
    ret
.inspectRailing
    ; Idempotent clue discovery: never duplicate ClueCount beyond 1.
    ld a, [ClueFound]
    and a
    ret nz
    inc a
    ld [ClueFound], a
    ld [ClueCount], a
    ret

ReadRow:
    ldh [JOYP], a
    REPT 4
        ldh a, [JOYP]
    ENDR
    cpl
    and $0f
    ret

; All VRAM updates run strictly inside VBlank.
; On a camera turn, BlitView + DrawCompass swap the entire 12x8 baked view
; atomically in one VBlank, and the 36-tile Window caption updates on the next
; VBlank (16.7 ms later) so worst-case VBlank work stays well inside LY <= 150.
Draw:
    ld a, [DirtyView]
    and a
    jr z, DrawHudAndCard
    xor a
    ld [DirtyView], a
    call BlitView
    jp DrawCompass
DrawHudAndCard:
    call DrawCompass
    call Message
    ld hl, Page
    cp [hl]
    ret z
    ld [hl], a
    ; Two 18-tile rows on the Window using stack-pop word copy (di is active).
    ld [SavedSP], sp
    ld h, d
    ld l, e
    ld sp, hl
    ld hl, $9c21
    REPT 9
        pop de
        ld a, e
        ld [hli], a
        ld a, d
        ld [hli], a
    ENDR
    ld hl, $9c41
    REPT 9
        pop de
        ld a, e
        ld [hli], a
        ld a, d
        ld [hli], a
    ENDR
    ld hl, SavedSP
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld sp, hl
    ret

; Blit 12x8 = 96 tiles from Views[View * 96] into BG ViewportOrigin ($9844).
; Interrupts are permanently disabled (di), so reading ROM0 via pop de is safe
; and copies all 96 bytes in ~1,924 T-cycles (~4.2 scanlines).
BlitView:
    ld [SavedSP], sp
    ld a, [View]
    ; Multiply View (0..3) by 96: e = View * 32, then hl = Views + 3 * de.
    swap a
    add a
    ld e, a
    ld d, 0
    ld hl, Views
    add hl, de
    add hl, de
    add hl, de
    ld sp, hl
    ld hl, ViewportOrigin
    REPT 8
        REPT 6
            pop de
            ld a, e
            ld [hli], a
            ld a, d
            ld [hli], a
        ENDR
        ld a, l
        add 20
        ld l, a
        jr nc, .nextRow\@
        inc h
.nextRow\@
    ENDR
    ld hl, SavedSP
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld sp, hl
    ret

; Draw 4-dot camera orientation strip + clue/choice indicator on row 12.
DrawCompass:
    ld hl, CompassOrigin
    ld a, [Mode]
    and a
    jr z, .outside
    ld b, 0
    ld a, [View]
    ld c, a
.dotLoop
    ld a, b
    cp c
    ld a, DotActive
    jr z, .writeDot
    ld a, DotIdle
.writeDot
    ld [hli], a
    inc b
    ld a, b
    cp 4
    jr c, .dotLoop
    ld a, FrameFill
    ld [hli], a
    ld a, [ClueFound]
    and a
    ld a, DotIdle
    jr z, .writeClue
    ld a, DotActive
.writeClue
    ld [hl], a
    ret
.outside
    ld a, FrameFill
    REPT 6
        ld [hli], a
    ENDR
    ret

; Return card id in A and pointer to 36-byte Window text in DE.
Message:
    ld a, [Mode]
    and a
    jr nz, .inside
    ld a, [Choice]
    cp ChoiceEast
    ld de, CardLeftEast
    ld a, 12
    ret z
    ld a, [Choice]
    cp ChoiceWest
    ld de, CardLeftWest
    ld a, 13
    ret z
    ld a, [ClueFound]
    and a
    ld de, CardLeftClue
    ld a, 11
    ret nz
    ld a, [LeaveCount]
    and a
    ld de, CardLeftEarly
    ld a, 10
    ret nz
    ld de, CardTitle
    xor a
    ret
.inside
    ld a, [View]
    cp ViewRailing
    jr z, .msgRailing
    cp ViewNeighbor
    jr z, .msgNeighbor
    cp ViewSluice
    jr z, .msgSluice
    ; ViewApproach
    ld a, [Choice]
    cp ChoiceEast
    ld de, CardDoneEast
    ld a, 8
    ret z
    ld a, [Choice]
    cp ChoiceWest
    ld de, CardDoneWest
    ld a, 9
    ret z
    ld a, [ClueFound]
    and a
    ld de, CardApproachClue
    ld a, 2
    ret nz
    ld de, CardApproach
    ld a, 1
    ret
.msgRailing
    ld a, [Choice]
    and a
    ld de, CardRailingDone
    ld a, 14
    ret nz
    ld a, [ClueFound]
    and a
    ld de, CardRailingFound
    ld a, 4
    ret nz
    ld de, CardRailing
    ld a, 3
    ret
.msgNeighbor
    ld a, [Choice]
    cp ChoiceEast
    ld de, CardNeighborEast
    ld a, 18
    ret z
    ld a, [Choice]
    cp ChoiceWest
    ld de, CardNeighborWest
    ld a, 19
    ret z
    ld a, [ClueFound]
    and a
    ld de, CardNeighborWait
    ld a, 5
    ret z
    ld a, [SelectedPath]
    and a
    ld de, CardPickEast
    ld a, 6
    ret z
    ld de, CardPickWest
    ld a, 7
    ret
.msgSluice
    ld a, [Choice]
    and a
    ld de, CardSluiceDone
    ld a, 17
    ret nz
    ld a, [ClueFound]
    and a
    ld de, CardSluiceClue
    ld a, 16
    ret nz
    ld de, CardSluice
    ld a, 15
    ret

IF DEF(LOCK_PROBE)
; Diagnostic build only. Verify post-draw LY remains inside VBlank (144..=152)
; and write 6 diagnostic glyphs into unused top border row 0 ($9800..$9805):
; [0] LY - 144, [1] Mode, [2] View, [3] ClueFound, [4] Choice, [5] ClueCount.
LockProbe:
    ldh a, [LY]
    sub 144
    cp 9
    jr c, .inTime
    xor a
    ldh [LCDC], a
    jr @
.inTime
    add FontBase
    ld hl, $9800
    ld [hli], a
    ld a, [Mode]
    add FontBase
    ld [hli], a
    ld a, [View]
    add FontBase
    ld [hli], a
    ld a, [ClueFound]
    add FontBase
    ld [hli], a
    ld a, [Choice]
    add FontBase
    ld [hli], a
    ld a, [ClueCount]
    add FontBase
    ld [hl], a
    ret
ENDC

; Compact tile-index charmap: space=0, A..Z=FontBase..FontBase+25 (zero gap bytes).
CHARMAP " ", 0
CHARMAP "A", 32
CHARMAP "B", 33
CHARMAP "C", 34
CHARMAP "D", 35
CHARMAP "E", 36
CHARMAP "F", 37
CHARMAP "G", 38
CHARMAP "H", 39
CHARMAP "I", 40
CHARMAP "J", 41
CHARMAP "K", 42
CHARMAP "L", 43
CHARMAP "M", 44
CHARMAP "N", 45
CHARMAP "O", 46
CHARMAP "P", 47
CHARMAP "Q", 48
CHARMAP "R", 49
CHARMAP "S", 50
CHARMAP "T", 51
CHARMAP "U", 52
CHARMAP "V", 53
CHARMAP "W", 54
CHARMAP "X", 55
CHARMAP "Y", 56
CHARMAP "Z", 57

MACRO card
    ASSERT STRLEN(\1) <= 18 && STRLEN(\2) <= 18
    db \1
    ds 18 - STRLEN(\1), 0
    db \2
    ds 18 - STRLEN(\2), 0
ENDM

CardTitle:        card "LOW WATER LOCK",     "A  ENTER LOCK"
CardApproach:     card "DRAINED LOCK WALL",  "TURN  FIND CLUE"
CardApproachClue: card "MARK AT RAILING",    "TURN TO NEIGHBOR"
CardRailing:      card "DARK MARK BEHIND",   "A  NOTE RAILING"
CardRailingFound: card "MARK NOTED  EAST",   "TURN TO NEIGHBOR"
CardNeighborWait: card "NEIGHBOR WAITS",     "FIND MARK FIRST"
CardPickEast:     card "TELL  EAST PATH",    "A CONFIRM  UP WEST"
CardPickWest:     card "TELL  WEST PATH",    "A CONFIRM  UP EAST"
CardDoneEast:     card "TOLD NEIGHBOR EAST", "B LEAVE  START NEW"
CardDoneWest:     card "TOLD NEIGHBOR WEST", "B LEAVE  START NEW"
CardNeighborEast: card "NEIGHBOR GOES EAST", "B LEAVE  START NEW"
CardNeighborWest: card "NEIGHBOR GOES WEST", "B LEAVE  START NEW"
CardLeftEarly:    card "LEFT LOCK EARLY",    "A  REOPEN LOCK"
CardLeftClue:     card "CLUE KEPT  REOPEN",  "A  RETURN TO LOCK"
CardLeftEast:     card "EAST TOLD  REOPEN",  "A  RETURN TO LOCK"
CardLeftWest:     card "WEST TOLD  REOPEN",  "A  RETURN TO LOCK"
CardRailingDone:  card "MARK STILL THERE",   "B LEAVE  START NEW"
CardSluice:       card "DRY SLUICE BASIN",   "TURN  CHECK RAILS"
CardSluiceClue:   card "EAST LEDGE IS DRY",  "TURN TO NEIGHBOR"
CardSluiceDone:   card "LOCK PATH CHOSEN",   "B LEAVE  START NEW"

; ============================================================================
; Shared 8x8 2bpp DMG tile dictionary (32 scene tiles + 26 font glyphs = 58 tiles).
; Default build uses four-shade ordered dithering; -D SILHOUETTE removes mid-tone
; dithering in favor of high-contrast monochrome silhouettes on the exact same maps.
; ============================================================================
Tiles::
DEF Blank EQU (@ - Tiles) / 16
    dw `00000000, `00000000, `00000000, `00000000
    dw `00000000, `00000000, `00000000, `00000000
DEF Border EQU (@ - Tiles) / 16
    dw `11111111, `33333333, `00000000, `00000000
    dw `22222222, `00000000, `00000000, `00000000
DEF FrameFill EQU (@ - Tiles) / 16
    dw `33333333, `33333333, `33333333, `33333333
    dw `33333333, `33333333, `33333333, `33333333
DEF FrameTop EQU (@ - Tiles) / 16
    dw `33333333, `33333333, `33333333, `33333333
    dw `22222222, `22222222, `11111111, `33333333
DEF FrameBot EQU (@ - Tiles) / 16
    dw `33333333, `11111111, `22222222, `22222222
    dw `33333333, `33333333, `33333333, `33333333
DEF DotIdle EQU (@ - Tiles) / 16
    dw `33333333, `33333333, `33222233, `33211233
    dw `33211233, `33222233, `33333333, `33333333
DEF DotActive EQU (@ - Tiles) / 16
    dw `33333333, `33111133, `31000013, `31000013
    dw `31000013, `31000013, `33111133, `33333333

IF DEF(SILHOUETTE)
; High-contrast silhouette tile set (same tile indices, zero ordered mid-dither).
DEF Sky EQU (@ - Tiles) / 16
    dw `00000000, `00000000, `00000000, `00000000
    dw `00000000, `00000000, `00000000, `00000000
DEF SkyMist EQU (@ - Tiles) / 16
    dw `00000000, `00000000, `00000000, `00000000
    dw `11111111, `11111111, `11111111, `11111111
DEF WallLight EQU (@ - Tiles) / 16
    dw `00000000, `00000000, `00000000, `11111111
    dw `00001000, `00001000, `00001000, `11111111
DEF WallMid EQU (@ - Tiles) / 16
    dw `11111111, `10001000, `10001000, `11111111
    dw `00100010, `00100010, `00100010, `11111111
DEF WallDark EQU (@ - Tiles) / 16
    dw `33333333, `32223222, `32223222, `33333333
    dw `22322232, `22322232, `22322232, `33333333
DEF WallArchL EQU (@ - Tiles) / 16
    dw `33333333, `33333300, `33333000, `33330000
    dw `33300000, `33000000, `33000000, `30000000
DEF WallArchR EQU (@ - Tiles) / 16
    dw `33333333, `00333333, `00033333, `00003333
    dw `00000333, `00000033, `00000033, `00000003
DEF BasinDry EQU (@ - Tiles) / 16
    dw `11111111, `00000000, `00000000, `00000000
    dw `11111111, `00000000, `00000000, `00000000
DEF WaterLow EQU (@ - Tiles) / 16
    dw `33333333, `30000333, `33333333, `33300003
    dw `33333333, `30003333, `33333333, `33330003
DEF GateSlats EQU (@ - Tiles) / 16
    dw `33033033, `33033033, `33033033, `33333333
    dw `33033033, `33033033, `33033033, `33333333
DEF RailTop EQU (@ - Tiles) / 16
    dw `00000000, `33333333, `33333333, `00000000
    dw `03000030, `03000030, `03000030, `03000030
DEF RailBar EQU (@ - Tiles) / 16
    dw `03000030, `03000030, `03000030, `03000030
    dw `03000030, `03000030, `03000030, `03000030
DEF RailPost EQU (@ - Tiles) / 16
    dw `00333300, `00333300, `00333300, `00333300
    dw `00333300, `00333300, `00333300, `00333300
DEF RailMarkL EQU (@ - Tiles) / 16
    dw `03000030, `03000033, `03000333, `03003333
    dw `03003333, `03000333, `03000033, `03000030
DEF RailMarkC EQU (@ - Tiles) / 16
    dw `03033330, `03333333, `33333333, `33333333
    dw `33333333, `33333333, `03333333, `03033330
DEF RailMarkR EQU (@ - Tiles) / 16
    dw `03000030, `33300030, `33333030, `33333330
    dw `33333330, `33330030, `33000030, `03000030
DEF MarkDrip EQU (@ - Tiles) / 16
    dw `03033030, `03033030, `03033030, `03003030
    dw `03003030, `03003030, `03000030, `03000030
DEF Catwalk EQU (@ - Tiles) / 16
    dw `33333333, `30303030, `33333333, `00000000
    dw `33333333, `03030303, `33333333, `00000000
DEF NeighborHead EQU (@ - Tiles) / 16
    dw `00333300, `03333330, `03000030, `03030330
    dw `03000030, `00333300, `00033000, `03333330
DEF NeighborBody EQU (@ - Tiles) / 16
    dw `03333330, `33300333, `33300333, `33333333
    dw `03333330, `03300330, `03300330, `03300330
DEF SignPost EQU (@ - Tiles) / 16
    dw `00033000, `33333330, `30000033, `33333330
    dw `00033000, `00033000, `00033000, `00333300
DEF RoofEave EQU (@ - Tiles) / 16
    dw `33333333, `33333333, `33003300, `33333333
    dw `00330033, `33333333, `33333333, `00000000
DEF SluiceDark EQU (@ - Tiles) / 16
    dw `33333333, `33333333, `33333333, `33333333
    dw `33333333, `33333333, `33333333, `33333333
DEF StepStone EQU (@ - Tiles) / 16
    dw `00000000, `00000000, `33333333, `00000000
    dw `00000000, `00000000, `33333333, `00000000
DEF MudBank EQU (@ - Tiles) / 16
    dw `33303330, `30333033, `33303330, `30333033
    dw `33303330, `30333033, `33303330, `30333033
ELSE
; Default four-shade ordered-dither tile set (uses all 4 DMG shades 0..3).
DEF Sky EQU (@ - Tiles) / 16
    dw `00010001, `00000000, `01000100, `00000000
    dw `00010001, `00000000, `01000100, `00000000
DEF SkyMist EQU (@ - Tiles) / 16
    dw `01010101, `10101010, `01010101, `10101010
    dw `11121112, `12111211, `11121112, `12111211
DEF WallLight EQU (@ - Tiles) / 16
    dw `10101010, `01010101, `10101010, `22222222
    dw `01012101, `10102010, `01012101, `22222222
DEF WallMid EQU (@ - Tiles) / 16
    dw `21212121, `12121212, `21212121, `22222222
    dw `12122212, `21212121, `12122212, `22222222
DEF WallDark EQU (@ - Tiles) / 16
    dw `32323232, `23232323, `32323232, `33333333
    dw `23233323, `32323232, `23233323, `33333333
DEF WallArchL EQU (@ - Tiles) / 16
    dw `32323232, `32323221, `32323210, `32322101
    dw `32321010, `32210101, `32101010, `32100101
DEF WallArchR EQU (@ - Tiles) / 16
    dw `23232323, `12232323, `01232323, `10122323
    dw `01012323, `10101223, `01010123, `10100123
DEF BasinDry EQU (@ - Tiles) / 16
    dw `22222222, `10101010, `01010101, `11111111
    dw `22222222, `11101110, `10111011, `11111111
DEF WaterLow EQU (@ - Tiles) / 16
    dw `22222222, `21001222, `22122212, `22210012
    dw `23222322, `21012222, `22232223, `22221012
DEF GateSlats EQU (@ - Tiles) / 16
    dw `32132132, `32132132, `32132132, `33333333
    dw `32132132, `32132132, `32132132, `33333333
DEF RailTop EQU (@ - Tiles) / 16
    dw `10101010, `33333333, `22222222, `10101010
    dw `13210132, `03201032, `13210132, `03201032
DEF RailBar EQU (@ - Tiles) / 16
    dw `13210132, `03201032, `13210132, `03201032
    dw `13210132, `03201032, `13210132, `03201032
DEF RailPost EQU (@ - Tiles) / 16
    dw `10332201, `01332210, `10332201, `01332210
    dw `10332201, `01332210, `10332201, `01332210
DEF RailMarkL EQU (@ - Tiles) / 16
    dw `13210132, `03201233, `13212333, `03223333
    dw `13223333, `03212333, `13201233, `03210132
DEF RailMarkC EQU (@ - Tiles) / 16
    dw `13223332, `03333333, `33323333, `33333233
    dw `33233333, `33332333, `13333332, `03223332
DEF RailMarkR EQU (@ - Tiles) / 16
    dw `13210132, `33201032, `33321032, `33332232
    dw `33332232, `33321032, `33201032, `13210132
DEF MarkDrip EQU (@ - Tiles) / 16
    dw `13233232, `03232332, `13223232, `03213232
    dw `13212332, `03202232, `13210132, `03201032
DEF Catwalk EQU (@ - Tiles) / 16
    dw `33333333, `21312131, `33333333, `22222222
    dw `33333333, `12131213, `33333333, `22222222
DEF NeighborHead EQU (@ - Tiles) / 16
    dw `10333301, `03322330, `13011031, `03030330
    dw `13011031, `01322310, `10133101, `03322330
DEF NeighborBody EQU (@ - Tiles) / 16
    dw `13322331, `33200233, `32200223, `33322333
    dw `13322331, `13211231, `03211230, `13200231
DEF SignPost EQU (@ - Tiles) / 16
    dw `10132101, `33333321, `31111132, `33333321
    dw `01032010, `10132101, `01032010, `10333201
DEF RoofEave EQU (@ - Tiles) / 16
    dw `33333333, `22222222, `32123212, `33333333
    dw `12321232, `22222222, `33333333, `11111111
DEF SluiceDark EQU (@ - Tiles) / 16
    dw `33333333, `33233323, `33333333, `32333233
    dw `33333333, `33233323, `33333333, `33333333
DEF StepStone EQU (@ - Tiles) / 16
    dw `10101010, `01010101, `33333333, `21212121
    dw `10101010, `01010101, `33333333, `21212121
DEF MudBank EQU (@ - Tiles) / 16
    dw `32313231, `23132313, `32313231, `23132313
    dw `32313231, `23132313, `32313231, `23132313
ENDC
SceneTilesEnd::
ASSERT (SceneTilesEnd - Tiles) == 32 * 16

ASSERT (@ - Tiles) == FontBase * 16
MACRO letter
    REPT 7
        dw \1 * $0404
        SHIFT
    ENDR
    dw 0
ENDM
    letter 14, 17, 17, 31, 17, 17, 17 ; A
    letter 30, 17, 17, 30, 17, 17, 30 ; B
    letter 15, 16, 16, 16, 16, 16, 15 ; C
    letter 30, 17, 17, 17, 17, 17, 30 ; D
    letter 31, 16, 16, 30, 16, 16, 31 ; E
    letter 31, 16, 16, 30, 16, 16, 16 ; F
    letter 15, 16, 16, 19, 17, 17, 15 ; G
    letter 17, 17, 17, 31, 17, 17, 17 ; H
    letter 14, 4, 4, 4, 4, 4, 14 ; I
    letter 7, 2, 2, 2, 2, 18, 12 ; J
    letter 17, 18, 20, 24, 20, 18, 17 ; K
    letter 16, 16, 16, 16, 16, 16, 31 ; L
    letter 17, 27, 21, 21, 17, 17, 17 ; M
    letter 17, 25, 25, 21, 19, 19, 17 ; N
    letter 14, 17, 17, 17, 17, 17, 14 ; O
    letter 30, 17, 17, 30, 16, 16, 16 ; P
    letter 14, 17, 17, 17, 21, 18, 13 ; Q
    letter 30, 17, 17, 30, 20, 18, 17 ; R
    letter 15, 16, 16, 14, 1, 1, 30 ; S
    letter 31, 4, 4, 4, 4, 4, 4 ; T
    letter 17, 17, 17, 17, 17, 17, 14 ; U
    letter 17, 17, 17, 17, 17, 10, 4 ; V
    letter 17, 17, 17, 21, 21, 21, 10 ; W
    letter 17, 17, 10, 4, 10, 17, 17 ; X
    letter 17, 17, 10, 4, 4, 4, 4 ; Y
    letter 31, 1, 2, 4, 8, 16, 31 ; Z
TilesEnd::
ASSERT (TilesEnd - Tiles) == 58 * 16

; ============================================================================
; Four baked 12x8 DMG camera views (96 bytes each = 384 bytes total).
; ============================================================================
Views::
; View 0: Approach (straight-on lock gate; mark behind railing is occluded).
View0::
    db Sky, Sky, Sky, Sky, SkyMist, SkyMist, SkyMist, SkyMist, Sky, Sky, Sky, Sky
    db WallLight, WallMid, SkyMist, SkyMist, SkyMist, SkyMist, SkyMist, SkyMist, SkyMist, SkyMist, WallMid, WallLight
    db WallMid, WallDark, WallArchL, GateSlats, GateSlats, GateSlats, GateSlats, GateSlats, GateSlats, WallArchR, WallDark, WallMid
    db WallDark, RailPost, RailTop, GateSlats, GateSlats, GateSlats, GateSlats, GateSlats, GateSlats, RailTop, RailPost, WallDark
    db WallDark, RailPost, RailBar, WallDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, WallDark, RailBar, RailPost, WallDark
    db Catwalk, Catwalk, BasinDry, BasinDry, WaterLow, WaterLow, WaterLow, WaterLow, BasinDry, BasinDry, Catwalk, Catwalk
    db BasinDry, BasinDry, BasinDry, WaterLow, WaterLow, WaterLow, WaterLow, WaterLow, WaterLow, BasinDry, BasinDry, BasinDry
    db MudBank, MudBank, BasinDry, BasinDry, WaterLow, WaterLow, WaterLow, WaterLow, BasinDry, BasinDry, StepStone, StepStone
ASSERT (@ - View0) == 96

; View 1: Railing (oblique turn reveals the dark mark behind the iron railing).
View1::
    db Sky, Sky, SkyMist, SkyMist, WallLight, WallLight, WallLight, WallLight, WallMid, WallMid, WallDark, WallDark
    db SkyMist, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, WallMid, WallMid, WallDark, WallDark
    db WallLight, WallMid, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, WallMid, WallDark, WallDark
    db RailTop, RailPost, RailTop, RailTop, RailTop, RailTop, RailTop, RailTop, RailTop, RailTop, RailPost, RailTop
    db RailBar, RailPost, RailBar, RailMarkL, RailMarkC, RailMarkC, RailMarkR, RailBar, RailBar, RailBar, RailPost, RailBar
    db RailBar, RailPost, RailBar, MarkDrip, MarkDrip, RailMarkR, RailBar, RailBar, RailBar, RailBar, RailPost, RailBar
    db Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk
    db WallDark, BasinDry, WaterLow, WaterLow, BasinDry, BasinDry, BasinDry, StepStone, StepStone, WallMid, WallDark, WallDark
ASSERT (@ - View1) == 96

; View 2: Neighbor (gatehouse landing with east/west signpost).
View2::
    db Sky, Sky, Sky, Sky, Sky, RoofEave, RoofEave, RoofEave, RoofEave, RoofEave, RoofEave, RoofEave
    db Sky, Sky, SkyMist, SkyMist, SkyMist, WallLight, WallLight, WallLight, WallMid, WallMid, WallDark, WallDark
    db SkyMist, WallLight, WallLight, SignPost, WallLight, WallLight, WallLight, WallMid, WallMid, WallDark, WallDark, WallDark
    db WallMid, WallLight, SignPost, SignPost, SignPost, WallMid, NeighborHead, WallMid, WallDark, GateSlats, WallDark, WallDark
    db RailTop, RailTop, WallMid, SignPost, WallMid, WallMid, NeighborBody, WallMid, WallDark, GateSlats, WallDark, WallDark
    db RailBar, RailBar, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk, Catwalk
    db MudBank, MudBank, BasinDry, BasinDry, BasinDry, BasinDry, BasinDry, StepStone, StepStone, StepStone, StepStone, StepStone
    db MudBank, MudBank, MudBank, BasinDry, BasinDry, BasinDry, StepStone, StepStone, StepStone, StepStone, StepStone, StepStone
ASSERT (@ - View2) == 96

; View 3: Sluice (drained outflow comparing wet west mud bank and dry east steps).
View3::
    db Sky, Sky, Sky, Sky, Sky, Sky, Sky, Sky, Sky, Sky, Sky, Sky
    db SkyMist, SkyMist, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, WallLight, SkyMist, SkyMist
    db WallMid, WallLight, WallMid, WallArchL, WallDark, WallDark, WallDark, WallDark, WallArchR, WallMid, WallLight, WallMid
    db WallDark, WallMid, WallDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, WallDark, WallMid, WallDark
    db WallDark, RailTop, WallDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, SluiceDark, WallDark, RailTop, WallDark
    db MudBank, RailBar, BasinDry, WaterLow, WaterLow, WaterLow, WaterLow, WaterLow, WaterLow, BasinDry, StepStone, StepStone
    db MudBank, MudBank, BasinDry, BasinDry, WaterLow, WaterLow, WaterLow, WaterLow, BasinDry, BasinDry, StepStone, StepStone
    db MudBank, MudBank, MudBank, BasinDry, BasinDry, WaterLow, WaterLow, BasinDry, BasinDry, StepStone, StepStone, StepStone
ASSERT (@ - View3) == 96
ViewsEnd::
ASSERT (ViewsEnd - Views) == 4 * 96
