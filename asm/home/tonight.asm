; What is different tonight: weather, a traveller, things left from last time,
; and the small events that come to somebody who sits still.

DEF W_CLEAR EQU 0
DEF W_RAIN EQU 1
DEF W_LIGHTS EQU 2       ; a warm night, small lights everywhere
DEF W_LEAVES EQU 3
DEF W_SNOW EQU 4
DEF W_STARS EQU 5        ; now and then one falls

DEF BITS_COUNT EQU 7     ; flakes, drops or leaves at once

SECTION "Tonight", WRAM0
wWeather: db
wWeatherTime: dw         ; lines fallen
wIdleWait: db            ; quarters of a beat until something happens
wIdlePtr: dw             ; the event under way, high byte 0 for none
wIdleBag: db             ; events already seen, a bit each
wStarAge: db             ; seconds left in which a fallen star is news
wIdle: db                ; seconds with nothing pressed, up to 255
wSleep: db               ; 0 awake, 1 asleep, 2 sat down by itself
wHello: db               ; frames until A with nobody near is answered again
wEdge: db                ; frames spent pushing at the west edge
wFromEast: db            ; 1 when the next place is entered backwards

SECTION "Weather", ROM0
; The evening follows the number of walks, so no two in a row are alike.
NightSet:
    ld a, [wWalks]
    and a
    jr z, .night
.five
    sub 5
    jr z, .fifth
    jr nc, .five
.fifth
    add 5
.night
    ld [wNight], a
    ret
WeatherSet:
    ld a, [wNight]
    ; * 7
    ld b, a
    add a
    add a
    add a
    sub b
    ld b, a
    ld a, [wScene]
    add b
    ld hl, .table
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld a, [hl]
    ld [wWeather], a
    ret
; By evening, then ferry, reeds, halt, orchard, hill, house, title. It clears up
; on the hill whenever there is something to look at up there.
.table
    db W_CLEAR, W_CLEAR, W_CLEAR, W_CLEAR, W_CLEAR, W_CLEAR, W_CLEAR
    db W_RAIN, W_RAIN, W_RAIN, W_RAIN, W_CLEAR, W_CLEAR, W_RAIN
    db W_LIGHTS, W_LIGHTS, W_LIGHTS, W_LIGHTS, W_LIGHTS, W_LIGHTS, W_LIGHTS
    db W_LEAVES, W_LEAVES, W_LEAVES, W_LEAVES, W_LEAVES, W_LEAVES, W_LEAVES
    db W_SNOW, W_SNOW, W_SNOW, W_SNOW, W_CLEAR, W_SNOW, W_SNOW
    db W_STARS, W_STARS, W_STARS, W_STARS, W_STARS, W_STARS, W_STARS

; Every drop is worked out from one clock and its own two numbers. Nothing is
; stored for it, and it stays with the path when the walker moves.
DrawWeather:
    ld a, [wWeather]
    and a
    ret z
    cp W_STARS
    jp z, StarFalls
    ld c, a
    ld a, [wFlat]
    and a
    ret nz
    ; clock
    ld hl, wWeatherTime
    ld a, c
    cp W_RAIN
    ld b, 4
    jr z, .run
    cp W_LEAVES
    ld b, 1
    jr z, .run
    ldh a, [hFrame]
    and 1
    ld b, a
.run
    ld a, [hl]
    add b
    ld [hli], a
    jr nc, .same
    inc [hl]
.same
    ld a, c
    cp W_LIGHTS
    jp z, Fireflies
    ld a, [wRates + RATE_MAIN]
    cpl
    inc a
    ldh [hTmp], a        ; the path slides under the sky
    ld a, [wWater]
    and a
    ld a, 106
    ld b, BITS_COUNT - 1 ; the lake has enough to do
    jr nz, .lake
    ld a, 98
    inc b
.lake
    ldh [hTmp + 1], a
    ld a, b
    ldh [hTmp + 2], a
    ld de, Seeds
    ld a, c
    cp W_RAIN
    jr z, Raindrops
    cp W_LEAVES
    jr z, BlownLeaves
    jp Snowflakes

