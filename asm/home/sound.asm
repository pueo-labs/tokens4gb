; Four-channel score and sound effects. Runs after the picture work in VBlank.
;
; Music bytes: 0-71 note, 72 rest, 73 hold, $80-$df length 1-96 ticks,
; $e0 voice, $e1 jump, $e2 stop, $e4 call, $e5 return.
DEF MUSIC_BANK EQU 3
DEF N_PTR EQU 0
DEF N_WAIT EQU 2
DEF N_LEN EQU 3
DEF N_VOICE EQU 4
DEF N_NOTE EQU 5
DEF N_AGE EQU 6
DEF N_CUT EQU 7
DEF N_RET EQU 8
DEF N_FREQ EQU 10
DEF N_STOLEN EQU 12
DEF N_SIZE EQU 16

SECTION "Sound state", WRAM0, ALIGN[6]
wVoices: ds 64
wSong: db
wSongOn: db
wTempo: db
wBeat: db
wQuiet: db               ; the walker is sitting
wHum: db                 ; Wick has joined in
wWaveNow: db
wToneWait: db
wTonePtr: dw
wHissWait: db
wHissPtr: dw
wGrid: db                ; ticks into the beat, 0 to 23
wStep: db                ; note of a step waiting for its place in time
wEcho: db                ; what last time's walk sang here, or 0
wStepList: ds 5          ; one-note effect list
wSung: db                ; last step note that sounded, for the replays
wHomeTune: ds 64         ; the melody brought home, built from six choices
wHomeLifts: dw           ; steps that join it, 0 for none
wHomeGrid: db            ; ticks into the eighth
wHomeStep: db            ; eighths so far, 96 to a verse
wHomeSang: db            ; counts the steps that sounded, for the picture
wHomeNote: db
wPan: db                 ; which ear hears which voice, as in rNR51

SECTION "Sound", ROM0
SoundInit:
    ld a, $80
    ldh [rNR52], a
    ld a, $ff
    ld [wPan], a
    ldh [rNR51], a
    ld a, $77
    ldh [rNR50], a
    xor a
    ldh [rNR10], a
    ld a, $ff
    ld [wWaveNow], a
    ld [wSong], a
    ret

; A = song. Asking for the song already playing changes nothing.
SoundPlay:
    ld hl, wSong
    cp [hl]
    ret z
    ld b, a
    xor a
    ld [wSongOn], a
    ld [hl], b
    ldh a, [hBank]
    push af
    ld a, MUSIC_BANK
    call SetBank
    ld a, b
    ld e, a
    add a
    add a
    add a
    add e                ; nine bytes each
    ld e, a
    ld d, 0
    ld hl, SongTable
    add hl, de
    ld a, [hli]
    ld [wTempo], a
    ld de, wVoices
    ld c, 4
.channel
    ld a, [hli]
    ld [de], a
    inc e
    ld a, [hli]
    ld [de], a
    inc e
    ld a, 1
    ld [de], a           ; wait
    inc e
    ld b, N_STOLEN - N_LEN
.clear
    xor a
    ld [de], a
    inc e
    dec b
    jr nz, .clear
    ld a, e
    add N_SIZE - N_STOLEN
    ld e, a
    dec c
    jr nz, .channel
    ld a, [wSong]
    cp SONG_HOME
    jr nz, .tune
    ld hl, wVoices
    ld a, LOW(wHomeTune)
    ld [hli], a
    ld [hl], HIGH(wHomeTune)
.tune
    ld a, $ff
    ld [wBeat], a
    xor a
    ld [wTicks], a
    ld [wTicks + 1], a
    ld [wGrid], a
    ld [wStep], a
    ld [wEcho], a
    ld a, 11
    ld [wHomeGrid], a
    ld a, $ff
    ld [wHomeStep], a
    call SoundRest
    ld a, 1
    ld [wSongOn], a
    pop af
    jp SetBank

; Let every voice go quiet without a click.
SoundRest:
    ld a, $08
    ldh [$ff12], a
    ldh [$ff17], a
    ldh [$ff21], a
    ld a, $80
    ldh [$ff14], a
    ldh [$ff19], a
    ldh [$ff23], a
    xor a
    ldh [$ff1c], a
    ret

SoundSeat:               ; A = 1 when sitting
    ld [wQuiet], a
    ret
