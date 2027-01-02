; Wick, a small light that keeps the walker company.
;
; The loop: read state into wObs, ask the policy for one tool call, check the
; call, carry it out, watch what happened, remember it. Select stops Wick at
; once and for good until Select is pressed again. Nothing in the story waits
; for Wick.
;
; The policy is a table of authored rules. It is not a learned model. Anything
; that fills the same contract can stand in its place:
;   in   wObs, OBS_SIZE bytes, read only
;   out  A = tool, B = argument
;   may  use any register and the story bank, and set carry to be asked again
;        in the next frame, when there is more to think about than fits in one

DEF T_FOLLOW EQU 0
DEF T_SAY EQU 1          ; argument: line
DEF T_LEAD EQU 2         ; argument: neighbour index
DEF T_HUM EQU 3          ; join the score while the walker rests
DEF T_GLOW EQU 4         ; brighten for a moment
DEF T_SETTLE EQU 5       ; land on the shell
DEF T_REMEMBER EQU 6     ; argument: fact
DEF TOOL_COUNT EQU 7

DEF WICK_ABSENT EQU 0
DEF WICK_HERE EQU 1
DEF WICK_RISING EQU 2    ; on its way up: drawn, and moved by the story

; Conditions the rule table may use
DEF C_ALWAYS EQU 0
DEF C_FIRST EQU 1        ; first walk ever
DEF C_SAME EQU 2         ; kept the same tune here as last time
DEF C_OTHER EQU 3        ; kept a different one
DEF C_HURRY EQU 4        ; hurried here for more than n seconds
DEF C_SLOWED EQU 5       ; hurried here last walk, not this one
DEF C_SAT EQU 6          ; sat here at least n seconds
DEF C_SEAT_HAD EQU 7     ; in the seat here, and card n came from it last walk
DEF C_SAT_NEW EQU 8      ; never stopped here last time
DEF C_TURNED EQU 9       ; turned back here
DEF C_ALL EQU 10         ; found everything here tonight
DEF C_ALWAYS_KEPT EQU 11 ; kept this tune on every walk, at least n of them
DEF C_MET EQU 12         ; how Wick joined: 1 by sitting, 2 by catching up
DEF C_IGNORED EQU 13     ; leads not followed on this walk
DEF C_STILL EQU 14       ; no input for n quarter seconds
DEF C_FLAG EQU 15        ; story flag n
DEF C_MISSED EQU 16      ; nothing found here, most of the way across
DEF C_SKIPPED EQU 17     ; kept nothing here last walk
DEF C_SEATED EQU 18      ; sitting now
DEF C_LEADABLE EQU 19    ; something new ahead, and the walker likes hints
DEF C_LONER EQU 20       ; over many walks, prefers to find things alone
DEF C_WALKS EQU 21       ; at least n walks finished
DEF C_NOTED EQU 22       ; fact n is in long memory
DEF C_ARRIVED EQU 23     ; less than n seconds in this place
DEF C_KEPT EQU 24        ; kept a tune here tonight
DEF C_RESTING EQU 25     ; seated now, for at least n seconds
DEF C_NIGHT EQU 26       ; the kind of evening is n
DEF C_BEGAN EQU 27       ; in the seat here, and this is how Wick first joined
DEF C_POSTED EQU 28      ; an old friend, and card n is in the album
DEF C_RUSHED EQU 29      ; never sat tonight, and found n cards at most
DEF C_MITTEN EQU 30      ; carries it: 1 knowing whose it is, 0 not
DEF C_RACING EQU 31      ; hurrying now, and for n seconds here
DEF C_FELL EQU 32        ; a star fell just now
DEF C_NTH EQU 33         ; this walk has a line of its own (PICKED)
DEF C_TALE EQU 34        ; a part of Wick's own story is due (PICKED)
DEF C_BENCH EQU 35       ; in the seat here, with at least n walks finished
DEF C_HAD EQU 36         ; card n was found on the walk before
DEF C_THEN EQU 37        ; story flag n was set on the walk before
DEF C_ENCORE EQU 38      ; this kind of evening, and not for the first time
DEF C_UNREAD EQU 39      ; left the letter last time, and has not folded it now

