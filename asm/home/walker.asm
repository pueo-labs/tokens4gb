; The walker. Right and Left walk, B hurries, Down sits, Up looks up, A greets.
DEF SPEED_AMBLE EQU 200  ; 256ths of a pixel a frame
DEF SPEED_HURRY EQU 400
DEF POSE_STAND EQU 0
DEF POSE_WALK EQU 1
DEF POSE_HURRY EQU 2
DEF POSE_SIT EQU 3
DEF POSE_UP EQU 4

SECTION "Walker", ROM0
StrideFrames: db SPR_STEP1, SPR_STAND, SPR_STEP2, SPR_STAND

WalkerTick:
    ldh a, [hHeld]
    ld b, a
    and (1 << PadLeft) | (1 << PadRight)
    jr nz, .walk
    ldh a, [hNew]
    bit PadDown, a
    jr z, .notSit
    ld a, POSE_SIT
    call SetPose
    jr .rest
.notSit
    ld a, [wPose]
    cp POSE_SIT
    jr z, .seated
    bit PadUp, b
    ld a, POSE_UP
    jr nz, .pose
    xor a
.pose
    call SetPose
    jr .rest
.seated
    ld hl, wSitTime
    inc [hl]
    jr nz, .rest
    inc hl
    inc [hl]
.rest
    ld hl, wStill
    ld a, [hl]
    inc a
    jr z, .posed
    ld [hl], a
.posed
    jp PoseFrame

.walk
    xor a
    ld [wStill], a
    bit PadB, b
    ld a, POSE_WALK
    jr z, .pace
    inc a
.pace
    call SetPose
    ld c, 2
    ld a, [wPose]
    cp POSE_HURRY
    jr nz, .stride
    ld c, 4
.stride
    ld a, [wStride]
    add c
    ld [wStride], a
    ld de, SPEED_AMBLE
    ld a, [wPose]
    cp POSE_HURRY
    jr nz, .go
    ld de, SPEED_HURRY
.go
    bit PadLeft, b
    jr nz, .west
    xor a
    ld [wFace], a
    ld hl, wXSub
    ld a, [hl]
    add e
    ld [hl], a
    ld hl, wX
    ld a, [hl]
    adc d
    ld [hli], a
    jr nc, .farthest
    inc [hl]
.farthest
    ld hl, wX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wFarX]
    sub l
    ld a, [wFarX + 1]
    sbc h
    jr nc, .posed
    ld a, l
    ld [wFarX], a
    ld a, h
    ld [wFarX + 1], a
    jr .posed
.west
    ld a, $20
    ld [wFace], a
    ld a, [wX + 1]
    and a
    jr nz, .room
    ld a, [wX]
    cp 14
    jr c, .posed
.room
    ld hl, wXSub
    ld a, [hl]
    sub e
    ld [hl], a
    ld hl, wX
    ld a, [hl]
    sbc d
    ld [hli], a
    jr nc, .back
    dec [hl]
.back
    ; A real change of mind: 96 pixels back from the farthest point.
    ld hl, wX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wFarX]
    sub l
    ld e, a
    ld a, [wFarX + 1]
    sbc h
    jr nz, .turned
    ld a, e
    cp 96
    jp c, .posed
.turned
    ld a, [wScene]
    ld e, a
    ld d, 0
    ld hl, wTurned
    add hl, de
    ld [hl], 1
    jp .posed

; A = pose. Sitting hushes the score.
SetPose:
    ld hl, wPose
    cp [hl]
    ret z
    ld c, [hl]
    ld [hl], a
    cp POSE_SIT
    jr z, .sit
    ld a, c
    cp POSE_SIT
    ret nz
    xor a
    ld [wSitTime], a
    ld [wSitTime + 1], a
    jp SoundSeat
.sit
    ld a, 1
    jp SoundSeat

PoseFrame:
    ld a, [wPose]
    and a
    ld b, SPR_STAND
    jr z, .set
    cp POSE_SIT
    jr z, .sit
    cp POSE_UP
    ld b, SPR_UP
    jr z, .set
    ld a, [wStride]
    swap a
    and 3
    ld e, a
    ld d, 0
    ld hl, StrideFrames
    add hl, de
    ld a, [wPoseFrame]
    ld c, a
    ld a, [hl]
    ld b, a
    cp c
    jr z, .set
    cp SPR_STAND
    jr z, .set
    push bc
    ld a, SFX_STEP
    call SoundEffect
    call StepSing
    pop bc
.set
    ld a, b
    ld [wPoseFrame], a
    ret
.sit
    ld b, SPR_SIT
    ldh a, [hFrame]
    cp 236
    jr c, .set
    ld b, SPR_BLINK
    jr .set

; Find a neighbour within reach. Writes wPrompt and wNear.
FindNear:
    xor a
    ld [wPrompt], a
    ld a, [wPose]
    cp POSE_SIT
    ret z
    ld a, [wActorCount]
    and a
    ret z
    ld b, a
    ld c, 0
    ld hl, wActors
.actor
    push bc
    push hl
    call ActorShown
    jr c, .next
    ld a, [hli]
    ld e, a
    ld a, [hli]
    ld d, a
    inc hl
    inc hl
    ld a, [hli]
    ld [wNearKind], a
    inc hl
    ld a, [hli]
    or [hl]
    jr z, .next
    ; distance
    ld hl, wX
    ld a, [hli]
    sub e
    ld e, a
    ld a, [hl]
    sbc d
    jr z, .right
    inc a
    jr nz, .next
    ld a, e
    cp -20
    jr c, .next
    jr .found
.right
    ld a, e
    cp 21
    jr nc, .next
.found
    pop hl
    pop bc
    ld a, c
    inc a
    ld [wPrompt], a
    ret
.next
    pop hl
    ld de, ACTOR_SIZE
    add hl, de
    pop bc
    inc c
    dec b
    jr nz, .actor
    ret