SoundHum:                ; A = 1 when Wick joins in
    ld [wHum], a
    ret

; A = effect. Tones borrow the second voice, hisses borrow the noise.
; Interrupts stay on: every line of the picture needs one, and the first
; version held them off for long enough to lose a line of sky at each step.
; The wait is cleared first and set last, so the player never sees half a pointer.
SoundEffect:
    push hl
    push de
    push bc
    ld e, a
    ld d, 0
    ld hl, EffectTable
    add hl, de
    add hl, de
    ldh a, [hBank]
    push af
    ld a, MUSIC_BANK
    call SetBank
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, [hli]
    and a
    ld bc, wToneWait
    jr z, .tone
    ld bc, wHissWait
.tone
    ld d, h
    ld e, l
    ld h, b
    ld l, c
    xor a
    ld [hli], a
    ld a, e
    ld [hli], a
    ld [hl], d
    dec hl
    dec hl
    ld [hl], 1
    pop af
    call SetBank
    pop bc
    pop de
    pop hl
    ret

SoundFrame:
    ld a, MUSIC_BANK
    ld [RomBank], a
    call Loudness
    ld a, [wSongOn]
    and a
    jr z, .effects
    ld hl, wBeat
    ld a, [wTempo]
    add [hl]
    ld [hl], a
    jr nc, .shape
    ld hl, wTicks
    inc [hl]
    jr nz, .near
    inc hl
    inc [hl]
.near
    call StepTick
    call HomeTick
    ld hl, wVoices
    ld b, 0
.voice
    push bc
    push hl
    call VoiceTick
    pop hl
    pop bc
    ld de, N_SIZE
    add hl, de
    inc b
    ld a, b
    cp 4
    jr nz, .voice
.shape
    call Vibrato
.effects
    call ToneTick
    call HissTick
    ldh a, [hBank]
    ld [RomBank], a
    ret

; The score sinks with the light and when the walker sits.
Loudness:
    ld a, [wFade]
    ld e, a
    ld a, [wQuiet]
    and a
    jr z, .set
    ld a, e
    add 4
    ld e, a
.set
    ld d, 0
    ld hl, .levels
    add hl, de
    ld a, [hl]
    ldh [rNR50], a
    ret
.levels: db $77, $44, $22, $11, $55, $33, $22, $11

; HL = voice, B = channel 0 to 3
VoiceTick:
    inc l
    ld a, [hld]
    and a
    ret z
    ld d, h
    ld e, l              ; DE = voice
    ld a, l
    add N_CUT
    ld l, a
    ld a, [hl]
    and a
    jr z, .held
    dec [hl]
    call z, NoteOff
.held
    ld h, d
    ld a, e
    add N_WAIT
    ld l, a
    dec [hl]
    ret nz
    ; read on
    ld h, d
    ld l, e
    ld a, [hli]
    ld h, [hl]
    ld l, a
.read
    ld a, [hli]
    cp 74
    jr c, .note
    cp $e0
    jr nc, .command
    sub $7f
    ld c, a
    ld a, e
    add N_LEN
    call .poke
    jr .read
.poke                    ; voice field A = C
    push hl
    ld l, a
    ld h, d
    ld [hl], c
    pop hl
    ret
.command
    jr z, .timbre
    cp $e1
    jr z, .jump
    cp $e4
    jr z, .call
    cp $e5
    jr z, .return
    ; stop
    ld h, d
    ld l, e
    inc l
    ld [hl], 0
    jp NoteOff
.timbre
    ld c, [hl]
    inc hl
    ld a, e
    add N_VOICE
    call .poke
    jr .read
.jump
    ld a, [hli]
    ld h, [hl]
    ld l, a
    jr .read
.call
    ld a, [hli]
    push af
    ld a, [hli]
    push af
    ld c, l
    ld a, e
    add N_RET
    call .poke
    ld c, h
    ld a, e
    add N_RET + 1
    call .poke
    pop af
    ld h, a
    pop af
    ld l, a
    jr .read
.return
    ld a, e
    add N_RET
    ld l, a
    ld h, d
    ld a, [hli]
    ld h, [hl]
    ld l, a
    jr .read
