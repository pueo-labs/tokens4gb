; The evening: title, the walk, the song, the album.
SECTION "Game state", WRAM0
wScene: db
wFarX: dw
wNear: db
wPlaceSeconds: db
wSecond: db
wGateDone: db
wSitDone: db             ; a bit for each neighbour whose seat has been used
wOver: db
wCardNow: db
wTicks: dw
wPage: db
wBackX: dw
wBackFace: db
wMenuNow: db             ; open the title's list at once
wPageKept: dw            ; the song page: whose tunes, whose steps
wPageLifts: dw
wPageTonight: db
wPageRow: db
wPageMark: db            ; row with the quaver, 0 for none
wPageSolo: db            ; row playing alone, 0 for the whole song
wSpent: db               ; a bit for each neighbour with nothing more to say
wNight: db               ; 0 on the first walk, then 1 to 5 in turn
wText: ds 64
wSkips: db
wGame: ds 5
wGameRound: db
wGameAt: db
wGamePhase: db           ; 1 when it is the player's turn

SECTION "Game", ROM0
Game:
    xor a
    ld [wOver], a
    far_call TitleScreen
    call Walk
    jr Game

; Forget the walk in progress, never the long memory.
WalkClear:
    ld hl, wWalk
    ld b, wWalkOld - wWalk
    xor a
.byte
    ld [hli], a
    dec b
    jr nz, .byte
    ld hl, wMore
    ld b, MORE_SIZE
.more
    ld [hli], a
    dec b
    jr nz, .more
    ld hl, wSaid
    ld b, SAID_SIZE
.said
    ld [hli], a
    dec b
    jr nz, .said
    inc a
    ld [wUnderway], a
    ; After the first walk, Wick is waiting at the ferry.
    ld a, [wWalks]
    and a
    ret z
    ld a, 3
    ld [wMet], a
    ret

; ---- the walk ---------------------------------------------------------------

Walk:
    ld a, [wAtPlace]
    call EnterPlace
.loop
    ld a, 1
    ldh [hCount], a
    call PlayTick
    call WorldFrame
    ld a, [wOver]
    and a
    jr nz, .over
    call WestEdge
    jr nc, .onward
    xor a
    ldh [hCount], a
    call CaptionDrop
    call FadeOut
    call PlaceBefore
    ld [wAtPlace], a
    ld a, 1
    ld [wFromEast], a
    jr Walk
.onward
    ; the east edge leads on
    ld a, [wScene]
    cp P_HOUSE
    jr z, .loop
    ld a, [wPlaceWidth]
    sub 10
    ld b, a
    ld a, [wPlaceWidth + 1]
    sbc 0
    ld c, a
    ld a, [wX]
    sub b
    ld a, [wX + 1]
    sbc c
    jr c, .loop
    xor a
    ldh [hCount], a
    call CaptionDrop
    call FadeOut
    call NextPlace
    ld [wAtPlace], a
    jr Walk
.over
    xor a
    ldh [hCount], a
    ret

; Every place can be walked back out of: push at the west edge for a moment.
; Carry set when it is time to go.
WestEdge:
    ld a, [wScene]
    and a
    ret z                ; the ferry is where the path begins
    ld hl, wEdge
    ld a, [wX + 1]
    and a
    jr nz, .away
    ld a, [wX]
    cp 16
    jr nc, .away
    ldh a, [hHeld]
    and 1 << PadLeft     ; clears carry too
    jr z, .away
    inc [hl]
    ld a, [hl]
    cp 20
    ccf
    ret nc
.away
    ld [hl], 0
    ret

; The one before it, on the same road. Returns A.
PlaceBefore:
    ld a, FL_LANE
    call FlagTest
    ld hl, .road
    jr z, .next
    ld hl, .lane
.next
    ld a, [wAtPlace]
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld a, [hl]
    ret
.road: db P_FERRY, P_FERRY, P_REEDS, P_HALT, P_ORCHARD, P_HILL
.lane: db P_FERRY, P_FERRY, P_ORCHARD, P_REEDS, P_HALT, P_HILL

