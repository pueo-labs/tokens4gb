; Objects: walker, neighbours, the small light, effects, and their reflections.

DEF ACTOR_MAX EQU 8
DEF ACTOR_SIZE EQU 10
DEF A_WIDE EQU 1
DEF A_TWO EQU 2          ; second drawing follows the first
DEF A_TALL EQU 4         ; upper half sits four tiles earlier
DEF A_WEST EQU 8
DEF A_MIRROR EQU 16
DEF A_BOB EQU 32
DEF A_SHOWN_BY EQU 128   ; flag shows it, rather than hiding it
DEF NO_TILE EQU $ff

DEF F_WIDE EQU 1
DEF F_MIRROR EQU 2
DEF F_SCREEN EQU 4       ; fixed to the screen, not the path
DEF F_TWINKLE EQU 8
DEF F_SKIM EQU 16        ; bounces on the water
DEF F_BEHIND EQU 32

SECTION "Actors", WRAM0
wActors: ds ACTOR_MAX * ACTOR_SIZE
wActorCount: db
wActorFrame: db
wMood: db                ; 1 makes two-drawing actors lively
wPoseFrame: db
wNearKind: db            ; kind byte of the neighbour within reach

SECTION "Objects code", ROM0
DrawObjects:
    xor a
    ldh [hObject], a
    ld a, [wFlat]
    and a
    jr nz, .effects
    call DrawPrompt
    call DrawWick
    ld a, [wHideWalker]
    and a
    call z, DrawWalker
    call DrawActors
    ld a, [wScene]
    cp P_ORCHARD
    call z, DrawSwing
.effects
    call DrawEffects
    ; Hide the rest.
    ldh a, [hObject]
    ld l, a
    ld h, HIGH(wObjects)
.hide
    ld a, l
    cp 160
    ret nc
    ld [hl], 0
    add 4
    ld l, a
    jr .hide

; HL = path position of a 16 pixel cell's centre. Returns C = object column,
; carry set when it is off the screen.
;
; Subtract a byte at a time. The first version made a negative camera in DE and
; finished it with `inc de`. With the camera between 256 and 511 that is a 16-bit
; increment inside $FE00 to $FEFF, which spoils object memory on this console
; when the screen is searching for objects.
ToScreen:
    ld a, [wCam]
    ld e, a
    ld a, l
    sub e
    ld l, a
    ld a, [wCam + 1]
    ld e, a
    ld a, h
    sbc e
    ld h, a
    and a
    jr z, .right
    inc a
    jr nz, .off
    ld a, l
    cp -8
    jr c, .off
    ld c, a              ; centre - 8 + 8
    and a
    ret
.right
    ld a, l
    cp 168
    jr nc, .off
    ld c, a
    and a
    ret
.off
    scf
    ret

; C = object column, B = object row, D = tile, E = attributes.
PutWide:
    bit 5, e
    jr nz, .flip
    call PutThin
    inc d
    inc d
    ld a, c
    add 8
    ld c, a
    jr PutThin
.flip
    inc d
    inc d
    call PutThin
    dec d
    dec d
    ld a, c
    add 8
    ld c, a
PutThin:
    ldh a, [hObject]
    cp 160
    ret nc
    ld l, a
    ld h, HIGH(wObjects)
    ld a, b
    ld [hli], a
    ld a, c
    ld [hli], a
    ld a, d
    ld [hli], a
    ld a, e
    ld [hli], a
    ld a, l
    ldh [hObject], a
    ret

; B = object row of something above the water. Returns B mirrored, carry when
; there is no water or the paper covers it.
MirrorRow:
    ld a, [wWater]
    and a
    jr z, .none
    ; top = 2 * 112 - (row - 16) - 16, back in object rows + 16
    ld a, 240
    sub b
    ld b, a
    ld a, [wPaperY]
    cp b
    ret c
    ld a, b
    cp 160
    ccf
    ret
.none
    scf
    ret

; Sideways sway for reflected objects, in step with the water.
SwayAt:
    ld a, [wRipple]
    add HIGH(SwayTables)
    ld h, a
    ld a, [wRipplePhase]
    add 90
    ld l, a
    ld a, c
    sub [hl]
    ld c, a
    ret

DrawWalker:
    ld hl, wX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call ToScreen
    ret c
    ld a, [wY]
    ld b, a
    ld a, [wPoseFrame]
    ld d, a
    ld a, [wFace]
    ld e, a
    push bc
    push de
    call PutWide
    pop de
    pop bc
    call MirrorRow
    ret c
    call SwayAt
    ld a, e
    or $50
    ld e, a
    jp PutWide