.note
    push af
    ld a, l
    ld [de], a
    inc e
    ld a, h
    ld [de], a
    dec e
    ld h, d
    ld a, e
    add N_LEN
    ld l, a
    ld a, [hld]
    ld [hl], a           ; wait = length
    ld c, a
    pop af
    cp 73
    ret z
    jr c, .sound
.sound
    cp 72
    jp z, NoteOff
    push af
    ; fresh note
    ld a, e
    add N_AGE
    ld l, a
    xor a
    ld [hli], a
    ld [hl], a           ; cut later
    pop af
    ld c, a
    ld a, b
    cp 3
    jp z, DrumOn
    cp 1
    jr nz, .tuned
    ld a, [wHum]
    and a
    jr z, .tuned
    ld a, c
    cp 60
    jr nc, .tuned
    add 12               ; Wick sings the inner part an octave up
    ld c, a
.tuned
    ld a, e
    add N_NOTE
    ld l, a
    ld [hl], c
    push de
    push bc
    ld l, c
    ld h, 0
    add hl, hl
    ld bc, NoteTable
    add hl, bc
    ld a, [hli]
    ld b, [hl]
    ld c, a
    ld h, d
    ld a, e
    add N_FREQ
    ld l, a
    ld a, c
    ld [hli], a
    ld [hl], b
    pop bc
    pop de
    ld a, e
    add N_STOLEN
    ld l, a
    ld a, [hl]
    and a
    ret nz
    ld a, b
    cp 2
    jp z, WaveOn
; Square voices. B = channel 0 or 1.
ToneOn:
    ld a, b
    and a
    call nz, PanHop
    ld a, e
    add N_VOICE
    ld l, a
    ld a, [hl]
    add a
    add a
    add LOW(VoiceTable)
    ld l, a
    ld a, 0
    adc HIGH(VoiceTable)
    ld h, a
    ld c, $11
    ld a, b
    and a
    jr z, .first
    ld c, $16
.first
    ld a, [hli]
    ldh [c], a
    inc c
    ld a, [hli]
    ldh [c], a
    inc c
    ld a, [hl]           ; ticks of silence before the next note
    ld h, d
    push af
    ld a, e
    add N_LEN
    ld l, a
    pop af
    push bc
    ld b, a
    ld a, [hl]
    sub b
    pop bc
    jr c, .full
    jr z, .full
    push af
    ld a, e
    add N_CUT
    ld l, a
    pop af
    ld [hl], a
.full
    ld a, e
    add N_FREQ
    ld l, a
    ld a, [hli]
    ldh [c], a
    inc c
    ld a, [hl]
    or $80
    ldh [c], a
    ret

; The tune and the bass stay in the middle. Each note of the accompaniment hops
; to the other ear, and the hats answer from the side it has left. The speaker
; adds both sides, so a voice in one ear counts half there: the voices that hop
; (pluck, soft pad, far box) and the hats are written louder in their tables to
; make up for it. The near music box has no room for that and stays in the
; middle, and so does every effect. Keeps BC and DE.
PanHop:
    ld a, e
    add N_VOICE
    ld l, a
    ld h, d
    ld a, [hl]
    cp 2
    jr c, PanTone
    cp 7
    jr nc, PanTone
    cp 4
    jr z, PanTone
    cp 5
    jr z, PanTone
    ld hl, wPan
    ld a, [hl]
    and $22
    cp $20
    ld a, $20
    jr nz, .side
    ld a, $02
.side
    ld l, a
    ld a, [wPan]
    and $dd
    or l
    jr PanSet
PanTone:                 ; voice two in both ears
    ld a, [wPan]
    or $22
PanSet:
    ld [wPan], a
    ldh [rNR51], a
    ret

WaveOn:
    ld a, e
    add N_VOICE
    ld l, a
    ld a, [hl]
    ld hl, wWaveNow
    cp [hl]
    jr z, .loaded
    ld [hl], a
    swap a
    ld l, a
    ld h, 0
    ld bc, WaveTable
    add hl, bc
    xor a
    ldh [rNR30], a
    ld c, LOW(WaveRam)
    ld b, 16
.sample
    ld a, [hli]
    ldh [c], a
    inc c
    dec b
    jr nz, .sample
