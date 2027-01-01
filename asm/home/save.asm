; Battery memory. Two copies take turns, so a power cut during a write always
; leaves the older one whole. Cartridge RAM is open only inside these routines.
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
wKeepEnd:
DEF KEEP_SIZE EQU wKeepEnd - wKeep
DEF WALK_SIZE EQU wKeepEnd - wWalk
ASSERT KEEP_SIZE < 248
wSaveTurn: db            ; sequence of the newest copy
wSaveState: db           ; 0 fresh cartridge, 1 loaded, 2 written and read back, 3 failed, 4 damaged

SECTION "Save media", SRAM[$a000]
sCopyA: ds 256
sCopyB: ds 256

SECTION "Save", ROM0
; HL = copy. Zero set when its marks and sum are right. Returns A = sequence in C.
CopyCheck:
    ld a, [hli]
    cp "W"
    ret nz
    ld a, [hli]
    cp "H"
    ret nz
    ld a, [hli]
    cp 2                 ; layout version
    ret nz
    ld c, [hl]
    ld b, KEEP_SIZE + 1
    ld de, $5a00
.sum
    ld a, [hli]
    add e
    ld e, a
    ld a, d
    adc 0
    rlca
    ld d, a
    dec b
    jr nz, .sum
    ld a, [hli]
    cp e
    ret nz
    ld a, [hl]
    cp d
    ret

SaveLoad:
    ld a, $0a
    ld [RamGate], a
    xor a
    ld [RamBank], a
    ld b, a
    ld hl, sCopyB
    call CopyCheck
    ld a, c
    ldh [hTmp], a
    ld a, 0
    jr nz, .noB
    inc a
.noB
    ldh [hTmp + 1], a
    ld hl, sCopyA
    call CopyCheck
    jr nz, .tryB
    ; A is good. Use B only when B is good and newer.
    ldh a, [hTmp + 1]
    and a
    ld hl, sCopyA
    jr z, .use
    ldh a, [hTmp]
    sub c
    dec a
    bit 7, a
    jr nz, .use
    ldh a, [hTmp]
    ld c, a
    ld hl, sCopyB
    jr .use
.tryB
    ldh a, [hTmp + 1]
    and a
    jr z, .fresh
    ldh a, [hTmp]
    ld c, a
    ld hl, sCopyB
.use
    ld a, c
    ld [wSaveTurn], a
    ld de, 4
    add hl, de
    ld de, wKeep
    ld b, KEEP_SIZE
.copy
    ld a, [hli]
    ld [de], a
    inc de
    dec b
    jr nz, .copy
    ld a, 1
    ld [wSaveState], a
.shut
    xor a
    ld [RamGate], a
    ret
; No good copy. Was there ever one?
.fresh
    ld hl, sCopyA + 1
    call .ours
    ld hl, sCopyB + 1
    call nz, .ours
    jr nz, .shut
    ld a, 4
    ld [wSaveState], a
    jr .shut
.ours
    ld a, [hli]
    cp "H"
    ret nz
    ld a, [hl]
    cp 2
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
    ld hl, sCopyA
    rra
    jr nc, .which
    ld hl, sCopyB
.which
    push hl
    ; Spoil the mark first, so a half-written copy can never pass.
    xor a
    ld [hli], a
    ld [hl], "H"
    inc hl
    ld a, 2
    ld [hli], a
    ld a, [wSaveTurn]
    ld [hli], a
    ld de, $5a00
    add e
    ld e, a
    ld a, d
    adc 0
    rlca
    ld d, a
    ld bc, wKeep
.byte
    ld a, [bc]
    inc bc
    ld [hli], a
    add e
    ld e, a
    ld a, d
    adc 0
    rlca
    ld d, a
    ld a, c
    cp LOW(wKeepEnd)
    jr nz, .byte
    ld a, e
    ld [hli], a
    ld [hl], d
    pop hl
    ld [hl], "W"
    call CopyCheck
    ld a, 2
    jr z, .state
    inc a
.state
    ld [wSaveState], a
    xor a
    ld [RamGate], a
    ret
