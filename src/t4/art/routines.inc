; Three routines that show what is below. They change all registers.

; Copy tiles to video memory. The screen has to be off.
;   hl  a list of tiles, such as meadow_tiles
ArtLoad:
    ld a, [hl+]
    ld e, a
    ld a, [hl+]
    ld d, a
    or a
    ret z               ; the list ends with an address of 0
    ld a, [hl+]
    ld c, a
    ld a, [hl+]
    ld b, a
.byte:
    ld a, [hl+]
    ld [de], a
    inc de
    dec bc
    ld a, b
    or c
    jr nz, .byte
    jr ArtLoad

; Copy a layout to one of the two maps. The screen has to be off.
;   hl  a layout, such as meadow_map
;   de  where its top left corner goes: $9800 and up, or $9C00 and up
;   b   its height in tiles, and c its width
ArtMap:
    push bc
    push de
.tile:
    ld a, [hl+]
    ld [de], a
    inc de
    dec c
    jr nz, .tile
    pop de
    ld a, e
    add a, 32           ; a map is 32 tiles wide
    ld e, a
    adc a, d
    sub e
    ld d, a
    pop bc
    dec b
    jr nz, ArtMap
    ret

; Add one frame to your list of sprites. That is 160 bytes in working memory,
; which you copy to $FE00 in each vertical blank.
;   hl  frames, such as kite_frames, and a  which of them
;   b   pixels from the left, and c  pixels from the top
;   de  where in the list. Afterwards, de is behind what was added
ArtSprite:
    add a, a
    add a, l
    ld l, a
    adc a, h
    sub l
    ld h, a
    ld a, [hl+]
    ld h, [hl]
    ld l, a
    ld a, [hl+]         ; how many sprites this frame has
    or a
    ret z
.sprite:
    push af
    ld a, [hl+]
    add a, c
    ld [de], a
    inc de
    ld a, [hl+]
    add a, b
    ld [de], a
    inc de
    ld a, [hl+]
    ld [de], a
    inc de
    ld a, [hl+]
    ld [de], a
    inc de
    pop af
    dec a
    jr nz, .sprite
    ret
