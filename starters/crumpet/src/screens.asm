; The title, the pause and the end of a round.

SECTION "screen memory", WRAM0
wBest::  dw                 ; the best score
wQuiet:  db                 ; pictures in which START does nothing
wNewBest: db                ; 1 if this round was better than all before

SECTION "screens", ROM0
ShowTitle:
    ld a, TITLE
    ld [wState], a
    call NewRound
    call ScreenOff
    call DrawMeadow
    call ClearSky
    ld hl, logo_map
    ld de, $9800 + 2 * 32 + 1
    ld bc, LOGO_HEIGHT << 8 | LOGO_WIDTH
    call ArtMap
    call ScreenOn
    ld hl, Words.start
    call Say
    call OpenPanel
    jp StartMusic

; The title plays by itself until somebody presses START.
Title:
    ld a, [wPressed]
    bit B_START, a
    jr nz, StartRound
    call Random             ; so that no two rounds are the same
    call Autopilot
    call Step
    ld a, [wDropped]
    cp MAY_DROP
    ret c
    jp NewRound

; d gets the buttons of a player who runs after the toast.
Autopilot:
    ld d, 1 << B_RIGHT
    ld a, [wCarried]
    cp 3
    ret nc                  ; enough, so to the table
    ; The good toast that is lowest and falling
    ld hl, wToasts
    ld bc, TOASTS << 8      ; c is how low the lowest is
    ld e, 64                ; where to be
.look:
    push hl
    ld a, [hl+]
    cp FLIES
    jr nz, .next
    ld a, [hl+]
    or a
    jr nz, .next
    inc hl
    inc hl                  ; T_X + 1
    ld d, [hl]
    inc hl
    inc hl                  ; T_Y + 1
    ld a, [hl]
    cp c
    jr c, .next
    ld c, a
    ld e, d
.next:
    pop hl
    ld a, l
    add a, T_SIZE
    ld l, a
    adc a, h
    sub l
    ld h, a
    dec b
    jr nz, .look
    ld d, 0
    ld a, [wHedgehog]
    sub e
    add a, 4
    cp 9
    ret c                   ; close enough
    ld d, 1 << B_LEFT
    bit 7, a
    ret z
    ld d, 1 << B_RIGHT
    ret

StartRound:
    call NewRound
    call ScreenOff
    call DrawMeadow
    call ScreenOn
    call ClosePanel
    ld a, PLAY
    ld [wState], a
    call StartMusic
    ld a, SOUND_START
    jp PlayEffect

StartPause:
    ld a, PAUSED
    ld [wState], a
    call StopMusic
    ld hl, Words.pause
    call Say
    jp OpenPanel

Pause:
    ld a, [wPressed]
    bit B_START, a
    ret z
    ld a, PLAY
    ld [wState], a
    call ClosePanel
    jp GoOnMusic

EndRound:
    ld a, OVER
    ld [wState], a
    ld a, 30
    ld [wQuiet], a
    call StopMusic
    xor a
    ld [wNewBest], a
    ; Is the score higher than the best?
    ld hl, wScore
    ld a, [wBest]
    ld c, a
    ld a, [wBest + 1]
    ld b, a
    ld a, c
    sub [hl]
    inc hl
    ld a, b
    sbc a, [hl]
    jr nc, .not_better
    ld a, [hl-]
    ld [wBest + 1], a
    ld a, [hl]
    ld [wBest], a
    ld a, 1
    ld [wNewBest], a
    call SaveBest
    ld a, SOUND_BEST
    jr .sound
.not_better:
    ld a, SOUND_OVER
.sound:
    call PlayEffect
    call SayResult
    jp OpenPanel

Over:
    ld hl, wQuiet
    ld a, [hl]
    or a
    jr z, .ready
    dec [hl]
    ret
.ready:
    ld a, [wPressed]
    bit B_START, a
    jp nz, StartRound
    bit B_B, a
    jp nz, ShowTitle
    ; Once in a second, the panel says something else.
    ld a, [wClock]
    and 63
    ret nz
    ld hl, Words.start
    ld a, [wClock]
    bit 6, a
    jp nz, Say
    jp SayResult

SayResult:
    ld hl, Words.over
    ld a, [wNewBest]
    or a
    jp z, Say
    ld hl, Words.new_best
    jp Say

; Words for the panel, 16 letters at most. Each ends with a byte of 255.
SETCHARMAP letters_letters
Words:
.start:    db "  PRESS START", 255
.pause:    db "     PAUSE", 255
.over:     db "   GAME OVER", 255
.new_best: db "   NEW BEST!", 255
SETCHARMAP main