DEF C_SWAN EQU 40        ; it is there, and in the album: 0 no, 1 yes
DEF C_SETTLED EQU 41     ; at least n steps of Wick's own story told

DEF FACT_SITTER EQU 0
DEF FACT_RUNNER EQU 1
DEF FACT_LOOKER EQU 2

DEF ANY EQU $ff
DEF PICKED EQU $ff       ; as a line: the one the condition has picked
MACRO rule ; place, condition, value, tool, argument
    db \1, \2, \3, \4, \5
ENDM

DEF OBS_SIZE EQU 12
SECTION "Companion", WRAM0
wObs:
wObsPlace: db
wObsSeconds: db          ; in this place
wObsStill: db            ; quarter seconds without input
wObsPose: db
wObsFound: db            ; bits for the three cards here
wObsKept: db             ; 0, or 1 to 3
wObsLastKept: db         ; the same, one walk ago
wObsFar: db              ; quarter of the place reached, 0 to 3
wObsAhead: db            ; neighbour with something new, or $ff
wObsWords: db            ; lines left for this place
wObsIgnored: db
wObsWalks: db
wWick: db
wWickX: dw
wWickY: db
wWickTool: db            ; tool in progress
wWickArg: db
wWickClock: db           ; quarter seconds left for it
wWickGlow: db
wWickWords: db
wRuleAt: dw              ; where the rules go on next frame, 0 when none are open
wRuleLeft: db            ; how much thinking is left for this frame
wChoseAt: db             ; the frame on which something was chosen

wRejected: db            ; calls refused by the check, for tests
wTrace: ds 24            ; the last eight calls: tool, argument, outcome
wTraceAt: db
wPick: db                ; line chosen by a condition that picks its own

SECTION "Companion code", ROM0
; A new place: fresh words, no unfinished business.
CompanionArrive:
    ld a, $ff            ; nobody seen here yet
    ld [wObsAhead], a
    ld a, 3
    ld [wWickWords], a
    xor a
    ld [wWickTool], a
    ld [wWickClock], a
    ld [wWickGlow], a
    ld [wRuleAt + 1], a
    ld a, [wX]
    ld [wWickX], a
    ld a, [wX + 1]
    ld [wWickX + 1], a
    ld a, [wY]
    sub 40
    ld [wWickY], a
    ld a, [wMet]
    and a
    jr z, .store
    ld a, FL_AWAY        ; or up there for a while
    call FlagTest
    ld a, WICK_ABSENT
    jr nz, .store
    inc a
.store
    ld [wWick], a
    ret

; Runs from the play loop only, so conversations are never interrupted.
CompanionThink:
    ldh a, [hNew]
    bit PadSelect, a
    jp nz, CompanionToggle
    ld a, [wWick]
    and a
    ret z
    ld a, [wWickHome]
    and a
    ret nz
    ; Every other frame. The walker's reach is measured on the rest.
    ldh a, [hFrame]
    rra
    ret c
    ld a, [wRuleAt + 1]
    and a
    jr nz, CompanionDecide
    ldh a, [hFrame]
    and 15
    ret nz
    ld hl, wWickClock
    ld a, [hl]
    and a
    jr z, .decide
    dec [hl]
    jp CompanionWatch
.decide
    ld a, [wWickTool]
    and a
    call nz, CompanionSettle
    ; Look ahead on one beat, look around on the next and choose on the third, so
    ; none of them is a long frame.
    ldh a, [hFrame]
    and 63
    cp 32
    jp z, LookAhead
    cp 48
    jp z, Observe
    and a
    ret nz
    ld a, [wObsPlace]
    ld hl, wScene
    cp [hl]
    ret nz
    ld a, [wCaption]
    and a
    ret nz
    ld a, LOW(CompanionRules)
    ld [wRuleAt], a
    ld a, HIGH(CompanionRules)
    ld [wRuleAt + 1], a
    ret