; One loop for each kind, because this runs in every frame of a walk.
MACRO falling ; tile, kind
.each
    ld hl, wWeatherTime
    ld a, [de]           ; its own start
    inc de
    add [hl]
    ld c, a
    inc hl
    ld a, [hl]
    adc 0
    ld b, a
    ld a, c
    add a
    rl b                 ; B = times it has fallen before
    srl a
    ld c, a              ; C = line
    ldh a, [hTmp + 1]
    cp c
    jr c, .next
    ; each fall lands somewhere else
    ld a, b
    swap a
    add b
    add b
    ld b, a
    ld a, [de]
    add b
    ld b, a
    ldh a, [hTmp]
    add b
    IF \2 != W_RAIN
        IF \2 == W_LEAVES
            sub c        ; the wind is from the east tonight
        ENDC
        ld b, a
        ld a, c
        add a
        ld l, a
        ld h, HIGH(SwayTables) + 4
        ld a, [hl]
        add b
    ENDC
    cp 168
    jr nc, .next
    ld b, a
    ldh a, [hObject]
    cp 160
    ret nc
    ld l, a
    ld h, HIGH(wObjects)
    ld a, c
    add 8
    ld c, a
    ldh a, [hPaperTop]
    cp c
    jr c, .next
    ld a, c
    ld [hli], a
    ld a, b
    ld [hli], a
    ld a, \1
    ld [hli], a
    xor a
    ld [hli], a
    ld a, l
    ldh [hObject], a
.next
    inc de
    ldh a, [hTmp + 2]
    dec a
    ldh [hTmp + 2], a
    jr nz, .each
    ret
ENDM
Raindrops:
    falling SPR_DROP, W_RAIN
BlownLeaves:
    falling SPR_LEAF, W_LEAVES
Snowflakes:
    falling SPR_FLAKE, W_SNOW
; time offset, column
Seeds: db 0, 20, 19, 190, 37, 96, 56, 240, 73, 60, 92, 140, 110, 215

; Lights that wander in place and go out one at a time.
Fireflies:
    ld b, 6
.each
    push bc
    ; phase = number * 43
    ld a, b
    swap a
    add a
    ld c, a
    ld a, b
    add a
    add a
    add a
    add c
    add b
    add b
    add b
    ld c, a
    ldh a, [hFrame]
    rra
    and 127
    add c
    ld e, a
    ld a, [wWeatherTime]
    add c
    and $60
    jr z, .next          ; dark for a while
    ld h, HIGH(SwayTables) + 4
    ld l, e
    ld a, [wRates + RATE_MAIN]
    cpl
    inc a
    add c
    add c
    add c
    add [hl]
    cp 168
    jr nc, .next
    ld d, a
    ld a, e
    add 64
    ld l, a
    ld a, c
    and 31
    add 78
    add [hl]
    ld b, a
    ld c, d
    ld d, SPR_SPARK
    ld e, 0
    call PutThin
.next
    pop bc
    dec b
    jr nz, .each
    ret

; About every nine seconds, when the sky has room for it.
StarFalls:
    ld hl, wWeatherTime
    inc [hl]
    ret nz
    inc hl
    inc [hl]
    bit 0, [hl]
    ret z
    ld a, [wFrozen]
    and a
    ret nz
    ld a, [wFlat]
    and a
    ret nz
    ld a, 4
    ld [wStarAge], a
    jp FallingStar

FallingStar:
    ld hl, wTemp
    ld a, SPR_METEOR + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, 150
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, 6
    ld [hli], a
    ld a, -46
    ld [hli], a
    ld a, 27
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 9
    ld [hli], a
    ld [hl], F_SCREEN | F_WIDE
    call SpawnEffect
    ld a, SFX_METEOR
    jp SoundEffect

SECTION "Tonight code", ROMX
; Before an evening in a place is shown: who and what is there.
Tonight:
    ld hl, wEvening      ; a fresh cartridge, or a save from before it counted
    ld a, [hl]
    and a
    jr nz, .counted
    inc [hl]
.counted
    ld a, FL_MOSS
    call FlagAt
    ld a, b
    cpl
    and [hl]
    ld [hl], a
    ; Who has come to stay: walks finished, and how far the story has to be.
    ld hl, Settlers
.settler
    ld a, [hli]
    and a
    jr z, .settled
    ld c, a              ; flag
    ld a, [hli]
    ld b, a
    ld a, [wWalks]
    cp b
    ld a, [hli]
    ld e, a
    ld d, 0
    ld a, [hli]          ; steps
    jr c, .settler
    push hl
    ld hl, wTales
    add hl, de
    ld b, a
    ld a, [hl]
    pop hl
    cp b
    jr c, .settler
    push hl
    ld a, c
    call FlagSet
    pop hl
    jr .settler
