; The numbers that make the game what it is. Change one, then: cargo t4 build

; How fast the hedgehog walks, in 1/256 of a pixel for each picture.
; 256 is one pixel, and there are 60 pictures in a second.
DEF WALK_SPEED   EQU 448    ; with nothing to carry
DEF TOAST_WEIGHT EQU 32     ; slower by this for each toast

; How many toasts fit on the spines, 1 to 6.
DEF MOST_TOASTS  EQU 5
; For bringing that many at once, more points than the usual 1, 3, 6, 10, 15.
DEF FULL_BONUS   EQU 5

; How many good toasts may fall into the grass before the round is over, 1 to 5.
DEF MAY_DROP     EQU 3

; Pictures from one toast to the next: at first, how much less after each
; delivery, and the least.
DEF FIRST_WAIT   EQU 110
DEF WAIT_LESS    EQU 4
DEF LEAST_WAIT   EQU 54

; Burnt toast comes after this many deliveries. Its chance out of 256 grows
; with each of them.
DEF BURNT_AFTER  EQU 2
DEF BURNT_CHANCE EQU 30
DEF BURNT_MORE   EQU 6
DEF BURNT_MOST   EQU 100

; How a toast flies, in 1/256 of a pixel for each picture.
DEF TOAST_UP     EQU 640    ; how fast it leaves the toaster
DEF TOAST_FALL   EQU 18     ; how much faster it falls each picture

; Places, in pixels from the left or the top of the screen.
DEF TOASTER_X    EQU 4
DEF TOASTER_Y    EQU 84
DEF LEFT_END     EQU 24     ; where the hedgehog has to turn
DEF TABLE_X      EQU 116
DEF HEDGEHOG_Y   EQU 104
DEF GRASS_Y      EQU 112
