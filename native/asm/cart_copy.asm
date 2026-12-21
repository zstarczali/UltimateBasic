; The cartridge copier, at $C000 (copied there by cart.asm): UB64C and UB64HELP into REU bank 5, UB64RT
; into bank 3, UB64X into bank 7
; with the IDE's build id (bank 5 $FFF8: compiler length, help length, BUILD_ID, BUILD_ID2 - the
; same as load_compiler in ide.ub leaves there), so the IDE does not load them from the disk; then
; the IDE to $0801, the cartridge off, and RUN.
    .include "cart_tab.asm"

REU_CMD = $DF01

* = $C000
    LDX #<msg            ; "LOADING..."
    LDY #>msg
    JSR print
    ; UB64C -> REU 5:$0801, UB64HELP -> REU 5:H_PAGE*256+1, UB64RT -> REU 3:R_PAGE*256+1 and the IDE
    ; -> REU 4:$0000 (then to $0801), straight from the cartridge's banks, where they follow each other
    LDA #5
    STA rbank
    LDA #$01
    STA dstl
    LDA #$08
    STA dsth
    LDX #0
    JSR part
    LDA #$01
    STA dstl
    LDA #H_PAGE
    STA dsth
    LDX #5
    JSR part
    LDA #3
    STA rbank
    LDA #$01
    STA dstl
    LDA #R_PAGE
    STA dsth
    LDX #10
    JSR part
    LDA #7
    STA rbank
    LDA #$01
    STA dstl
    LDA #X_PAGE
    STA dsth
    LDX #20
    JSR part
    LDA #4
    STA rbank
    LDA #0
    STA dstl
    STA dsth
    LDX #15
    JSR part
    ; the build id: REU 5:$FFF8
    LDA #<bid
    STA $DF02
    LDA #>bid
    STA $DF03
    LDA #$F8
    STA $DF04
    LDA #$FF
    STA $DF05
    LDA #5
    STA $DF06
    LDA #8
    STA $DF07
    LDA #0
    STA $DF08
    LDA #$90
    STA REU_CMD
    ; the IDE: REU 4:$0000 -> $0801 (the DMA writes under the cartridge ROM and BASIC go to the RAM)
    LDA #$01
    STA $DF02
    LDA #$08
    STA $DF03
    LDA #0
    STA $DF04
    STA $DF05
    LDA #4
    STA $DF06
    LDA #<I_LEN
    STA $DF07
    LDA #>I_LEN
    STA $DF08
    LDA #$91
    STA REU_CMD
    LDA #$80             ; cartridge off
    STA $DE00
    LDA #0               ; BASIC: memory top $A000 again (RAMTAS stopped at the cartridge)
    STA $0283
    LDA #$A0
    STA $0284
    JSR $E3BF
    LDA #8               ; the disk drive: device 8
    STA $BA
    LDA #<I_END
    STA $2D
    STA $2F
    STA $31
    LDA #>I_END
    STA $2E
    STA $30
    STA $32
    JSR $A659            ; CLR
    JMP $A7AE            ; RUN

; part X/4 of the table (bank, offset in it, length) to REU bank rbank at dstl/dsth
part:
    LDA ptab,X
    STA bank
    LDA ptab+1,X
    STA srcl
    LDA ptab+2,X
    STA srch
    LDA ptab+3,X
    STA reml
    LDA ptab+4,X
    STA remh
bs_loop:
    LDA reml
    ORA remh
    BNE bs_more
    RTS
bs_more:
    LDA bank
    STA $DE00
    SEC                 ; n = what is left of this bank ($2000 - offset), at most the rest
    LDA #0
    SBC srcl
    STA nl
    LDA #$20
    SBC srch
    STA nh
    LDA reml
    CMP nl
    LDA remh
    SBC nh
    BCS bs_n
    LDA reml
    STA nl
    LDA remh
    STA nh
bs_n:
    LDA srcl
    STA $DF02
    LDA srch
    ORA #$80
    STA $DF03
    LDA dstl
    STA $DF04
    LDA dsth
    STA $DF05
    LDA rbank
    STA $DF06
    LDA nl
    STA $DF07
    LDA nh
    STA $DF08
    LDA #$90
    STA REU_CMD
    CLC
    LDA dstl
    ADC nl
    STA dstl
    LDA dsth
    ADC nh
    STA dsth
    SEC
    LDA reml
    SBC nl
    STA reml
    LDA remh
    SBC nh
    STA remh
    LDA #0
    STA srcl
    STA srch
    INC bank
    JMP bs_loop

print:
    STX $FB
    STY $FC
    LDY #0
pr_loop:
    LDA ($FB),Y
    BEQ pr_done
    JSR $FFD2
    INY
    BNE pr_loop
pr_done:
    RTS

bank:
    .byte 0
reml:
    .byte 0
remh:
    .byte 0
srcl:
    .byte 0
srch:
    .byte 0
dstl:
    .byte 0
dsth:
    .byte 0
rbank:
    .byte 0
nl:
    .byte 0
nh:
    .byte 0
ptab:                   ; UB64C, UB64HELP, UB64RT, IDE, UB64X: bank, offset in it, length
    .byte C_BANK, <C_OFF, >C_OFF, <C_LEN, >C_LEN
    .byte H_BANK, <H_OFF, >H_OFF, <H_LEN, >H_LEN
    .byte R_BANK, <R_OFF, >R_OFF, <R_LEN, >R_LEN
    .byte I_BANK, <I_OFF, >I_OFF, <I_LEN, >I_LEN
    .byte X_BANK, <X_OFF, >X_OFF, <X_LEN, >X_LEN
bid:
    .word C_LEN, H_LEN, BUILD_ID, BUILD_ID2
msg:
    .byte 147, 13, 13, 32, 32, 32, 32
    .byte "ULTIMATE BASIC 64 IDE"
    .byte 13, 13, 32, 32, 32, 32
    .byte "LOADING..."
    .byte 0
