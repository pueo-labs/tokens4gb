; Crumpet: catch the toast, and bring it to the table.
;
; This file starts the console, and runs the game one picture at a time.
;   rules.inc   numbers to play with
;   play.asm    the hedgehog, the toast and the points
;   screens.asm the title, the pause and the end of a round
;   draw.asm    what goes on the screen
;   sound.asm   music and effects, and tune.inc holds the tune
;   save.asm    the best score, which survives a power cut

INCLUDE "src/hardware.inc"
INCLUDE "src/rules.inc"

; What the game is doing, in wState.
DEF TITLE  EQU 0
DEF PLAY   EQU 1
DEF PAUSED EQU 2
DEF OVER   EQU 3

SECTION "sprites", WRAM0[$C000]
wSprites:: ds 160           ; 40 sprites, copied to the screen in each blank

SECTION "main memory", WRAM0
wState::     db
wClock::     dw             ; pictures since the power came on
wReady::     db             ; 1 when a picture is waiting to be shown
wLate::      db             ; pictures that were not ready in time
wPad::       db             ; buttons that are down
wPressed::   db             ; buttons that have just gone down
wRandom::    dw

SECTION "stack", WRAM0[$DF00]
    ds $FF
wStack:

SECTION "start", ROM0[$0100]
    nop
    jp Start
    ds $0150 - @, 0         ; cargo t4 build writes the cartridge header here

SECTION "blank", ROM0[$0040]
    jp Blank

SECTION "main", ROM0
Start:
    di
    ld sp, wStack
    call ScreenOff
    ; Memory holds anything when the power comes on, so all of it is cleared.
    ld hl, $C000
    ld bc, $DF00 - $C000
    call Clear
    ld hl, $8000
    ld bc, $2000
    call Clear
    ld hl, $FE00
    ld bc, 160
    call Clear
    ld a, 1
    ld [$2000], a           ; the second half of a 32K cartridge
    ld [wRandom], a
    call CopySpriteRoutine
    call LoadBest
    call SoundOn
    call LoadPictures
    call ShowTitle
    xor a
    ldh [rIF], a
    ld a, 1                 ; only the vertical blank interrupts us
    ldh [rIE], a
    ei

Loop:
    ld a, 1
    ld [wReady], a
.wait:
    halt
    nop
    ld a, [wReady]
    or a
    jr nz, .wait

    ld hl, wClock
    inc [hl]
    jr nz, .clock
    inc hl
    inc [hl]
.clock:
    call ReadPad
    call PlaySound
    ld a, [wState]
    or a
    jr nz, .not_title
    call Title
    jr .draw
.not_title:
    dec a
    jr nz, .not_play
    call Play
    jr .draw
.not_play:
    dec a
    jr nz, .not_paused
    call Pause
    jr .draw
.not_paused:
    call Over
.draw:
    call Draw
    jr Loop

; 60 times in a second, when the last line has been drawn. Only now may sprites
; and letters be written to the screen.
Blank:
    push af
    push bc
    push de
    push hl
    ld a, [wReady]
    or a
    jr z, .late
    call hCopySprites
    call ShowWords
    xor a
    ld [wReady], a
    jr .done
.late:
    ld hl, wLate
    inc [hl]
.done:
    pop hl
    pop de
    pop bc
    pop af
    reti

; Switch the screen off, which may only happen in the vertical blank.
ScreenOff:
    ldh a, [rLCDC]
    add a, a
    ret nc                  ; it is off already
.wait:
    ldh a, [rLY]
    cp 145
    jr nz, .wait
    xor a
    ldh [rLCDC], a
    ret

; hl  where, and bc  how many bytes become 0
Clear:
    xor a
    ld [hl+], a
    dec bc
    ld a, b
    or c
    jr nz, Clear
    ret

; The buttons: the low four bits are A, B, SELECT and START, the high four are
; right, left, up and down.
ReadPad:
    ld a, $20               ; the four directions
    ldh [rP1], a
    ldh a, [rP1]
    ldh a, [rP1]
    cpl
    and $0F
    swap a
    ld b, a
    ld a, $10               ; the four buttons
    ldh [rP1], a
    REPT 6
        ldh a, [rP1]        ; the lines need a moment
    ENDR
    cpl
    and $0F
    or b
    ld b, a
    ld a, $30
    ldh [rP1], a
    ld a, [wPad]
    cpl
    and b
    ld [wPressed], a
    ld a, b
    ld [wPad], a
    ret

; A number from 0 to 255 in a. Keeps all other registers but the flags.
Random:
    push hl
    ld hl, wRandom
    ld a, [hl+]
    ld h, [hl]
    ld l, a
    REPT 3
        add hl, hl
        jr nc, :+
        ld a, l
        xor $2D
        ld l, a
:
    ENDR
    ld a, l
    ld [wRandom], a
    ld a, h
    ld [wRandom + 1], a
    xor l
    pop hl
    ret

; Sprites are copied by the hardware. Meanwhile the processor sees only the
; fast memory at $FF80, so the routine that waits has to be there.
CopySpriteRoutine:
    ld hl, SpriteRoutine
    ld c, LOW(hCopySprites)
    ld b, SpriteRoutine.end - SpriteRoutine
.byte:
    ld a, [hl+]
    ldh [c], a
    inc c
    dec b
    jr nz, .byte
    ret
SpriteRoutine:
    ld a, HIGH(wSprites)
    ldh [rDMA], a
    ld a, 40
.wait:
    dec a
    jr nz, .wait
    ret
.end:

SECTION "fast memory", HRAM
hCopySprites: ds SpriteRoutine.end - SpriteRoutine

; All pictures, as cargo t4 art made them.
SECTION "pictures", ROM0
INCLUDE "build/art/all.inc"

INCLUDE "src/play.asm"
INCLUDE "src/screens.asm"
INCLUDE "src/draw.asm"
INCLUDE "src/sound.asm"
INCLUDE "src/save.asm"
