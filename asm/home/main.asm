; A Song for the Walk Home, the finished cartridge. SM83, stock Game Boy,
; MBC5 with battery RAM. See docs/design.md for the plan and the budgets.
INCLUDE "assets.inc"
INCLUDE "asm/home/hw.inc"
INCLUDE "asm/home/ram.inc"

SECTION "Entry", ROM0[$0100]
    nop
    jp Boot
    ; Blank here. The cartridge build fills the boot bytes from the installed
    ; assembler tools, on the owner's machine only.
    ds $150 - @, 0

SECTION "Boot", ROM0
Boot:
    di
    ld sp, $e000
    xor a
    ldh [rIF], a
    ldh [rIE], a
.blank
    ldh a, [rLY]
    cp 145
    jr nz, .blank
    xor a
    ldh [rLCDC], a
    ldh [rNR52], a
    ; All of work RAM below the stack.
    ld hl, $c000
    ld bc, $1f00
.ram
    xor a
    ld [hli], a
    dec bc
    ld a, b
    or c
    jr nz, .ram
    ld hl, $ff80
    ld c, $7e
.fast
    xor a
    ld [hli], a
    dec c
    jr nz, .fast
    ld [RomBankHigh], a
    ld [RamBank], a
    ld [RamGate], a
    inc a
    call SetBank
    ld hl, DmaRoutine
    ld c, LOW(hDma)
    ld b, 10
.dma
    ld a, [hli]
    ldh [c], a
    inc c
    dec b
    jr nz, .dma
    ld hl, $8000
    ld bc, $2000
.video
    xor a
    ld [hli], a
    dec bc
    ld a, b
    or c
    jr nz, .video
    ld a, BANK(SpriteTiles)
    call SetBank
    ld de, SpriteTiles
    ld hl, $8000
    ld bc, SpriteTilesEnd - SpriteTiles
    call CopyVideo
    ld a, BANK(FontData)
    call SetBank
    ld de, FontData
    ld hl, FontTiles
    ld bc, FontDataEnd - FontData
    call CopyVideo
    ld a, TableA
    ldh [hTab], a
    ld a, TableB
    ldh [hBack], a
    ld a, 144
    ld [wPaperY], a
    ldh [hPaperY], a
    ld [wPaperGoal], a
    ldh [rWY], a
    ld a, 7
    ldh [rWX], a
    ld a, 3
    ld [wFade], a
    ld a, $ff
    ldh [rBGP], a
    ld a, $5b
    ld [wRandom], a
    ld a, $e4
    ld [wFlatShade], a
    ld a, $ff
    ld hl, wShadeA
    ld de, wShadeB
    ld c, 145
.dark
    ld [hli], a
    ld [de], a
    inc de
    dec c
    jr nz, .dark
    call SoundInit
    call SaveLoad
    ld a, $08            ; horizontal blank only
    ldh [rSTAT], a
    ld a, $e7            ; screen, paper map $9C00, tall objects, all layers
    ldh [rLCDC], a
    xor a
    ldh [rIF], a
    ld a, 3
    ldh [rIE], a
    ei
    jp Game

DmaRoutine:
    ld a, HIGH(wObjects)
    ldh [rDMA], a
    ld a, 40
.hold
    dec a
    jr nz, .hold
    ret

; ---- small helpers --------------------------------------------------------

Random:
    ld a, [wRandom]
    ld b, a
    add a
    add a
    add b
    add 77
    ld b, a
    ldh a, [hFrame]
    swap a
    xor b
    ld [wRandom], a
    ret

; HL = HL / 2
Halve:
    srl h
    rr l
    ret

; ---- world ----------------------------------------------------------------

; A = place. Loads art, level and light, with the screen already black.
LoadPlace:
    ld [wScene], a
    call NightSet
    ldh a, [hBank]
    push af
    ld a, BANK(PlaceTable)
    call SetBank
    ; The places lie there once more under snow, after the title.
    ld a, [wNight]
    cp NIGHT_SNOW
    ld a, [wScene]
    jr nz, .bare
    cp P_TITLE
    jr nc, .bare
    add P_TITLE + 1
.bare
    ld l, a
    ld h, 0
    ; 24 bytes each
    add hl, hl
    add hl, hl
    add hl, hl
    ld d, h
    ld e, l
    add hl, hl
    add hl, de
    ld de, PlaceTable
    add hl, de
    ld de, wTemp
    ld b, 24