; The next place on the way. The sign among the reeds may put the orchard first.
NextPlace:
    ld a, FL_LANE
    call FlagTest
    ld hl, .road
    jr z, .next
    ld hl, .lane
.next
    ld a, [wAtPlace]
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld a, [hl]
    ret
.road: db P_REEDS, P_HALT, P_ORCHARD, P_HILL, P_HOUSE
.lane: db P_REEDS, P_ORCHARD, P_HILL, P_HALT, P_HOUSE

; A = place. Returns A = its turn on tonight's way, 0 to 5. Keeps BC.
PlaceTurn:
    cp P_HALT
    jr z, .two
    cp P_ORCHARD
    ret nz
.two
    push bc
    ld b, a
    ld a, FL_LANE
    push bc
    call FlagTest
    pop bc
    ld a, b
    pop bc
    ret z
    xor P_HALT ^ P_ORCHARD
    ret

; A = place
EnterPlace:
    push af
    call LoadPlace
    pop af
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    ld a, [wScene]
    add a
    ld e, a
    ld d, 0
    ld hl, StoryPlaces
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ; song, start x, gate x, gate script, then neighbours
    ld a, [hli]
    push af
    ld a, [hli]
    ld c, a
    ld a, [hli]
    ld b, a
    ld a, [hli]
    ld [wGateAt], a
    ld a, [hli]
    ld [wGateAt + 1], a
    ld a, [hli]
    ld [wGateScript], a
    ld a, [hli]
    ld [wGateScript + 1], a
    ld a, [hli]
    ld [wActorCount], a
    push bc
    and a
    jr z, .empty
    ld b, a
    ld de, wActors
.actor
    ld c, 9
.field
    ld a, [hli]
    ld [de], a
    inc de
    dec c
    jr nz, .field
    push hl
    push bc
    push de
    ; row from the ground under it
    ld h, d
    ld l, e
    ld bc, -9
    add hl, bc
    ld a, [hli]
    ld c, a
    ld a, [hli]
    ld b, a
    push hl
    ld a, [wX]
    ld e, a
    ld a, [wX + 1]
    ld d, a
    push de
    ld a, c
    ld [wX], a
    ld a, b
    ld [wX + 1], a
    call GroundLine
    pop de
    ld b, a
    ld a, e
    ld [wX], a
    ld a, d
    ld [wX + 1], a
    pop hl
    ld a, b
    sub [hl]
    pop de
    ld [de], a
    inc de
    pop bc
    pop hl
    dec b
    jr nz, .actor
.empty
    pop hl
    ld a, l
    ld [wFarX], a
    ld a, h
    ld [wFarX + 1], a
    ld a, [wFromEast]
    and a
    jr z, .west
    ld a, $20
    ld [wFace], a
    ld a, [wPlaceWidth]
    sub 30
    ld l, a
    ld [wFarX], a
    ld a, [wPlaceWidth + 1]
    sbc 0
    ld h, a
    ld [wFarX + 1], a
.west
    call PlaceWalker
    call CompanionArrive
    xor a
    ld [wPlaceSeconds], a
    ld [wSecond], a
    ld [wSitDone], a
    ld [wIdle], a
    ld [wSleep], a
    ld [wEdge], a
    ld [wStarAge], a
    ld [wStill], a
    ld [wFrozen], a
    call SoundSeat
    xor a
    call SoundHum
    ; Nothing waits at a gate for somebody who comes from behind it.
    ld hl, wFromEast
    ld a, [hl]
    ld [wGateDone], a
    ld [hl], 0
    far_call Tonight
    call SaveStore
    pop af
    call SoundPlay
    far_call PromptsSettle
    ; name the place
    ld a, BANK(PlaceNames)
    call SetBank
    ld a, [wScene]
    add a
    ld e, a
    ld d, 0
    ld hl, PlaceNames
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ; On the very first evening the plate says how to walk.
    ld a, [wScene]
    ld b, a
    ld a, [wWalks]
    or b
    jr nz, .plate
    ld hl, FirstPlate
