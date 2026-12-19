; The driver behind `upic on / show / off` and `upic()`: the display code of the VMA macros
; .upic_palette / .upic_init / .upic_show (github.com/zstarczali/VMA, src/upic.rs), with the zero page, $01 and the
; interrupt flag given back after every call. Assembled into driver.bin, which the compiler embeds:
;   vma build driver.asm --raw -o driver.prg     (VMA 2.7+; driver.bin = driver.prg without its 2 byte header)
; $1000-$1AFF is written by .upic_init at run time, the picture is at $2000-$BFFF.
* = $1B00
    JMP d_on
    JMP d_show
    JMP d_off
d_ok:                       ; $1B09: 1 while the picture can be shown
    .byte 0
d_std:
    .byte 0
d_on:
    PHP
    SEI
    JSR d_save
    LDA #$00
    STA d_ok
    .upic_palette
    .upic_init
    LDA #$00
    ROL
    EOR #$01
    STA d_ok
    LDA $02
    STA d_std
    JMP d_restore
d_show:
    LDA d_ok
    BEQ d_ret
    PHP
    SEI
    JSR d_save
    LDA #$35
    STA $01
    LDA d_std
    STA $02
    .upic_show
d_restore:
    LDX #39
d_r1:
    LDA d_zp,X
    STA $B0,X
    DEX
    BPL d_r1
    LDX #3
d_r2:
    LDA d_zp+40,X
    STA $FB,X
    DEX
    BPL d_r2
    LDA d_zp+44
    STA $02
    LDA d_zp+45
    STA $01
    PLP
d_ret:
    RTS
d_off:
    LDA d_ok
    BEQ d_ret
    LDA #$00
    STA $D031
    STA d_ok
    LDA #$1B
    STA $D011
    LDA #$0E
    STA $D020
    RTS
d_save:
    LDX #39
d_s1:
    LDA $B0,X
    STA d_zp,X
    DEX
    BPL d_s1
    LDX #3
d_s2:
    LDA $FB,X
    STA d_zp+40,X
    DEX
    BPL d_s2
    LDA $02
    STA d_zp+44
    LDA $01
    STA d_zp+45
    RTS
d_zp:
    .fill 46, 0
d_end:
.assert d_end <= $2000, "the driver runs into the picture"