.record
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .record
    call ClearWorld
    ld a, [wTemp]
    ld [wPlaceBank], a
    call SetBank
    ; tiles
    ld hl, wTemp + 1
    ld a, [hli]
    ld e, a
    ld a, [hli]
    ld d, a
    ld hl, $9000
    ld bc, 128 * 16
    call CopyVideo
    ld hl, $8e00
    ld bc, 32 * 16
    call CopyVideo
    ; scenery rows
    ld a, [wTemp + 3]
    ld e, a
    ld a, [wTemp + 4]
    ld d, a
    ld hl, MapBack
    ld bc, 32 * 18
    call CopyVideo
    ld hl, MapBack + 32 * 18
    ld bc, 32 * 14
    xor a
    call FillVideo
    ; level
    ld hl, wTemp + 5
    ld a, [hli]
    ld [wColumnSource], a
    ld a, [hli]
    ld [wColumnSource + 1], a
    ld a, [hli]
    ld [wGroundSource], a
    ld a, [hli]
    ld [wGroundSource + 1], a
    ld a, [hli]
    ld [wHourBase], a
    ld [wHourSource], a
    ld a, [hli]
    ld [wHourBase + 1], a
    ld [wHourSource + 1], a
    ld a, [hli]
    ld [wHourCount], a
    ld a, [hli]
    ld [wColumns], a
    ld l, a
    ld h, 0
    add hl, hl
    add hl, hl
    add hl, hl
    ld a, l
    ld [wPlaceWidth], a
    ld a, h
    ld [wPlaceWidth + 1], a
    ld hl, wTemp + 13
    ld a, [hli]
    ld [wMainTop], a
    ld a, [hli]
    ld [wMainRows], a
    ld a, [hli]
    ld [wWater], a
    ld a, [hli]
    ld [wSailSource], a
    ld a, [hli]
    ld [wSailSource + 1], a
    ld a, [wTemp + 20]
    ld [wStrip], a
    ld a, [wTemp + 21]
    ld [wStrip + 1], a
    ; scroll slots follow the table: 18 bytes at the start of the blob
    ld a, [wTemp + 18]
    ld e, a
    ld a, [wTemp + 19]
    ld d, a
    ld hl, wRowRate
    ld b, 18
.slots
    ld a, [de]
    inc de
    ld [hli], a
    dec b
    jr nz, .slots
    ld a, [wSailSource + 1]
    and a
    jr z, .noSails
    ld a, 1
    ld [wSailOn], a
    ; Draw the first sail page at once so the mill is never blank.
    ld a, [wSailSource]
    ld e, a
    ld a, [wSailSource + 1]
    ld d, a
    ld hl, $9000 + SAIL_TILE * 16
    ld bc, 36 * 16
    call CopyVideo
.noSails
    ; A mill that was hushed stays at rest for the night.
    ld a, [wScene]
    cp P_HILL
    jr nz, .weather
    ld a, FL_STILL
    call FlagTest
    jr z, .weather
    ld a, 1
    ld [wSailStill], a
.weather
    call WeatherSet
    ; characters
    ld a, [wScene]
    cp 6
    jr nc, .noLocal
    add a
    ld e, a
    ld d, 0
    ld a, BANK(LocalTable)
    call SetBank
    ld hl, LocalTable
    add hl, de
    ld a, [hli]
    ld e, a
    ld d, [hl]
    ld hl, LocalSprites
    ld bc, (128 - SPR_LOCAL) * 16
    call CopyVideo
.noLocal
    pop af
    call SetBank
    ld a, 2
    ld [wDirtyRow], a
    ld [wDirtyShade], a
    ret

ClearWorld:
    ld hl, wWorld
    ld b, wFade - wWorld
    xor a
.byte
    ld [hli], a
    dec b
    jr nz, .byte
    ld [wFlat], a
    ld [wFlatRow], a
    ld [wRates], a
    ld [wRipple], a
    ld [wTrainOn], a
    ld [wHideWalker], a
    ld [wPrompt], a
    ld [wDusk], a
    ld [wSailOn], a
    ld [wSailStep], a
    ld [wSailPage], a
    ld [wCopyTiles], a
    ld hl, wFx
    ld b, FX_COUNT * FX_SIZE
.effects
    ld [hli], a
    dec b
    jr nz, .effects
    ret

