; Battery memory. Two copies take turns, so a power cut during a write always
; leaves the older one whole. Cartridge RAM is open only inside these routines.
DEF MORE_SIZE EQU 2
; Stories that move a step on each walk.
DEF TALE_PELL EQU 0
DEF TALE_BRAM EQU 1
DEF TALE_TAMSIN EQU 2
DEF TALE_WICK EQU 3
DEF TALE_COUNT EQU 4
; How many evenings a line is left alone once it has been said.
DEF REST EQU 6
DEF WICK_AGES EQU 104
DEF SMALL_AGES EQU 400

SECTION "Kept", WRAM0
wKeep:
; the long memory
wAlbum: ds 3             ; one bit for each postcard ever found
wWalks: db               ; walks finished, stops at 255
wLastKept: ds 6          ; 1 to 3 for each place on the previous walk
wLastSat: ds 6
wLastHurried: ds 6
wLastLifts: ds 12        ; where the steps were sung high, a bit for each 64 pixels
wTimes: ds 18            ; how often each tune came home
wEverFollowed: db
wEverIgnored: db
wFacts: db
wSongs: ds 8 * 6         ; the last eight songs, newest first
wSongCount: db
wWickHome: db            ; 1 when Wick was asked to stay in the shell
; the walk in progress
wWalk:
wUnderway: db
wAtPlace: db
wKept: ds 6
wCards: ds 3
wFlags: ds 5
wSat: ds 6               ; seconds
wHurried: ds 6           ; seconds
wTurned: ds 6
wLifts: ds 12            ; the same for tonight
wMet: db
wFollowed: db
wIgnored: db
wSeconds: dw             ; time walked
wWalkOld:                ; layout 2 ended here. Later fields only follow.
wSongLifts: ds 8 * 12    ; the steps that go with each of the eight songs
wDeeds: db               ; last time: bit 0 a boat folded, bit 1 a kite let up
wWalk3:                  ; layout 3 ended here
; What may be said about other evenings. Nothing is claimed without one of these.
wLastCards: ds 3         ; postcards found on the previous walk
wLastFlags: ds 5         ; its story flags
wEverFlags: ds 5         ; and those of every walk finished
wOrigin: db              ; how Wick first joined: 1 by sitting, 2 by catching up
wWalk4:                  ; layout 4 ended here
; Room for more of the same, and the stories that go on from walk to walk.
wAlbumMore: db           ; postcards from number 24 on
wLastMore: ds MORE_SIZE  ; story flags from 40 on: last time, ever, tonight
wEverMore: ds MORE_SIZE
wMore: ds MORE_SIZE
wTales: ds TALE_COUNT    ; how many steps of each story have been told
wWalk5:                  ; layout 5 ended here
; When each line was last said, so that it can rest. 0 is never.
wEvening: db             ; 1 to 255 and round again
wTaleQuill: db           ; three more stories, counted like the four above
wTaleNan: db
wTaleAlbum: db           ; 1 once Nan has spoken of the full album, 2 once she wrote
wWickAge: ds WICK_AGES
wSmallAge: ds SMALL_AGES
wKeepEnd:
DEF TALE_QUILL EQU wTaleQuill - wTales
DEF TALE_NAN EQU wTaleNan - wTales
DEF TALE_ALBUM EQU wTaleAlbum - wTales
DEF KEEP_SIZE EQU wKeepEnd - wKeep
DEF SIZE_5 EQU wWalk5 - wKeep
DEF SIZE_4 EQU wWalk4 - wKeep
DEF SIZE_3 EQU wWalk3 - wKeep
DEF SIZE_2 EQU wWalkOld - wKeep
ASSERT KEEP_SIZE + 6 <= 1024 && SIZE_5 == 278 && SIZE_4 == 267 && SIZE_3 == 253 && SIZE_2 == 156
DEF LAYOUT EQU 6
wSaveTurn: db            ; sequence of the newest copy
wSaveState: db           ; 0 fresh cartridge, 1 loaded, 2 written and read back, 3 failed, 4 damaged

SECTION "Save media", SRAM[$a000]
sOldA: ds 256            ; layout 2, read once and then retired
sOldB: ds 256
sCopyA: ds 512          ; layouts 3 to 5, retired in the same way
sCopyB: ds 512
sCopyC: ds 1024
sCopyD: ds 1024

SECTION "Save", ROM0
; HL = copy, A = layout version, BC = bytes kept. Zero set when its marks and
; sum are right. Returns the sequence in C.
CopyCheck:
    ld d, a
    ld a, [hli]
    cp "W"
    ret nz
    ld a, [hli]
    cp "H"
    ret nz
    ld a, [hli]
    cp d
    ret nz
    ld a, [hl]
    ldh [hTmp + 1], a
    inc bc               ; the sequence is summed too
    ld de, $5a00
.sum
    ld a, [hli]
    call SumByte
    dec bc
    ld a, b
    or c
    jr nz, .sum
    ldh a, [hTmp + 1]
    ld c, a
    ld a, [hli]
    cp e
    ret nz
    ld a, [hl]
    cp d
    ret

