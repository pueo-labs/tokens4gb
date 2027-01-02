; What goes on the screen: the meadow, all sprites, and words.

DEF PANEL_Y EQU 120         ; where the panel opens, from the top

SECTION "draw memory", WRAM0
wList:     db               ; how much of wSprites is in use
wTopWords: ds 20            ; the first line of the screen
wPanelWords: ds 16          ; the words in the panel
wPanelY:   db               ; where the panel is now
wPanelTo:  db               ; and where it is going

SECTION "draw", ROM0
; Copy the tiles of all pictures. The screen has to be off.
LoadPictures:
    ld hl, meadow_tiles
    call ArtLoad
    ld hl, logo_tiles
    call ArtLoad
    ld hl, panel_tiles
    call ArtLoad
    ld hl, letters_tiles
    call ArtLoad
    ld hl, hedgehog_tiles
    call ArtLoad
    ld hl, toast_tiles
    call ArtLoad
    ld hl, heart_tiles
    call ArtLoad
    ; The panel is in the window, which has a map of its own.
    ld hl, panel_map
    ld de, $9C00
    ld bc, PANEL_HEIGHT << 8 | PANEL_WIDTH
    call ArtMap
    ld a, 144
    ld [wPanelY], a
    ld [wPanelTo], a
    ld hl, wPanelWords
    ld b, 16
    SETCHARMAP letters_letters
    ld a, ' '
    SETCHARMAP main
.clear:
    ld [hl+], a
    dec b
    jr nz, .clear
    ret

DrawMeadow:
    ld hl, meadow_map
    ld de, $9800
    ld bc, MEADOW_HEIGHT << 8 | MEADOW_WIDTH
    jp ArtMap

; Make room for the name of the game: five empty lines of tiles.
ClearSky:
    ld a, [meadow_map]      ; the top left corner is empty
    ld hl, $9800 + 32
    ld b, 5 * 32
.tile:
    ld [hl+], a
    dec b
    jr nz, .tile
    ret

ScreenOn:
    xor a
    ldh [rSCX], a
    ldh [rSCY], a
    ld a, 7
    ldh [rWX], a            ; 7 is the left edge
    ld a, [wPanelY]
    ldh [rWY], a
    ld a, ART_BGP
    ldh [rBGP], a
    ld a, ART_OBP0
    ldh [rOBP0], a
    ld a, ART_OBP1
    ldh [rOBP1], a
    ; The screen, the window with the map at $9C00, sprites and background
    ld a, %11100011 | ART_LCDC
    ldh [rLCDC], a
    xor a
    ld [wLate], a           ; while the screen was off, nobody waited
    ret

OpenPanel:
    ld a, PANEL_Y
    ld [wPanelTo], a
    ret
ClosePanel:
    ld a, 144               ; below the last line
    ld [wPanelTo], a
    ret

; Put all sprites and words into memory. The next blank shows them.
Draw:
    xor a
    ld [wList], a
    call DrawHeart
    call DrawHedgehog
    call DrawPile
    call DrawToasts
    ; Draw more pictures below this line.

    ; Sprites that are not used go above the screen.
    ld a, [wList]
    ld l, a
    ld h, HIGH(wSprites)
.hide:
    ld a, l
    cp 160
    jr nc, .hidden
    ld [hl], 0
    add a, 4
    ld l, a
    jr .hide
.hidden:
    ; The panel slides by 4 lines.
    ld a, [wPanelTo]
    ld b, a
    ld a, [wPanelY]
    cp b
    jr z, .panel
    jr c, .down
    sub 8
.down:
    add a, 4
    ld [wPanelY], a
.panel:
    jp TopWords

; Draw one frame of a picture.
;   hl  its frames, a  which one, b  pixels from the left, c  from the top
DrawFrame:
    push af
    ld a, [wList]
    ld e, a
    ld d, HIGH(wSprites)
    pop af
    call ArtSprite
    ld a, e
    ld [wList], a
    ret

DrawHedgehog:
    ld a, [wHedgehog]
    ld b, a
    ld c, HEDGEHOG_Y
    ld a, [wOuch]
    or a
    ld a, 2                 ; the face it makes at burnt toast
    jr nz, .look
    ld a, [wSteps]
    rrca
    rrca
    rrca
    and 1
.look:
    ld d, a
    ld a, [wLooksLeft]
    or a
    ld a, d
    jr z, .right
    add a, HEDGEHOG_MIRROR