.loaded
    ; Restarting a running wave can scramble it, so stop it first.
    xor a
    ldh [rNR30], a
    ld a, $80
    ldh [rNR30], a
    ld a, $20
    ldh [$ff1c], a
    ld h, d
    ld a, e
    add N_LEN
    ld l, a
    ld a, [hl]
    sub 2
    jr z, .full
    jr c, .full
    push af
    ld a, e
    add N_CUT
    ld l, a
    pop af
    ld [hl], a
.full
    ld a, e
    add N_FREQ
    ld l, a
    ld a, [hli]
    ldh [$ff1d], a
    ld a, [hl]
    or $80
    ldh [$ff1e], a
    ret

DrumOn:                  ; C = drum
    ld a, [wQuiet]
    and a
    ret nz
    ld a, e
    add N_STOLEN
    ld l, a
    ld a, [hl]
    and a
    ret nz
    ; hats are 2 and 3
    ld a, c
    sub 2
    cp 2
    ld a, [wPan]
    jr nc, .middle
    and $77
    ld l, a
    and $02              ; opposite the last plucked note
    ld a, $80
    jr nz, .side
    ld a, $08
.side
    or l
    jr .pan
.middle
    or $88
.pan
    call PanSet
    ld h, 0
    ld l, c
    add hl, hl
    ld bc, DrumTable
    add hl, bc
    ld a, [hli]
    ldh [$ff21], a
    ld a, [hl]
    ldh [$ff22], a
    ld a, $80
    ldh [$ff23], a
    ret

; B = channel, DE = voice
NoteOff:
    ld h, d
    ld a, e
    add N_AGE
    ld l, a
    ld [hl], $ff
    ld a, e
    add N_STOLEN
    ld l, a
    ld a, [hl]
    and a
    ret nz
    ld a, b
    cp 3
    ret z                ; drums ring out on their own
    cp 2
    jr z, .wave
    ld c, $12
    and a
    jr z, .tone
    ld c, $17
.tone
    ld a, $08
    ldh [c], a
    inc c
    inc c
    ld a, $80
    ldh [c], a
    ret
.wave
    xor a
    ldh [$ff1c], a
    ret

; A slow waver on notes that have been held for a while.
Vibrato:
    ld de, wVoices
    ld c, $13
    call .one
    ld de, wVoices + N_SIZE
    ld c, $18
.one
    ld a, e
    add N_AGE
    ld l, a
    ld h, d
    ld a, [hl]
    cp $ff
    ret z
    inc [hl]
    cp 250
    jr c, .young
    dec [hl]
.young
    cp 22
    ret c
    ld a, e
    add N_STOLEN
    ld l, a
    ld a, [hl]
    and a
    ret nz
    ld a, e
    add N_VOICE
    ld l, a
    ld a, [hl]
    add a
    add a
    add LOW(VoiceTable + 3)
    ld l, a
    ld a, 0
    adc HIGH(VoiceTable + 3)
    ld h, a
    ld a, [hl]
    and a
    ret z
    ldh a, [hFrame]
    rra
    rra
    and 7
    ld hl, .wave
    add l
    ld l, a
    jr nc, .near
    inc h
.near
    ld b, [hl]
    ld h, d
    ld a, e
    add N_FREQ
    ld l, a
    ld a, [hli]
    add b
    ldh [c], a
    ret
.wave: db 0, 1, 2, 1, 0, -1, -2, -1

ToneTick:
    ld hl, wToneWait
    ld a, [hl]
    and a
    ret z
    dec [hl]
    ret nz
    ld a, [wTonePtr]
    ld l, a
    ld a, [wTonePtr + 1]
    ld h, a
    ld a, [hli]
    ld [wToneWait], a
    ld [wVoices + N_SIZE + N_STOLEN], a
    and a
    jr z, .over
    call PanTone
    ld a, [hli]
    ldh [$ff16], a
    ld a, [hli]
    ldh [$ff17], a
    ld a, [hli]
    push hl
    ld l, a
    ld h, 0
    add hl, hl
    ld de, NoteTable
    add hl, de
    ld a, [hli]
    ldh [$ff18], a
    ld a, [hl]
    or $80
    ldh [$ff19], a
    pop hl
    ld a, l
    ld [wTonePtr], a
    ld a, h
    ld [wTonePtr + 1], a
    ret
.over
    ld a, $08
    ldh [$ff17], a
    ld a, $80
    ldh [$ff19], a
    ret