.plate
    call CaptionShow
    ld a, 130
    ld [wCaption], a
    pop af
    call SetBank
    jp FadeIn

PlayTick:
    call Waking
    ld hl, wHello
    ld a, [hl]
    and a
    call nz, HelloTick
    ldh a, [hNew]
    bit PadStart, a
    jr z, .walk
    far_call PauseMenu
    ret
.walk
    ; Down by the swing means the seat of the swing, not the grass.
    bit PadDown, a
    jr z, .step
    ld a, [wNearCard]
    cp CARD_SWING
    jr nz, .step
    ld a, [wPrompt]
    and a
    jr nz, .greet
.step
    call WalkerTick
    call SitTick
    call CaptionTick
    call CompanionThink
    ldh a, [hFrame]      ; on the frames between two thoughts
    rra
    call c, FindNear
    ld hl, wSecond
    inc [hl]
    ld a, [hl]
    cp 60
    jr c, .same
    ld [hl], 0
    call SecondTick
.same
    call GateTick
    ldh a, [hNew]
    bit PadA, a
    ret z
    ld a, [wPrompt]
    and a
    jr z, .open
    ld a, [wNearKind]
    bit 6, a
    jr z, .greet
    ld a, POSE_SIT
    jp SetPose
.greet
    ld a, [wPrompt]
    call ActorScript
    push hl
    call StandBeside
    pop hl
    jp RunScript
.open
    ld a, [wTrainOn]
    and a
    jr z, Hello
    ld hl, ScriptWave
    call SpeakHere
    jp RunScript

; A with nobody near. The turtle hums the note the music is on, the water
; listens, and a light that is there answers a moment later.
Hello:
    ld hl, wHello
    ld a, [hl]
    and a
    ret nz
    ld [hl], 50
    call StepNote
    ld a, [wVoices + N_SIZE + N_NOTE]
    and a
    jr z, .still
    add 12
    cp 72
    jr c, .sing
    sub 12
.sing
    ld [wStep], a
.still
    ld a, [wWater]
    and a
    ret z
    ld hl, wRipple
    ld a, [hl]
    and a
    ret nz
    inc [hl]
    ret
HelloTick:
    dec [hl]
    ld a, [hl]
    cp 24
    ret nz
    ld a, [wWick]
    and a
    ret z
    ld a, [wWickHome]
    and a
    ret nz
    ld a, 40
    ld [wWickGlow], a
    ld a, SFX_TWINKLE
    jp SoundEffect

; Any button ends a doze. The press that wakes the turtle does nothing else.
Waking:
    ldh a, [hHeld]
    and a
    ret z
    xor a
    ld [wIdle], a
    ld hl, wSleep
    cp [hl]
    ret z
    ld [hl], a
    ldh [hNew], a
    ; Whoever nodded off at the end of the jetty gets up again. The last song
    ; begins only for somebody who sat down to hear it.
    call AtJetty
    jr c, .ashore
    xor a
    call SetPose
.ashore
    ld a, [wDusk]
    and a
    ret z
    xor a
    jp Dusk

; Carry clear at the far end of the last place, past the front door.
AtJetty:
    ld a, [wScene]
    cp P_HOUSE
    ret c
    ld a, [wX + 1]
    cp HIGH(600)
    ret

; A = neighbour plus one. Returns HL = script, and points wSpeakX at it.
ActorScript:
    ld hl, wActors - ACTOR_SIZE
    ld de, ACTOR_SIZE
.find
    add hl, de
    dec a
    jr nz, .find
    ld a, [hli]
    ld [wSpeakX], a
    ld a, [hli]
    ld [wSpeakX + 1], a
    ld de, 4
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ret

; Nobody talks from on top of somebody. Back off to arm's length, then face
; whoever it is.
StandBeside:
    ld a, [wNearBody]
    cp 33
    jr nz, .face
    ld a, 1
    ld [wFrozen], a
    xor a
    ld [wPrompt], a
    ld c, 18
