; Music on two sounds and effects on the other two, so that they never cut
; each other off.

INCLUDE "src/tune.inc"

; Numbers of the effects, for PlayEffect.
RSRESET
DEF SOUND_POP   RB 1
DEF SOUND_CATCH RB 1
DEF SOUND_TABLE RB 1
DEF SOUND_DROP  RB 1
DEF SOUND_BURNT RB 1
DEF SOUND_START RB 1
DEF SOUND_OVER  RB 1
DEF SOUND_BEST  RB 1

SECTION "sound memory", WRAM0
wMusic:      db             ; 1 while the music plays
wMelody:     dw             ; the next note
wMelodyTime: db             ; pictures until then
wBass:       dw
wBassTime:   db
wEffect:     dw             ; the next step of the effect
wEffectTime: db             ; 0 when there is none

SECTION "sound", ROM0
SoundOn:
    ld a, $80
    ldh [rNR52], a
    ld a, $66               ; not too loud
    ldh [rNR50], a
    ld a, %10110111         ; the bass is right, the noise left, the rest both
    ldh [rNR51], a
    xor a
    ldh [rNR30], a
    ; The bass is a soft wave.
    ld hl, Wave
    ld c, LOW(rWave)
    ld b, 16
.wave:
    ld a, [hl+]
    ldh [c], a
    inc c
    dec b
    jr nz, .wave
    ld a, $80
    ldh [rNR30], a
    ret
Wave:
    db $89, $BC, $DE, $EF, $FF, $EE, $DC, $BA
    db $98, $64, $32, $11, $00, $11, $23, $56

StartMusic:
    ld hl, Melody
    ld a, l
    ld [wMelody], a
    ld a, h
    ld [wMelody + 1], a
    ld hl, Bass
    ld a, l
    ld [wBass], a
    ld a, h
    ld [wBass + 1], a
    ld a, 1
    ld [wMelodyTime], a
    ld [wBassTime], a
GoOnMusic:
    ld a, 1
    ld [wMusic], a
    ret
StopMusic:
    xor a
    ld [wMusic], a
    ldh [rNR22], a
    ldh [rNR32], a
    ret

; Once for each picture.
PlaySound:
    call StepEffect
    ld a, [wMusic]
    or a
    ret z
    ld hl, wMelodyTime
    dec [hl]
    jr nz, .bass
    ld hl, wMelody
    call NextNote
    ld [wMelodyTime], a
    ld a, d
    or e
    jr z, .bass             ; a rest
    ld a, %10000000
    ldh [rNR21], a
    ld a, $93               ; fades away
    ldh [rNR22], a
    ld a, e
    ldh [rNR23], a
    ld a, d
    or $80
    ldh [rNR24], a
.bass:
    ld hl, wBassTime
    dec [hl]
    ret nz
    ld hl, wBass
    call NextNote
    ld [wBassTime], a
    ld a, d
    or e
    jr z, .rest
    xor a                   ; the wave has to stop before it begins anew
    ldh [rNR30], a
    ld a, $80
    ldh [rNR30], a
    ld a, $20
    ldh [rNR32], a
    ld a, e
    ldh [rNR33], a
    ld a, d
    or $80
    ldh [rNR34], a
    ret
.rest:
    xor a
    ldh [rNR32], a
    ret

; hl  the place that holds where a voice is. de gets the pitch, a the length.
; At the end the voice begins again.
NextNote:
    push hl
    ld a, [hl+]
    ld h, [hl]
    ld l, a
    ld a, [hl+]
    or a
    jr nz, .note
    ; A length of 0 is the end, and the beginning comes after it.
    ld a, [hl+]
    ld h, [hl]
    ld l, a
    ld a, [hl+]
.note:
    ld b, a
    ld a, [hl+]
    ld e, a
    ld a, [hl+]
    ld d, a
    ld a, l
    ld c, h
    pop hl
    ld [hl+], a
    ld [hl], c
    ld a, b
    ret

; a  one of the numbers above
PlayEffect:
    push hl
    push de
    ld d, a
    ; The title is quiet but for its music.
    ld a, [wState]
    or a
    jr z, .done
    ld a, d
    add a, a
    add a, LOW(Effects)
    ld l, a
    adc a, HIGH(Effects)
    sub l
    ld h, a
    ld a, [hl+]
    ld h, [hl]
    ld l, a
    ld a, l
    ld [wEffect], a
    ld a, h
    ld [wEffect + 1], a
    ld a, 1
    ld [wEffectTime], a
.done:
    pop de
    pop hl
    ret

; Each step of an effect is a length, then how the tone slides or NOISE, then
; the four bytes for that sound. A length of 0 ends it.
StepEffect:
    ld hl, wEffectTime
    ld a, [hl]
    or a
    ret z
    dec [hl]
    ret nz
    ld a, [wEffect]
    ld l, a
    ld a, [wEffect + 1]
    ld h, a
    ld a, [hl+]
    ld [wEffectTime], a
    or a
    ret z
    ld a, [hl+]
    cp NOISE
    ld c, LOW(rNR41)
    jr z, .four
    ldh [rNR10], a          ; how the tone slides
    ld c, LOW(rNR11)
.four:
    ld b, 4
.byte:
    ld a, [hl+]
    ldh [c], a
    inc c
    dec b
    jr nz, .byte
    ld a, l
    ld [wEffect], a
    ld a, h
    ld [wEffect + 1], a
    ret