.right:
    ld hl, hedgehog_frames
    jp DrawFrame

DrawPile:
    ld a, [wCarried]
    or a
    ret z
    ld d, a
    ld c, HEDGEHOG_Y - 5
.toast:
    push de
    push bc
    ; The pile sways while the hedgehog walks.
    ld a, [wSteps]
    rrca
    rrca
    rrca
    add a, d
    and 1
    ld b, a
    ld a, [wHedgehog]
    add a, b
    add a, 2
    ld b, a
    ld a, [wLooksLeft]
    add a, a
    add a, a
    add a, b
    ld b, a
    xor a
    ld hl, toast_frames
    call DrawFrame
    pop bc
    pop de
    ld a, c
    sub 6
    ld c, a
    dec d
    jr nz, .toast
    ret

DrawToasts:
    ld hl, wToasts
    ld b, TOASTS
.toast:
    push bc
    push hl
    ld a, [hl+]
    or a
    jr z, .next
    cp LIES
    ld a, [hl+]             ; 0 is good and 1 is burnt, like the frames
    jr nz, .frame
    ld a, 2                 ; crumbs
.frame:
    inc hl
    inc hl
    ld b, [hl]
    inc hl
    inc hl
    ld c, [hl]
    ld hl, toast_frames
    call DrawFrame
.next:
    pop hl
    pop bc
    ld a, l
    add a, T_SIZE
    ld l, a
    adc a, h
    sub l
    ld h, a
    dec b
    jr nz, .toast
    ret

; A heart rises from the table after a delivery.
DrawHeart:
    ld a, [wHeart]
    or a
    ret z
    rrca
    rrca
    and $3F
    add a, 66
    ld c, a
    ld b, 148
    xor a
    ld hl, heart_frames
    jp DrawFrame

; The first line: points, the best score, and the toasts that may still drop.
TopWords:
    SETCHARMAP letters_letters
    ld hl, wTopWords
    ld a, ' '
    ld b, 20
.clear:
    ld [hl+], a
    dec b
    jr nz, .clear
    ; The best score is always there.
    ld hl, wTopWords + 6
    ld a, 'B'
    ld [hl+], a
    ld a, 'E'
    ld [hl+], a
    ld a, 'S'
    ld [hl+], a
    ld a, 'T'
    ld [hl+], a
    inc hl
    ld a, [wBest]
    ld c, a
    ld a, [wBest + 1]
    ld b, a
    call Digits
    ld a, [wState]
    or a
    ret z                   ; the title shows no score
    ld a, [wScore]
    ld c, a
    ld a, [wScore + 1]
    ld b, a
    ld hl, wTopWords + 1
    call Digits
    ld a, [wDropped]
    ld b, a
    ld hl, wTopWords + 18
    ld c, MAY_DROP
.toast:
    ld a, b
    or a
    ld a, '*'
    jr z, .there
    dec b
    ld a, '.'
.there:
    ld [hl-], a
    dec c
    jr nz, .toast
    ret

; Write bc as four digits to hl.
Digits:
    ld de, -1000
    call .digit
    ld de, -100
    call .digit
    ld de, -10
    call .digit
    ld a, c
    add a, '0'
    ld [hl+], a
    ret
.digit:
    push hl
    ld h, b
    ld l, c
    ld a, '0' - 1
.count:
    inc a
    ld b, h
    ld c, l
    add hl, de
    jr c, .count
    pop hl
    cp '9' + 1
    jr c, .small
    ld a, '9'               ; more than four digits can show
.small:
    ld [hl+], a
    ret

; hl  words for the panel
Say:
    ld de, wPanelWords
    ld b, 16
.letter:
    ld a, [hl+]
    cp 255
    jr z, .rest
    ld [de], a
    inc de
    dec b
    jr nz, .letter
    ret
.rest:
    ld a, b
    or a
    ret z
    ld a, ' '
.space:
    ld [de], a
    inc de
    dec b
    jr nz, .space
    ret
SETCHARMAP main

; In the vertical blank: copy the words and move the panel.
ShowWords:
    ld hl, wTopWords
    ld de, $9800
    ld b, 20
    call .copy
    ld de, $9C00 + 32 + 2
    ld b, 16
    call .copy
    ld a, [wPanelY]
    ldh [rWY], a
    ret
.copy:
    ld a, [hl+]
    ld [de], a
    inc e
    dec b
    jr nz, .copy
    ret
