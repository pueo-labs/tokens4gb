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
wCardNew: db
wTicks: dw
wPage: db
wBackX: dw
wBackFace: db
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
    call TitleScreen
    call Walk
    jr Game

; ---- title ------------------------------------------------------------------

TitleScreen:
    ld a, P_TITLE
    call LoadPlace
    xor a
    ld [wActorCount], a
    ld [wFrozen], a
    ld [wWick], a
    ld hl, 30
    call PlaceWalker
    ld a, POSE_SIT
    ld [wPose], a
    ld a, SPR_SIT
    ld [wPoseFrame], a
    ld a, [wWalks]
    and a
    jr z, .alone
    call CompanionArrive
    ld a, WICK_HERE
    ld [wWick], a
.alone
    ld a, SONG_TITLE
    call SoundPlay
    xor a
    call SoundSeat
    call FadeIn
.wait
    call TitlePrompt
    call WorldFrame
    call SitFrames
    ldh a, [hNew]
    and (1 << PadStart) | (1 << PadA)
    jr z, .wait
    call ClearEffects    ; the prompt leaves at once
    ld a, SFX_TURN
    call SoundEffect
    xor a
    ld [wChoice], a
.menu
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    ld a, [wUnderway]
    and a
    jr nz, .resume
    ld de, MenuFresh
    ld b, 3
    call MenuRun
    jr .chosen
.resume
    ld de, MenuUnderway
    ld b, 4
    call MenuRun
    cp $ff
    jr z, .chosen
    dec a                ; "walk on" is minus one
.chosen
    ld b, a
    pop af
    call SetBank
    ld a, b
    cp $ff
    jr z, .onward
    and a
    jr z, .fresh
    push af
    call PaperClose
    pop af
    dec a
    jr z, .album
    call SongBook
    jr .menu
.album
    call Album
    jp TitleScreen
.onward
    ; $ff is either B, or "walk on" with a walk under way.
    ldh a, [hNew]
    bit PadB, a
    jr z, .begin
    call PaperClose
    jp .wait
.fresh
    call PaperClose
    call WalkClear
    ld hl, wSaveState
    ld a, [hl]
    cp 4
    jr nz, .kept
    ld [hl], 0
    ld hl, ScriptLost
    call RunScript
.kept
    ld hl, ScriptLetter
    ld a, [wWalks]
    and a
    jr z, .letter
    ld hl, ScriptAgain
.letter
    xor a
    ld [wSpeakX], a
    ld [wSpeakX + 1], a
    call RunScript
.begin
    call PaperClose
    jp FadeOut

; "Press start" drawn with objects, so the lake keeps its reflection.
TitlePrompt:
    ldh a, [hFrame]
    and 63
    ret nz
    ld b, 6
    ld c, 56
    ld d, SPR_PRESS + 1
.cell
    push bc
    push de
    ld hl, wTemp
    ld a, d
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, c
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, 64
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld [hli], a
    ld a, 22
    ld [hli], a
    ld [hl], F_SCREEN
    call SpawnEffect
    pop de
    pop bc
    inc d
    inc d
    ld a, c
    add 8
    ld c, a
    dec b
    jr nz, .cell
    ret

SitFrames:
    ld a, POSE_SIT
    ld [wPose], a
    jp PoseFrame

; Forget the walk in progress, never the long memory.
WalkClear:
    ld hl, wWalk
    ld b, WALK_SIZE
    xor a
.byte
    ld [hli], a
    dec b
    jr nz, .byte
    ld hl, wSaid
    ld b, 8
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
    ld hl, wAtPlace
    inc [hl]
    jr Walk
.over
    xor a
    ldh [hCount], a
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
    call PlaceWalker
    call CompanionArrive
    xor a
    ld [wPlaceSeconds], a
    ld [wSecond], a
    ld [wGateDone], a
    ld [wSitDone], a
    ld [wStill], a
    ld [wFrozen], a
    call SoundSeat
    xor a
    call SoundHum
    call SaveStore
    pop af
    call SoundPlay
    ; name the place
    ld a, [wScene]
    add a
    ld e, a
    ld d, 0
    ld hl, PlaceNames
    add hl, de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    call CaptionShow
    ld a, 130
    ld [wCaption], a
    pop af
    call SetBank
    jp FadeIn

PlayTick:
    ldh a, [hNew]
    bit PadStart, a
    jp nz, PauseMenu
    call WalkerTick
    call CaptionTick
    call CompanionThink
    call FindNear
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
    jp RunScript
