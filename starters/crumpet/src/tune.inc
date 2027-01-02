; The tune, and the effects. A note is a pitch and how many pictures it lasts.
; C_5 is the C in the middle of the melody, and Cs_5 the black key above it.

DEF C_3  EQU 1046
DEF Cs_3 EQU 1102
DEF D_3  EQU 1155
DEF Ds_3 EQU 1205
DEF E_3  EQU 1253
DEF F_3  EQU 1297
DEF Fs_3 EQU 1339
DEF G_3  EQU 1379
DEF Gs_3 EQU 1417
DEF A_3  EQU 1452
DEF As_3 EQU 1486
DEF B_3  EQU 1517
DEF C_4  EQU 1547
DEF Cs_4 EQU 1575
DEF D_4  EQU 1602
DEF Ds_4 EQU 1627
DEF E_4  EQU 1650
DEF F_4  EQU 1673
DEF Fs_4 EQU 1694
DEF G_4  EQU 1714
DEF Gs_4 EQU 1732
DEF A_4  EQU 1750
DEF As_4 EQU 1767
DEF B_4  EQU 1783
DEF C_5  EQU 1798
DEF Cs_5 EQU 1812
DEF D_5  EQU 1825
DEF Ds_5 EQU 1837
DEF E_5  EQU 1849
DEF F_5  EQU 1860
DEF Fs_5 EQU 1871
DEF G_5  EQU 1881
DEF Gs_5 EQU 1890
DEF A_5  EQU 1899
DEF As_5 EQU 1907
DEF B_5  EQU 1915
DEF C_6  EQU 1923
DEF Cs_6 EQU 1930
DEF D_6  EQU 1936
DEF Ds_6 EQU 1943
DEF E_6  EQU 1949
DEF F_6  EQU 1954
DEF Fs_6 EQU 1959
DEF G_6  EQU 1964
DEF Gs_6 EQU 1969
DEF A_6  EQU 1974
DEF As_6 EQU 1978
DEF B_6  EQU 1982
DEF C_7  EQU 1985
DEF Cs_7 EQU 1989
DEF D_7  EQU 1992
DEF Ds_7 EQU 1995
DEF E_7  EQU 1998
DEF F_7  EQU 2001
DEF Fs_7 EQU 2004
DEF G_7  EQU 2006
DEF Gs_7 EQU 2009
DEF A_7  EQU 2011
DEF As_7 EQU 2013
DEF B_7  EQU 2015

MACRO note ; pitch, pictures
    db \2
    dw \1
ENDM
MACRO rest ; pictures
    db \1
    dw 0
ENDM
; Two notes in the time of one beat, the first a little longer.
MACRO swing
    note \1, 14
    note \2, 10
ENDM
DEF BEAT EQU 24
; One bar of bass: two pitches in turn, with air between them.
MACRO walk
    REPT 2
        note \1, 18
        rest 6
        note \2, 18
        rest 6
    ENDR
ENDM
MACRO again ; from the beginning
    db 0
    dw \1
ENDM

SECTION "tune", ROM0
Melody:
    ; bar 1
    swing E_5, G_5
    note C_6, BEAT
    swing G_5, E_5
    note C_5, BEAT
    ; bar 2
    swing F_5, A_5
    swing C_6, A_5
    note G_5, BEAT * 2
    ; bar 3
    swing E_5, G_5
    swing C_6, B_5
    swing C_6, G_5
    swing E_5, C_5
    ; bar 4
    swing D_5, E_5
    swing F_5, D_5
    note G_5, BEAT * 2
    ; bar 5
    swing E_5, G_5
    note C_6, BEAT
    swing G_5, E_5
    note C_5, BEAT
    ; bar 6
    swing F_5, A_5
    swing C_6, D_6
    note C_6, BEAT * 2
    ; bar 7
    swing B_5, A_5
    swing G_5, F_5
    swing E_5, D_5
    swing G_5, B_4
    ; bar 8
    note C_5, BEAT
    note E_5, BEAT
    note C_5, BEAT
    rest BEAT
    ; bar 9
    note A_5, BEAT
    swing A_5, B_5
    note C_6, BEAT
    note A_5, BEAT
    ; bar 10
    note G_5, BEAT
    swing E_5, G_5
    note B_5, BEAT
    note G_5, BEAT
    ; bar 11
    note F_5, BEAT
    swing F_5, A_5
    note C_6, BEAT
    note A_5, BEAT
    ; bar 12
    swing G_5, A_5
    swing B_5, C_6
    note D_6, BEAT * 2
    ; bar 13
    note E_6, BEAT
    swing C_6, E_6
    note D_6, BEAT
    note C_6, BEAT
    ; bar 14
    swing A_5, C_6
    swing B_5, A_5
    note G_5, BEAT * 2
    ; bar 15
    swing F_5, E_5
    swing D_5, F_5
    swing E_5, D_5
    swing B_4, D_5
    ; bar 16
    note C_5, BEAT
    note G_5, BEAT
    note C_6, BEAT
    rest BEAT
    again Melody

Bass:
    walk C_4, G_4    ; bar 1
    walk F_4, C_5    ; bar 2
    walk C_4, G_4    ; bar 3
    walk G_4, D_5    ; bar 4
    walk C_4, G_4    ; bar 5
    walk F_4, C_5    ; bar 6
    walk G_4, D_5    ; bar 7
    walk C_4, G_4    ; bar 8
    walk A_4, E_5    ; bar 9
    walk E_4, B_4    ; bar 10
    walk F_4, C_5    ; bar 11
    walk G_4, D_5    ; bar 12
    walk A_4, E_5    ; bar 13
    walk F_4, C_5    ; bar 14
    walk G_4, D_5    ; bar 15
    walk C_4, G_4    ; bar 16
    again Bass

DEF NOISE EQU $FF
MACRO tone ; pictures, slide, loudness, pitch
    db \1, \2, $80, \3, LOW(\4), HIGH(\4) | $80
ENDM
MACRO noise ; pictures, loudness, kind
    db \1, NOISE, 0, \2, \3, $80
ENDM

; In the order of the numbers in sound.asm.
Effects:
    dw .pop, .catch, .table, .drop, .burnt, .start, .over, .best
.pop:
    tone 10, $14, $A1, C_5
    db 0
.catch:
    tone 4, 0, $A2, E_6
    tone 10, 0, $A1, A_6
    db 0
.table:
    tone 5, 0, $A3, C_6
    tone 5, 0, $A3, E_6
    tone 5, 0, $A3, G_6
    tone 14, 0, $A2, C_7
    db 0
.drop:
    noise 6, $91, $47
    tone 16, $1C, $92, G_4
    db 0
.burnt:
    noise 10, $C2, $33
    tone 24, $2B, $A3, E_5
    db 0
.start:
    tone 5, 0, $A3, G_5
    tone 5, 0, $A3, C_6
    tone 12, 0, $A2, E_6
    db 0
.over:
    tone 14, 0, $A4, G_5
    tone 14, 0, $A4, E_5
    tone 30, 0, $A4, C_5
    db 0
.best:
    tone 8, 0, $A3, C_6
    tone 8, 0, $A3, C_6
    tone 8, 0, $A3, C_6
    tone 16, 0, $A4, E_6
    tone 8, 0, $A3, D_6
    tone 30, 0, $A4, G_6
    db 0