; DE = sum so far, A = byte.
SumByte:
    add e
    ld e, a
    ld a, d
    adc 0
    rlca
    ld d, a
    ret

NewCheck:
    ld a, LAYOUT
    ld bc, KEEP_SIZE
    jr CopyCheck

; B, C = sequences of two good copies, A and B. Carry when B is the newer.
Newer:
    ld a, c
    sub b
    dec a
    add a                ; newer by 1 to 128
    ccf
    ret

; Every layout there has been, the newest first: where its two copies are,
; its version and its size. The third to the fifth share their places. A write
; goes to the two places of the newest layout only, so whatever an older one
; left behind stays whole until both of those hold.
MACRO layout ; first copy, second copy, version, bytes
    dw \1, \2
    db \3
    dw \4
ENDM
Layouts:
    layout sCopyC, sCopyD, LAYOUT, KEEP_SIZE
    layout sCopyA, sCopyB, 5, SIZE_5
    layout sCopyA, sCopyB, 4, SIZE_4
    layout sCopyA, sCopyB, 3, SIZE_3
    layout sOldA, sOldB, 2, SIZE_2
    dw 0

SaveLoad:
    ld a, $0a
    ld [RamGate], a
    xor a
    ld [RamBank], a
    ld hl, Layouts
.layout
    ld de, wTemp
    ld a, [hl]
    inc hl
    or [hl]
    dec hl
    jr z, .none
    ld b, 7
.row
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .row
    push hl
    ld hl, wTemp
    call .check
    ld a, c
    ld [wTemp + 7], a
    jr nz, .second
    ld hl, wTemp + 2
    call .check
    jr nz, .first
    ld a, [wTemp + 7]
    ld b, a
    call Newer
    jr c, .other
.first
    ld a, [wTemp + 7]
    ld c, a
    ld hl, wTemp
    jr .found
.second
    ld hl, wTemp + 2
    call .check
    jr z, .other
    ; Nothing good. Was there ever one?
    ld hl, wTemp
    call .ours
    ld hl, wTemp + 2
    call nz, .ours
    jr nz, .never
    ld a, 4
    ld [wSaveState], a
.never
    pop hl
    jr .layout
.none
    xor a
    ld [RamGate], a
    ret
.other
    ld hl, wTemp + 2
.found
    pop de
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wTemp + 5]
    ld e, a
    ld a, [wTemp + 6]
    ld d, a
    jr .use
; HL = address of a copy's address. Checks it with the row in wTemp.
.check
    ld a, [wTemp + 5]
    ld c, a
    ld a, [wTemp + 6]
    ld b, a
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [wTemp + 4]
    jp CopyCheck
; HL = copy, C = sequence, DE = bytes
.use
    ld a, c
    ld [wSaveTurn], a
    ld bc, 4
    add hl, bc
    ld b, d
    ld c, e
    ld de, wKeep
.copy
    ld a, [hli]
    ld [de], a
    inc de
    dec bc
    ld a, b
    or c
    jr nz, .copy
    ld a, 1
    ld [wSaveState], a
    xor a
    ld [RamGate], a
    ret
.ours
    ld a, [hli]
    ld h, [hl]
    ld l, a
    inc hl
    ld a, [hli]
    cp "H"
    ret nz
    ld a, [wTemp + 4]
    cp [hl]
    ret

; Write the older copy, then read it back.
SaveStore:
    ld a, $0a
    ld [RamGate], a
    xor a
    ld [RamBank], a
    ld hl, wSaveTurn
    inc [hl]
    ld a, [hl]
    ld hl, sCopyC
    rra
    jr nc, .which
    ld hl, sCopyD
.which
    push hl
    ; Spoil the mark first, so a half-written copy can never pass.
    xor a
    ld [hli], a
    ld [hl], "H"
    inc hl
    ld a, LAYOUT
    ld [hli], a
    ld a, [wSaveTurn]
    ld [hli], a
    ld de, $5a00
    call SumByte
    ld bc, wKeep
.byte
    ld a, [bc]
    inc bc
    ld [hli], a
    call SumByte
    ld a, c
    cp LOW(wKeepEnd)
    jr nz, .byte
    ld a, b
    cp HIGH(wKeepEnd)
    jr nz, .byte
    ld a, e
    ld [hli], a
    ld [hl], d
    pop hl
    push hl
    ld [hl], "W"
    call NewCheck
    pop hl
    ld a, 3
    jr nz, .state
    ; Once both new copies hold, an old layout has nothing left to offer.
    ld a, h
    xor HIGH(sCopyC) ^ HIGH(sCopyD)
    ld h, a
    call NewCheck
    jr nz, .written
    xor a
    ld [sOldA], a
    ld [sOldB], a
    ld [sCopyA], a
    ld [sCopyB], a
.written
    ld a, 2
.state
    ld [wSaveState], a
    xor a
    ld [RamGate], a
    ret
