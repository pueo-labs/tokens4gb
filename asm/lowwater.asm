; Low Water DMG: a pocket RPG built around a village that remembers (#4).
; Playable SM83 cartridge for Original Game Boy (DMG):
;   - MBC5 + 8 KiB Battery SRAM (header $1B, 32 KiB ROM, blank 48-byte logo)
;   - Walkable 4-shade village circuit (Dock/Kit, Sluice Gate/Ivo, Seed Beds/Nell)
;   - Two-button crossing verb wheel (BRACE / RELAY / ANCHOR) + slip retry
;   - Four canonical histories (H0..H3) with 4 distinct village return scenes
;   - Original 4-channel DMG APU melody shifting arrangement on gate choice
;   - Optional capped 3-frame SM83 integer look-back job (OFF by default)
;   - Canonical-only 12-byte LW01 battery SRAM (zero generated prose stored)
; Assemble with -D LW_PROBE for VBlank LY and telemetry row 0 probe.

DEF JOYP EQU $ff00
DEF LCDC EQU $ff40
DEF LY EQU $ff44
DEF ObjTable EQU $fe00

; DMG APU registers
DEF NR10 EQU $ff10
DEF NR11 EQU $ff11
DEF NR12 EQU $ff12
DEF NR13 EQU $ff13
DEF NR14 EQU $ff14
DEF NR21 EQU $ff16
DEF NR22 EQU $ff17
DEF NR23 EQU $ff18
DEF NR24 EQU $ff19
DEF NR30 EQU $ff1a
DEF NR31 EQU $ff1b
DEF NR32 EQU $ff1c
DEF NR33 EQU $ff1d
DEF NR34 EQU $ff1e
DEF NR41 EQU $ff20
DEF NR42 EQU $ff21
DEF NR43 EQU $ff22
DEF NR44 EQU $ff23
DEF NR50 EQU $ff24
DEF NR51 EQU $ff25
DEF NR52 EQU $ff26
DEF WaveRam EQU $ff30

; MBC5 battery SRAM registers and record address
DEF SramEnable EQU $0000
DEF SramBank EQU $4000
DEF SramRecord EQU $a000

; Canonical stages
DEF StageArrival EQU 0
DEF StageCrossing EQU 1
DEF StageGate EQU 2
DEF StageAid EQU 3
DEF StageReturn EQU 4
DEF StageEnding EQU 5

; Canonical choices & flags
DEF EventNone EQU 0
DEF EventBrace EQU 1
DEF EventRelay EQU 2
DEF EventAnchor EQU 3

DEF GateNone EQU 0
DEF GateFerry EQU 1
DEF GateSeeds EQU 2

DEF AidNone EQU 0
DEF AidLent EQU 1
DEF AidKept EQU 2

DEF WitnessDock EQU 1
DEF WitnessBeds EQU 2
DEF WitnessCross EQU 4

DEF VillagerKit EQU 0
DEF VillagerNell EQU 1

; UI modes
DEF ModeWalk EQU 0
DEF ModeCrossing EQU 1
DEF ModeGate EQU 2
DEF ModeAid EQU 3
DEF ModeDialogue EQU 4

; Ephemeral look-back status codes (never written to SRAM or CanonDigest)
DEF LbStatusAuth EQU 0
DEF LbStatusStep EQU 1
DEF LbStatusMlOk EQU 2
DEF LbStatusLate EQU 3
DEF LbStatusAbst EQU 4
DEF LbStatusCanc EQU 5

DEF LbThreshold EQU 8

; Tile indices (0..31 scene/sprite/mark, 32..57 A..Z, 58..67 0..9)
DEF TileBlank EQU 0
DEF TileSky EQU 1
DEF TileCloud EQU 2
DEF TileWater EQU 3
DEF TileWaterWave EQU 4
DEF TileDryBed EQU 5
DEF TilePlank EQU 6
DEF TileStone EQU 7
DEF TileRoof EQU 8
DEF TileGateWest EQU 9
DEF TileGateEast EQU 10
DEF TileBoat EQU 11
DEF TileFurrowDry EQU 12
DEF TileFurrowFlood EQU 13
DEF TileFurrowIdle EQU 14
DEF TileLampDark EQU 15
DEF TileLampLit EQU 16
DEF TileCrateFull EQU 17
DEF TileCrateEmpty EQU 18
DEF TileFlagConvoy EQU 19
DEF TileBorder EQU 20
DEF TileT4Mark EQU 21
DEF TileSprPlayer EQU 22
DEF TileSprKit EQU 23
DEF TileSprIvo EQU 24
DEF TileSprNell EQU 25
DEF TileShore EQU 26
DEF TilePost EQU 27
DEF TileReeds EQU 28
DEF TileSluiceBar EQU 29
DEF TileDockPier EQU 30
DEF TileGrass EQU 31
DEF FontBase EQU 32
DEF DigitBase EQU 58

SECTION "LowWaterState", WRAM0[$c000]
; Canonical 10-byte block hashed by CanonDigest (must stay contiguous!)
CanonStart::
Stage: ds 1
Event1: ds 1
Gate: ds 1
Aid: ds 1
WitnessMask: ds 1
Promise: ds 1
Supply: ds 1
Delay: ds 1
Retries: ds 1
EndingReached: ds 1
CanonEnd::

; Runtime & UI state (canonical-adjacent, non-ML)
Visits:: ds 1
RevLo: ds 1
RevHi: ds 1
PlayerX: ds 1
PlayerY: ds 1
Facing: ds 1
Held: ds 1
AwaitRelease: ds 1
UiMode: ds 1
VerbCursor: ds 1
TalkVillager: ds 1
SlipBanner: ds 1
DirtyMap: ds 1
DirtySram: ds 1
Page: ds 1
AudioDiv: ds 1
AudioStep: ds 1
AudioSong: ds 1
SavedSP: ds 2
RuntimeEnd::

; Strictly ephemeral optional SM83 look-back WRAM (never saved to SRAM!)
MlStart::
ModelOn:: ds 1
LbStep: ds 1
LbStatus: ds 1
LbClass: ds 1
LbTarget: ds 1
LbRevLo: ds 1
LbRevHi: ds 1
LbSeed: ds 1
LbBestScore: ds 1
LbBestClass: ds 1
LbFeat: ds 6
MlEnd::

SECTION "Entry", ROM0[$0100]
    nop
    jp Init
    ; Deliberately blank 48-byte logo. rgbfix sets MBC5+RAM+BATTERY and sums.
    ds $150 - @, 0

SECTION "LowWaterCode", ROM0[$0150]
Init:
    di
    ld sp, $e000
    ldh a, [LCDC]
    bit 7, a
    jr z, .off
.wait
    ldh a, [LY]
    cp 144
    jr c, .wait
.off
    xor a
    ldh [LCDC], a
    ldh [NR52], a
    ldh [$ff42], a
    ldh [$ff43], a
    ; Clear OAM
    ld hl, ObjTable
    ld b, 160
.clearOam
    ld [hli], a
    dec b
    jr nz, .clearOam
    ; Copy 4-shade tile dictionary + zero-gap font to VRAM $8000
    ld de, Tiles
    ld hl, $8000
    ld bc, TilesEnd - Tiles
.loadTiles
    ld a, [de]
    inc de
    ld [hli], a
    dec bc
    ld a, b
    or c
    jr nz, .loadTiles
    ; Copy 20x14 base village circuit BG map to $9800
    ld de, BaseMap
    ld hl, $9800
    ld b, 14
.mapRow
    ld c, 20
.mapCol
    ld a, [de]
    inc de
    ld [hli], a
    dec c
    jr nz, .mapCol
    ld a, l
    add 12
    ld l, a
    jr nc, .mapNext
    inc h
.mapNext
    dec b
    jr nz, .mapRow
    ; Clear Window map ($9c00, 4 rows) and draw border + T4 family micro-mark
    ld hl, $9c00
    ld b, 128
    xor a
.clearWin
    ld [hli], a
    dec b
    jr nz, .clearWin
    ld hl, $9c00
    ld a, TileBorder
    ld b, 19
.rule
    ld [hli], a
    dec b
    jr nz, .rule
    ld a, TileT4Mark
    ld [hl], a
    ; Standard 4-shade DMG palettes: 0 lightest .. 3 darkest
    ld a, $e4
    ldh [$ff47], a
    ldh [$ff48], a
    ld a, 7
    ldh [$ff4b], a
    ld a, 112
    ldh [$ff4a], a
    ; Initialize WRAM state, then restore canonical LW01 SRAM if present
    call InitFreshState
    call LoadSramIfValid
    call AudioInit
    ; Apply history-dependent village map tiles and initial Window card
    xor a
    ld [DirtyMap], a
    call PatchVillageMap
    call DrawSprites
    call DrawWindowCard
    ; LCD on, Window at $9c00, Window on, BG/Win $8000, BG $9800, OBJ on, BG on
    ld a, $f3
    ldh [LCDC], a

Loop:
    ldh a, [LY]
    cp 144
    jr nc, Loop
.wait
    ldh a, [LY]
    cp 144
    jr c, .wait
    call Update
    call Draw
IF DEF(LW_PROBE)
    call LowWaterProbe
ENDC
    call FlushSramIfDirty
    call AudioTick
    ; Bounded background SM83 look-back runs strictly after VBlank draw,
    ; never touching VRAM, OAM, APU, canonical WRAM, or SRAM.
    call LookbackSlice
    jr Loop

; Zero all WRAM and set fresh Chapter 1 arrival defaults (ModelOn = 0 OFF).
InitFreshState:
    xor a
    ld hl, CanonStart
    ld b, MlEnd - CanonStart
.zero
    ld [hli], a
    dec b
    jr nz, .zero
    ld a, 6
    ld [Supply], a
    ld a, 1
    ld [RevLo], a
    ld [AwaitRelease], a
    ld [DirtyMap], a
    ld a, 9
    ld [PlayerX], a
    ld a, 7
    ld [PlayerY], a
    ld a, $ff
    ld [Page], a
    ret

; Full Start reset: clears WRAM, invalidates look-back, and schedules LW01 SRAM erase.
ResetGame:
    call InitFreshState
    ld a, 2
    ld [DirtySram], a
    call AudioSyncSong
    ret

; Read active-low DMG joypad rows (4 settle reads each).
; C = current buttons (0=R,1=L,2=U,3=D,4=A,5=B,6=Sel,7=Start), D = rising edges.
Update:
    ld a, $20
    call ReadRow
    ld c, a
    ld a, $10
    call ReadRow
    swap a
    or c
    ld c, a
    ld a, $30
    ldh [JOYP], a
    ld a, [Held]
    cpl
    and c
    ld d, a
    ld a, c
    ld [Held], a
    ; Gate held inputs across power-on and Start reset.
    ld hl, AwaitRelease
    ld a, [hl]
    and a
    jr z, .ready
    ld a, c
    and a
    ret nz
    ld [hl], a
    ret
.ready
    ; Start resets chapter and clears SRAM cleanly.
    bit 7, d
    jp nz, ResetGame
    ; Select toggles optional SM83 look-back (OFF by default) and clears cache.
    bit 6, d
    jr z, .dispatchMode
    ld a, [ModelOn]
    xor 1
    ld [ModelOn], a
    call ClearLookback
    ld a, $ff
    ld [Page], a
    ret
.dispatchMode
    ld a, [UiMode]
    cp ModeCrossing
    jp z, UpdateCrossing
    cp ModeGate
    jp z, UpdateGate
    cp ModeAid
    jp z, UpdateAid
    cp ModeDialogue
    jp z, UpdateDialogue
    ; ModeWalk:
    ; B outside dialogue cancels any pending/cached look-back in 1 frame.
    bit 5, d
    jr z, .walkCheckA
    call CancelLookback
    ret
.walkCheckA
    bit 4, d
    jr z, .walkMove
    jp HandleWalkInteract
.walkMove
    ; Check D-pad rising edges (R=0, L=1, U=2, D=3)
    bit 0, d
    jr z, .tryLeft
    xor a
    ld [Facing], a
    ld a, [PlayerX]
    inc a
    ld b, a
    ld a, [PlayerY]
    ld c, a
    jr .tryStep
.tryLeft
    bit 1, d
    jr z, .tryUp
    ld a, 1
    ld [Facing], a
    ld a, [PlayerX]
    dec a
    ld b, a
    ld a, [PlayerY]
    ld c, a
    jr .tryStep
.tryUp
    bit 2, d
    jr z, .tryDown
    ld a, [PlayerX]
    ld b, a
    ld a, [PlayerY]
    dec a
    ld c, a
    jr .tryStep
.tryDown
    bit 3, d
    ret z
    ld a, [PlayerX]
    ld b, a
    ld a, [PlayerY]
    inc a
    ld c, a
.tryStep
    call IsWalkable
    ret nc
    ld a, b
    ld [PlayerX], a
    ld a, c
    ld [PlayerY], a
    call MaybeStartLookback
    ret

; Check if candidate tile (B=X, C=Y) lies on the walkable village circuit.
; Returns carry set if walkable, carry clear if blocked.
IsWalkable:
    ld a, c
    cp 7
    jr z, .row7
    cp 6
    jr z, .row6
    cp 11
    jr z, .row11
    ; Vertical connectors between row 7 and row 11 at X=5 and X=14
    cp 8
    jr c, .blocked
    cp 11
    jr nc, .blocked
    ld a, b
    cp 5
    jr z, .ok
    cp 14
    jr z, .ok
    jr .blocked
.row7
    ld a, b
    cp 2
    jr c, .blocked
    cp 18
    jr nc, .blocked
    jr .ok
.row6
    ld a, b
    cp 3
    jr z, .ok
    cp 9
    jr z, .ok
    cp 16
    jr z, .ok
    jr .blocked
.row11
    ld a, b
    cp 5
    jr c, .blocked
    cp 15
    jr nc, .blocked
.ok
    scf
    ret
.blocked
    and a
    ret

; Handle A press while walking: Gate (x=8..11), Dock/Kit (x<=6), Beds/Nell (x>=13).
HandleWalkInteract:
    ld a, [PlayerX]
    cp 7
    jr c, .talkKit
    cp 13
    jr nc, .talkNell
    ; At Sluice Gate (x = 7..12)
    ld a, [Stage]
    cp StageArrival
    jr z, .enterCrossing
    cp StageCrossing
    jr z, .enterCrossing
    cp StageGate
    jr z, .openGate
    cp StageAid
    jr z, .openAid
    cp StageReturn
    jr z, .doEnding
    ; StageEnding: already committed, keep ending card visible
    ret
.enterCrossing
    ld a, StageCrossing
    ld [Stage], a
    ld a, ModeCrossing
    ld [UiMode], a
    xor a
    ld [SlipBanner], a
    ld a, $ff
    ld [Page], a
    ret
.openGate
    ld a, ModeGate
    ld [UiMode], a
    ld a, $ff
    ld [Page], a
    ret
.openAid
    ld a, ModeAid
    ld [UiMode], a
    ld a, $ff
    ld [Page], a
    ret
.doEnding
    ld a, 1
    ld [EndingReached], a
    ld a, StageEnding
    ld [Stage], a
    call BumpRevision
    call ClearLookback
    ld a, 1
    ld [DirtySram], a
    call AudioSyncSong
    ld a, $ff
    ld [Page], a
    ret
.talkKit
    ld a, VillagerKit
    ld [TalkVillager], a
    ld a, [WitnessMask]
    or WitnessDock
    ld [WitnessMask], a
    jr OpenDialogue
.talkNell
    ld a, VillagerNell
    ld [TalkVillager], a
    ld a, [WitnessMask]
    or WitnessBeds
    ld [WitnessMask], a
OpenDialogue:
    ld a, ModeDialogue
    ld [UiMode], a
    ld a, $ff
    ld [Page], a
    ; Zero required wait: if ModelOn == 1 and background job is still mid-slice
    ; (LbStep in 1..2), mark LATE immediately and abort pending compute.
    ld a, [ModelOn]
    and a
    ret z
    ld a, [Stage]
    cp StageReturn
    ret c
    ld a, [LbStep]
    cp 1
    jr z, .markLate
    cp 2
    jr z, .markLate
    ret
.markLate
    xor a
    ld [LbStep], a
    ld a, LbStatusLate
    ld [LbStatus], a
    ret

; ModeCrossing: two-button verb wheel (Left/Right/B cycles BRACE/RELAY/ANCHOR,
; Down triggers hazard slip retry without losing progress, A commits verb).
UpdateCrossing:
    bit 3, d
    jr z, .checkCycle
    ; Hazard slip retry (caps at 15, keeps stage/story intact)
    ld a, 1
    ld [SlipBanner], a
    ld a, [Retries]
    cp 15
    jr nc, .slipDone
    inc a
    ld [Retries], a
.slipDone
    ld a, $ff
    ld [Page], a
    ret
.checkCycle
    ; Right or B cycles forward (0->1->2->0), Left cycles backward
    ld a, d
    and $21 ; Right (bit 0) or B (bit 5)
    jr z, .checkPrev
    ld a, [VerbCursor]
    inc a
    cp 3
    jr c, .storeVerb
    xor a
.storeVerb
    ld [VerbCursor], a
    xor a
    ld [SlipBanner], a
    ld a, $ff
    ld [Page], a
    ret
.checkPrev
    bit 1, d
    jr z, .checkCommitVerb
    ld a, [VerbCursor]
    and a
    jr nz, .decVerb
    ld a, 3
.decVerb
    dec a
    jr .storeVerb
.checkCommitVerb
    bit 4, d
    ret z
    ld a, [VerbCursor]
    inc a
    ld [Event1], a
    ld a, [WitnessMask]
    or WitnessCross
    ld [WitnessMask], a
    ld a, StageGate
    ld [Stage], a
    ld a, ModeGate
    ld [UiMode], a
    xor a
    ld [SlipBanner], a
    ld a, $ff
    ld [Page], a
    ret

; ModeGate: A chooses FERRY, B chooses SEEDS.
UpdateGate:
    bit 4, d
    jr nz, .pickFerry
    bit 5, d
    ret z
    ld a, GateSeeds
    jr .commitGate
.pickFerry
    ld a, GateFerry
.commitGate
    ld [Gate], a
    ld [Promise], a
    ld a, StageAid
    ld [Stage], a
    ld a, ModeAid
    ld [UiMode], a
    call BumpRevision
    call ClearLookback
    ld a, 1
    ld [DirtyMap], a
    call AudioSyncSong
    ld a, $ff
    ld [Page], a
    ret

; ModeAid: A lends lamp (Reserve: Supply=4, Delay=0), B keeps lamp (Convoy: Supply=6, Delay=2).
UpdateAid:
    bit 4, d
    jr nz, .pickLent
    bit 5, d
    ret z
    ld a, AidKept
    ld [Aid], a
    ld a, 6
    ld [Supply], a
    ld a, 2
    ld [Delay], a
    jr .commitAid
.pickLent
    ld a, AidLent
    ld [Aid], a
    ld a, 4
    ld [Supply], a
    xor a
    ld [Delay], a
.commitAid
    ld a, StageReturn
    ld [Stage], a
    ld a, ModeWalk
    ld [UiMode], a
    call BumpRevision
    call ClearLookback
    ld a, 1
    ld [DirtyMap], a
    ld [DirtySram], a
    ld a, $ff
    ld [Page], a
    ret

; ModeDialogue: B exits and cancels look-back in 1 frame; A exits cleanly.
UpdateDialogue:
    bit 5, d
    jr z, .checkA
    call CancelLookback
    xor a
    ld [UiMode], a
    ld a, $ff
    ld [Page], a
    ret
.checkA
    bit 4, d
    ret z
    xor a
    ld [UiMode], a
    ld a, $ff
    ld [Page], a
    ret

BumpRevision:
    ld hl, RevLo
    inc [hl]
    ret nz
    inc hl
    inc [hl]
    ret

; ---------------------------------------------------------------------------
; Ephemeral optional SM83 integer look-back engine (capped 3-frame slice)
; ---------------------------------------------------------------------------
ClearLookback:
    xor a
    ld [LbStep], a
    ld [LbStatus], a
    ld [LbClass], a
    ld [LbBestScore], a
    ld [LbBestClass], a
    ld [LbRevLo], a
    ld [LbRevHi], a
    ret

CancelLookback:
    ld a, [ModelOn]
    and a
    ret z
    xor a
    ld [LbStep], a
    ld [LbRevLo], a
    ld [LbRevHi], a
    ld a, LbStatusCanc
    ld [LbStatus], a
    ret

; Trigger background look-back when ModelOn==1, Stage>=Return, and player enters
; Dock (x<=6 -> Kit) or Seed Beds (x>=13 -> Nell) without a fresh settled result.
MaybeStartLookback:
    ld a, [ModelOn]
    and a
    ret z
    ld a, [Stage]
    cp StageReturn
    ret c
    ld a, [PlayerX]
    cp 7
    jr c, .wantKit
    cp 13
    ret c
    ld b, VillagerNell
    jr .checkFresh
.wantKit
    ld b, VillagerKit
.checkFresh
    ; If already running or freshly settled for same target & revision, keep going.
    ld a, [LbTarget]
    cp b
    jr nz, .startJob
    ld a, [LbRevLo]
    ld hl, RevLo
    cp [hl]
    jr nz, .startJob
    ld a, [LbRevHi]
    ld hl, RevHi
    cp [hl]
    jr nz, .startJob
    ld a, [LbStep]
    and a
    ret nz
    ld a, [LbStatus]
    cp LbStatusMlOk
    ret z
.startJob
    ld a, b
    ld [LbTarget], a
    ld a, [RevLo]
    ld [LbRevLo], a
    ld a, [RevHi]
    ld [LbRevHi], a
    ld a, 1
    ld [LbStep], a
    ld a, LbStatusStep
    ld [LbStatus], a
    ret

; Runs once per frame AFTER VBlank draw (capped SM83 compute slice):
;   LbStep == 1: build LW_CARD_V1 features, score classes 0 and 1, advance to 2.
;   LbStep == 2: score classes 2 and 3, advance to 3.
;   LbStep == 3: validate grounding + threshold + revision, commit MLOK or ABST.
LookbackSlice:
    ld a, [ModelOn]
    and a
    ret z
    ld a, [LbStep]
    cp 1
    jr z, .slice1
    cp 2
    jr z, .slice2
    cp 3
    jr z, .slice3
    ret
.slice1
    call BuildLookbackFeatures
    ld a, $80 ; -128 signed minimum
    ld [LbBestScore], a
    xor a
    ld [LbBestClass], a
    ld a, 0
    call ScoreAndUpdateBest
    ld a, 1
    call ScoreAndUpdateBest
    ld a, 2
    ld [LbStep], a
    ret
.slice2
    ld a, 2
    call ScoreAndUpdateBest
    ld a, 3
    call ScoreAndUpdateBest
    ld a, 3
    ld [LbStep], a
    ret
.slice3
    xor a
    ld [LbStep], a
    ; Verify revision still matches canonical RevLo/RevHi
    ld a, [LbRevLo]
    ld hl, RevLo
    cp [hl]
    jr nz, .abstain
    ld a, [LbRevHi]
    ld hl, RevHi
    cp [hl]
    jr nz, .abstain
    ; Verify canonical grounding: Gate in 1..2, Aid in 1..2, WitnessCross set
    ld a, [Gate]
    cp GateFerry
    jr z, .gateOk
    cp GateSeeds
    jr nz, .abstain
.gateOk
    ld a, [Aid]
    cp AidLent
    jr z, .aidOk
    cp AidKept
    jr nz, .abstain
.aidOk
    ld a, [WitnessMask]
    and WitnessCross
    jr z, .abstain
    ; Signed compare: LbBestScore >= LbThreshold (8)
    ld a, [LbBestScore]
    bit 7, a
    jr nz, .abstain
    cp LbThreshold
    jr c, .abstain
    ld a, [LbBestClass]
    ld [LbClass], a
    ld a, LbStatusMlOk
    ld [LbStatus], a
    ret
.abstain
    ld a, LbStatusAbst
    ld [LbStatus], a
    ret

; Build 6 signed 8-bit features in LbFeat[0..5] from read-only LW_CARD_V1 state.
BuildLookbackFeatures:
    ; x0: Gate (+2 Ferry, -2 Seeds, 0 None)
    ld a, [Gate]
    cp GateFerry
    jr nz, .x0Seeds
    ld a, 2
    jr .storeX0
.x0Seeds
    cp GateSeeds
    jr nz, .x0Zero
    ld a, $fe ; -2
    jr .storeX0
.x0Zero
    xor a
.storeX0
    ld [LbFeat + 0], a
    ; x1: Aid (+2 Lent, -2 Kept, 0 None)
    ld a, [Aid]
    cp AidLent
    jr nz, .x1Kept
    ld a, 2
    jr .storeX1
.x1Kept
    cp AidKept
    jr nz, .x1Zero
    ld a, $fe ; -2
    jr .storeX1
.x1Zero
    xor a
.storeX1
    ld [LbFeat + 1], a
    ; x2: Villager (+2 Kit, -2 Nell)
    ld a, [LbTarget]
    and a
    jr nz, .x2Nell
    ld a, 2
    jr .storeX2
.x2Nell
    ld a, $fe ; -2
.storeX2
    ld [LbFeat + 2], a
    ; x3: Event1 & 3
    ld a, [Event1]
    and 3
    ld [LbFeat + 3], a
    ; x4: WitnessMask & 3
    ld a, [WitnessMask]
    and 3
    ld [LbFeat + 4], a
    ; x5: (LbSeed & 1) == 0 ? +1 : -1
    ld a, [LbSeed]
    and 1
    jr nz, .x5Neg
    ld a, 1
    jr .storeX5
.x5Neg
    ld a, $ff ; -1
.storeX5
    ld [LbFeat + 5], a
    ret

; Score class A (0..3) using signed 8x8 -> 16-bit dot product against LookbackWeights,
; and update (LbBestScore, LbBestClass) if strictly greater (signed).
ScoreAndUpdateBest:
    push af ; save class id
    ; Offset = A * 7
    ld b, a
    add a
    add a
    add a
    sub b
    ld e, a
    ld d, 0
    ld hl, LookbackWeights
    add hl, de
    ; HL = weight row pointer, C = feature index (0..5), DE = signed 16-bit sum
    ld de, 0
    ld c, 0
.dotLoop
    push hl ; save weight ptr
    push de ; save sum
    push bc ; save index in C
    ld b, [hl] ; signed weight
    ld e, c
    ld d, 0
    ld hl, LbFeat
    add hl, de
    ld c, [hl] ; signed feature
    call MulS8 ; DE = (signed B) * (signed C)
    pop bc ; restore index in C
    pop hl ; restore sum into HL
    add hl, de ; HL = sum + product
    ld d, h
    ld e, l
    pop hl ; restore weight ptr
    inc hl
    inc c
    ld a, c
    cp 6
    jr c, .dotLoop
    ; Add signed 8-bit bias [hl] to DE (low byte E holds exact signed 8-bit score since |score| <= 32)
    ld a, [hl]
    add e
    ld b, a ; B = signed score for this class
    pop af ; A = class id
    ld c, a
    ; Signed compare: B > LbBestScore?
    ; Flip sign bits and compare unsigned.
    ld a, [LbBestScore]
    xor $80
    ld d, a
    ld a, b
    xor $80
    cp d
    ret c
    ret z
    ld a, b
    ld [LbBestScore], a
    ld a, c
    ld [LbBestClass], a
    ret

; Signed 8x8 -> signed 16-bit multiply: DE = (signed B) * (signed C).
MulS8:
    ld a, b
    xor c
    push af ; bit 7 = result sign
    bit 7, b
    jr z, .bPos
    ld a, b
    cpl
    inc a
    ld b, a
.bPos
    bit 7, c
    jr z, .cPos
    ld a, c
    cpl
    inc a
    ld c, a
.cPos
    ld hl, 0
    ld e, c
    ld d, 0
    ld a, 8
.mulLoop
    srl b
    jr nc, .noAdd
    add hl, de
.noAdd
    sla e
    rl d
    dec a
    jr nz, .mulLoop
    ld d, h
    ld e, l
    pop af
    bit 7, a
    ret z
    ; Negate DE = -DE
    xor a
    sub e
    ld e, a
    sbc a, a
    sub d
    ld d, a
    ret

; ---------------------------------------------------------------------------
; Canonical-only 12-byte MBC5 battery SRAM ($A000..$A00B, "LW01")
; ZERO ephemeral look-back or prose bytes are ever written here.
; ---------------------------------------------------------------------------
; Flush deferred MBC5 SRAM save (1) or erase (2) strictly after VBlank Draw.
FlushSramIfDirty:
    ld a, [DirtySram]
    and a
    ret z
    ld b, a
    xor a
    ld [DirtySram], a
    ld a, b
    cp 2
    jp z, EraseSram
    ; Fall through to SaveSram
SaveSram::
    ld a, $0a
    ld [SramEnable], a
    xor a
    ld [SramBank], a
    ld hl, SramRecord
    ld a, $4c ; 'L'
    ld [hli], a
    ld a, $57 ; 'W'
    ld [hli], a
    ld a, $30 ; '0'
    ld [hli], a
    ld a, $31 ; '1'
    ld [hli], a
    ld a, [Stage]
    ld [hli], a
    ld a, [Event1]
    ld [hli], a
    ld a, [Gate]
    ld [hli], a
    ld a, [Aid]
    ld [hli], a
    ld a, [WitnessMask]
    ld [hli], a
    ; Packed byte: bits 0..1 = Promise, bit 2 = EndingReached, bits 4..7 = Retries
    ld a, [Retries]
    swap a
    and $f0
    ld b, a
    ld a, [EndingReached]
    and 1
    add a
    add a
    or b
    ld b, a
    ld a, [Promise]
    and 3
    or b
    ld [hli], a
    ld a, [Visits]
    ld [hli], a
    ; Checksum over 11 bytes XOR $5A
    ld hl, SramRecord
    ld b, 11
    xor a
.sumLoop
    add [hl]
    inc hl
    dec b
    jr nz, .sumLoop
    xor $5a
    ld [hl], a
    xor a
    ld [SramEnable], a
    ret

EraseSram::
    ld a, $0a
    ld [SramEnable], a
    xor a
    ld [SramBank], a
    ld hl, SramRecord
    ld b, 12
    ld a, $ff
.eraseLoop
    ld [hli], a
    dec b
    jr nz, .eraseLoop
    xor a
    ld [SramEnable], a
    ret

LoadSramIfValid:
    ld a, $0a
    ld [SramEnable], a
    xor a
    ld [SramBank], a
    ld hl, SramRecord
    ld a, [hli]
    cp $4c ; 'L'
    jp nz, .invalid
    ld a, [hli]
    cp $57 ; 'W'
    jp nz, .invalid
    ld a, [hli]
    cp $30 ; '0'
    jp nz, .invalid
    ld a, [hli]
    cp $31 ; '1'
    jp nz, .invalid
    ; Verify checksum
    ld hl, SramRecord
    ld b, 11
    xor a
.checkLoop
    add [hl]
    inc hl
    dec b
    jr nz, .checkLoop
    xor $5a
    cp [hl]
    jp nz, .invalid
    ; Check field ranges
    ld a, [SramRecord + 4]
    cp StageEnding + 1
    jr nc, .invalid
    ld [Stage], a
    ld a, [SramRecord + 5]
    cp EventAnchor + 1
    jr nc, .invalid
    ld [Event1], a
    ld a, [SramRecord + 6]
    cp GateSeeds + 1
    jr nc, .invalid
    ld [Gate], a
    ld a, [SramRecord + 7]
    cp AidKept + 1
    jr nc, .invalid
    ld [Aid], a
    ld a, [SramRecord + 8]
    ld [WitnessMask], a
    ld a, [SramRecord + 9]
    ld b, a
    and 3
    ld [Promise], a
    ld a, b
    rrca
    rrca
    and 1
    ld [EndingReached], a
    ld a, b
    swap a
    and $0f
    ld [Retries], a
    ; Derive canonical Supply & Delay deterministically from Aid
    ld a, [Aid]
    cp AidLent
    jr z, .aidLent
    cp AidKept
    jr z, .aidKept
    ld a, 6
    ld [Supply], a
    xor a
    ld [Delay], a
    jr .visitsUp
.aidLent
    ld a, 4
    ld [Supply], a
    xor a
    ld [Delay], a
    jr .visitsUp
.aidKept
    ld a, 6
    ld [Supply], a
    ld a, 2
    ld [Delay], a
.visitsUp
    ld a, [SramRecord + 10]
    inc a
    ld [Visits], a
    xor a
    ld [SramEnable], a
    ; Persist incremented Visits counter (still canonical-only, zero prose!)
    call SaveSram
    ret
.invalid
    xor a
    ld [SramEnable], a
    ret

; Compute exact 8-bit canonical digest over Stage..EndingReached (10 bytes).
; Returns digest in A. Must match LowWaterState::sm83_canon_digest in Rust.
CanonDigest:
    ld hl, CanonStart
    ld b, CanonEnd - CanonStart
    ld a, $5a
.loop
    rlca
    add [hl]
    xor $a5
    inc hl
    dec b
    jr nz, .loop
    ret

; ---------------------------------------------------------------------------
; Authentic 4-channel DMG APU melody engine (arrangement shifts on Gate choice)
; Safe CH3 wave RAM load ONCE at init while CH3 DAC is OFF; never touched again.
; ---------------------------------------------------------------------------
AudioInit:
    ld a, $80
    ldh [NR52], a
    ld a, $77
    ldh [NR50], a
    ld a, $ff
    ldh [NR51], a
    ; Preload CH3 bass wave once while CH3 DAC is off (DMG hardware safe)
    xor a
    ldh [NR30], a
    ld hl, WaveRam
    ld de, Ch3WaveData
    ld b, 16
.copyWave
    ld a, [de]
    inc de
    ld [hli], a
    dec b
    jr nz, .copyWave
    ld a, $80
    ldh [NR30], a
    xor a
    ld [AudioDiv], a
    ld [AudioStep], a
    call AudioSyncSong
    ret

AudioSyncSong:
    ld a, [EndingReached]
    and a
    jr nz, .songEnding
    ld a, [Gate]
    cp GateFerry
    jr z, .songFerry
    cp GateSeeds
    jr z, .songSeeds
    xor a
    jr .setSong
.songFerry
    ld a, 1
    jr .setSong
.songSeeds
    ld a, 2
    jr .setSong
.songEnding
    ld a, 3
.setSong
    ld [AudioSong], a
    xor a
    ld [AudioDiv], a
    ld [AudioStep], a
    ret

AudioTick:
    ld a, [AudioDiv]
    and a
    jr nz, .decDiv
    ld a, 15
    ld [AudioDiv], a
    ; Index = AudioSong * 8 + AudioStep (0..31)
    ld a, [AudioSong]
    add a
    add a
    add a
    ld hl, AudioStep
    add [hl]
    ld c, a
    ; Advance step (0..7)
    ld a, [hl]
    inc a
    and 7
    ld [hl], a
    ; --- CH1 Pulse Lead (11-bit period = $0400 | table_lo) ---
    ld hl, SongCh1
    ld b, 0
    add hl, bc
    ld a, [hl]
    and a
    jr z, .ch2
    ld d, a
    xor a
    ldh [NR10], a
    ld a, $80
    ldh [NR11], a
    ld a, $82
    ldh [NR12], a
    ld a, d
    ldh [NR13], a
    ld a, $85 ; trigger, hi=5
    ldh [NR14], a
.ch2
    ; --- CH2 Pulse Harmony (rest when table byte == 0) ---
    ld hl, SongCh2
    ld b, 0
    add hl, bc
    ld a, [hl]
    and a
    jr z, .ch3
    ld d, a
    ld a, $40
    ldh [NR21], a
    ld a, $53
    ldh [NR22], a
    ld a, d
    ldh [NR23], a
    ld a, $84 ; trigger, hi=4
    ldh [NR24], a
.ch3
    ; --- CH3 Preloaded Wave Bass (authored rest via NR32=0, never pops DAC) ---
    ld hl, SongCh3
    ld b, 0
    add hl, bc
    ld a, [hl]
    and a
    jr z, .ch3Rest
    ld d, a
    ld a, $40 ; 50% output volume
    ldh [NR32], a
    ld a, d
    ldh [NR33], a
    ld a, $83 ; trigger, hi=3
    ldh [NR34], a
    jr .ch4
.ch3Rest
    xor a
    ldh [NR32], a
.ch4
    ; --- CH4 Soft Tide Noise (beats 0 and 4 except Ending quiet rest) ---
    ld a, [AudioSong]
    cp 3
    ret z
    ld a, c
    and 3
    ret nz
    ld a, $21
    ldh [NR42], a
    ld a, $53
    ldh [NR43], a
    ld a, $80
    ldh [NR44], a
    ret
.decDiv
    dec a
    ld [AudioDiv], a
    ret

ReadRow:
    ldh [JOYP], a
    REPT 4
        ldh a, [JOYP]
    ENDR
    cpl
    and $0f
    ret

; ---------------------------------------------------------------------------
; VBlank rendering (sprites, atomic village map patches, Window HUD card)
; ---------------------------------------------------------------------------
Draw:
    call DrawSprites
    ld a, [DirtyMap]
    and a
    jr z, .checkCard
    xor a
    ld [DirtyMap], a
    jp PatchVillageMap
.checkCard
    jp DrawWindowCard

; Write 4 active 8x8 OAM objects (Player, Kit, Ivo, Nell). Max 4/scanline <= 10.
DrawSprites:
    ld hl, ObjTable
    ; Sprite 0: Player
    ld a, [PlayerY]
    add a
    add a
    add a
    add 16
    ld [hli], a
    ld a, [PlayerX]
    add a
    add a
    add a
    add 8
    ld [hli], a
    ld a, TileSprPlayer
    ld [hli], a
    ld a, [Facing]
    and a
    jr z, .pRight
    ld a, $20
.pRight
    ld [hli], a
    ; Sprite 1: Kit at Dock (3, 5)
    ld a, 5 * 8 + 16
    ld [hli], a
    ld a, 3 * 8 + 8
    ld [hli], a
    ld a, TileSprKit
    ld [hli], a
    xor a
    ld [hli], a
    ; Sprite 2: Ivo at Sluice Gate (9, 5)
    ld a, 5 * 8 + 16
    ld [hli], a
    ld a, 9 * 8 + 8
    ld [hli], a
    ld a, TileSprIvo
    ld [hli], a
    xor a
    ld [hli], a
    ; Sprite 3: Nell at Seed Beds (16, 5)
    ld a, 5 * 8 + 16
    ld [hli], a
    ld a, 16 * 8 + 8
    ld [hli], a
    ld a, TileSprNell
    ld [hli], a
    xor a
    ld [hli], a
    ret

; Patch history-visible village tiles atomically in one VBlank (~350 T-cycles).
; Yields 5 pairwise-distinct 160x112 scenes: Arrival + H0, H1, H2, H3.
PatchVillageMap:
    ; 1. Gate wheel at (10, 5), Dock bay at (2..4, 9), Seed beds at (14..17, 9)
    ld a, [Gate]
    cp GateFerry
    jr z, .gateFerry
    cp GateSeeds
    jr z, .gateSeeds
    ; Arrival (uncommitted)
    ld a, TileSluiceBar
    ld [$9800 + 5 * 32 + 10], a
    ld a, TileWater
    ld [$9800 + 9 * 32 + 2], a
    ld [$9800 + 9 * 32 + 3], a
    ld [$9800 + 9 * 32 + 4], a
    ld a, TileFurrowIdle
    ld [$9800 + 9 * 32 + 14], a
    ld [$9800 + 9 * 32 + 15], a
    ld [$9800 + 9 * 32 + 16], a
    ld [$9800 + 9 * 32 + 17], a
    jr .patchAid
.gateFerry
    ld a, TileGateWest
    ld [$9800 + 5 * 32 + 10], a
    ld a, TileWaterWave
    ld [$9800 + 9 * 32 + 2], a
    ld a, TileBoat
    ld [$9800 + 9 * 32 + 3], a
    ld a, TileWaterWave
    ld [$9800 + 9 * 32 + 4], a
    ld a, TileFurrowFlood
    ld [$9800 + 9 * 32 + 14], a
    ld [$9800 + 9 * 32 + 15], a
    ld [$9800 + 9 * 32 + 16], a
    ld [$9800 + 9 * 32 + 17], a
    jr .patchAid
.gateSeeds
    ld a, TileGateEast
    ld [$9800 + 5 * 32 + 10], a
    ld a, TileDryBed
    ld [$9800 + 9 * 32 + 2], a
    ld [$9800 + 9 * 32 + 3], a
    ld [$9800 + 9 * 32 + 4], a
    ld a, TileFurrowDry
    ld [$9800 + 9 * 32 + 14], a
    ld [$9800 + 9 * 32 + 15], a
    ld [$9800 + 9 * 32 + 16], a
    ld [$9800 + 9 * 32 + 17], a
.patchAid
    ; 2. Storm lamps at west (5, 6) & east (14, 6), crate at (8, 6), convoy flag at (11, 6)
    ld a, [Aid]
    cp AidLent
    jr z, .aidLent
    cp AidKept
    jr z, .aidKept
    ; Default arrival props
    ld a, TileLampDark
    ld [$9800 + 6 * 32 + 5], a
    ld [$9800 + 6 * 32 + 14], a
    ld a, TileCrateFull
    ld [$9800 + 6 * 32 + 8], a
    ld a, TilePost
    ld [$9800 + 6 * 32 + 11], a
    ret
.aidLent
    ld a, TileCrateEmpty
    ld [$9800 + 6 * 32 + 8], a
    ld a, TilePost
    ld [$9800 + 6 * 32 + 11], a
    ; Light the losing side's lantern!
    ld a, [Gate]
    cp GateFerry
    jr z, .lampEast
    ld a, TileLampLit
    ld [$9800 + 6 * 32 + 5], a
    ld a, TileLampDark
    ld [$9800 + 6 * 32 + 14], a
    ret
.lampEast
    ld a, TileLampDark
    ld [$9800 + 6 * 32 + 5], a
    ld a, TileLampLit
    ld [$9800 + 6 * 32 + 14], a
    ret
.aidKept
    ld a, TileCrateFull
    ld [$9800 + 6 * 32 + 8], a
    ld a, TileFlagConvoy
    ld [$9800 + 6 * 32 + 11], a
    ld a, TileLampDark
    ld [$9800 + 6 * 32 + 5], a
    ld [$9800 + 6 * 32 + 14], a
    ret

DrawWindowCard:
    call SelectCard
    ld hl, Page
    cp [hl]
    ret z
    ld [hl], a
    ; Copy 2 rows x 18 tiles from DE into Window $9c21 and $9c41 using pop de (di active)
    ld [SavedSP], sp
    ld h, d
    ld l, e
    ld sp, hl
    ld hl, $9c21
    REPT 9
        pop de
        ld a, e
        ld [hli], a
        ld a, d
        ld [hli], a
    ENDR
    ld hl, $9c41
    REPT 9
        pop de
        ld a, e
        ld [hli], a
        ld a, d
        ld [hli], a
    ENDR
    ld hl, SavedSP
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld sp, hl
    ret

; Select Window card ID in A and 36-byte pointer in DE.
SelectCard:
    ld a, [UiMode]
    cp ModeCrossing
    jp z, .crossing
    cp ModeGate
    jp z, .gate
    cp ModeAid
    jp z, .aid
    cp ModeDialogue
    jp z, .dialogue
    ; ModeWalk: stage-driven HUD
    ld a, [Stage]
    cp StageEnding
    jr z, .walkEnding
    cp StageReturn
    jr z, .walkReturn
    ld a, [ModelOn]
    and a
    jr nz, .walkArriveMl
    ld de, CardArriveOff
    ld a, 0
    ret
.walkArriveMl
    ld de, CardArriveOn
    ld a, 1
    ret
.walkReturn
    ld a, [ModelOn]
    and a
    jr nz, .walkReturnMl
    ld de, CardReturnOff
    ld a, 2
    ret
.walkReturnMl
    ld de, CardReturnOn
    ld a, 3
    ret
.walkEnding
    ld a, [Gate]
    cp GateFerry
    jr nz, .endSeeds
    ld a, [Aid]
    cp AidLent
    jr nz, .endH1
    ld de, CardEndH0
    ld a, 4
    ret
.endH1
    ld de, CardEndH1
    ld a, 5
    ret
.endSeeds
    ld a, [Aid]
    cp AidLent
    jr nz, .endH3
    ld de, CardEndH2
    ld a, 6
    ret
.endH3
    ld de, CardEndH3
    ld a, 7
    ret
.crossing
    ld a, [SlipBanner]
    and a
    jr z, .verbCard
    ld de, CardSlip
    ld a, 8
    ret
.verbCard
    ld a, [VerbCursor]
    cp 1
    jr z, .verbRelay
    cp 2
    jr z, .verbAnchor
    ld de, CardVerbBrace
    ld a, 9
    ret
.verbRelay
    ld de, CardVerbRelay
    ld a, 10
    ret
.verbAnchor
    ld de, CardVerbAnchor
    ld a, 11
    ret
.gate
    ld de, CardGateChoice
    ld a, 12
    ret
.aid
    ld de, CardAidChoice
    ld a, 13
    ret
.dialogue
    ld a, [Stage]
    cp StageReturn
    jr nc, .returnDialogue
    ld a, [TalkVillager]
    and a
    jr nz, .preNell
    ld de, CardPreKit
    ld a, 14
    ret
.preNell
    ld de, CardPreNell
    ld a, 15
    ret
.returnDialogue
    ; Check if validated native SM83 look-back is active, fresh, and matches villager!
    ld a, [ModelOn]
    and a
    jr z, .authoredRecomb
    ld a, [LbStatus]
    cp LbStatusMlOk
    jr nz, .authoredRecomb
    ld a, [LbTarget]
    ld hl, TalkVillager
    cp [hl]
    jr nz, .authoredRecomb
    ld a, [LbRevLo]
    ld hl, RevLo
    cp [hl]
    jr nz, .authoredRecomb
    ld a, [LbRevHi]
    ld hl, RevHi
    cp [hl]
    jr nz, .authoredRecomb
    ; Validated SM83 look-back line: index = TalkVillager * 4 + (LbClass & 3)
    ld a, [TalkVillager]
    add a
    add a
    ld b, a
    ld a, [LbClass]
    and 3
    add b
    ld c, a
    add 24 ; card IDs 24..31
    push af
    ld a, c
    call Lookup36TableLb
    pop af
    ret
.authoredRecomb
    ; Strong authored recombination: index = TalkVillager * 4 + history_id (0..3)
    ld a, [TalkVillager]
    add a
    add a
    ld b, a
    ld a, [Gate]
    cp GateSeeds
    jr nz, .recombAid
    inc b
    inc b
.recombAid
    ld a, [Aid]
    cp AidKept
    jr nz, .recombDone
    inc b
.recombDone
    ld a, b
    add 16 ; card IDs 16..23
    push af
    ld a, b
    call Lookup36TableRecomb
    pop af
    ret

; Compute DE = table + A * 36 (A in 0..7).
Lookup36TableRecomb:
    ld hl, RecombCards
    jr Mul36Add
Lookup36TableLb:
    ld hl, LookbackCards
Mul36Add:
    ; A * 36 = A * 32 + A * 4
    ld b, a
    add a
    add a ; A * 4
    ld c, a
    add a
    add a
    add a ; A * 32 (max 7*32 = 224 < 256)
    ld e, a
    ld d, 0
    add hl, de
    ld e, c
    add hl, de
    ld d, h
    ld e, l
    ret

IF DEF(LW_PROBE)
; Diagnostic probe: verifies post-draw LY stays in 144..=152 (halts LCD off on
; overrun) and draws 10 telemetry glyphs into unused sky row 0 ($9800..$9809):
;   [0]=LY-144, [1]=Stage, [2]=History(0..4), [3]=ModelOn, [4]=LbStep,
;   [5]=LbStatus, [6]=LbClass, [7]=CanonDigestHi, [8]=CanonDigestLo, [9]=Visits&15
LowWaterProbe:
    ld a, [Stage]
    add FontBase
    ld [$9800 + 1], a
    ; History ID (0..3 if Gate & Aid set, 4 if unset)
    ld a, [Gate]
    and a
    jr z, .histUnset
    ld b, 0
    cp GateSeeds
    jr nz, .hAid
    ld b, 2
.hAid
    ld a, [Aid]
    and a
    jr z, .histUnset
    cp AidKept
    jr nz, .hReady
    inc b
.hReady
    ld a, b
    jr .writeHist
.histUnset
    ld a, 4
.writeHist
    add FontBase
    ld [$9800 + 2], a
    ld a, [ModelOn]
    add FontBase
    ld [$9800 + 3], a
    ld a, [LbStep]
    add FontBase
    ld [$9800 + 4], a
    ld a, [LbStatus]
    add FontBase
    ld [$9800 + 5], a
    ld a, [LbClass]
    add FontBase
    ld [$9800 + 6], a
    call CanonDigest
    ld b, a
    swap a
    and $0f
    add FontBase
    ld [$9800 + 7], a
    ld a, b
    and $0f
    add FontBase
    ld [$9800 + 8], a
    ld a, [Visits]
    and $0f
    add FontBase
    ld [$9800 + 9], a
    ; Sample LY AFTER all Draw + Probe VRAM writes so overrun is impossible to hide.
    ldh a, [LY]
    cp 144
    jr c, .overrun
    cp 153
    jr nc, .overrun
    sub 144
    add FontBase
    ld [$9800 + 0], a
    ret
.overrun
    xor a
    ldh [LCDC], a
.halt
    halt
    jr .halt
ENDC

; ---------------------------------------------------------------------------
; Packed ROM0 data: SM83 look-back weights, 4-ch APU tables, cards, map, tiles
; ---------------------------------------------------------------------------

; 4 classes x 7 signed i8 bytes = 28 bytes (exact match to LOOKBACK_WEIGHTS in Rust)
LookbackWeights::
    db 3, 2, 1, 1, 1, 0, 1         ; Class 0: Ferry + Lent
    db 3, $fe, 1, 1, 1, 0, 1       ; Class 1: Ferry + Kept
    db $fd, 2, $ff, 1, 1, 0, 1     ; Class 2: Seeds + Lent
    db $fd, $fe, $ff, 1, 1, 0, 1   ; Class 3: Seeds + Kept
LookbackWeightsEnd::

; Original 16-byte warm CH3 wave bass (32 4-bit samples)
Ch3WaveData:
    db $12, $46, $8a, $bd, $ef, $fe, $dc, $a8
    db $64, $21, $12, $35, $78, $9a, $86, $42

; 4-channel DMG APU song tables (4 songs x 8 steps = 32 bytes per channel)
; 0 = authored rest. Distinct arrangements for Arrival (0), Ferry (1), Seeds (2), Ending (3).
SongCh1:
    db $40, 0, $60, 0, $50, 0, $30, 0           ; Arrival: sparse overcast
    db $50, $78, $98, $b0, $98, $78, $88, $50   ; Ferry: open rising fifths
    db $38, $60, $80, $60, $90, $80, $60, $48   ; Seeds: warm pastoral fourths
    db $60, 0, $40, 0, $30, 0, 0, 0             ; Ending: quiet closing cadence
SongCh2:
    db 0, 0, $20, 0, 0, 0, $10, 0               ; Arrival: minimal pulse
    db $20, 0, $50, $70, $50, 0, $40, $20       ; Ferry: rhythmic answer
    db $18, $38, 0, $38, $58, 0, $38, $18       ; Seeds: gentle counter-line
    db 0, 0, 0, 0, 0, 0, 0, 0                   ; Ending: authored quiet rest
SongCh3:
    db $20, 0, $20, 0, $10, 0, $10, 0           ; Arrival: low steady bass
    db $30, $30, $50, $50, $60, $60, $40, $30   ; Ferry: moving channel bass
    db $18, $18, $38, $18, $48, $48, $28, $18   ; Seeds: warm earthy drone
    db $20, 0, 0, 0, $10, 0, 0, 0               ; Ending: sparse bass rest

; Zero-gap uppercase alphanumeric CHARMAP (0 = space, 32..57 = A..Z, 58..67 = 0..9)
CHARMAP " ", 0
CHARMAP "A", 32
CHARMAP "B", 33
CHARMAP "C", 34
CHARMAP "D", 35
CHARMAP "E", 36
CHARMAP "F", 37
CHARMAP "G", 38
CHARMAP "H", 39
CHARMAP "I", 40
CHARMAP "J", 41
CHARMAP "K", 42
CHARMAP "L", 43
CHARMAP "M", 44
CHARMAP "N", 45
CHARMAP "O", 46
CHARMAP "P", 47
CHARMAP "Q", 48
CHARMAP "R", 49
CHARMAP "S", 50
CHARMAP "T", 51
CHARMAP "U", 52
CHARMAP "V", 53
CHARMAP "W", 54
CHARMAP "X", 55
CHARMAP "Y", 56
CHARMAP "Z", 57
CHARMAP "0", 58
CHARMAP "1", 59
CHARMAP "2", 60
CHARMAP "3", 61
CHARMAP "4", 62
CHARMAP "5", 63
CHARMAP "6", 64
CHARMAP "7", 65
CHARMAP "8", 66
CHARMAP "9", 67

MACRO card
    db \1
    db \2
ENDM

CardArriveOff:  card "LOW WATER  ML OFF ", "A GATE  TALK K N  "
CardArriveOn:   card "LOW WATER  ML ON  ", "A GATE  TALK K N  "
CardReturnOff:  card "VILLAGE REMEMBERS ", "TALK K N  A ENDING"
CardReturnOn:   card "VILLAGE  ML READY ", "TALK K N  A ENDING"
CardEndH0:      card "H0 FERRY AND LAMP ", "SAVED  START NEW  "
CardEndH1:      card "H1 FERRY NO LAMP  ", "SAVED  START NEW  "
CardEndH2:      card "H2 SEEDS AND LAMP ", "SAVED  START NEW  "
CardEndH3:      card "H3 SEEDS NO LAMP  ", "SAVED  START NEW  "
CardSlip:       card "SLIP TRY AGAIN    ", "B VERB  A ACT     "
CardVerbBrace:  card "CROSSING  BRACE   ", "B NEXT  A COMMIT  "
CardVerbRelay:  card "CROSSING  RELAY   ", "B NEXT  A COMMIT  "
CardVerbAnchor: card "CROSSING  ANCHOR  ", "B NEXT  A COMMIT  "
CardGateChoice: card "GATE  A FERRY     ", "      B SEED BEDS "
CardAidChoice:  card "AID   A LEND LAMP ", "      B KEEP LAMP "
CardPreKit:     card "KIT  THREE STRAND ", "BY THE BAY TONIGHT"
CardPreNell:    card "NELL  WINTER CROP ", "NEEDS DRY BEDS    "

; 8/8 distinct authored recombination cards (Villager * 4 + History 0..3)
RecombCards:
    card "THREE HOME BY LAMP", "KIT  AUTH RECOMB  "
    card "THREE HOME IN DARK", "KIT  AUTH RECOMB  "
    card "FERRY HELD BY LAMP", "KIT  AUTH RECOMB  "
    card "LONG ROW NO LAMP  ", "KIT  AUTH RECOMB  "
    card "HALF ROW BY LAMP  ", "NELL AUTH RECOMB  "
    card "HALF ROW IN DARK  ", "NELL AUTH RECOMB  "
    card "BEDS DRY LAMP SENT", "NELL AUTH RECOMB  "
    card "BEDS DRY FERRY FAR", "NELL AUTH RECOMB  "

; 8/8 distinct validated native SM83 look-back cards (Villager * 4 + Class 0..3)
LookbackCards:
    card "LAMP KEPT OUR OARS", "KIT  SM83 LOOKBACK"
    card "DARK WATER WE MADE", "KIT  SM83 LOOKBACK"
    card "YOUR LAMP HELD BAY", "KIT  SM83 LOOKBACK"
    card "WE WAITED OUT TIDE", "KIT  SM83 LOOKBACK"
    card "LAMP SAVED MY ROWS", "NELL SM83 LOOKBACK"
    card "COLD MUD HALF CROP", "NELL SM83 LOOKBACK"
    card "DRY FURROWS SHARED", "NELL SM83 LOOKBACK"
    card "DRY CROP QUIET BAY", "NELL SM83 LOOKBACK"

; 20x14 base village circuit BG map ($9800, 280 bytes)
BaseMap:
    ; Row 0: clear sky (probe row in LW_PROBE)
    db 1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1
    ; Row 1: dusk clouds
    db 1,2,2,1,1,1,1,2,2,1,1,1,1,1,2,2,1,1,1,1
    ; Row 2: sky horizon
    db 1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1
    ; Row 3: village roofs (Kit cottage West, Ivo gatehouse Center, Nell shed East)
    db 1,1,8,8,8,1,1,1,8,8,8,8,1,1,1,8,8,8,1,1
    ; Row 4: village walls
    db 1,1,7,7,7,1,1,1,7,7,7,7,1,1,1,7,7,7,1,1
    ; Row 5: NPC ledges + sluice wheel at (10,5)
    db 26,26,7,26,7,26,26,26,7,26,29,7,26,26,26,7,26,7,26,26
    ; Row 6: upper steps (x=3,9,16), lamps (x=5,14), crate (x=8), flag post (x=11)
    db 31,31,31,6,31,15,31,31,17,6,31,27,31,31,15,31,6,31,31,31
    ; Row 7: main horizontal walkable village circuit (x=2..17)
    db 28,28,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6,6,28,28
    ; Row 8: dock pier, river embankment, seed terrace edge
    db 28,30,30,30,30,6,26,26,26,26,26,26,26,26,6,26,26,26,26,28
    ; Row 9: dynamic row! Dock bay (2..4), river channel (6..13), seed beds (14..17)
    db 3,3,3,3,3,6,3,3,3,3,3,3,3,3,6,14,14,14,31,31
    ; Row 10: water and soil lower edge + walkways (x=5, 14)
    db 3,3,3,3,3,6,3,3,3,3,3,3,3,3,6,31,31,31,31,31
    ; Row 11: lower walkable bank circuit (x=5..14)
    db 3,3,28,28,26,6,6,6,6,6,6,6,6,6,6,26,28,28,31,31
    ; Row 12: reeds and lower shore
    db 3,3,3,28,28,26,26,26,26,26,26,26,26,26,26,26,28,28,31,31
    ; Row 13: dusk bay foreground
    db 3,3,3,3,3,3,28,28,3,3,3,3,28,28,3,3,3,3,28,28
BaseMapEnd::

; ---------------------------------------------------------------------------
; Shared 4-shade 8x8 tile dictionary (32 scene/sprite tiles + 36 font tiles)
; ---------------------------------------------------------------------------
Tiles::
; 0: Blank / Space (shade 0)
    db $00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00
; 1: Sky (shade 0)
    db $00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00,$00
; 2: Dusk cloud (shade 0/1)
    db $00,$00,$00,$00,$3c,$00,$7e,$00,$ff,$00,$7e,$00,$00,$00,$00,$00
; 3: Calm bay water (shade 1/2)
    db $ff,$00,$ff,$00,$aa,$55,$ff,$00,$ff,$00,$55,$aa,$ff,$00,$ff,$00
; 4: Open Ferry channel wave (shade 2/3)
    db $00,$ff,$3c,$ff,$ff,$ff,$c3,$ff,$00,$ff,$3c,$ff,$ff,$ff,$c3,$ff
; 5: Drained dry stone bed (shade 0/1)
    db $00,$00,$66,$00,$66,$00,$00,$00,$18,$00,$99,$00,$00,$00,$42,$00
; 6: Footbridge plank / walkable path (shade 1/2)
    db $ff,$ff,$ff,$00,$ff,$00,$aa,$55,$ff,$00,$ff,$00,$ff,$00,$ff,$ff
; 7: Cottage / gatehouse stone wall (shade 2/3)
    db $ff,$ff,$00,$ff,$18,$ff,$00,$ff,$ff,$ff,$00,$ff,$81,$ff,$00,$ff
; 8: Gabled dark roof (shade 2/3)
    db $00,$3c,$3c,$7e,$7e,$ff,$ff,$ff,$ff,$ff,$aa,$ff,$ff,$ff,$ff,$ff
; 9: Sluice gate OPEN WEST (Ferry)
    db $ff,$ff,$81,$ff,$99,$ff,$b9,$ff,$b9,$ff,$99,$ff,$81,$ff,$ff,$ff
; 10: Sluice gate OPEN EAST (Seeds)
    db $ff,$ff,$81,$ff,$99,$ff,$9d,$ff,$9d,$ff,$99,$ff,$81,$ff,$ff,$ff
; 11: Ferry boat silhouette (4-shade)
    db $00,$00,$10,$10,$18,$18,$1c,$1c,$ff,$ff,$7e,$ff,$3c,$ff,$00,$ff
; 12: Dry sprouted seed furrow (Seeds chosen)
    db $24,$00,$66,$24,$24,$24,$ff,$00,$24,$00,$66,$24,$24,$24,$ff,$00
; 13: Flooded seed furrow (Ferry chosen)
    db $ff,$00,$aa,$ff,$ff,$00,$55,$ff,$ff,$00,$aa,$ff,$ff,$00,$55,$ff
; 14: Idle tilled seed soil
    db $ff,$00,$00,$ff,$ff,$00,$00,$00,$ff,$00,$00,$ff,$ff,$00,$00,$00
; 15: Dark lantern post
    db $00,$00,$18,$18,$3c,$3c,$3c,$3c,$18,$18,$18,$18,$18,$18,$3c,$3c
; 16: Lit storm lamp (bright shade-0 core inside shade-3 frame!)
    db $18,$00,$3c,$3c,$66,$42,$66,$42,$3c,$3c,$18,$18,$18,$18,$3c,$3c
; 17: Full supply crate
    db $ff,$ff,$81,$ff,$bd,$ff,$a5,$ff,$a5,$ff,$bd,$ff,$81,$ff,$ff,$ff
; 18: Empty spent crate (Reserve aid spent)
    db $ff,$ff,$81,$81,$81,$00,$81,$00,$81,$00,$81,$00,$81,$81,$ff,$ff
; 19: Convoy banner flag (Convoy aid delay)
    db $18,$18,$1f,$1f,$1f,$18,$1f,$1f,$18,$18,$18,$18,$18,$18,$3c,$3c
; 20: Window top border rule (shade 3)
    db $00,$00,$00,$00,$ff,$ff,$ff,$ff,$00,$00,$00,$00,$00,$00,$00,$00
; 21: Compact original Tokens4 family micro-mark ("T4", 8x8)
    db $ff,$ff,$00,$00,$e8,$e8,$4a,$4a,$4f,$4f,$42,$42,$00,$00,$ff,$ff
; 22: Player traveler silhouette (OAM sprite)
    db $00,$00,$3c,$3c,$24,$3c,$3c,$3c,$18,$3c,$3c,$7e,$24,$66,$66,$66
; 23: Kit silhouette at Dock (OAM sprite)
    db $00,$00,$18,$3c,$3c,$3c,$18,$18,$3c,$7e,$3c,$3c,$24,$24,$24,$66
; 24: Ivo silhouette at Sluice Gate (OAM sprite)
    db $00,$00,$7e,$7e,$3c,$3c,$18,$3c,$7e,$7e,$3c,$3c,$24,$24,$66,$66
; 25: Nell silhouette at Seed Beds (OAM sprite)
    db $00,$00,$3c,$18,$7e,$3c,$3c,$3c,$18,$3c,$3c,$7e,$66,$7e,$24,$24
; 26: Shore bank (shade 1/2)
    db $ff,$00,$ff,$00,$00,$ff,$ff,$00,$ff,$00,$00,$ff,$ff,$00,$ff,$00
; 27: Wooden post
    db $00,$00,$18,$18,$18,$18,$18,$18,$18,$18,$18,$18,$3c,$3c,$3c,$3c
; 28: Reeds
    db $24,$00,$24,$24,$66,$24,$66,$66,$24,$66,$24,$66,$ff,$ff,$ff,$ff
; 29: Unset sluice bar
    db $ff,$ff,$81,$ff,$81,$ff,$ff,$ff,$ff,$ff,$81,$ff,$81,$ff,$ff,$ff
; 30: Dock pier timber
    db $ff,$ff,$ff,$00,$ff,$ff,$18,$18,$18,$18,$18,$18,$ff,$00,$ff,$00
; 31: Village grass terrace
    db $00,$00,$22,$00,$00,$00,$88,$00,$00,$00,$44,$00,$00,$00,$11,$00
SceneTilesEnd::

; Zero-gap 2bpp uppercase font (A..Z = tiles 32..57, 0..9 = tiles 58..67)
MACRO glyph
    REPT 8
        db \1, \1
        SHIFT
    ENDR
ENDM

; A..Z (32..57)
    glyph $3c,$66,$66,$7e,$66,$66,$66,$00 ; A
    glyph $7c,$66,$66,$7c,$66,$66,$7c,$00 ; B
    glyph $3c,$66,$60,$60,$60,$66,$3c,$00 ; C
    glyph $78,$6c,$66,$66,$66,$6c,$78,$00 ; D
    glyph $7e,$60,$60,$78,$60,$60,$7e,$00 ; E
    glyph $7e,$60,$60,$78,$60,$60,$60,$00 ; F
    glyph $3c,$66,$60,$6e,$66,$66,$3c,$00 ; G
    glyph $66,$66,$66,$7e,$66,$66,$66,$00 ; H
    glyph $3c,$18,$18,$18,$18,$18,$3c,$00 ; I
    glyph $1e,$0c,$0c,$0c,$6c,$6c,$38,$00 ; J
    glyph $66,$6c,$78,$70,$78,$6c,$66,$00 ; K
    glyph $60,$60,$60,$60,$60,$60,$7e,$00 ; L
    glyph $63,$77,$7f,$6b,$63,$63,$63,$00 ; M
    glyph $66,$76,$7e,$7e,$6e,$66,$66,$00 ; N
    glyph $3c,$66,$66,$66,$66,$66,$3c,$00 ; O
    glyph $7c,$66,$66,$7c,$60,$60,$60,$00 ; P
    glyph $3c,$66,$66,$66,$6a,$6c,$36,$00 ; Q
    glyph $7c,$66,$66,$7c,$6c,$66,$66,$00 ; R
    glyph $3c,$66,$60,$3c,$06,$66,$3c,$00 ; S
    glyph $7e,$18,$18,$18,$18,$18,$18,$00 ; T
    glyph $66,$66,$66,$66,$66,$66,$3c,$00 ; U
    glyph $66,$66,$66,$66,$66,$3c,$18,$00 ; V
    glyph $63,$63,$63,$6b,$7f,$77,$63,$00 ; W
    glyph $66,$66,$3c,$18,$3c,$66,$66,$00 ; X
    glyph $66,$66,$66,$3c,$18,$18,$18,$00 ; Y
    glyph $7e,$06,$0c,$18,$30,$60,$7e,$00 ; Z
; 0..9 (58..67)
    glyph $3c,$66,$6e,$76,$66,$66,$3c,$00 ; 0
    glyph $18,$38,$18,$18,$18,$18,$7e,$00 ; 1
    glyph $3c,$66,$06,$1c,$30,$60,$7e,$00 ; 2
    glyph $3c,$66,$06,$1c,$06,$66,$3c,$00 ; 3
    glyph $0c,$1c,$3c,$6c,$7e,$0c,$0c,$00 ; 4
    glyph $7e,$60,$7c,$06,$06,$66,$3c,$00 ; 5
    glyph $3c,$60,$7c,$66,$66,$66,$3c,$00 ; 6
    glyph $7e,$06,$0c,$18,$30,$30,$30,$00 ; 7
    glyph $3c,$66,$66,$3c,$66,$66,$3c,$00 ; 8
    glyph $3c,$66,$66,$3e,$06,$0c,$38,$00 ; 9
TilesEnd:
