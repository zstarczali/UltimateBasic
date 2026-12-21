; Ultimate Basic 64 IDE cartridge (Magic Desk, 8 KB banks at $8000, bank select $DE00, bit 7: off).
; Bank 0: this start code at $8000 and, from $8100, the copier (cart_copy.asm, run at $C000).
; Banks 1..: the parts in pieces, one after the other (cart_segs.asm, by build.py).

* = $8000
    .word cold
    .word cold
    .byte $C3, $C2, $CD, $38, $30    ; "CBM80"
cold:
    SEI
    LDX #$FF
    TXS
    CLD
    STX $D016
    JSR $FDA3            ; IOINIT
    JSR $FD50            ; RAMTAS
    JSR $FD15            ; RESTOR
    JSR $FF5B            ; CINT
    CLI
    JSR $E453            ; BASIC vectors
    JSR $E3BF            ; BASIC RAM
    LDX #0
cc_copy:
    LDA $8100,X          ; the copier: four pages to $C000 (it switches the banks under itself)
    STA $C000,X
    LDA $8200,X
    STA $C100,X
    LDA $8300,X
    STA $C200,X
    LDA $8400,X
    STA $C300,X
    INX
    BNE cc_copy
    JMP $C000