.step
    call .gap
    jr nz, .face         ; far more than an arm
    ld a, e
    cp 18
    jr nc, .face
    push bc
    ld hl, wX
    ld a, [wFace]
    and a
    jr nz, .east
    ld a, [hl]
    sub 1
    ld [hli], a
    jr nc, .moved
    dec [hl]
    jr .moved
.east
    inc [hl]
    jr nz, .moved
    inc hl
    inc [hl]
.moved
    ld a, c
    bit 2, a
    ld a, SPR_STEP1
    jr nz, .foot
    ld a, SPR_STEP2
.foot
    ld [wPoseFrame], a
    call WorldFrame
    pop bc
    dec c
    jr nz, .step
.face
    call .gap
    ld a, SPR_STAND
    ld [wPoseFrame], a
    ret
; DE = distance to the speaker. Turns toward them. Zero set when D is 0.
.gap
    ld a, [wSpeakX]
    ld e, a
    ld a, [wX]
    sub e
    ld e, a
    ld a, [wSpeakX + 1]
    ld d, a
    ld a, [wX + 1]
    sbc d
    ld d, a
    ld a, $20
    jr nc, .turn
    xor a
    sub e
    ld e, a
    ld a, 0
    sbc d
    ld d, a
    xor a
.turn
    ld [wFace], a
    ld a, d
    and a
    ret

SpeakHere:
    ld a, [wX]
    ld [wSpeakX], a
    ld a, [wX + 1]
    ld [wSpeakX + 1], a
    ret

SecondTick:
    ld hl, wSeconds
    inc [hl]
    jr nz, .counted
    inc hl
    inc [hl]
.counted
    ld hl, wPlaceSeconds
    call Bump
    ld hl, wStarAge
    ld a, [hl]
    and a
    jr z, .old
    dec [hl]
.old
    far_call DozeSecond
    ld a, [wScene]
    ld e, a
    ld d, 0
    ld a, [wPose]
    ld hl, wSat
    cp POSE_SIT
    jr z, .count
    ld hl, wHurried
    cp POSE_HURRY
    ret nz
.count
    add hl, de
    call Bump
    ; Three seconds in the right seat is a discovery of its own.
    ld a, [wPose]
    cp POSE_SIT
    ret nz
    ld a, [wSleep]
    and a
    ret nz               ; but not to somebody who nodded off in it
    ld a, [wSitTime]
    cp 150
    ret c
    ld a, [wSeat]
    and a
    jr z, .ground
    call AtJetty         ; the last seat is not one of the five
    jr nc, .ground
    ld a, [wScene]
    add FL_SEATED
    call FlagSet
.ground
    ld a, [wActorCount]
    and a
    ret z
    ld b, a
    ld c, 1
    ld hl, wActors
.actor
    push bc
    push hl
    call ActorShown
    jr c, .next
    push hl
    ld de, 4
    add hl, de
    bit 6, [hl]
    pop hl
    jr z, .next
    ld a, [wSitDone]
    and c
    jr nz, .next
    ld a, [hli]
    ld e, a
    ld d, [hl]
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
    cp -28
    jr c, .next
    jr .found
.right
    ld a, e
    cp 29
    jr nc, .next
.found
    ld a, [wSitDone]
    or c
    ld [wSitDone], a
    pop hl
    pop bc
    ld a, [hli]
    ld [wSpeakX], a
    ld a, [hli]
    ld [wSpeakX + 1], a
    ld de, 4
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ; Somebody who sits still may not be there at all. Only the last song waits.
    push hl
    call AtJetty
    pop hl
    jp nc, RunScript
    ld a, 1
    ld [wPatience], a
    call RunScript
    xor a
    ld [wPatience], a
    ret
.next
    pop hl
    ld de, ACTOR_SIZE
    add hl, de
    pop bc
    sla c
    dec b
    jr nz, .actor
    ret

; Something in each place may happen as the walker passes a point.
GateTick:
    ld a, [wGateDone]
    and a
    ret nz
    ld a, [wGateScript + 1]
    and a
    ret z
    ld a, [wGateAt]
    ld e, a
    ld a, [wGateAt + 1]
    ld d, a
    ld a, [wX]
    sub e
    ld a, [wX + 1]
    sbc d
    ret c
    ; The end of the jetty only says what it is for, when nobody is talking.
    ld a, [wScene]
    cp P_HOUSE
    jr nz, .pass
    ld a, [wCaption]
    ld hl, wLater
    or [hl]
    ret nz