; To choose and to act are two long steps, so they never share a frame. What was
; chosen waits in wRuleAt and wRuleLeft, marked by a page no rule is on. If
; anything came in between, it is dropped, because it may not be true any more.
DEF CHOSEN EQU 1
CompanionDecide:
    ldh a, [hBank]
    push af
    ld a, BANK(CompanionRules)
    call SetBank
    ld hl, wRuleAt + 1
    ld a, [hl]
    dec a
    jr z, .act
    call PolicyChoose
    jr c, .undecided
    ld hl, wRuleAt
    ld [hli], a
    ld [hl], CHOSEN
    inc hl
    ld [hl], b           ; wRuleLeft
    inc hl
    ldh a, [hFrame]
    ld [hl], a           ; wChoseAt
.undecided
    pop af
    jp SetBank
.act
    ld [hli], a
    ld b, [hl]
    inc hl
    ldh a, [hFrame]
    sub [hl]
    cp 2
    jr nz, .undecided
    ld a, [wRuleAt]
    call ToolCheck
    call ToolRun
    jr .undecided

; Select: stop now. Words leave the screen and the light goes in.
CompanionToggle:
    ld a, [wWick]
    and a
    ret z
    ld hl, wWickHome
    ld a, [hl]
    xor 1
    ld [hl], a
    jr z, .out
    xor a
    ld [wWickTool], a
    ld [wWickClock], a
    ld [wWickGlow], a
    ld [wRuleAt + 1], a
    call SoundHum
    ld a, [wCaption]
    and a
    jr z, .hushed
    ld a, 1
    ld [wCaption], a
.hushed
    ld a, SFX_HUSH
    jp SoundEffect
.out
    ld a, SFX_TWINKLE
    jp SoundEffect

Observe:
    ld a, [wScene]
    ld [wObsPlace], a
    ld e, a
    ld d, 0
    ld a, [wPlaceSeconds]
    ld [wObsSeconds], a
    ld a, [wStill]
    swap a
    and 15
    ld [wObsStill], a
    ld a, [wPose]
    ld [wObsPose], a
    ld a, [wScene]
    call CardsHere
    ld [wObsFound], a
    ld hl, wKept
    add hl, de
    ld a, [hl]
    ld [wObsKept], a
    ld hl, wLastKept
    add hl, de
    ld a, [hl]
    ld [wObsLastKept], a
    ld a, [wX + 1]
    ld [wObsFar], a
    ld a, [wWickWords]
    ld [wObsWords], a
    ld a, [wIgnored]
    ld [wObsIgnored], a
    ld a, [wWalks]
    ld [wObsWalks], a
    ret

; A = place. Returns A = found bits for its three cards. Keeps DE.
CardsHere:
    push de
    ld e, a
    add a
    add e
    ld c, a              ; first card
    xor a
    ld d, a
    ld b, 3
    ld e, 1
.each
    push bc
    ld a, c
    ld hl, wCards
    call BitTest
    pop bc
    jr z, .next
    ld a, d
    or e
    ld d, a
.next
    sla e
    inc c
    dec b
    jr nz, .each
    ld a, d
    pop de
    ret

LookAhead:
    call NewAhead
    ld [wObsAhead], a
    ret

; The first neighbour to the east, 60 to 320 pixels off, whose card is new.
NewAhead:
    ld a, [wActorCount]
    and a
    jr z, .none
    ld b, a
    ld c, 0
    ld hl, wActors
.actor
    push bc
    push hl
    call ActorShown
    jr c, .next
    ld a, [wX]
    ld e, a
    ld a, [wX + 1]
    ld d, a
    ld a, [hli]
    sub e
    ld e, a
    ld a, [hl]
    sbc d
    jr c, .next
    cp 2
    jr nc, .next
    and a
    jr nz, .far
    ld a, e
    cp 60
    jr c, .next
.far
    ld de, 7
    add hl, de
    ld a, [hl]           ; card this neighbour holds, $ff for none
    cp $ff
    jr z, .next
    ld hl, wCards
    call BitTest
    jr nz, .next
    pop hl
    pop bc
    ld a, c
    ret
.next
    pop hl
    ld de, ACTOR_SIZE
    add hl, de
    pop bc
    inc c
    dec b
    jr nz, .actor
