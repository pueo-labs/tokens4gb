; Work RAM. Two sets of line tables are built in turn: one is on the screen
; while the other is being written.
SECTION "Objects", WRAM0[$c000]
wObjects: ds 160

SECTION "Lines A", WRAM0[$c100]
wScrollA: ds 145
SECTION "Lines A row", WRAM0[$c200]
wRowA: ds 145
SECTION "Lines A shade", WRAM0[$c300]
wShadeA: ds 145
SECTION "Lines B", WRAM0[$c400]
wScrollB: ds 145
SECTION "Lines B row", WRAM0[$c500]
wRowB: ds 145
SECTION "Lines B shade", WRAM0[$c600]
wShadeB: ds 145
SECTION "Transfer queue", WRAM0[$c700]
wQueue: ds 256

SECTION "Rates", WRAM0[$c800]
wRates: ds 8
wRowRate: ds 18          ; rate slot for every tile row

SECTION "World", WRAM0
wWorld:
wX: dw                   ; walker, in path pixels
wXSub: db
wY: db                   ; line the walker stands on
wFace: db                ; 0 east, $20 west
wPose: db                ; 0 stand, 1 walk, 2 hurry, 3 sit, 4 look up
wStride: db
wStill: db               ; frames without input, saturating
wLift: db                ; how high the seat under the walker is
wSeat: db                ; the height of the seat being used
wSeatX: dw
wSitTime: dw             ; frames seated this time
wCam: dw
wCamGoal: dw
wCamWay: db              ; $80 when it last moved west
wCamRest: db             ; frames since it moved, up to CAM_REST
wColumnL: db
wColumnR: db
wColumns: db             ; level width in tiles
wMainTop: db
wMainRows: db
wWater: db
wPlaceWidth: dw
wPlaceBank: db
wColumnSource: dw
wGroundSource: dw
wHourBase: dw            ; the first hour of this place
wHourSource: dw          ; the hour on the screen
wHourCount: db
wHour: db
wSailSource: dw
wStrip: dw               ; the train, where this place has one
wSailOn: db
wSailClock: db
wSailFrame: db
wSailStep: db
wSailPage: db
wSailStill: db
wFade: db                ; 0 clear to 3 black
wDirtyShade: db
wDirtyPaper: db          ; the same when only the paper moved
wDusk: db                ; extra steps of dark for the scenery alone
wDirtyRow: db
wFlat: db                ; constant palette screens
wFlatShade: db
wFlatRow: db             ; vertical scroll of a flat screen
wPaperY: db              ; top line of the paper window
wRipple: db              ; water strength, 0 calm to 3 rough
wRippleTime: dw
wRipplePhase: db
wTrain: dw
wTrainOn: db
wTrainColumn: db
wFrozen: db              ; 1 while a script owns the walker
wHideWalker: db
wPrompt: db              ; entity index plus one under the walker
wPlate: db               ; frames left for a caption

DEF FX_COUNT EQU 10
DEF FX_SIZE EQU 12
SECTION "Effects", WRAM0
wFx: ds FX_COUNT * FX_SIZE

SECTION "Engine", WRAM0
wMaxVBlank: db           ; worst line reached by the transfer part of VBlank
wLate: dw                ; frames that missed their deadline while walking
wRandom: db
wCopyTiles: db
wCopyBank: db
wCopySource: dw
wCopyTarget: dw

SECTION "Scratch", WRAM0, ALIGN[5]
wTemp: ds 32

SECTION "Fast", HRAM
hDma: ds 10
hBank: db
hTab: db                 ; high byte of the set on screen
hBack: db                ; high byte of the set being written
hReady: db
hCount: db               ; count late frames only while play is running
hFrame: db
hHeld: db
hNew: db
hQueue: db
hObject: db
hObjectLast: db
hPaperY: db
hPaperTop: db            ; objects with their foot below this line are covered
hLight: dw               ; object palettes for the next frame
hTmp: ds 4

SECTION "Gate", WRAM0
wGateAt: dw
wGateScript: dw
