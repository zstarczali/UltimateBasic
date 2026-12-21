; The cartridge copier, at $C000 (copied there by cart.asm): UB64C and UB64HELP into REU bank 5, UB64RT
; into bank 3
; with the IDE's build id (bank 5 $FFF8: compiler length, help length, BUILD_ID, BUILD_ID2 - the
; same as load_compiler in ide.ub leaves there), so the IDE does not load them from the disk; then
; the IDE to $0801, the cartridge off, and RUN.
    .include "cart_tab.asm"

REU_CMD = $DF01

* = $C000
    LDX #<msg            ; "LOADING..."
    LDY #>msg
    JSR print
    ; UB64C -> REU 5:$0801, UB64HELP -> REU 5:H_PAGE*256+1, UB64RT -> REU 3:R_PAGE*256+1, straight
    ; from the cartridge's banks (through the RAM they would not fit: UB64C reaches the window at $8000)
    LDA #5
    STA rbank
    LDA #<C_LEN
    STA reml
    LDA #>C_LEN
    STA remh
    LDA #C_BANK
    LDY #$08
    JSR bstash
    LDA #<H_LEN
    STA reml
    LDA #>H_LEN
    STA remh
    LDA #H_BANK
    LDY #H_PAGE
    JSR bstash
    LDA #<R_LEN
    STA reml
    LDA #>R_LEN
    STA remh
    LDA #3
    STA rbank
    LDA #R_BANK
    LDY #R_PAGE
    JSR bstash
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
    ; the IDE -> $0801 (writes under the cartridge ROM and BASIC go to the RAM)
    LDA #$01
    STA st+1
    LDA #$08
    STA st+2
    LDA #I_BANK
    LDX #I_PAGES
    JSR copy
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

; X pages from the cartridge (bank A, from $8000) to the address in st+1/st+2
copy:
    STA bank
    STA $DE00
    STX npg
    LDA #$80
    STA ld+2
cp_page:
    LDY #0
cp_byte:
ld:
    LDA $8000,Y
st:
    STA $0801,Y
    INY
    BNE cp_byte
    INC st+2
    INC ld+2
    LDA ld+2
    CMP #$A0
    BNE cp_next
    LDA #$80
    STA ld+2
    INC bank
    LDA bank
    STA $DE00
cp_next:
    DEC npg
    BNE cp_page
    RTS

; reml/remh bytes from the cartridge (bank A on, at $8000, 8 KB a bank) to REU bank rbank at Y * 256 + 1
bstash:
    STA bank
    STY dsth
bs_loop:
    LDA bank
    STA $DE00
    LDA #$00
    STA $DF02
    LDA #$80
    STA $DF03
    LDA #$01
    STA $DF04
    LDA dsth
    STA $DF05
    LDA rbank
    STA $DF06
    LDA remh
    CMP #$20
    BCC bs_last
    LDA #$00
    STA $DF07
    LDA #$20
    STA $DF08
    LDA #$90
    STA REU_CMD
    LDA remh
    SEC
    SBC #$20
    STA remh
    LDA dsth
    CLC
    ADC #$20
    STA dsth
    INC bank
    LDA reml
    ORA remh
    BNE bs_loop
    RTS
bs_last:
    LDA reml
    STA $DF07
    LDA remh
    STA $DF08
    ORA reml
    BEQ bs_done
    LDA #$90
    STA REU_CMD
bs_done:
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
reml:
    .byte 0
remh:
    .byte 0
dsth:
    .byte 0
rbank:
    .byte 0
npg:
    .byte 0
bid:
    .word C_LEN, H_LEN, BUILD_ID, BUILD_ID2
msg:
    .byte 147, 13, 13, 32, 32, 32, 32
    .byte "ULTIMATE BASIC 64 IDE"
    .byte 13, 13, 32, 32, 32, 32
    .byte "LOADING..."
    .byte 0
