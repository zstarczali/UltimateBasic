; Ultimate Basic 64 IDE cartridge (Magic Desk, 8 KB banks at $8000, bank select $DE00, bit 7: off).
; Bank 0: this start code at $8000 and, from $8100, the copier (cart_copy.asm, run at $C000).
; Banks 1..: UB64C, UB64HELP and IDE, each from the start of a bank (cart_tab.asm, by build.py).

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
    LDA $8100,X          ; the copier: two pages to $C000 (it switches the banks under itself)
    STA $C000,X
    LDA $8200,X
    STA $C100,X
    INX
    BNE cc_copy
    JMP $C000