.none
    ld a, $ff
    ret

; Policy entry. Swap this one jump to try another policy.
PolicyChoose:
    jp PolicyRules

; First rule that holds and would still do something. A few each frame: to work
; out a condition counts three, and to pass over another place's rule one.
DEF THINKING EQU 7
PolicyRules:
    ld hl, wRuleAt
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, THINKING
    ld [wRuleLeft], a
.rule
    ld a, [wRuleLeft]
    dec a
    bit 7, a
    jr nz, .later
    ld [wRuleLeft], a
    ld a, [hli]
    cp $fe
    jr z, .nothing
    ld b, a
    ld a, [hli]
    ld c, a              ; condition
    ld a, [hli]
    ld d, a              ; value
    ld a, b
    cp ANY
    jr z, .here
    ld a, [wObsPlace]
    cp b
    jr nz, .elsewhere
.here
    push hl
    ld a, [wRuleLeft]
    sub 2
    ld [wRuleLeft], a
    call Condition
    jr z, .skip
    pop hl
    push hl
    ld a, [hli]
    ld b, [hl]
    cp T_SAY
    jr nz, .fits
    ; Lines are said once a walk, and not past the allowance.
    ld a, [wSleep]       ; nobody talks over a sleeping turtle
    dec a
    jr z, .skip
    ld a, [wObsWords]
    and a
    jr z, .skip
    ld a, b
    cp PICKED
    jr nz, .line
    ld a, [wPick]
.line
    ld c, a
    ld hl, wWickAge
    call AgeIn
    ld b, c
    jr c, .skip          ; and after that they rest
    ld a, T_SAY
.fits
    cp T_REMEMBER
    jr nz, .plain
    ld a, b
    ld hl, wFacts
    push bc
    call BitTest
    pop bc
    jr nz, .skip
    ld a, T_REMEMBER
.plain
    cp T_LEAD
    jr nz, .chosen
    ld hl, wObsAhead
    ld b, [hl]
.chosen
    pop hl
    and a
    ret
.later
    ld a, l
    ld [wRuleAt], a
    ld a, h
    ld [wRuleAt + 1], a
    scf
    ret
.skip
    pop hl
.elsewhere
    inc hl
    inc hl
    jp .rule
.nothing
    xor a
    ld b, a
    ret

; C = condition, D = value. Zero clear when it holds.
Condition:
    ld a, c
    add a
    ld c, a
    ld b, 0
    ld hl, Conditions
    add hl, bc
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wObsPlace]
    ld c, a              ; BC = place, for the per-place lists
    jp hl
Conditions:
    dw Yes, IsFirst, IsSame, IsOther, IsHurry, IsSlowed, IsSat, IsSeatHad
    dw IsSatNew, IsTurned, IsAll, IsAlways, IsMet, IsIgnored, IsStill, IsFlag
    dw IsMissed, IsSkipped, IsSeated, IsLeadable, IsLoner, IsWalks, IsNoted
    dw IsArrived, IsKept, IsResting, IsNight, IsBegan, IsPosted, IsRushed, IsMitten
    dw IsRacing, IsFell, IsNth, IsTale, IsBench, IsHad, IsThen, IsEncore, IsUnread
    dw IsSwan, IsSettled
Yes:
    or 1
    ret
No:
    xor a
    ret

AtLeast:                 ; A >= D
    cp d
    jr nc, Yes
    jr No
IsFirst:
    ld a, [wObsWalks]
    and a
    jr z, Yes
    jr No
IsSame:
    ld a, [wObsKept]
    and a
    ret z
    ld b, a
    ld a, [wObsLastKept]
    cp b
    jr z, Yes
    jr No
IsOther:
    ld a, [wObsKept]
    and a
    ret z
    ld b, a
    ld a, [wObsLastKept]
    and a
    ret z
    cp b
    jr nz, Yes
    jr No
IsHurry:
    ld hl, wHurried
    add hl, bc
    ld a, [hl]
    jr AtLeast
IsSlowed:
    ld hl, wLastHurried
    add hl, bc
    ld a, [hl]
    cp d
    jr c, No
    ld hl, wHurried
    add hl, bc
    ld a, [hl]
    cp 2
    jr c, Yes
    jr No
