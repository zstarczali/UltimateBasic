; The cartridge copier, at $C000 (copied there by cart.asm): UB64C and UB64HELP into REU bank 5, UB64RT
; and UB64X into bank 7
; with the IDE's build id (bank 5 $FFF8: compiler length, help length, BUILD_ID, BUILD_ID2 - the
; same as load_compiler in ide.ub leaves there), so the IDE does not load them from the disk; then
; the IDE to $0801, the cartridge off, and RUN.
    .include "cart_tab.asm"

REU_CMD = $DF01
RP      = $FB           ; the packed bytes' address in the cartridge window
buf     = $C400         ; (after the copier's four pages)

* = $C000
    LDX #<msg            ; "LOADING..."
    LDY #>msg
    JSR print
    ; UB64C -> REU 5:$0801, UB64HELP -> REU 5:$8301, UB64RT -> REU 7:$2001, UB64X -> REU 7:$1001 and
    ; the IDE -> REU 4:$0000 (then to $0801), straight from the cartridge's banks
    ; the parts, LZ-packed one after the other from bank 1 (cart_segs.asm, by build.py: REU bank,
    ; destination, cartridge bank, address in its window; 0 ends the table)
    LDX #0
pt_loop:
    LDA segs,X
    BEQ pt_end
    STA rbank
    LDA segs+1,X
    STA dstl
    LDA segs+2,X
    STA dsth
    LDA segs+3,X
    STA bank
    LDA segs+4,X
    STA RP
    LDA segs+5,X
    STA RP+1
    STX px
    JSR unlz
    LDA px
    CLC
    ADC #6
    TAX
    JMP pt_loop
pt_end:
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

; one packed part: tokens from the cartridge (RP, bank) into the REU (rbank: dstl/dsth). A token
; byte below $80: a literal run of it + 1 bytes; $80-$FE: a match of (it and $7F) + 3 bytes, 2 bytes
; of distance back follow (never shorter than the match); $FF: the end
unlz:
    LDA bank
    STA $DE00
uz_loop:
    JSR getb
    CMP #$FF
    BNE uz_tok
    RTS
uz_tok:
    CMP #$80
    BCS uz_match
    TAX
    INX
    STX nl
    CLC                 ; all of it in this bank's window: straight from the ROM
    LDA RP
    ADC nl
    LDA RP+1
    ADC #0
    CMP #$A0
    BCC uz_ldma
    LDY #0              ; else byte by byte through buf
uz_lb:
    STY yy
    JSR getb
    LDY yy
    STA buf,Y
    INY
    CPY nl
    BNE uz_lb
    BEQ uz_buf
uz_ldma:
    LDA RP
    STA $DF02
    LDA RP+1
    STA $DF03
    CLC
    LDA RP
    ADC nl
    STA RP
    BCC uz_stash
    INC RP+1
    BNE uz_stash
uz_match:
    AND #$7F
    CLC
    ADC #3
    STA nl
    JSR getb
    STA ol
    JSR getb
    STA oh
    SEC                 ; the bytes already in the REU, distance back, to buf ...
    LDA dstl
    SBC ol
    STA $DF04
    LDA dsth
    SBC oh
    STA $DF05
    LDA rbank
    STA $DF06
    LDA #<buf
    STA $DF02
    LDA #>buf
    STA $DF03
    LDA nl
    STA $DF07
    LDA #0
    STA $DF08
    LDA #$91
    STA REU_CMD
uz_buf:                 ; ... and from buf to the destination
    LDA #<buf
    STA $DF02
    LDA #>buf
    STA $DF03
uz_stash:
    LDA dstl
    STA $DF04
    LDA dsth
    STA $DF05
    LDA rbank
    STA $DF06
    LDA nl
    STA $DF07
    LDA #0
    STA $DF08
    LDA #$90
    STA REU_CMD
    CLC
    LDA dstl
    ADC nl
    STA dstl
    BCC uz_next
    INC dsth
uz_next:
    JMP uz_loop

; the next byte of the cartridge (the next bank after $9FFF)
getb:
    LDY #0
    LDA (RP),Y
    INC RP
    BNE gb_done
    INC RP+1
    LDY RP+1
    CPY #$A0
    BNE gb_done
    LDY #$80
    STY RP+1
    INC bank
    LDY bank
    STY $DE00
gb_done:
    RTS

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
dstl:
    .byte 0
dsth:
    .byte 0
rbank:
    .byte 0
nl:
    .byte 0
px:
    .byte 0
yy:
    .byte 0
ol:
    .byte 0
oh:
    .byte 0
segs:
    .include "cart_segs.asm"
bid:
    .word C_LEN, H_LEN, BUILD_ID, BUILD_ID2
msg:
    .byte 147, 13, 13, 32, 32, 32, 32
    .byte "ULTIMATE BASIC 64 IDE"
    .byte 13, 13, 32, 32, 32, 32
    .byte "LOADING..."
    .byte 0
