; Names for the places that control the console.

DEF rP1    EQU $FF00        ; buttons
DEF rIF    EQU $FF0F        ; interrupts that wait
DEF rNR10  EQU $FF10        ; sound 1: a tone that can slide
DEF rNR11  EQU $FF11
DEF rNR12  EQU $FF12
DEF rNR13  EQU $FF13
DEF rNR14  EQU $FF14
DEF rNR21  EQU $FF16        ; sound 2: a tone
DEF rNR22  EQU $FF17
DEF rNR23  EQU $FF18
DEF rNR24  EQU $FF19
DEF rNR30  EQU $FF1A        ; sound 3: a wave that we draw
DEF rNR31  EQU $FF1B
DEF rNR32  EQU $FF1C
DEF rNR33  EQU $FF1D
DEF rNR34  EQU $FF1E
DEF rNR41  EQU $FF20        ; sound 4: noise
DEF rNR42  EQU $FF21
DEF rNR43  EQU $FF22
DEF rNR44  EQU $FF23
DEF rNR50  EQU $FF24        ; how loud
DEF rNR51  EQU $FF25        ; which sound is left and right
DEF rNR52  EQU $FF26        ; all sound on or off
DEF rWave  EQU $FF30
DEF rLCDC  EQU $FF40        ; the screen and its parts on or off
DEF rSCY   EQU $FF42        ; where the background begins
DEF rSCX   EQU $FF43
DEF rLY    EQU $FF44        ; the line that is drawn now
DEF rDMA   EQU $FF46        ; copies sprites
DEF rBGP   EQU $FF47        ; shades of the background
DEF rOBP0  EQU $FF48        ; shades of sprites
DEF rOBP1  EQU $FF49
DEF rWY    EQU $FF4A        ; where the window begins
DEF rWX    EQU $FF4B
DEF rIE    EQU $FFFF        ; interrupts we want

; Bits of the pad, in wPad and wPressed.
DEF B_A      EQU 0
DEF B_B      EQU 1
DEF B_SELECT EQU 2
DEF B_START  EQU 3
DEF B_RIGHT  EQU 4
DEF B_LEFT   EQU 5