.settled
    ; The mitten on the bench is a drawing under nobody.
    ld a, [wScene]
    cp P_HALT
    jr nz, .noBench
    ld a, FL_AT_HOME
    call FlagTest
    jr z, .noBench
    ld a, SPR_MITTEN
    ld [wActors + 3], a  ; the first neighbour here is the seat
.noBench
    ; On the one evening Wick goes up, the hill has a gate. By the lake the
    ; gate brings it back, and only then tells what the last seat is for.
    ld a, [wScene]
    cp P_HILL
    jr nz, .noStar
    call StarDue
    jr z, .noStar
    xor a
    ld [wGateScript + 1], a
.noStar
    ld a, [wScene]
    cp P_HOUSE
    jr nz, .noReturn
    ld a, FL_AWAY
    call FlagTest
    jr z, .noReturn
    ld a, LOW(300)
    ld [wGateAt], a
    ld a, HIGH(300)
    ld [wGateAt + 1], a
    ld a, LOW(ScriptWickBack)
    ld [wGateScript], a
    ld a, HIGH(ScriptWickBack)
    ld [wGateScript + 1], a
    xor a
    ld [wGateDone], a    ; also for somebody who rested here and woke up later
.noReturn
    ; Moss left the lake house after the first walk and is going the other way.
    ld a, [wWalks]
    and a
    jr z, .nobody
    ld b, a
    ld a, 6
    sub b
    jr nc, .there
    ; After a winter away it comes back the same way, and stays.
    ld a, b
    sub WALK_MOSS
    jr c, .nobody
    cp P_HOUSE
    jr c, .there
    ld a, P_HOUSE
.there
    ld hl, wScene
    cp [hl]
    ld a, FL_MOSS
    call z, FlagSet
.nobody
    ; Pell's swan, once there has been enough talk about it.
    ld a, [wScene]
    and a
    jr nz, .noSwan
    ld a, [wWalks]
    cp WALK_SWAN
    jr c, .noSwan
    ld a, [wTales + TALE_PELL]
    cp 3
    ld a, FL_SWAN
    call nc, FlagSet
.noSwan
    ; A kite let up last time is still up.
    ld a, [wScene]
    cp P_HILL
    jr nz, .noKite
    ld a, [wDeeds]
    bit 1, a
    jr z, .noKite
    ld a, FL_KITE_UP
    call FlagSet
    ld a, FL_KITE_OFF
    call FlagSet
.noKite
    ld a, [wScene]
    cp P_HOUSE
    jr nz, .absent
    ; A folded boat comes in by the jetty, tonight's or the one before.
    ld a, FL_BOAT
    call FlagTest
    jr nz, .boat
    ld a, [wDeeds]
    bit 0, a
    jr z, .absent
.boat
    ld a, FL_BOAT_IN
    call FlagSet
.absent
    ; Who is not in this place tonight will not turn up later. Without a drawing
    ; they cost no time in each frame.
    ld a, [wActorCount]
    and a
    ret z
    ld b, a
    ld hl, wActors
.each
    push bc
    push hl
    call ActorShown
    pop hl
    jr nc, .present
    ld de, 5
    add hl, de
    ld a, [hl]
    push hl
    ld hl, .visitors
    ld c, a
.visitor
    ld a, [hli]
    and a
    jr z, .other
    cp c
    jr nz, .visitor
    pop hl
    dec hl
    dec hl
    ld [hl], NO_TILE
    jr .passed
.other
    pop hl
    jr .passed
.present
    ld de, 5
    add hl, de
.passed                  ; HL is 3 or 5 into this one
    pop bc
    push bc
    ld a, [wActorCount]
    sub b
    inc a                ; number of the next one
    ld c, a
    ld hl, wActors
    ld de, ACTOR_SIZE
.step
    add hl, de
    dec c
    jr nz, .step
    pop bc
    dec b
    jr nz, .each
    ret
.visitors: db FL_MOSS, FL_SWAN, FL_GOOSE, FL_COUSIN, FL_GRAN, FL_LANE, 0

; flag, walks finished at least, story, steps of it at least
Settlers:
    db FL_GOOSE, WALK_GOOSE, TALE_PELL, 8
    db FL_COUSIN, WALK_COUSIN, TALE_TAMSIN, 7
    db FL_GRAN, WALK_GRAN, TALE_BRAM, 9
    db FL_AT_HOME, 0, TALE_BRAM, 9
    db 0