IsSat:
    ld hl, wSat
    add hl, bc
    ld a, [hl]
    jr AtLeast
; On the seat of this place itself, not just on the ground near it.
InSeat:
    ld a, [wPose]
    cp POSE_SIT
    jr nz, .no
    ld a, [wSeat]
    and a
    ret
.no
    xor a
    ret
IsBench:
    call InSeat
    ret z
    ld a, [wObsPlace]
    cp P_HOUSE
    jp nz, IsWalks
    ld a, [wX + 1]       ; not in the last seat: the song is about to begin
    cp 2
    jp c, IsWalks
    jp No
; The line for this very walk, if there is one.
IsNth:
    ld a, [wObsWalks]
    cp NTH_COUNT
    jp nc, No
    ld hl, NthLines
    call .pick
    inc a
    ret
.pick
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld a, [hl]
    ld [wPick], a
    ret
; The next part of Wick's own story, one each evening and none too early.
IsTale:
    ld a, [wTales + TALE_WICK]
    cp LINE_TALE_END - LINE_TALE
    jp nc, No
    push af
    add LINE_TALE
    ld [wPick], a
    ld a, FL_LIGHT_TALE
    call FlagTest
    pop bc
    jp nz, No
    ld a, b
    ld hl, TaleFrom
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld d, [hl]
    jp IsWalks
IsSettled:
    ld a, [wTales + TALE_WICK]
    jp AtLeast
IsThen:
    ld a, d
    ld hl, wLastFlags
    jp BitTest
IsSwan:
    ld a, FL_SWAN
    call FlagTest
    ret z
    ld a, [wAlbumMore]
    and 1 << (CARD_SWAN - 24)
    cp d
    jp z, Yes
    jp No
IsUnread:
    ld a, FL_BOAT
    call FlagTest
    jp nz, No
    ld a, FL_BOAT        ; it may have been folded later on that walk
    ld hl, wLastFlags
    call BitTest
    jp nz, No
    ld a, FL_LET_LIE - FLAGS_FIRST
    ld hl, wLastMore
    jp BitTest
IsEncore:
    ld a, [wObsWalks]
    cp 6
    jp nc, IsNight
    jp No
IsSeatHad:
    call InSeat
    ret z
IsHad:
    ld a, d
    ld hl, wLastCards
    jp BitTest
IsBegan:
    call InSeat
    ret z
    ld a, [wOrigin]
    cp d
    jp z, Yes
    jp No
IsPosted:
    ld a, [wMet]
    cp 3
    jp nz, No
    ld a, d
    ld hl, wAlbum
    jp BitTest
; How many cards tonight? Counts down from one more than is allowed.
IsRushed:
    ld a, [wMet]
    cp 2
    jp nz, No
    ld hl, wSat
    ld b, 6
    xor a
.sat
    or [hl]
    inc hl
    dec b
    jr nz, .sat
    and a
    jp nz, No
    inc d
    ld hl, wCards
    ld b, 3
.byte
    ld a, [hli]
.bit
    srl a
    jr nc, .clear
    dec d
    jp z, No
.clear
    and a
    jr nz, .bit
    dec b
    jr nz, .byte
    jp Yes
; Whose mitten? Known from tonight, or from any walk before.
IsMitten:
    ld a, FL_MITTEN
    call FlagTest
    ret z
    push de
    ld a, FL_BRAM
    call FlagTest
    jr nz, .known
    ld hl, wEverFlags
    ld a, FL_BRAM
    call BitTest
    jr nz, .known
    ld hl, wEverFlags
    ld a, FL_RETURNED
    call BitTest
    jr nz, .known
    ld a, CARD_PAIR
    ld hl, wAlbum
    call BitTest
    jr nz, .known
    pop de
    ld a, d
    xor 1
    ret
.known
    pop de
    ld a, d
    and a
    ret
IsRacing:
    ld a, [wPose]
    cp POSE_HURRY
    jp nz, No
    jp IsHurry
IsFell:
    ld a, [wStarAge]
    and a
    ret