; Put the walker at HL and fill the level around the camera.
PlaceWalker:
    ld a, l
    ld [wX], a
    ld a, h
    ld [wX + 1], a
    call CameraGoal
    ld a, [wCamGoal]
    ld [wCam], a
    ld l, a
    ld a, [wCamGoal + 1]
    ld [wCam + 1], a
    ld h, a
    call Halve
    call Halve
    call Halve
    ld a, l
    ld [wColumnL], a
    dec a
    ld [wColumnR], a
.column
    call QueueColumnR
    call FlushNow
    ld a, [wColumnL]
    add 22
    ld b, a
    ld a, [wColumnR]
    cp b
    jr nz, .column
    call GroundLine
    ld [wY], a
    ret

; Write queued columns while the screen is black, outside VBlank.
FlushNow:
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
    ret

; A = standing line under the walker.
GroundLine:
    ld a, [wX]
    ld l, a
    ld a, [wX + 1]
    ld h, a
    call Halve
    call Halve
    ld a, [wGroundSource]
    ld e, a
    ld a, [wGroundSource + 1]
    ld d, a
    add hl, de
    ldh a, [hBank]
    push af
    ld a, [wPlaceBank]
    call SetBank
    ld b, [hl]
    pop af
    call SetBank
    ld a, b
    ret

; The camera leads a little in the direction of travel.
CameraGoal:
    ld hl, wX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld de, -68
    ld a, [wFace]
    and a
    jr z, .east
    ld de, -92
.east
    add hl, de
    bit 7, h
    jr z, .left
    ld hl, 0
.left
    ld a, [wPlaceWidth]
    sub 160
    ld e, a
    ld a, [wPlaceWidth + 1]
    sbc 0
    ld d, a
    ; HL = min(HL, DE)
    ld a, l
    sub e
    ld a, h
    sbc d
    jr c, .store
    ld h, d
    ld l, e
.store
    ld a, l
    ld [wCamGoal], a
    ld a, h
    ld [wCamGoal + 1], a
    ret

DEF CAM_REST EQU 10
CameraTick:
    call CameraGoal
    ld hl, wCam
    ld a, [hli]
    ld d, [hl]
    ld e, a
    ld hl, wCamGoal
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ; HL = goal - cam
    ld a, l
    sub e
    ld l, a
    ld a, h
    sbc d
    ld h, a
    or l
    jr z, .still
    ; Never straight from one way to the other. A turn at the end of a stroll
    ; used to push the picture one pixel out and back in a single frame.
    ld a, h
    and $80
    ld c, a
    ld a, [wCamWay]
    cp c
    jr z, .sure
    ld a, [wCamRest]
    cp CAM_REST
    jr c, .still
    ld a, c
    ld [wCamWay], a
.sure
    xor a
    ld [wCamRest], a
    bit 7, h
    jr nz, .back
    ; step = min(distance, 1 or 2)
    ld b, 1
    ld a, h
    and a
    jr nz, .fast
    ld a, l
    cp 14
    jr c, .go
.fast
    inc b
.go
    ld a, e
    add b
    ld e, a
    jr nc, .store
    inc d
    jr .store
.back
    ld b, 1
    ld a, h
    inc a
    jr nz, .fastBack
    ld a, l
    cp -14
    jr nc, .goBack
.fastBack
    inc b
.goBack
    ld a, e
    sub b
    ld e, a
    jr nc, .store
    dec d
.store
    ld hl, wCam
    ld a, e
    ld [hli], a
    ld [hl], d
    ret
.still
    ld hl, wCamRest
    ld a, [hl]
    cp CAM_REST
    ret z
    inc [hl]
    ret

; Derive every layer's scroll from the camera.
RatesTick:
    ld hl, wCam
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld [wRates + RATE_MAIN], a
    ld b, a
    call Halve
    ld a, l
    ld [wRates + RATE_HALF], a
    add b
    ld [wRates + RATE_FRONT], a
    call Halve
    ld a, l
    ld [wRates + RATE_QUARTER], a
    call Halve
    ld a, l
    ld [wRates + RATE_EIGHTH], a
    ; water time
    ld hl, wRippleTime
    ld a, [wRipple]
    add a
    add a
    add a
    add a
    add 70
    add [hl]
    ld [hl], a
    ret nc
    ld hl, wRipplePhase
    inc [hl]
    ret

; One new column a frame is enough at any walking speed.
StreamTick:
    ld a, [wFlat]
    and a
    ret nz
    ld hl, wCam
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call Halve
    call Halve
    call Halve
    ld a, l
    ld b, a
    add 21
    ld c, a
    ld a, [wColumnR]
    cp c
    jr c, QueueColumnR
    ld a, [wColumnL]
    and a
    ret z
    cp b
    ret c
    dec a
    ld [wColumnL], a
    ld b, a
    ld a, [wColumnR]
    dec a
    ld [wColumnR], a
    ld a, b
    jr QueueColumn