HissTick:
    ld hl, wHissWait
    ld a, [hl]
    and a
    ret z
    dec [hl]
    ret nz
    ld a, [wHissPtr]
    ld l, a
    ld a, [wHissPtr + 1]
    ld h, a
    ld a, [hli]
    ld [wHissWait], a
    ld [wVoices + N_SIZE * 3 + N_STOLEN], a
    and a
    ret z
    ld a, [wPan]
    or $88
    call PanSet
    ld a, [hli]
    ldh [$ff21], a
    ld a, [hli]
    ldh [$ff22], a
    ld a, $80
    ldh [$ff23], a
    ld a, l
    ld [wHissPtr], a
    ld a, h
    ld [wHissPtr + 1], a
    ret

; ---- steps that sing ------------------------------------------------------
;
; A footstep plays the accompaniment's own note, so it always fits the chord.
; East sings an octave up, west stays low, and Up lifts it once more. The note
; waits for the next sixteenth, and one that lands on the beat rings longer.
; Where the last walk was lifted, its high note answers on the sixteenth after.
StepSing:
    ld a, [wVoices + N_SIZE + N_NOTE]
    and a
    ret z
    ld d, a
    ld a, [wFace]
    and a
    jr nz, .west
    ld a, d
    add 12
    ld d, a
.west
    ld e, d
    ; 64 pixels of path to a bit, sixteen bits to a place
    ld a, [wX]
    rlca
    rlca
    and 3
    ld b, a
    ld a, [wX + 1]
    add a
    add a
    or b
    and 15
    ld b, a
    ld a, [wScene]
    swap a
    or b
    ld c, a
    ldh a, [hHeld]
    bit PadUp, a
    jr z, .level
    ld a, e
    add 12
    ld e, a
    push de
    push bc
    ld a, c
    ld hl, wLifts
    call BitSet
    call StepNote
    pop bc
    pop de
.level
    ld a, c
    ld hl, wLastLifts
    call BitTest
    jr z, .alone
    push de
    call StepEcho
    pop de
    ld a, d
    add 12
    call .fit
.alone
    ld [wEcho], a
    ld a, e
    call .fit
    ld [wStep], a
    ret
.fit
    cp 72
    ret c
    sub 12
    jr .fit

; Last time's walker is a spark a few steps behind.
StepEcho:
    ld hl, wTemp
    ld a, SPR_SPARK + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wFace]
    and a
    ld bc, -22
    jr z, .behind
    ld bc, 22
.behind
    ld a, [wX]
    add c
    ld [hli], a
    ld a, [wX + 1]
    adc b
    ld [hli], a
    xor a
    ld [hli], a
    ld a, [wY]
    sub 32
    ld [hli], a
    xor a
    ld [hli], a
    ld a, -4
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 12
    ld [hli], a
    ld [hl], 0
    jp SpawnEffect

; A small quaver over the shell.
StepNote:
    ld hl, wTemp
    ld a, SPR_NOTE + 1
    ld [hli], a
    xor a
    ld [hli], a
    ld [hli], a
    ld a, [wX]
    ld [hli], a
    ld a, [wX + 1]
    ld [hli], a
    xor a
    ld [hli], a
    ld a, [wY]
    sub 26
    ld [hli], a
    xor a
    ld [hli], a
    ld a, -8
    ld [hli], a
    xor a
    ld [hli], a
    ld a, 14
    ld [hli], a
    ld [hl], 0
    jp SpawnEffect

; Once a tick, inside VBlank sound. A bell or a voice is never cut off.
StepTick:
    ld hl, wGrid
    ld a, [hl]
    inc a
    cp 24
    jr c, .beat
    xor a
.beat
    ld [hl], a
    ld c, a
.six
    and a
    jr z, .grid
    sub 6
    ret c
    jr .six
.grid
    ld a, [wToneWait]
    and a
    jr z, .free
    ld a, [wTonePtr + 1]
    cp HIGH(wStepList)
    ret nz
.free
    ld hl, wStep
    ld a, [hl]
    and a
    jr nz, .sing
    inc hl
    ld a, [hl]
    and a
    ret z
    ld [hl], 0
    ld b, a
    ld de, $0851
    jr .build