IsSatNew:
    ld a, [wObsWalks]
    and a
    ret z
    ld a, c              ; everybody has sat on the jetty, with Nan
    cp P_HOUSE
    ret z
    ld hl, wLastSat
    add hl, bc
    ld a, [hl]
    and a
    jp nz, No
    jp IsSat
IsTurned:
    ld hl, wTurned
    add hl, bc
    ld a, [hl]
    and a
    ret
IsAll:
    ld a, [wObsFound]
    cp 7
    jp z, Yes
    jp No
IsAlways:
    ld a, [wObsKept]
    and a
    ret z
    ld hl, wTimes - 1
    add l
    ld l, a
    ld a, 0
    adc h
    ld h, a
    add hl, bc
    add hl, bc
    add hl, bc
    ld a, [wObsWalks]
    cp [hl]
    jp nz, No
    jp AtLeast
IsMet:
    ld a, [wMet]
    cp d
    jp z, Yes
    jp No
IsIgnored:
    ld a, [wObsIgnored]
    jp AtLeast
IsStill:
    ld a, [wObsStill]
    jp AtLeast
IsFlag:
    ld a, d
    jp FlagTest
IsMissed:
    ld a, [wObsFound]
    and a
    jp nz, No
    ld a, [wObsFar]
    cp 3
    jp nc, Yes
    jp No
IsSkipped:
    ld a, [wObsWalks]
    and a
    ret z
    ld a, [wObsKept]
    ld b, a
    ld a, [wObsLastKept]
    or b
    jp z, Yes
    jp No
IsSeated:
    ld a, [wObsPose]
    cp POSE_SIT
    jp z, Yes
    jp No
IsLeadable:
    ld a, [wObsAhead]
    cp $ff
    jp z, No
    ld a, [wObsIgnored]
    cp 2
    jp nc, No
    call IsLoner
    jp nz, No
    jp Yes
IsLoner:
    ; Three more leads ignored than taken, over every walk so far.
    ld a, [wEverFollowed]
    add 3
    ld b, a
    ld a, [wEverIgnored]
    cp b
    jp nc, Yes
    jp No
IsWalks:
    ld a, [wObsWalks]
    jp AtLeast
; A habit: in long memory, on the last walk too, and not plain to see here
; tonight already.
IsNoted:
    push de
    push bc
    ld a, d
    and a                ; FACT_SITTER
    ld hl, wLastSat
    jr z, .last
    ld hl, wLastHurried
.last
    ld b, 6
    ld c, 0
.most
    ld a, [hli]
    cp c
    jr c, .less
    ld c, a
.less
    dec b
    jr nz, .most
    ld a, c
    pop bc
    pop de
    cp 8
    jp c, No
    ld a, d
    and a
    ld hl, wSat
    jr z, .tonight
    ld hl, wHurried
.tonight
    add hl, bc
    ld a, [hl]
    and a
    jp nz, No
    ld a, d
    ld hl, wFacts
    jp BitTest
IsArrived:
    ld a, [wObsSeconds]
    cp d
    jp c, Yes
    jp No
IsNight:
    ld a, [wNight]
    cp d
    jp z, Yes
    jp No
IsResting:
    ; The seat counts frames. Sixty-four of them will do for a second.
    ld a, [wPose]
    cp POSE_SIT
    jp nz, No
    ld a, [wSitTime]
    rlca
    rlca
    and 3
    ld b, a
    ld a, [wSitTime + 1]
    add a
    add a
    or b
    jp AtLeast
IsKept:
    ld a, [wObsKept]
    and a
    ret

; A = tool, B = argument. Anything outside the catalogue, or out of place,
; becomes T_FOLLOW and is counted.
ToolCheck:
    cp TOOL_COUNT
    jr nc, .refuse
    ld c, a
    cp T_SAY
    jr z, .say
    cp T_LEAD
    jr z, .lead
    cp T_HUM
    jr z, .seated
    cp T_SETTLE
    jr z, .seated
    cp T_REMEMBER
    ret nz
    ld a, b
    cp 8
    jr nc, .refuse
    ld a, c
    ret
