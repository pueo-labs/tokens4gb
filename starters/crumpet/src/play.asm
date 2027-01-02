; The round itself: the hedgehog walks, toast flies, and points are counted.

DEF TOASTS EQU 3            ; how many can be on their way

; What a toast is doing.
RSRESET
DEF GONE  RB 1
DEF WAITS RB 1              ; it looks out of the toaster
DEF FLIES RB 1
DEF LIES  RB 1              ; crumbs in the grass

; One toast in memory.
RSRESET
DEF T_STATE RB 1
DEF T_BURNT RB 1            ; 0 is good, 1 is burnt
DEF T_TIME  RB 1
DEF T_X     RB 2            ; 1/256 of a pixel, and pixels
DEF T_Y     RB 2
DEF T_DX    RB 2            ; how far each picture
DEF T_DY    RB 2
DEF T_SIZE  RB 0

SECTION "play memory", WRAM0
wHedgehogPart: db           ; 1/256 of a pixel
wHedgehog::    db           ; pixels from the left
wLooksLeft:    db
wSteps:        db           ; counts while the hedgehog walks
wOuch:         db           ; pictures until it can walk again
wCarried::     db           ; toasts on its spines
wDropped::     db           ; good toasts in the grass
wDeliveries:   db
wScore::       dw
wWait:         db           ; the time from one toast to the next
wNext:         db           ; pictures until the next one
wHeart:        db           ; pictures that the heart still shows
wToasts:       ds TOASTS * T_SIZE

SECTION "play", ROM0
; Everything as it is at the beginning of a round.
NewRound:
    ld hl, wHedgehogPart
    ld bc, wToasts + TOASTS * T_SIZE - wHedgehogPart
    call Clear
    ld a, 64
    ld [wHedgehog], a
    ld a, FIRST_WAIT
    ld [wWait], a
    ld a, 40
    ld [wNext], a
    ret

Play:
    ld a, [wPressed]
    bit B_START, a
    jp nz, StartPause
    ld a, [wPad]
    ld d, a
    call Step
    ld a, [wDropped]
    cp MAY_DROP
    ret c
    jp EndRound

; One picture of the round. d holds the buttons, so that the title can play by
; itself.
Step:
    call Walk
    call Launch
    call MoveToasts
    call Deliver
    ld a, [wHeart]
    or a
    ret z
    dec a
    ld [wHeart], a
    ret

Walk:
    ld a, [wOuch]
    or a
    jr z, .free
    dec a
    ld [wOuch], a
    ret
.free:
    ld a, d
    and 1 << B_RIGHT | 1 << B_LEFT
    ret z
    ld hl, wSteps
    inc [hl]
    ; bc is the speed: less for each toast on the spines
    ld hl, WALK_SPEED
    ld a, [wCarried]
    or a
    jr z, .speed
    ld bc, -TOAST_WEIGHT
.weight:
    add hl, bc
    dec a
    jr nz, .weight
.speed:
    ld b, h
    ld c, l
    ld hl, wHedgehogPart
    bit B_LEFT, d
    jr nz, .left
    xor a
    ld [wLooksLeft], a
    ld a, [hl]
    add a, c
    ld [hl+], a
    ld a, [hl]
    adc a, b
    cp TABLE_X
    jr c, .moved
    ld a, TABLE_X
    jr .moved
.left:
    ld a, 1
    ld [wLooksLeft], a
    ld a, [hl]
    sub c
    ld [hl+], a
    ld a, [hl]
    sbc a, b
    cp LEFT_END
    jr nc, .moved
    ld a, LEFT_END
.moved:
    ld [hl], a
    ret

; Put a new toast into the toaster when it is time.
Launch:
    ld hl, wNext
    dec [hl]
    ret nz
    ld a, [wWait]
    ld [hl], a
    ld hl, wToasts
    ld b, TOASTS
.look:
    ld a, [hl]
    or a                    ; GONE is free
    jr z, .free
    ld a, l
    add a, T_SIZE
    ld l, a
    adc a, h
    sub l
    ld h, a
    dec b
    jr nz, .look
    ret
.free:
    ld a, WAITS
    ld [hl+], a
    call IsBurnt
    ld [hl+], a
    ld a, 24                ; time to see which kind it is
    ld [hl+], a
    xor a
    ld [hl+], a
    ld a, TOASTER_X
    ld [hl+], a
    xor a
    ld [hl+], a
    ld a, TOASTER_Y
    ld [hl+], a
    ; How far it flies is left to chance.
    call Random
    and 63
    ld e, a
    ld d, 0
    call Random
    add a, e
    ld e, a
    ld a, d
    adc a, 0
    ld d, a
    ld a, e
    add a, 40
    ld [hl+], a
    ld a, d
    adc a, 0
    ld [hl+], a
    ld a, LOW(-TOAST_UP)
    ld [hl+], a
    ld [hl], HIGH(-TOAST_UP)
    ret

; a is 1 if the next toast is burnt, and 0 if not.
IsBurnt:
    push hl
    ld a, [wDeliveries]
    sub BURNT_AFTER
    jr c, .good
    ld b, a
    ld a, BURNT_CHANCE