; Zero set when Wick means to go up tonight: three letters have come, it is
; here, and it has not been yet.
StarDue:
    ld a, [wTales + TALE_WICK]
    cp LINE_TALE_END - LINE_TALE
    ret nz
    ld a, [wWalks]
    cp WALK_STAR
    jr c, .no
    ld a, [wMet]
    and a
    jr z, .no
    ld a, FL_AWAY
    jp FlagTest
.no
    or 1
    ret

; ---- left alone --------------------------------------------------------------

; Once a second in the walk. A turtle that nobody steers sits down, dozes off,
; and the evening goes on without it: the air darkens, small lights come out of
; the grass, and later a star falls now and then. Any button wakes it.
DEF DOZE_SIT EQU 20
DEF DOZE_SLEEP EQU 40
DEF DOZE_DUSK EQU 64
DEF DOZE_LIGHTS EQU 90
DEF DOZE_STARS EQU 130
DozeSecond:
    ld hl, wIdle
    ld a, [hl]
    inc a
    jr z, .late
    ld [hl], a
    cp DOZE_SIT
    jr z, .sit
    cp DOZE_SLEEP
    jr z, .sleep
    cp DOZE_DUSK
    jr z, .dusk
    cp DOZE_LIGHTS
    jr z, .lights
    cp DOZE_STARS
    jr c, .breath
.late
    ; A star about every half minute.
    call Random
    cp 9
    jr nc, .breath
    call FallingStar
.breath
    ld a, [wSleep]
    dec a
    ret nz
    ld a, [wIdle]
    and 3
    ret nz
    ld hl, wTemp         ; a small z, every four seconds
    ld a, SPR_ZED + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wX]
    add 10
    ld [hli], a
    ld a, [wX + 1]
    adc 0
    ld [hli], a
    xor a
    ld [hli], a
    ld a, [wLift]
    ld b, a
    ld a, [wY]
    sub 28
    sub b
    ld [hli], a
    ld a, 2
    ld [hli], a
    ld a, -4
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 36
    ld [hli], a
    ld [hl], 0
    jp SpawnEffect
.sit
    ld a, [wPose]
    cp POSE_SIT
    ret z
    ld a, 2
    ld [wSleep], a
    ld a, POSE_SIT
    jp SetPose
.sleep
    ld a, 1
    ld [wSleep], a
    ld a, FL_SLEPT
    jp FlagSet
.dusk
    ld a, 1
    jp Dusk
.lights
    ld a, [wWeather]
    and a
    ret nz
    ld a, W_LIGHTS
    ld [wWeather], a
    ret

; ---- sitting still ------------------------------------------------------------

; The next step of an event, or the choice of one. Each comes up once before
; any comes back.
IdleNext:
    ld a, [wIdlePtr + 1]
    and a
    jr nz, .step
    call Random
.six
    sub 6
    jr nc, .six
    add 6
    ld c, a
    ld a, [wIdleBag]
    cp %111111
    jr nz, .look
    xor a
    ld [wIdleBag], a
.look
    ld a, c
    ld hl, wIdleBag
    call BitTest
    jr z, .chosen
    inc c
    ld a, c
    cp 6
    jr nz, .look
    ld c, 0
    jr .look
.chosen
    ld a, c
    ld hl, wIdleBag
    call BitSet
    ld hl, IdleWet
    ld a, [wWater]
    and a
    jr nz, .list
    ld hl, IdleDry
.list
    ld b, 0
    add hl, bc
    add hl, bc
    ld a, [hli]
    ld [wIdlePtr], a
    ld a, [hl]
    ld [wIdlePtr + 1], a
.step
    ld hl, wIdlePtr
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [hli]          ; frames / 4 to the next step, 0 at the end
    and a
    jr nz, .go
    ld [wIdlePtr + 1], a
    call Random
    and 63
    add 100              ; seven to eleven seconds of quiet
    ld [wIdleWait], a
    ret
.go
    ld [wIdleWait], a
    ld a, [hli]
    cp $ff
    call nz, SoundEffect
    ld a, [hli]
    and a
    jr z, .calm
    ld [wRipple], a
.calm
    ld a, [hli]
    and a
    jr z, .done
    ld b, a
.each
    push bc
    ld de, wTemp
    ld a, [hli]          ; tile
    ld [de], a
    inc de
    ld a, [hli]          ; attributes
    ld [de], a
    inc de
    xor a
    ld [de], a
    inc de
    ld a, [wX]
    add [hl]
    ld [de], a
    inc hl
    inc de
    ld a, [wX + 1]
    adc [hl]
    ld [de], a
    inc hl
    inc de
    xor a
    ld [de], a
    inc de
    ld b, 6