DrawPrompt:
    ld a, [wPrompt]
    and a
    ret z
    ld hl, wX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld de, 4
    add hl, de
    call ToScreen
    ret c
    ldh a, [hFrame]
    rra
    rra
    rra
    rra
    and 1
    ld b, a
    ld a, [wY]
    sub 17
    sub b
    ld b, a
    ld d, SPR_BUBBLE
    ld a, [wNearKind]
    bit 6, a
    jr z, .hello
    ld d, SPR_SITSIGN
.hello
    ld e, 0
    jp PutThin

DrawActors:
    ldh a, [hFrame]
    swap a
    and 3
    ld b, a
    ld a, [wMood]
    and a
    ld a, b
    jr z, .calm
    ldh a, [hFrame]
    rra
    rra
    rra
    and 1
    jr .frame
.calm
    ; A quiet neighbour moves one beat in four.
    cp 3
    ld a, 0
    jr nz, .frame
    inc a
.frame
    ld [wActorFrame], a
    ld a, [wActorCount]
    and a
    ret z
    ld b, a
    ld hl, wActors
.actor
    push bc
    push hl
    call DrawActor
    pop hl
    ld de, ACTOR_SIZE
    add hl, de
    pop bc
    dec b
    jr nz, .actor
    ret

; HL = actor. Carry clear when it is present.
ActorShown:
    push hl
    ld de, 4
    add hl, de
    ld a, [hli]
    ld b, a
    ld a, [hl]
    pop hl
    and a
    ret z
    push hl
    push bc
    call FlagTest        ; zero clear when set
    pop bc
    pop hl
    jr z, .clear
    ; flag set: shown only for A_SHOWN_BY
    bit 7, b
    jr z, .no
    and a
    ret
.clear
    bit 7, b
    jr nz, .no
    and a
    ret
.no
    scf
    ret

DrawActor:
    call ActorShown
    ret c
    ld a, [hli]
    ld c, a
    ld a, [hli]
    ld b, a
    push hl
    ld h, b
    ld l, c
    call ToScreen
    pop hl
    ret c
    inc hl
    ld a, [hli]          ; tile
    cp NO_TILE
    ret z
    ld d, a
    ld a, [hli]          ; kind
    ld e, a
    inc hl
    inc hl
    inc hl
    inc hl
    ld b, [hl]           ; row
    bit 1, e
    jr z, .still
    ld a, [wActorFrame]
    and a
    jr z, .still
    ld a, d
    add 4
    ld d, a
.still
    bit 5, e
    jr z, .level
    ldh a, [hFrame]
    swap a
    and 1
    add b
    ld b, a
.level
    ld a, e
    ldh [hTmp + 1], a
    and A_WEST
    rlca
    rlca
    ld e, a              ; A_WEST to horizontal flip
    ldh a, [hTmp + 1]
    bit 0, a
    jr nz, .wide
    ld a, c
    add 4
    ld c, a
    push bc
    push de
    call PutThin
    pop de
    pop bc
    ldh a, [hTmp + 1]
    bit 4, a
    ret z
    call MirrorRow
    ret c
    call SwayAt
    ld a, e
    or $50
    ld e, a
    jp PutThin
.wide
    push bc
    push de
    call PutWide
    pop de
    pop bc
    ldh a, [hTmp + 1]
    bit 2, a
    jr z, .short
    push bc
    push de
    ld a, d
    sub 4
    ld d, a
    ld a, b
    sub 16
    ld b, a
    call PutWide
    pop de
    pop bc
.short
    ldh a, [hTmp + 1]
    bit 4, a
    ret z
    call MirrorRow
    ret c
    call SwayAt
    ld a, e
    or $50
    ld e, a
    jp PutWide

; ---- effects ----------------------------------------------------------------
; tile plus one, attributes, x part, x low, x high, y part, y, vx, vy, weight,
; life in pairs of frames, kind
; Velocities are signed sixteenths of a pixel a frame.

EffectsTick:
    ld hl, wFx
    ld b, FX_COUNT
.each
    push bc
    push hl
    ld a, [hl]
    and a
    call nz, EffectMove
    pop hl
    ld de, FX_SIZE
    add hl, de
    pop bc
    dec b
    jr nz, .each
    ret

EffectMove:
    push hl
    ; life, counted every other frame
    ld de, 10
    add hl, de
    ldh a, [hFrame]
    rra
    jr c, .alive
    ld a, [hl]
    and a
    jr z, .alive
    dec [hl]
    jr nz, .alive
    pop hl
    ld [hl], 0
    ret