.pass
    ld a, 1
    ld [wGateDone], a
    jr nz, .script
    far_call JettySign
    ret
.script
    call SpeakHere
    ld a, [wGateScript]
    ld l, a
    ld a, [wGateScript + 1]
    ld h, a
    jp RunScript

; The place's own music again.
SongHere:
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    ld a, [wScene]
    add a
    ld e, a
    ld d, 0
    ld hl, StoryPlaces
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld b, [hl]
    pop af
    call SetBank
    ld a, b
    jp SoundPlay

; HL = six choices. Builds wHomeTune: two verses and a last note.
TuneBuild:
    push hl
    pop bc
    ld hl, wHomeTune
    call TuneStart
    push bc
    call .verse
    pop bc
    ld [hl], $e0
    inc hl
    ld [hl], 0
    inc hl
    call .verse
    ld a, $df            ; 96 ticks
    ld [hli], a
    ld [hl], 29          ; G4
    inc hl
    ld [hl], 72
    inc hl
    ld [hl], $e2
    ret
.verse
    ld d, 0
.place
    ld a, [bc]
    inc bc
    push bc
    push de
    and a
    jr z, .quiet
    dec a
    add d
    add d
    add d
    call TuneAdd
    jr .next
.quiet
    ld a, $df
    ld [hli], a
    ld a, 72
    ld [hli], a
    ld [hli], a
.next
    pop de
    pop bc
    inc d
    ld a, d
    cp 6
    jr nz, .place
    ret

; ---- postcards ----------------------------------------------------------------

; A screen with one postcard. A = card.
CardLoad:
    ld [wCardNow], a
    ldh a, [hBank]
    push af
    call FlatScreen
    ld a, BANK(CardTable)
    call SetBank
    ld a, [wCardNow]
    ld e, a
    ld d, 0
    ld hl, CardTable
    add hl, de
    add hl, de
    add hl, de
    ld a, [hli]
    ld b, a
    ld a, [hli]
    ld e, a
    ld d, [hl]
    ld a, b
    call SetBank
    ld hl, $9000
    ld bc, 128 * 16
    call CopyVideo
    ld hl, $8e00
    ld bc, 32 * 16
    call CopyVideo
    ; picture, sixteen by ten, with a paper margin
    ld hl, MapBack + 32 + 2
    ld c, 10
.row
    push bc
    push hl
    ld bc, 16
    call CopyVideo
    pop hl
    ld bc, 32
    add hl, bc
    pop bc
    dec c
    jr nz, .row
    pop af
    jp SetBank

; A white page with still tables. Call while the screen is black.
FlatScreen:
    call ClearWorld
    ld a, 1
    ld [wFlat], a
    ld hl, wRowRate
    ld b, 18
    xor a
.row
    ld [hli], a
    dec b
    jr nz, .row
    ld hl, MapBack
    ld bc, 32 * 32
    ld a, TILE_SPACE
    call FillVideo
    ld a, 2
    ld [wDirtyRow], a
    jp MarkShades

; Title and two lines under the picture. A = card.
CardWords:
    ldh a, [hBank]
    push af
    ld a, BANK(CardTexts)
    call SetBank
    ld a, [wCardNow]
    ld e, a
    ld d, 0
    ld hl, CardTexts
    add hl, de
    add hl, de
    ld a, [hli]
    ld d, [hl]
    ld e, a
    ld hl, MapBack + 32 * 12 + 1
    ld b, 3
.line
    push hl
    call PrintLine
    pop hl
    push de
    ld de, 32
    add hl, de
    pop de
    dec b
    jr nz, .line
    pop af
    jp SetBank