.seated
    ld a, [wPose]
    cp POSE_SIT
    jr nz, .refuse
    ld a, c
    ret
.say
    ld a, b
    cp LINE_COUNT
    jr nc, .refuse
    ld a, [wWickWords]
    and a
    jr z, .refuse
    ld a, c
    ret
.lead
    ld a, [wActorCount]
    dec a
    cp b
    jr c, .refuse
    ld a, [wIgnored]
    cp 2
    jr nc, .refuse
    ld a, c
    ret
.refuse
    ld hl, wRejected
    inc [hl]
    xor a
    ld b, a
    ret

ToolRun:
    ld [wWickTool], a
    ld c, a
    ld a, b
    ld [wWickArg], a
    ld a, c
    and a
    ret z
    ld d, 0
    call Trace
    ld a, c
    dec a
    jr z, .say
    dec a
    jr z, .lead
    dec a
    jr z, .hum
    dec a
    jr z, .glow
    dec a
    jr z, .settle
    ; remember
    ld a, [wWickArg]
    ld hl, wFacts
    call BitSet
    ld a, 1
    ld [wWickClock], a
    ret
.say
    ld hl, wWickWords
    dec [hl]
    ld a, [wWickArg]
    cp LINE_QUIET
    jr nz, .more
    ld [hl], 0           ; a light that says it will be quiet is quiet
.more
    push af
    ld hl, wWickAge
    call AgeIn
    ld [hl], b
    pop af
    push af
    sub LINE_TALE        ; its own story goes on by one step
    cp LINE_TALE_END - LINE_TALE
    jr nc, .told
    ld hl, wTales + TALE_WICK
    inc [hl]
    ld a, FL_LIGHT_TALE
    call FlagSet
.told
    pop af
    ld l, a
    ld h, 0
    add hl, hl
    ld de, CompanionLines
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call CaptionSoon
    ld a, 16
    ld [wWickClock], a
    ld a, 60
    ld [wWickGlow], a
    ld a, SFX_TWINKLE
    jp SoundEffect
.lead
    ld a, 30
    ld [wWickClock], a
    ld [wWickGlow], a
    ret
.hum
    ld a, 40
    ld [wWickClock], a
    ld a, 1
    jp SoundHum
.glow
    ld a, 120
    ld [wWickGlow], a
    ld a, 8
    ld [wWickClock], a
    ret
.settle                  ; lands on the shell and hums on from there
    ld a, 255
    ld [wWickClock], a
    ld a, 1
    jp SoundHum

; Watch the tool in progress. Called every quarter second.
CompanionWatch:
    ld a, [wWickTool]
    cp T_LEAD
    jr z, .lead
    cp T_HUM
    jr z, .rest
    cp T_SETTLE
    ret nz
.rest
    ld a, [wPose]
    cp POSE_SIT
    ret z
    xor a
    ld [wWickClock], a
    ret
.lead
    ; Followed as soon as the walker stands near the neighbour.
    ld a, [wWickArg]
    inc a
    ld b, a
    ld a, [wPrompt]
    cp b
    ret nz
    ld hl, wEverFollowed
    call Bump
    ld hl, wFollowed
    call Bump
    xor a
    ld [wWickClock], a
    ld [wWickTool], a
    ld c, T_LEAD
    ld d, 1
    jp Trace

; The time for a tool ran out.
CompanionSettle:
    cp T_HUM
    jr z, .quiet
    cp T_SETTLE
    jr nz, .notHum
.quiet
    xor a
    call SoundHum
.notHum
    ld a, [wWickTool]
    cp T_LEAD
    jr nz, .done
    call CompanionWatch  ; there at the very last moment is there
    ld a, [wWickTool]
    and a
    ret z
    ld hl, wEverIgnored
    call Bump
    ld hl, wIgnored
    call Bump
    ld c, T_LEAD
    ld d, 2
    call Trace
.done
    xor a
    ld [wWickTool], a
    ret

Bump:
    inc [hl]
    ret nz
    dec [hl]
    ret

