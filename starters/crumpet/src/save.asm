; The best score is in memory with a battery. The power can go at any moment,
; also while it is being written. So there are two copies, and only the older
; one is ever written. Until the new one is whole, the other still counts.

RSRESET
DEF S_MARK  RB 2            ; "Cr", so that we know it is ours
DEF S_TURN  RB 1            ; one more than in the other copy
DEF S_BEST  RB 2
DEF S_SUM   RB 1            ; of the three bytes above
DEF S_CHECK RB 1            ; the sum with all bits turned over
DEF S_SIZE  RB 0

SECTION "save", SRAM
sCopies: ds 2 * S_SIZE

SECTION "save memory", WRAM0
wCopy: db                   ; which copy holds the best, 0 or 1
wTurn: db

SECTION "save code", ROM0
OpenSave:
    ld a, $0A               ; the cartridge listens only after this
    ld [$0000], a
    ret
CloseSave:
    xor a
    ld [$0000], a
    ret

LoadBest:
    xor a
    ld [wBest], a
    ld [wBest + 1], a
    ld [wTurn], a
    inc a
    ld [wCopy], a           ; the first save goes to copy 0
    call OpenSave
    ld hl, sCopies
    call IsWhole
    jr nz, .second
    xor a
    call .take
.second:
    ld hl, sCopies + S_SIZE
    call IsWhole
    jr nz, .done
    ld a, [wCopy]
    or a
    jr nz, .only            ; copy 0 is broken, so this one counts
    ld a, [wTurn]
    ld b, a
    ld a, [sCopies + S_SIZE + S_TURN]
    sub b
    bit 7, a
    jr nz, .done            ; copy 0 is newer
.only:
    ld hl, sCopies + S_SIZE
    ld a, 1
    call .take
.done:
    jr CloseSave
; hl  a whole copy, and a  which one
.take:
    ld [wCopy], a
    inc hl
    inc hl
    ld a, [hl+]
    ld [wTurn], a
    ld a, [hl+]
    ld [wBest], a
    ld a, [hl]
    ld [wBest + 1], a
    ret

; The zero flag is set if the copy at hl is whole. Keeps hl.
IsWhole:
    push hl
    ld a, [hl+]
    cp 'C'
    jr nz, .no
    ld a, [hl+]
    cp 'r'
    jr nz, .no
    ld a, [hl+]
    add a, [hl]
    inc hl
    add a, [hl]
    inc hl
    cp [hl]
    jr nz, .no
    inc hl
    cpl
    cp [hl]
.no:
    pop hl
    ret

; Write wBest over the older copy.
SaveBest:
    call OpenSave
    ld hl, wTurn
    inc [hl]
    ld a, [wCopy]
    xor 1
    ld [wCopy], a
    ld hl, sCopies
    jr z, .here
    ld hl, sCopies + S_SIZE
.here:
    ld [hl], 0              ; from now on this copy is not whole
    inc hl
    ld a, 'r'
    ld [hl+], a
    ld a, [wTurn]
    ld b, a
    ld [hl+], a
    ld a, [wBest]
    ld [hl+], a
    add a, b
    ld b, a
    ld a, [wBest + 1]
    ld [hl+], a
    add a, b
    ld [hl+], a
    cpl
    ld [hl], a
    ; The mark comes last, and makes it whole.
    ld a, [wCopy]
    or a
    ld hl, sCopies
    jr z, .mark
    ld hl, sCopies + S_SIZE
.mark:
    ld [hl], 'C'
    jp CloseSave