.alive
    dec hl
    ldh a, [hFrame]
    and 3
    jr nz, .noWeight
    ld a, [hld]
    add [hl]
    ld [hli], a
.noWeight
    dec hl
    dec hl
    ld a, [hli]          ; vx
    ld e, [hl]           ; vy
    pop hl
    inc hl
    inc hl
    call Delta
    ld a, [hl]
    add b
    ld [hli], a
    ld a, [hl]
    adc c
    ld [hli], a
    ld a, [hl]
    adc d
    ld [hli], a
    ld a, e
    call Delta
    ld a, [hl]
    add b
    ld [hli], a
    ld a, [hl]
    adc c
    ld [hl], a
    ld b, a
    ; gone over the top
    sub 200
    cp 40
    jr nc, .inSight
    ld de, -6
    add hl, de
    ld [hl], 0
    ret
.inSight
    ; skimming stones
    ld de, 5
    add hl, de
    bit 4, [hl]
    ret z
    ld a, b
    cp 124
    ret c
    dec hl
    dec hl
    dec hl
    ld a, [hl]
    bit 7, a
    ret nz
    ; Each touch keeps three quarters of the fall, less the throw's weakness.
    ld b, a
    srl a
    srl a
    ld c, a
    ld a, b
    sub c
    ld b, a
    ld a, [wSkipLoss]
    ld c, a
    ld a, b
    sub c
    jr c, .sink
    cp 5
    jr c, .sink
    cpl
    inc a
    ld [hl], a
    ld hl, wSkips
    inc [hl]
    ld a, 3
    ld [wRipple], a
    ld a, SFX_SKIP
    jp SoundEffect
.sink
    ld de, -8
    add hl, de
    ld [hl], 0
    ld a, SFX_PLOP
    jp SoundEffect

; A = signed sixteenths. Returns C.B as 8.8 and the sign in D.
Delta:
    swap a
    ld b, a
    and $0f
    bit 3, a
    jr z, .plus
    or $f0
.plus
    ld c, a
    rla
    sbc a
    ld d, a
    ld a, b
    and $f0
    ld b, a
    ret

DrawEffects:
    ld hl, wFx
    ld b, FX_COUNT
.each
    push bc
    push hl
    ld a, [hl]
    and a
    call nz, DrawEffect
    pop hl
    ld de, FX_SIZE
    add hl, de
    pop bc
    dec b
    jr nz, .each
    ret

DrawEffect:
    dec a                ; stored plus one so zero means free
    ld d, a
    inc hl
    ld e, [hl]
    push de
    inc hl
    inc hl
    ld a, [hli]
    ld c, a
    ld a, [hli]
    ld b, a
    inc hl
    ld a, [hl]
    ldh [hTmp + 2], a    ; y
    ld de, 5
    add hl, de
    ld a, [hl]
    ldh [hTmp + 1], a
    ld h, b
    ld l, c
    bit 2, a
    jr nz, .fixed
    call ToScreen
    jr nc, .ready
    pop de
    ret
.fixed
    ld c, l
.ready
    pop de
    ldh a, [hTmp + 2]
    add 16
    ld b, a
    ldh a, [hTmp + 1]
    bit 3, a
    jr z, .steady
    ldh a, [hFrame]
    add c
    and 12
    ret z
.steady
    ldh a, [hTmp + 1]
    bit 0, a
    jr nz, .wide
    ld a, c
    add 4
    ld c, a
    push bc
    push de
    call PutThin
    pop de
    pop bc
    ldh a, [hTmp + 1]
    bit 1, a
    ret z
    call MirrorRow
    ret c
    call SwayAt
    ld a, e
    xor $50
    ld e, a
    jp PutThin
.wide
    push bc
    push de
    call PutWide
    pop de
    pop bc
    ldh a, [hTmp + 1]
    bit 1, a
    ret z
    call MirrorRow
    ret c
    call SwayAt
    ld a, e
    xor $50
    ld e, a
    jp PutWide

; Start an effect from the 11 bytes in wTemp. Drops it when all slots are busy.
SpawnEffect:
    ld hl, wFx
    ld b, FX_COUNT
.find
    ld a, [hl]
    and a
    jr z, .free
    ld de, FX_SIZE
    add hl, de
    dec b
    jr nz, .find
    ret
.free
    ld de, wTemp
    ld b, FX_SIZE
.copy
    ld a, [de]
    inc de
    ld [hli], a
    dec b
    jr nz, .copy
    ret

ClearEffects:
    ld hl, wFx
    ld b, FX_COUNT * FX_SIZE
    xor a
.byte
    ld [hli], a
    dec b
    jr nz, .byte
    ret