.sing
    ld [hl], 0
    ld b, a
    ld de, $0881
    ld a, c
    and a
    jr nz, .build
    ld de, $12a2
.build
    ld a, [wScene]
    ld c, a
; B = note, C = place whose colour it has, D = frames, E = envelope.
StepPlay:
    push bc
    ld b, 0
    ld hl, StepDuty
    add hl, bc
    pop bc
    ld c, [hl]
    ld hl, wStepList
    ld a, d
    ld [hli], a
    ld a, c
    ld [hli], a
    ld a, e
    ld [hli], a
    ld a, b
    ld [wSung], a
    ld [hli], a
    ld [hl], 0
    ld a, 1
    ld [wToneWait], a
    ld a, LOW(wStepList)
    ld [wTonePtr], a
    ld a, HIGH(wStepList)
    ld [wTonePtr + 1], a
    ret

; The walk inside the song. A place is two bars, and two bars are sixteen
; eighths, one for each 64 pixels of its path. Wherever the walker sang high,
; the chord's own note sounds there, an octave over the accompaniment.
HomeTick:
    ld a, [wSong]
    cp SONG_HOME
    ret nz
    ld hl, wHomeGrid
    inc [hl]
    ld a, [hl]
    cp 12
    ret c
    ld [hl], 0
    ld hl, wHomeStep
    ld a, [hl]
    cp 192
    ret z                ; both verses are over
    inc [hl]
    ld a, [hl]
    cp 192
    ret z
    cp 96
    jr c, .verse
    sub 96
.verse
    ld c, a
    ld hl, wHomeLifts
    ld a, [hli]
    ld h, [hl]
    ld l, a
    ld a, h
    and a
    ret z
    ld a, c
    call BitTest
    ret z
    ld b, 0
    ld hl, HomeSteps
    add hl, bc
    ld b, [hl]
    ld a, b
    ld [wHomeNote], a
    ld hl, wHomeSang
    inc [hl]
    ld a, c
    swap a
    and 15
    ld c, a
    ld de, $10a2
    jr StepPlay

; Planks, reeds, platform, grass, hill and jetty each have their own colour.
StepDuty: db $80, $00, $40, $80, $00, $40, $80

; A = phrase 0 to 17. Play it alone, as a postcard does.
PhraseSolo:
    ld hl, wHomeLifts + 1
    ld [hl], 0
    ld hl, wHomeTune
    call TuneStart
    call TuneAdd
    ld [hl], 72
    inc hl
    ld [hl], $e2
    ld a, $ff
    ld [wSong], a
    ld a, SONG_HOME
    call SoundPlay
    ; The other parts stay out of it.
    xor a
    ld [wVoices + N_SIZE + 1], a
    ld [wVoices + N_SIZE * 2 + 1], a
    ld [wVoices + N_SIZE * 3 + 1], a
    ret
TuneStart:               ; keeps A
    ld [hl], $e0
    inc hl
    ld [hl], 5
    inc hl
    ret
; Append a call to phrase A at HL.
TuneAdd:
    push hl
    ld e, a
    ld d, 0
    ld hl, PhraseTable
    add hl, de
    add hl, de
    ldh a, [hBank]
    push af
    ld a, MUSIC_BANK
    call SetBank
    ld a, [hli]
    ld d, [hl]
    ld e, a
    pop af
    call SetBank
    pop hl
    ld [hl], $e4
    inc hl
    ld [hl], e
    inc hl
    ld [hl], d
    inc hl
    ret

; Duty, envelope, gap before the next note, waver.
SECTION "Voices", ROM0
VoiceTable:
    db $80, $b4, 1, 1    ; glass
    db $40, $a5, 2, 1    ; reed
    db $00, $e1, 2, 0    ; pluck, in one ear
    db $80, $c4, 1, 1    ; soft pad, in one ear
    db $80, $a7, 3, 1    ; whistle
    db $40, $c3, 1, 0    ; music box
    db $40, $e2, 1, 0    ; the same box, further off, in one ear
DrumTable:
    db $61, $56          ; k
    db $51, $43          ; s
    db $31, $12          ; h, in one ear
    db $42, $21          ; o, in one ear
    db $41, $64          ; t
    db $0a, $31          ; w, a breath of wind