.more:
    dec b
    bit 7, b
    jr nz, .chance
    add a, BURNT_MORE
    cp BURNT_MOST
    jr c, .more
    ld a, BURNT_MOST
.chance:
    ld b, a
    call Random
    cp b
    ld a, 0
    jr nc, .good
    inc a
    pop hl
    ret
.good:
    xor a
    pop hl
    ret

MoveToasts:
    ld hl, wToasts
    ld b, TOASTS
.toast:
    push bc
    push hl
    call MoveToast
    pop hl
    pop bc
    ld a, l
    add a, T_SIZE
    ld l, a
    adc a, h
    sub l
    ld h, a
    dec b
    jr nz, .toast
    ret

; hl  one toast
MoveToast:
    ld d, h
    ld e, l                 ; de stays at its beginning
    ld a, [hl]
    or a
    ret z
    cp FLIES
    jr z, .flies
    ; It waits, or its crumbs lie in the grass.
    ld b, a
    inc hl
    inc hl
    dec [hl]
    ret nz
    ld a, b
    cp LIES
    ld a, GONE
    jr z, .store
    ld a, SOUND_POP
    call PlayEffect
    ld a, FLIES
.store:
    ld [de], a
    ret

.flies:
    ld hl, T_X
    add hl, de
    push de
    ld d, h
    ld e, l
    inc hl
    inc hl
    inc hl
    inc hl                  ; de is at T_X, and hl at T_DX
    call .add               ; x
    call .add               ; y
    ; Now hl is behind T_DY. The toast falls faster.
    dec hl
    dec hl
    ld a, [hl]
    add a, TOAST_FALL
    ld [hl+], a
    ld a, [hl]
    adc a, 0
    ld [hl], a
    ld c, a                 ; negative while it rises
    pop de
    bit 7, c
    ret nz
    jp Land
; Add the two bytes at hl to those at de.
.add:
    ld a, [de]
    add a, [hl]
    ld [de], a
    inc hl
    inc de
    ld a, [de]
    adc a, [hl]
    ld [de], a
    inc hl
    inc de
    ret

; A falling toast: is it on the spines, or in the grass?
Land:
    ld hl, T_Y + 1
    add hl, de
    ld a, [hl-]
    ld b, a                 ; b is how low it is
    cp GRASS_Y
    jr nc, .grass
    dec hl
    ld c, [hl]              ; c is how far right
    ; The top of the pile is higher with each toast on it.
    call PileTop
    ld h, a
    ld a, b
    sub h
    cp 6
    ret nc                  ; not there yet, or too late
    ld a, [wHedgehog]
    ld h, a
    ld a, c
    sub h
    add a, 10
    cp 29
    ret nc                  ; beside it
    inc de
    ld a, [de]              ; T_BURNT
    dec de
    or a
    jr nz, .burnt
    ld a, [wCarried]
    cp MOST_TOASTS
    ret nc                  ; no more room, so it slides off
    inc a
    ld [wCarried], a
    xor a
    ld [de], a              ; GONE
    ld a, SOUND_CATCH
    jp PlayEffect
.burnt:
    ; Hot! All toasts are lost, but they do not count as dropped.
    xor a
    ld [wCarried], a
    ld a, 40
    ld [wOuch], a
    ld a, SOUND_BURNT
    call PlayEffect
    jr .crumbs
.grass:
    ld [hl], 0
    inc hl
    ld [hl], GRASS_Y
    inc de
    ld a, [de]
    dec de
    or a
    jr nz, .crumbs          ; nobody minds a burnt one
    ld hl, wDropped
    inc [hl]
    ld a, SOUND_DROP
    call PlayEffect
.crumbs:
    ld h, d
    ld l, e
    ld a, LIES
    ld [hl+], a
    inc hl
    ld [hl], 40
    ret

; a is where the next toast would lie on the pile, from the top of the screen.
PileTop:
    ld a, [wCarried]
    add a, a
    ld h, a
    add a, a
    add a, h                ; 6 pixels for each
    cpl
    add a, HEDGEHOG_Y - 5 + 1
    ret

; At the table, all toasts become points: 1, 3, 6, 10 or 15.
Deliver:
    ld a, [wHedgehog]
    cp TABLE_X
    ret c
    ld a, [wCarried]
    or a
    ret z
    ld b, a
    xor a
.sum:
    add a, b
    dec b
    jr nz, .sum
    ld c, a
    ld a, [wCarried]
    cp MOST_TOASTS
    jr nz, .points
    ld a, c
    add a, FULL_BONUS
    ld c, a
.points:
    ld hl, wScore
    ld a, [hl]
    add a, c
    ld [hl+], a
    ld a, [hl]
    adc a, 0
    ld [hl], a
    xor a
    ld [wCarried], a
    ld a, 48
    ld [wHeart], a
    ld hl, wDeliveries
    inc [hl]
    jr nz, :+
    dec [hl]                ; 255 is enough
:
    ; The next toasts come faster.
    ld a, [wWait]
    sub WAIT_LESS
    cp LEAST_WAIT
    jr nc, .wait
    ld a, LEAST_WAIT
.wait:
    ld [wWait], a
    ld a, SOUND_TABLE
    jp PlayEffect