QueueColumnR:
    ld a, [wColumnR]
    inc a
    ld [wColumnR], a
    ld b, a
    sub 30
    jr c, .keep
    ld hl, wColumnL
    cp [hl]
    jr c, .keep
    ld [hl], a
.keep
    ld a, b
; A = level column. Right of the level is left alone.
QueueColumn:
    ld hl, wColumns
    cp [hl]
    ret nc
    ld c, a
    ; source = base + column * rows
    ld e, a
    ld d, 0
    ld hl, wColumnSource
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wMainRows]
    ld b, a
.multiply
    add hl, de
    dec b
    jr nz, .multiply
    push hl
    ; target = map + top * 32 + (column & 31)
    ld a, [wMainTop]
    ld l, a
    ld h, 0
    REPT 5
        add hl, hl
    ENDR
    ld a, c
    and 31
    add l
    ld l, a
    ld a, h
    add HIGH(MapBack)
    ld h, a
    ld a, [wMainRows]
    or $80
    call QueueEntry
    pop hl
    ldh a, [hBank]
    push af
    ld a, [wPlaceBank]
    call SetBank
    ld a, [wMainRows]
    ld b, a
.copy
    ld a, [hli]
    ld [de], a
    inc e
    dec b
    jr nz, .copy
    pop af
    call SetBank
    jp QueueEnd

; Hour of the evening follows the walk across a place.
HourTick:
    ld a, [wFlat]
    and a
    ret nz
    ld a, [wX + 1]
    ld b, a
    ld a, [wHourCount]
    ld c, a
    xor a
.times
    add b
    dec c
    jr nz, .times
    srl a
    srl a
    ld hl, wHour
    cp [hl]
    ret z
    ld b, a
    ld a, [wHourCount]
    dec a
    cp b
    ret c
    ld [hl], b
    ; Count from the first hour. A return to the middle of a place may be more
    ; than one hour from where the table last pointed.
    ld hl, wHourBase
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld de, 144
    inc b
    jr .next
.hour
    add hl, de
.next
    dec b
    jr nz, .hour
    ld a, l
    ld [wHourSource], a
    ld a, h
    ld [wHourSource + 1], a
    jp MarkShades

; A = 1 for a world one shade darker. Objects and paper keep their own light.
Dusk:
    ld [wDusk], a
    jp MarkShades

; ---- everything that moves without the player ------------------------------

WorldFrame:
    call WorldTick
    jp Frame

WorldTick:
    ld a, [wFlat]
    and a
    jr nz, .flat
    call CameraTick
    call HourTick
    call GroundEase
.flat
    call PaperTick
    call RippleTick
    call RatesTick
    call StreamTick
    call TrainTick
    call SailTick
    call EffectsTick
    call CompanionMove
    call DrawObjects
    call BuildLines
    ld a, [wPaperY]
    ldh [hPaperY], a
    ret

; Rough water settles one step about every second.
RippleTick:
    ldh a, [hFrame]
    and 63
    ret nz
    ld hl, wRipple
    ld a, [hl]
    and a
    ret z
    dec [hl]
    ret

GroundEase:
    call GroundLine
    ld hl, wY
    cp [hl]
    ret z
    jr c, .up
    inc [hl]
    ret
.up
    dec [hl]
    ret

; The mill turns through two tile pages: one shown, one being drawn.
SailTick:
    ld a, [wSailOn]
    and a
    ret z
    ld a, [wCopyTiles]
    and a
    ret nz
    ld hl, wSailClock
    inc [hl]
    ld a, [hl]
    cp 5
    ret c
    ld a, [wSailStep]
    and a
    jr nz, .show
    ld a, [wSailStill]
    and a
    ret nz
    ; Ask for the next frame on the hidden page.
    ld a, [wSailFrame]
    inc a
    and 3
    ld [wSailFrame], a
    ld hl, 0
    ld de, 36 * 16
    and a
    jr z, .source
.multiply
    add hl, de
    dec a
    jr nz, .multiply