.byte
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .byte
    push hl
    call SpawnEffect
    pop hl
    pop bc
    dec b
    jr nz, .each
.done
    ld a, l
    ld [wIdlePtr], a
    ld a, h
    ld [wIdlePtr + 1], a
    ret

MACRO moment ; frames to the next, sound, ripple, how many things
    db (\1) / 4, \2, \3, \4
ENDM
MACRO thing ; tile, attributes, dx, y, vx, vy, weight, life, kind
    db \1 + 1, \2
    dw \3
    db \4, \5, \6, \7, \8, \9
ENDM
DEF HUSHED EQU $ff

IdleWet: dw IdleFish, IdleDucks, IdleFarBell, IdleStar, IdleMoth, IdleGather
IdleDry: dw IdleLeaves, IdleMoth, IdleFarTrain, IdleStar, IdleGather, IdleHoot
IdleFish:
    moment 40, SFX_PLOP, 2, 1
    thing SPR_SPLASH, 0, 44, 104, 0, 0, 0, 10, 0
    moment 60, SFX_SKIP, 2, 1
    thing SPR_SPLASH, 0, 62, 102, 0, 0, 0, 10, 0
    db 0
IdleDucks:
    moment 200, SFX_QUACK, 1, 3
    thing SPR_DUCK, 0, 92, 92, -6, 0, 0, 220, F_WIDE | F_MIRROR
    thing SPR_DUCKLING, 0, 112, 92, -6, 0, 0, 220, F_MIRROR
    thing SPR_DUCKLING, 0, 124, 92, -6, 0, 0, 220, F_MIRROR
    moment 200, SFX_QUACK, 1, 0
    db 0
IdleFarBell:
    moment 90, SFX_FAR, 1, 1
    thing SPR_SPARK, 0, 50, 50, 0, 0, 0, 40, F_TWINKLE
    moment 100, SFX_FAR, 1, 1
    thing SPR_SPARK, 0, 50, 50, 0, 0, 0, 40, F_TWINKLE
    db 0
IdleStar:
    moment 80, SFX_METEOR, 0, 1
    thing SPR_METEOR, 0, 60, 6, -46, 27, 0, 9, F_WIDE
    db 0
; A moth looks at the turtle, sits on its nose, and remembers something.
IdleMoth:
    moment 80, HUSHED, 0, 1
    thing SPR_MOTH, 0, 50, 48, -5, 4, 0, 40, 0
    moment 80, HUSHED, 0, 1
    thing SPR_MOTH, $20, 25, 68, -3, 1, 0, 40, 0
    moment 120, SFX_TICK, 0, 1
    thing SPR_MOTH, 0, 10, 73, 0, 0, 0, 60, 0
    moment 120, SFX_TWINKLE, 0, 1
    thing SPR_MOTH, $20, 10, 73, 7, -6, 0, 60, 0
    db 0
IdleGather:
    moment 60, HUSHED, 0, 1
    thing SPR_SPARK, 0, -50, 60, 5, 2, 0, 100, F_TWINKLE | F_MIRROR
    moment 60, SFX_TWINKLE, 0, 1
    thing SPR_SPARK, 0, 46, 54, -5, 2, 0, 90, F_TWINKLE | F_MIRROR
    moment 120, HUSHED, 0, 1
    thing SPR_SPARK, 0, 8, 40, 0, 4, 0, 70, F_TWINKLE | F_MIRROR
    db 0
IdleLeaves:
    moment 50, SFX_RUSTLE, 0, 1
    thing SPR_LEAF, 0, 54, 44, -9, 4, 0, 90, 0
    moment 120, HUSHED, 0, 1
    thing SPR_LEAF, 0, 70, 36, -8, 5, 0, 90, 0
    db 0
IdleFarTrain:
    moment 80, SFX_FAR, 0, 0
    moment 200, SFX_TRAIN, 0, 3
    thing SPR_SPARK, 0, 90, 46, -12, 0, 0, 120, 0
    thing SPR_SPARK, 0, 100, 46, -12, 0, 0, 120, 0
    thing SPR_SPARK, 0, 110, 46, -12, 0, 0, 120, 0
    db 0
IdleHoot:
    moment 60, SFX_HOOT, 0, 1
    thing SPR_NOTE, 0, 60, 46, 0, -3, 0, 24, 0
    moment 90, SFX_HOOT, 0, 1
    thing SPR_NOTE, 0, 70, 42, 0, -3, 0, 24, 0
    db 0