; A = place, or keepsake. Three spread lines about a card still out there.
HintWords:
    add a
    ld e, a
    ld d, 0
    ldh a, [hBank]
    push af
    ld a, BANK(AlbumHints)
    call SetBank
    ld hl, AlbumHints
    add hl, de
    ld a, [hli]
    ld d, [hl]
    ld e, a
    ld hl, MapBack + 32 * 5 + 1
    ld b, 3
.line
    push hl
    call PrintLine
    pop hl
    push de
    ld de, 64
    add hl, de
    pop de
    dec b
    jr nz, .line
    pop af
    jp SetBank

; A card turned up on the walk. Show it, play it, offer its tune.
CardFound:
    push af
    call AlbumAt
    call BitSet
    pop af
    push af
    cp 24                ; the later ones are in no list of tonight's
    ld hl, wCards
    call c, BitSet
    call LeaveWorld
    pop af
    call CardLoad
    call CardWords
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, SFX_CARD
    call SoundEffect
    call FadeIn
    ld c, 40
    call WaitFrames
    ld a, [wCardNow]
    cp 18
    jr nc, .memento
    call PhraseSolo
    call CardPlace
    ld hl, wKept
    add hl, de
    ld a, [hl]
    and a
    jr nz, .swap
    ld de, AskKeep
    call CardFoot
    call WaitChoice
    dec a                ; kept too when nobody is there to answer
    jr z, .shown
    jr .keep
.swap
    far_call SwapAsk
    and a
    jr nz, .shown
.keep
    call CardPlace
    ld hl, wKept
    add hl, de
    ld [hl], c
    jr .shown
.memento
    ld de, AskPocket
    call CardFoot
    call WaitChoice
.shown
    call SaveStore
    ld a, [wCardNow]
    cp 18
    jr c, ReturnWorld
    cp 24
    jp c, FadeOut        ; keepsakes come after the walk, with no world to go back to
    ; fall through

; Two full screens (postcards, the telescope) replace the world for a while.
ReturnWorld:
    call FadeOut
    ld a, $e4
    ld [wFlatShade], a
    ld a, [wScene]
    call LoadPlace
    ld hl, wBackX
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call PlaceWalker
    ld a, [wBackFace]
    ld [wFace], a
    ld a, SPR_STAND
    ld [wPoseFrame], a
    call HourTick        ; the hour that fits, while it is still dark
    call WickReturn
    call SongHere
    jp FadeIn
LeaveWorld:
    ld a, [wX]
    ld [wBackX], a
    ld a, [wX + 1]
    ld [wBackX + 1], a
    ld a, [wFace]
    ld [wBackFace], a
    jp FadeOut

WickReturn:
    ld a, [wWick]
    and a
    ret z
    ld a, [wX]
    ld [wWickX], a
    ld a, [wX + 1]
    ld [wWickX + 1], a
    ret

; A = card. Returns HL and A = its bit in the album.
AlbumAt:
    ld hl, wAlbum
    cp 24
    ret c
    sub 24
    ld hl, wAlbumMore
    ret

; Returns DE = place of the postcard on show, C = 1 to 3, which one.
CardPlace:
    ld a, [wCardNow]
    ld de, 0
.divide
    cp 3
    jr c, .found
    sub 3
    inc e
    jr .divide
.found
    inc a
    ld c, a
    ret

CardFoot:                ; DE = lines in fixed memory
    ld hl, MapBack + 32 * 15 + 1
    call PrintLine
    ld hl, MapBack + 32 * 16 + 1
    ld a, [wCardNow]
    cp 18
    jp c, PrintLine
    ret
AskKeep: db "A Keep this melody", 10, "B Let go, no tune", 10
AskPocket: db "A Put it away", 10

; A = 0 to 255 as digits at HL.
PutNumber:
    ld b, 0              ; digits written
    ld c, 100
    call .digit
    ld c, 10
    call .digit
    add "0"
    ld [hli], a
    ret
.digit
    ld d, "0" - 1
.take
    inc d
    sub c
    jr nc, .take
    add c
    ld e, a
    ld a, d
    cp "0"
    jr nz, .put
    ld a, b
    and a
    ld a, e
    ret z
    ld a, "0"
.put
    ld [hli], a
    inc b
    ld a, e
    ret