.open
    ld a, [wTrainOn]
    and a
    ret z
    ld hl, ScriptWave
    call SpeakHere
    jp RunScript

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
    ; Turn to face them.
    ld a, [wSpeakX]
    ld e, a
    ld a, [wX]
    sub e
    ld a, [wSpeakX + 1]
    ld e, a
    ld a, [wX + 1]
    sbc e
    ld a, 0
    jr c, .face
    ld a, $20
.face
    ld [wFace], a
    ld a, SPR_STAND
    ld [wPoseFrame], a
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
    ld a, [wSitTime]
    cp 150
    ret c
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
    jp RunScript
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
    ld a, 1
    ld [wGateDone], a
    call SpeakHere
    ld a, [wGateScript]
    ld l, a
    ld a, [wGateScript + 1]
    ld h, a
    jp RunScript

; ---- pause ------------------------------------------------------------------

PauseMenu:
    xor a
    ldh [hCount], a
    call CaptionDrop
    xor a
    ld [wChoice], a
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    ld de, MenuPause
    ld b, 3
    call MenuRun
    ld b, a
    pop af
    call SetBank
    ld a, b
    push af
    call PaperClose
    pop af
    cp 1
    jr z, .hear
    cp 2
    jr z, .rest
    xor a
    ldh [hNew], a
    ret
.hear
    ld hl, wKept
    call TuneBuild
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, SONG_HOME
    call SoundPlay
    ; Melody and bass only, and any button goes back to the walk.
    xor a
    ld [wVoices + N_SIZE + 1], a
    ld [wVoices + N_SIZE * 3 + 1], a
    ld hl, wKept
    call SongMarks
    call ShowMarks
.listen
    call WorldFrame
    ld a, [wTicks + 1]
    cp HIGH(192 * 6)
    jr nc, .heard
    ldh a, [hNew]
    and $0f
    jr z, .listen
.heard
    call PaperClose
    call SongHere
    xor a
    ldh [hNew], a
    ret
.rest
    call SaveStore
    ld a, [wSaveState]
    cp 3
    ld hl, ScriptNoSave
    call z, RunScript
    call FadeOut
    ld a, 1
    ld [wOver], a
    ret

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

; HL = six choices. Draws one sign for each place into wText.
SongMarks:
    ld de, wText
    ld b, 6
.sign
    ld a, [hli]
    and a
    ld a, "-"
    jr z, .put
    ld a, "\{"           ; a quaver in this typeface
.put
    ld [de], a
    inc de
    ld a, " "
    ld [de], a
    inc de
    dec b
    jr nz, .sign
    xor a
    ld [de], a
    ret
ShowMarks:
    call PaperBlank
    ld de, wText
    ld hl, MapPaper + 32 + 4
    call PrintLine
    ld a, 3
    jp PaperOpenSoft
PaperOpenSoft:
    call PaperRaise
.rise
    call WorldFrame
    ld a, [wPaperY]
    ld b, a
    ld a, [wPaperGoal]
    cp b
    jr nz, .rise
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
    ld a, BANK("Story")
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

; A card turned up on the walk. Show it, play it, offer its tune.
CardFound:
    push af
    ld hl, wAlbum
    call BitTest
    ld b, 1
    jr z, .new
    ld b, 0
.new
    ld a, b
    ld [wCardNew], a
    pop af
    push af
    ld hl, wAlbum
    call BitSet
    pop af
    push af
    ld hl, wCards
    call BitSet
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
    ld de, AskKeep
    call CardFoot
    call WaitChoice
    and a
    jr nz, .shown
    ; keep: kept[place] = variant + 1
    ld a, [wCardNow]
    ld b, 0
.divide
    cp 3
    jr c, .place
    sub 3
    inc b
    jr .divide
.place
    inc a
    ld c, a
    ld e, b
    ld d, 0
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
    jp nc, FadeOut       ; keepsakes come after the walk, with no world to go back to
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
    call HourSettle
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

; Bring the light to the hour that fits wX, in the dark.
HourSettle:
    ld b, 4
.again
    push bc
    call HourTick
    pop bc
    dec b
    jr nz, .again
    ret

CardFoot:                ; DE = line in ROM0
    ld hl, MapBack + 32 * 16 + 1
    jp PrintLine
AskKeep: db "A Keep  B Let go", 0
AskPocket: db "A Put it away", 0
AskAlbum: db "B Back", 0

; ---- album --------------------------------------------------------------------

Album:
    call FadeOut
    xor a
    ld [wPage], a