.source
    ld a, [wSailSource]
    ld e, a
    ld a, [wSailSource + 1]
    ld d, a
    add hl, de
    ld a, l
    ld [wCopySource], a
    ld a, h
    ld [wCopySource + 1], a
    ld a, [wPlaceBank]
    ld [wCopyBank], a
    ld hl, $9000 + (SAIL_TILE + 36) * 16
    ld a, [wSailPage]
    and a
    jr z, .target
    ld hl, $9000 + SAIL_TILE * 16
.target
    ld a, l
    ld [wCopyTarget], a
    ld a, h
    ld [wCopyTarget + 1], a
    ld a, 36
    ld [wCopyTiles], a
    ld a, 1
    ld [wSailStep], a
    xor a
    ld [wSailClock], a
    ret
.show
    ldh a, [hQueue]
    and a
    ret nz               ; a level column goes first
    xor a
    ld [wSailStep], a
    ld [wSailClock], a
    ld a, [wSailPage]
    xor 1
    ld [wSailPage], a
    ld c, SAIL_TILE
    jr z, .rows
    ld c, SAIL_TILE + 36
.rows
    ld hl, MapBack + SAIL_ROW * 32 + SAIL_COLUMN
    ld b, 6
.row
    push bc
    ld a, 6
    call QueueEntry
    REPT 6
        ld a, c
        ld [de], a
        inc e
        inc c
    ENDR
    call QueueEnd
    ld a, c
    pop bc
    ld c, a
    ld de, 32
    add hl, de
    dec b
    jr nz, .row
    ret

; ---- the night train --------------------------------------------------------

; Lay an empty track in the hidden rows, then let it roll.
TrainStart:
    ld a, [wTrainOn]
    and a
    ret nz               ; one train at a time
    ld [wTrain], a
    ld [wTrain + 1], a
    ld [wTrainColumn], a
.fill
    call TrainColumn
    call WorldFrame
    ld a, [wTrainColumn]
    cp 22
    jr c, .fill
    ld a, RATE_TRAIN
    ld hl, wRowRate + 6
    ld [hli], a
    ld [hli], a
    ld [hl], a
    ld a, 1
    ld [wTrainOn], a
    ld a, 2
    ld [wDirtyRow], a
    ret

TrainTick:
    ld a, [wTrainOn]
    and a
    ret z
    ld hl, wTrain
    ld a, [hl]
    add 2
    ld [hli], a
    jr nc, .same
    inc [hl]
.same
    ld a, [hld]
    ld b, a
    ld a, [hl]
    ld [wRates + RATE_TRAIN], a
    ld h, b
    ld l, a
    call Halve
    call Halve
    call Halve
    ld a, l
    add 21
    ld b, a
    ld a, [wTrainColumn]
    cp b
    call c, TrainColumn
    ld a, [wTrain + 1]
    cp HIGH((96 - 20) * 8)
    ret c
    ld a, [wTrain]
    cp LOW((96 - 20) * 8)
    ret c
    ; Gone. Put the trees back.
    xor a
    ld [wTrainOn], a
    ld a, RATE_HALF
    ld hl, wRowRate + 6
    ld [hli], a
    ld [hli], a
    ld [hl], a
    ld a, 2
    ld [wDirtyRow], a
    ret

TrainColumn:
    ld a, [wTrainColumn]
    ld c, a
    inc a
    ld [wTrainColumn], a
    cp 97
    ret nc
    ld a, c
    and 31
    ld l, a
    ld h, 0
    ld de, MapBack + 18 * 32
    add hl, de
    ld a, $83
    call QueueEntry
    ldh a, [hBank]
    push af
    ld a, [wPlaceBank]
    call SetBank
    ld l, c
    ld h, 0
    ld a, l
    add hl, hl
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    push de
    ld a, [wStrip]
    ld e, a
    ld a, [wStrip + 1]
    ld d, a
    add hl, de
    pop de
    REPT 3
        ld a, [hli]
        ld [de], a
        inc e
    ENDR
    pop af
    call SetBank
    jp QueueEnd

INCLUDE "asm/home/video.asm"
INCLUDE "asm/home/objects.asm"
INCLUDE "asm/home/walker.asm"
INCLUDE "asm/home/script.asm"
INCLUDE "asm/home/companion.asm"
INCLUDE "asm/home/sound.asm"
INCLUDE "asm/home/save.asm"
INCLUDE "asm/home/game.asm"
INCLUDE "asm/home/natives.asm"
INCLUDE "asm/home/tonight.asm"
INCLUDE "asm/home/story.asm"
INCLUDE "asm/home/rooms.asm"
INCLUDE "data.inc"