WaveTable:
    db $01, $36, $8a, $cd, $ef, $ff, $fe, $dc, $ba, $87, $65, $43, $21, $10, $00, $00
    db $48, $ce, $ff, $ec, $84, $20, $02, $48, $ce, $ec, $84, $20, $00, $12, $33, $34
    db $ff, $ee, $dd, $cc, $bb, $aa, $99, $88, $77, $66, $55, $44, $33, $22, $11, $00
    ; the first again with its overtones up, so that a small speaker has some of it
    db $9c, $ef, $ff, $ff, $ee, $fe, $d9, $51, $03, $8d, $fd, $95, $21, $00, $00, $25

SECTION "Effect data", ROMX, BANK[3]
DEF FXN = 0
MACRO effect ; name, 0 tone or 1 hiss
    DEF SFX_\1 EQU FXN
    DEF FXN += 1
    PUSHS
    SECTION FRAGMENT "Effect table", ROM0
    dw Effect_\1
    POPS
Effect_\1:
    db \2
ENDM
SECTION FRAGMENT "Effect table", ROM0
EffectTable:
SECTION "Effect lists", ROMX, BANK[3]
    effect TURN, 1
    db 2, $41, $22, 0
    effect TICK, 1
    db 2, $31, $14, 0
    effect STEP, 1
    db 2, $11, $35, 0
    effect TALK_LOW, 0
    db 2, $40, $41, 12, 0
    effect TALK_MID, 0
    db 2, $80, $41, 24, 0
    effect TALK_HIGH, 0
    db 2, $80, $31, 38, 0
    effect TALK_WICK, 0
    db 2, $00, $31, 52, 0
    effect BELL, 0
    db 20, $80, $c4, 43, 20, $80, $74, 43, 40, $80, $45, 31, 0
    effect SKIP, 0
    db 3, $80, $81, 40, 5, $80, $62, 45, 0
    effect PLOP, 0
    db 3, $80, $91, 30, 3, $80, $71, 25, 6, $80, $51, 20, 0
    effect TWINKLE, 0
    db 4, $00, $51, 48, 4, $00, $51, 52, 4, $00, $51, 55, 10, $00, $52, 60, 0
    effect HUSH, 0
    db 4, $00, $51, 55, 4, $00, $41, 52, 8, $00, $31, 48, 0
    effect CARD, 0
    db 5, $80, $81, 31, 5, $80, $81, 35, 5, $80, $81, 38, 16, $80, $a3, 43, 0
    effect FROG, 0
    db 3, $40, $a1, 12, 3, $40, $a1, 15, 5, $40, $91, 12, 0
    effect FROG_LOW, 0
    db 10, $40, $a2, 16, 0
    effect FROG_MID, 0
    db 10, $40, $a2, 23, 0
    effect FROG_HIGH, 0
    db 10, $40, $a2, 28, 0
    effect WRONG, 0
    db 6, $40, $61, 13, 10, $40, $61, 12, 0
    effect WHISTLE, 0
    db 18, $80, $a0, 40, 4, $80, $80, 38, 30, $80, $a4, 40, 0
    effect LEVER, 1
    db 3, $a1, $44, 4, $81, $56, 0
    effect RUSTLE, 1
    db 5, $61, $22, 5, $51, $21, 6, $41, $22, 0
    effect THUD, 1
    db 4, $81, $65, 0
    effect CREAK, 0
    db 3, $40, $41, 8, 3, $40, $41, 9, 3, $40, $31, 10, 0
    effect METEOR, 0
    db 3, $00, $61, 64, 3, $00, $51, 60, 3, $00, $51, 57, 3, $00, $41, 52, 3, $00, $31, 48, 0
    effect KNOCK, 1
    db 7, $a1, $46, 7, $a1, $46, 0
    effect TRAIN, 1
    db 6, $72, $43, 6, $52, $33, 6, $72, $43, 6, $52, $33, 0
    effect FAR, 0
    db 16, $80, $43, 43, 30, $80, $25, 43, 0
    effect QUACK, 0
    db 3, $40, $51, 21, 3, $40, $41, 18, 0
    effect HOOT, 0
    db 8, $80, $45, 26, 4, $80, $08, 26, 22, $80, $46, 24, 0
    effect LIGHT, 0
    db 4, $80, $61, 36, 12, $80, $73, 43, 0