.page
    ld a, [wPage]
    ld hl, wAlbum
    call BitTest
    jr z, .missing
    ld a, [wPage]
    call CardLoad
    call CardWords
    ld a, [wPage]
    cp 18
    jr nc, .still
    ld a, SONG_SILENCE
    call SoundPlay
    ld a, [wPage]
    call PhraseSolo
    jr .foot
.still
    ld a, SONG_SILENCE
    call SoundPlay
    jr .foot
.missing
    call FlatScreen
    call AlbumFrame
    ldh a, [hBank]
    push af
    ld a, BANK("Story")
    call SetBank
    call AlbumHint
    pop af
    call SetBank
.foot
    call AlbumCount
    call FadeIn
.idle
    call WorldFrame
    ldh a, [hNew]
    bit PadB, a
    jr nz, .leave
    bit PadStart, a
    jr nz, .leave
    bit PadRight, a
    jr nz, .next
    bit PadLeft, a
    jr nz, .back
    bit PadA, a
    jr z, .idle
    ld a, [wPage]
    cp 18
    jr nc, .idle
    ld b, a
    ld hl, wAlbum
    push bc
    call BitTest
    pop bc
    jr z, .idle
    ld a, b
    call PhraseSolo
    jr .idle
.next
    ld a, [wPage]
    inc a
    cp CARD_COUNT
    jr c, .turn
    xor a
    jr .turn
.back
    ld a, [wPage]
    and a
    jr nz, .less
    ld a, CARD_COUNT
.less
    dec a
.turn
    ld [wPage], a
    ld a, SFX_TURN
    call SoundEffect
    call FadeOut
    jp .page
.leave
    jp FadeOut

; An empty mount for a card that is still out there.
AlbumFrame:
    ld hl, MapBack + 32 + 2
    ld a, TILE_RULE
    ld bc, 16
    call FillVideo
    ld hl, MapBack + 32 * 11 + 2
    ld a, TILE_RULE
    ld bc, 16
    jp FillVideo

; "No. 7 of 24" along the bottom.
AlbumCount:
    ld hl, wText
    ld [hl], "N"
    inc hl
    ld [hl], "o"
    inc hl
    ld [hl], " "
    inc hl
    ld a, [wPage]
    inc a
    call PutNumber
    ld de, .tail
.copy
    ld a, [de]
    inc de
    ld [hli], a
    and a
    jr nz, .copy
    ld de, wText
    ld hl, MapBack + 32 * 16 + 1
    call PrintLine
    ld de, AskAlbum
    ld hl, MapBack + 32 * 16 + 13
    jp PrintLine
.tail: db " of 24 ", 0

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

; ---- songs --------------------------------------------------------------------

; Leaf through the last eight songs over the title lake.
SongBook:
    ld a, [wSongCount]
    and a
    jp z, .none
    xor a
    ld [wPage], a
.page
    ld a, SONG_SILENCE
    call SoundPlay
    call PaperBlank
    ld hl, wText
    ld [hl], "W"
    inc hl
    ld [hl], "a"
    inc hl
    ld [hl], "l"
    inc hl
    ld [hl], "k"
    inc hl
    ld [hl], " "
    inc hl
    ld a, [wPage]
    ld b, a
    ld a, [wWalks]
    sub b
    call PutNumber
    xor a
    ld [hl], a
    ld de, wText
    ld hl, MapPaper + 33
    call PrintLine
    call .choices
    call SongMarks
    ld de, wText
    ld hl, MapPaper + 65 + 2
    call PrintLine
    ld de, .keys
    ld hl, MapPaper + 97
    call PrintLine
    ld a, 4
    call PaperOpenSoft
    call .choices
    call TuneBuild
    ld a, SONG_HOME
    call SoundPlay
.idle
    call WorldFrame
    ldh a, [hNew]
    and (1 << PadB) | (1 << PadStart) | (1 << PadA)
    jr nz, .leave
    ldh a, [hNew]
    bit PadRight, a
    jr nz, .older
    bit PadLeft, a
    jr z, .idle
    ld a, [wPage]
    and a
    jr z, .idle
    dec a
    jr .turn
.older
    ld a, [wSongCount]
    ld b, a
    ld a, [wPage]
    inc a
    cp b
    jr nc, .idle
.turn
    ld [wPage], a
    ld a, SFX_TURN
    call SoundEffect
    jp .page
.leave
    ld a, SONG_TITLE
    call SoundPlay
    jp PaperClose
.choices
    ld a, [wPage]
    add a
    ld b, a
    add a
    add b
    ld e, a
    ld d, 0
    ld hl, wSongs
    add hl, de
    ret
.keys: db "Left Right  B Back", 0
.none
    ld hl, ScriptNoSongs
    jp RunScript