; C = tool, D = outcome: 0 begun, 1 followed, 2 ignored.
Trace:
    push bc
    ld a, [wTraceAt]
    ld e, a
    add 3
    cp 24
    jr c, .store
    xor a
.store
    ld [wTraceAt], a
    ld a, d
    ld d, 0
    ld hl, wTrace
    add hl, de
    ld [hl], c
    inc hl
    ld b, a
    ld a, [wWickArg]
    ld [hli], a
    ld [hl], b
    pop bc
    ret

; ---- the light itself -------------------------------------------------------

CompanionMove:
    ld a, [wWick]
    cp WICK_HERE
    ret nz
    ld a, [wFlat]
    and a
    ret nz
    ld hl, wWickGlow
    ld a, [hl]
    and a
    jr z, .dim
    dec [hl]
.dim
    ; Where to be: behind the shoulder, over a find, or on the shell.
    ld a, [wX]
    ld l, a
    ld a, [wX + 1]
    ld h, a
    ld a, [wLift]
    ld b, a
    ld a, [wY]
    sub b
    sub 40
    ld b, a
    ld a, [wWickTool]
    cp T_LEAD
    jr z, .lead
    cp T_SETTLE
    jr z, .settle
    ld de, -18
    ld a, [wFace]
    and a
    jr z, .behind
    ld de, 18
.behind
    add hl, de
    jr .bob
.settle
    ld de, -3
    add hl, de
    ld a, b
    add 17
    ld b, a
    jr .go
.lead
    ld a, [wWickArg]
    ld c, a
    push bc
    ld hl, wActors
    ld de, ACTOR_SIZE
    inc c
.find
    dec c
    jr z, .found
    add hl, de
    jr .find
.found
    ld a, [hli]
    ld h, [hl]
    ld l, a
    pop bc
.bob
    ld a, [wPrompt]
    and a
    jr z, .free
    ld a, b              ; higher, clear of the button over the walker
    sub 14
    ld b, a
.free
    ldh a, [hFrame]
    add a
    ld e, a
    ld d, HIGH(SwayTables) + 1
    ld a, [de]
    add b
    ld b, a
    ld a, [wPaperY]      ; and over a tall sheet, not on its first line
    sub 16
    cp b
    jr nc, .go
    ld b, a
.go
    ; Close a sixteenth of the distance each frame.
    ld a, [wWickX]
    ld e, a
    ld a, [wWickX + 1]
    ld d, a
    ld a, l
    sub e
    ld l, a
    ld a, h
    sbc d
    ld h, a
    REPT 4
        sra h
        rr l
    ENDR
    ; Round away from zero so it always arrives.
    ld a, h
    or l
    jr z, .rows
    bit 7, h
    jr nz, .west
    ld a, h
    and a
    jr nz, .cap
    ld a, l
    cp 3
    jr c, .move
.cap
    ld hl, 3
    jr .move
.west
    ld a, h
    inc a
    jr nz, .capWest
    ld a, l
    cp -3
    jr nc, .move
.capWest
    ld hl, -3
.move
    add hl, de
    ld a, l
    ld [wWickX], a
    ld a, h
    ld [wWickX + 1], a
.rows
    ld hl, wWickY
    ld a, b
    sub [hl]
    ret z
    sra a
    sra a
    sra a
    jr nz, .step
    ldh a, [hFrame]
    and 3
    ret nz
    ld a, b
    cp [hl]
    ld a, 1
    jr nc, .step
    ld a, -1
.step
    add [hl]
    ld [hl], a
    ret

DrawWick:
    ld a, [wWick]
    and a
    ret z
    ld a, [wWickHome]
    and a
    ret nz
    ld hl, wWickX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call ToScreen
    ret c
    ld a, c
    add 4
    ld c, a
    ld a, [wWickY]
    add 16
    ld b, a
    ld d, SPR_WICK
    ld a, [wWickGlow]
    and a
    jr z, .dim
    bit 3, a
    jr z, .dim
    ld d, SPR_WICK_BRIGHT
.dim
    ld e, 0
    push bc
    call PutThin
    pop bc
    call MirrorRow
    ret c
    call SwayAt
    ld d, SPR_WICK
    ld e, $40
    jp PutThin
