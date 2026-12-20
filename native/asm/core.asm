; Ultimate Basic 64 (native) - IDE core: the 80-column half-character screen, source lines in the
; REU, the compiler's output buffer, keyword and symbol lookup. Called by ide.ub through the jump
; table; parameters and results are in the cell page at $A700 (see gen.ub for the names).
;
; Memory of the IDE:
;   $0801-$7FFF the editor (ide.ub) or the compiler (compiler.ub, swapped in from REU bank 5)
;   $8000-$83FF swapper image  $8800-$99FF this code   $9A00-$9FFF font   $A000-$A6FF run-time image
;   $A700 cells / LBUF         $A800-$AFFF line table $B000-$BBFF symbols          $BC00 tokens, operators
;   $BD00-$BEFF fix-ups        $BF00-$BFFF block stack
;   $C000-$C3FF Ultimate Basic (spilled variables)   $C400-$CBCF shadow text (80 x 25)   $CC00-$CFFF swapper (image at $8000)
;   $D000 colours (RAM under the I/O, written with the I/O banked out)   $E000 bitmap (VIC bank 3)
; REU: banks 0-1 source lines (1024 slots of 128 bytes), 2 program, 3 IDE snapshot, 4 file buffer, 7 recovery.
; Runs with $01 = $36 (BASIC banked out). Uses no zero page: pointers are in the code (self-modifying).

P0      = $A700
P1      = $A701
P2      = $A702
P3      = $A703
P4      = $A704
P5      = $A705
P6      = $A706
P7      = $A707
CUR_COL = $A708
CUR_ROW = $A709
LCOUNT  = $A70A
OUTPC   = $A70C
R0      = $A70E
R1      = $A70F
IDLEN   = $A710
IDBUF   = $A711
SYMCOUNT = $A720
SYMPTR  = $A721
FBPC    = $A723
INVROW  = $A725
RTLEN   = $A726
SIG     = $A728
FNLEN   = $A72C
FNAME   = $A72D
DEVICE  = $A73D
COLOURS = $A73E
LBUF    = $A780

LTLO    = $A800
LTHI    = $AC00
SYMTAB  = $B000
SHADOW  = $C400
MATRIX  = $D000
BITMAP  = $E000
STUBADR = $CC00
MAXLINES = 1024
MAXSYMS = 192

* = $8800
    JMP init            ; $8800  P0 = 1: keep the line table (recovery)
    JMP draw_row        ; $8803  A = row
    JMP fill_row        ; $8806  A = row: spaces
    JMP fetch_line      ; $8809  P0/P1 = line, A = row
    JMP store_line      ; $880C  P0/P1 = line, A = row
    JMP ins_line        ; $880F  P0/P1 = line: insert an empty line there (R0 = 1: full)
    JMP del_line        ; $8812  P0/P1 = line
    JMP out_byte        ; $8815  A -> program at OUTPC, OUTPC + 1
    JMP out_get         ; $8818  P0/P1 = address -> A, R0
    JMP out_put         ; $881B  P0/P1 = address, A = byte
    JMP get_lbuf        ; $881E  P0/P1 = line -> LBUF (80 characters + 0)
    JMP puts            ; $8821  A = message, P2 = column, P3 = row -> R0 = next column
    JMP putnum          ; $8824  P0/P1 = number, P2, P3 -> R0
    JMP putbuf          ; $8827  P4/P5 = address, P6 = length, P2, P3 -> R0
    JMP kw_lookup       ; $882A  IDBUF/IDLEN -> A = R0 = keyword (0: none)
    JMP sym_find        ; $882D  IDBUF/IDLEN -> A = R0 = symbol ($FF: none), SYMPTR
    JMP sym_add         ; $8830  P0 = kind, P1 = info, P4/P5 = value -> A = R0 ($FF: full), SYMPTR
    JMP out_rt          ; $8833  run-time image to $0801, OUTPC after it
    JMP vic_on          ; $8836  80-column bitmap screen
    JMP fb_put          ; $8839  A -> file buffer at FBPC, FBPC + 1
    JMP fb_get          ; $883C  file buffer at FBPC -> A, R0, FBPC + 1
    JMP save_meta       ; $883F  line table + cells to REU bank 7
    JMP load_meta       ; $8842  -> A = R0 = 1 if a saved source was found
    JMP vic_off         ; $8845  text screen, cleared
    JMP sym_clear       ; $9048
    JMP draw_all        ; $884B  rows 0-24
    JMP ins_char        ; $884E  A = row, P2 = column: shift right, space at the column
    JMP del_char        ; $8851  A = row, P2 = column: shift left, space at 79
    JMP row_len         ; $8854  A = row -> A = R0 = length without trailing spaces
    JMP sym_ptr         ; $8857  A = symbol -> SYMPTR

; ---------------------------------------------------------------- set-up
init:
    LDX #0
in_stub:
    LDA stub_img,X
    STA STUBADR,X
    LDA stub_img+$100,X
    STA STUBADR+$100,X
    LDA stub_img+$200,X
    STA STUBADR+$200,X
    LDA stub_img+$300,X
    STA STUBADR+$300,X
    INX
    BNE in_stub
    LDA #0
    STA $DF0A
    SEC
    LDA rt_img+$0F
    SBC #$01
    STA RTLEN
    LDA rt_img+$10
    SBC #$08
    STA RTLEN+1
    LDA #24
    STA INVROW
    LDA P0
    BNE in_keep
    LDX #0
in_lt:
    TXA
    STA LTLO,X
    STA LTLO+$100,X
    STA LTLO+$200,X
    STA LTLO+$300,X
    LDA #0
    STA LTHI,X
    LDA #1
    STA LTHI+$100,X
    LDA #2
    STA LTHI+$200,X
    LDA #3
    STA LTHI+$300,X
    INX
    BNE in_lt
    LDA #1
    STA LCOUNT
    LDA #0
    STA LCOUNT+1
    STA SL
    STA SH
    JSR clear_slot
in_keep:
    JMP vic_on

vic_on:
    LDA $DD02
    ORA #$03
    STA $DD02
    LDA $DD00
    AND #$FC
    STA $DD00
    LDA #$48
    STA $D018
    LDA #$C8
    STA $D016
    LDA #0
    STA $D015
    LDA COLOURS
    BNE vo_col
    LDA #$E6
    STA COLOURS
vo_col:
    PHP
    SEI
    LDX #$34
    STX $01
    LDX #0
vo_mx:
    STA MATRIX,X
    STA MATRIX+$100,X
    STA MATRIX+$200,X
    STA MATRIX+$2E8,X
    INX
    BNE vo_mx
    LDX #$36
    STX $01
    PLP
    AND #$0F
    STA $D020
    LDA #$3B
    STA $D011
    RTS

vic_off:
    LDA $DD00
    ORA #$03
    STA $DD00
    LDA #$1B
    STA $D011
    LDA #$15
    STA $D018
    LDA #$C8
    STA $D016
    LDA #14
    STA $D020
    STA $0286
    LDA #6
    STA $D021
    JMP $E544

; ---------------------------------------------------------------- screen
; row_setup: X = row -> rs_s (shadow row address) set into the SMC operands of the caller
fill_row:
    TAX
    LDA sh_lo,X
    STA fr_st+1
    LDA sh_hi,X
    STA fr_st+2
    LDA #$20
    LDY #79
fr_st:
    STA $FFFF,Y
    DEY
    BPL fr_st
    RTS

draw_all:
    LDA #0
    STA da_row
da_loop:
    LDA da_row
    JSR draw_row
    INC da_row
    LDA da_row
    CMP #25
    BNE da_loop
    RTS
da_row:
    .byte 0

draw_row:
    STA dr_row
    TAX
    LDA sh_lo,X
    STA dr_c1+1
    STA dr_c2+1
    LDA sh_hi,X
    STA dr_c1+2
    STA dr_c2+2
    LDA bm_lo,X
    STA dr_bm+1
    LDA bm_hi,X
    STA dr_bm+2
    LDA #0
    CPX INVROW
    BNE dr_noinv
    LDA #$FF
dr_noinv:
    STA dr_inv
    LDA #$FF
    CPX CUR_ROW
    BNE dr_nocur
    LDA CUR_COL
dr_nocur:
    STA dr_cc
    LDA #0
    STA dr_col
dr_cell:
    LDY dr_col
dr_c1:
    LDA $FFFF,Y
    JSR glyph
    CLC
    ADC #<font_l
    STA dr_fl+1
    TXA
    ADC #>font_l
    STA dr_fl+2
    LDY dr_col
    INY
dr_c2:
    LDA $FFFF,Y
    JSR glyph
    CLC
    ADC #<font_r
    STA dr_fr+1
    TXA
    ADC #>font_r
    STA dr_fr+2
    LDA dr_inv
    LDX dr_col
    CPX dr_cc
    BNE dr_m1
    EOR #$F0
dr_m1:
    INX
    CPX dr_cc
    BNE dr_m2
    EOR #$0F
dr_m2:
    STA dr_m+1
    LDY #7
dr_px:
dr_fl:
    LDA $FFFF,Y
dr_fr:
    ORA $FFFF,Y
dr_m:
    EOR #$00
dr_bm:
    STA $FFFF,Y
    DEY
    BPL dr_px
    CLC
    LDA dr_bm+1
    ADC #8
    STA dr_bm+1
    BCC dr_next
    INC dr_bm+2
dr_next:
    LDA dr_col
    CLC
    ADC #2
    STA dr_col
    CMP #80
    BNE dr_cell
    RTS
dr_row:
    .byte 0
dr_col:
    .byte 0
dr_inv:
    .byte 0
dr_cc:
    .byte 0

; A = character -> A = low, X = high byte of (glyph * 8)
glyph:
    CMP #$20
    BCC gl_bad
    CMP #$80
    BCC gl_ok
gl_bad:
    LDA #$7F
gl_ok:
    SEC
    SBC #$20
    PHA
    LSR
    LSR
    LSR
    LSR
    LSR
    TAX
    PLA
    ASL
    ASL
    ASL
    RTS

; ins_char: A = row, P2 = column
ins_char:
    TAX
    LDA sh_lo,X
    STA ic_ld+1
    STA ic_st+1
    STA ic_sp+1
    LDA sh_hi,X
    STA ic_ld+2
    STA ic_st+2
    STA ic_sp+2
    LDY #78
ic_loop:
    CPY P2
    BCC ic_done
ic_ld:
    LDA $FFFF,Y
    INY
ic_st:
    STA $FFFF,Y
    DEY
    DEY
    CPY #$FF
    BNE ic_loop
ic_done:
    LDY P2
    LDA #$20
ic_sp:
    STA $FFFF,Y
    RTS

del_char:
    TAX
    LDA sh_lo,X
    STA dc_ld+1
    STA dc_st+1
    STA dc_sp+1
    LDA sh_hi,X
    STA dc_ld+2
    STA dc_st+2
    STA dc_sp+2
    LDY P2
dc_loop:
    CPY #79
    BCS dc_done
    INY
dc_ld:
    LDA $FFFF,Y
    DEY
dc_st:
    STA $FFFF,Y
    INY
    BNE dc_loop
dc_done:
    LDA #$20
    LDY #79
dc_sp:
    STA $FFFF,Y
    RTS

row_len:
    TAX
    LDA sh_lo,X
    STA rl_ld+1
    LDA sh_hi,X
    STA rl_ld+2
    LDY #79
rl_loop:
rl_ld:
    LDA $FFFF,Y
    CMP #$20
    BNE rl_found
    DEY
    BPL rl_loop
rl_found:
    INY
    TYA
    STA R0
    RTS

; text output into the shadow: ps_put writes A at column P2 of row P3 (until column 79)
ps_setrow:
    LDX P3
    LDA sh_lo,X
    STA ps_st+1
    LDA sh_hi,X
    STA ps_st+2
    RTS
ps_put:
    LDY P2
    CPY #80
    BCS ps_full
ps_st:
    STA $FFFF,Y
    INC P2
ps_full:
    RTS

puts:
    ASL
    TAX
    LDA msg_tab,X
    STA pu_ld+1
    LDA msg_tab+1,X
    STA pu_ld+2
    JSR ps_setrow
    LDX #0
pu_loop:
pu_ld:
    LDA $FFFF,X
    BEQ pu_end
    JSR ps_put
    INX
    BNE pu_loop
pu_end:
    LDA P2
    STA R0
    RTS

putbuf:
    LDA P4
    STA pb_ld+1
    LDA P5
    STA pb_ld+2
    JSR ps_setrow
    LDX #0
pb_loop:
    CPX P6
    BEQ pu_end
pb_ld:
    LDA $FFFF,X
    JSR ps_put
    INX
    BNE pb_loop
    BEQ pu_end

putnum:
    JSR ps_setrow
    LDA P0
    STA pn_v
    LDA P1
    STA pn_v+1
    LDA #0
    STA pn_started
    LDX #3
pn_digit:
    LDY #0
pn_sub:
    LDA pn_v
    SEC
    SBC pow_lo,X
    PHA
    LDA pn_v+1
    SBC pow_hi,X
    BCC pn_out
    STA pn_v+1
    PLA
    STA pn_v
    INY
    BNE pn_sub
pn_out:
    PLA
    TYA
    ORA pn_started
    BEQ pn_skip
    STA pn_started
    TYA
    ORA #$30
    JSR ps_put
pn_skip:
    DEX
    BPL pn_digit
    LDA pn_v
    ORA #$30
    JSR ps_put
    JMP pu_end
pn_v:
    .word 0
pn_started:
    .byte 0
pow_lo:
    .byte $0A, $64, $E8, $10
pow_hi:
    .byte $00, $00, $03, $27

; ---------------------------------------------------------------- REU
RC64:
    .word 0
RADR:
    .word 0
RBANK:
    .byte 0
RLEN:
    .word 0
SL:
    .byte 0
SH:
    .byte 0
ONE:
    .byte 0

; A = command ($90 stash, $91 fetch): RC64 / RADR / RBANK / RLEN -> $DF02-$DF08
reu_go:
    PHA
    LDX #6
rg_loop:
    LDA RC64,X
    STA $DF02,X
    DEX
    BPL rg_loop
    PLA
    STA $DF01
    RTS

; line P0/P1 -> SL/SH = its slot
slot_of:
    LDY P0
    CLC
    LDA P1
    ADC #>LTLO
    STA so_lo+2
    ADC #4
    STA so_hi+2
so_lo:
    LDA LTLO,Y
    STA SL
so_hi:
    LDA LTHI,Y
    STA SH
    RTS

; SL/SH -> RADR/RBANK, RLEN = 80
slot_reu:
    LDA SL
    LSR
    STA RADR+1
    LDA #0
    ROR
    STA RADR
    LDA SH
    LSR
    STA RBANK
    LDA #0
    ROR
    ORA RADR+1
    STA RADR+1
    LDA #80
    STA RLEN
    LDA #0
    STA RLEN+1
    RTS

clear_slot:
    JSR slot_reu
    LDA #<spaces
    STA RC64
    LDA #>spaces
    STA RC64+1
    LDA #$90
    JMP reu_go

; carry set when P0/P1 >= LCOUNT
line_past:
    LDA P1
    CMP LCOUNT+1
    BNE lp_done
    LDA P0
    CMP LCOUNT
lp_done:
    RTS

; X = row -> RC64 = shadow row
row_c64:
    LDA sh_lo,X
    STA RC64
    LDA sh_hi,X
    STA RC64+1
    RTS

fetch_line:
    STA fl_row
    JSR line_past
    BCC fl_ok
    LDA fl_row
    JMP fill_row
fl_ok:
    JSR slot_of
    JSR slot_reu
    LDX fl_row
    JSR row_c64
    LDA #$91
    JMP reu_go
fl_row:
    .byte 0

store_line:
    STA fl_row
    JSR line_past
    BCS sl_done
    JSR slot_of
    JSR slot_reu
    LDX fl_row
    JSR row_c64
    LDA #$90
    JMP reu_go
sl_done:
    RTS

get_lbuf:
    LDA #0
    STA LBUF+80
    JSR line_past
    BCC gb_ok
    LDA #$20
    LDX #79
gb_sp:
    STA LBUF,X
    DEX
    BPL gb_sp
    RTS
gb_ok:
    JSR slot_of
    JSR slot_reu
    LDA #<LBUF
    STA RC64
    LDA #>LBUF
    STA RC64+1
    LDA #$91
    JMP reu_go

; 1-byte transfer of ONE: A = command, X = bank, RADR set
one_byte:
    STX RBANK
    LDX #<ONE
    STX RC64
    LDX #>ONE
    STX RC64+1
    LDX #1
    STX RLEN
    LDX #0
    STX RLEN+1
    JMP reu_go

out_byte:
    STA ONE
    LDA OUTPC
    STA RADR
    LDA OUTPC+1
    STA RADR+1
    LDA #$90
    LDX #2
    JSR one_byte
    INC OUTPC
    BNE ob_done
    INC OUTPC+1
ob_done:
    RTS

out_get:
    LDA P0
    STA RADR
    LDA P1
    STA RADR+1
    LDA #$91
    LDX #2
    JSR one_byte
    LDA ONE
    STA R0
    RTS

out_put:
    STA ONE
    LDA P0
    STA RADR
    LDA P1
    STA RADR+1
    LDA #$90
    LDX #2
    JMP one_byte

fb_put:
    STA ONE
    LDA FBPC
    STA RADR
    LDA FBPC+1
    STA RADR+1
    LDA #$90
    LDX #4
    JSR one_byte
fb_inc:
    INC FBPC
    BNE fb_done
    INC FBPC+1
fb_done:
    RTS

fb_get:
    LDA FBPC
    STA RADR
    LDA FBPC+1
    STA RADR+1
    LDA #$91
    LDX #4
    JSR one_byte
    JSR fb_inc
    LDA ONE
    STA R0
    RTS

out_rt:
    LDA #<rt_img
    STA RC64
    LDA #>rt_img
    STA RC64+1
    LDA #$01
    STA RADR
    LDA #$08
    STA RADR+1
    LDA #2
    STA RBANK
    LDA RTLEN
    STA RLEN
    LDA RTLEN+1
    STA RLEN+1
    LDA #$90
    JSR reu_go
    CLC
    LDA RTLEN
    ADC #$01
    STA OUTPC
    LDA RTLEN+1
    ADC #$08
    STA OUTPC+1
    RTS

; ---------------------------------------------------------------- line table
; move LEN bytes (lm_len) from lm_src to lm_dst; lm_dir = 0: ascending, 1: descending (from the end)
lm_move:
    LDA lm_len
    ORA lm_len+1
    BEQ lm_ret
lm_loop:
lm_src:
    LDA $FFFF
lm_dst:
    STA $FFFF
    LDA lm_dir
    BNE lm_dec
    INC lm_src+1
    BNE lm_i2
    INC lm_src+2
lm_i2:
    INC lm_dst+1
    BNE lm_cnt
    INC lm_dst+2
    JMP lm_cnt
lm_dec:
    LDA lm_src+1
    BNE lm_d1
    DEC lm_src+2
lm_d1:
    DEC lm_src+1
    LDA lm_dst+1
    BNE lm_d2
    DEC lm_dst+2
lm_d2:
    DEC lm_dst+1
lm_cnt:
    LDA lm_len
    BNE lm_c1
    DEC lm_len+1
lm_c1:
    DEC lm_len
    LDA lm_len
    ORA lm_len+1
    BNE lm_loop
lm_ret:
    RTS
lm_len:
    .word 0
lm_dir:
    .byte 0
lm_base:
    .word 0
lm_cnt0:
    .word 0

; shift one table (base page in A) from P0/P1: up (lm_dir = 1) or down (0) by one entry, lm_cnt0 entries
; up:   t[n+1 .. c] = t[n .. c-1]   (from the end)        down: t[n .. c-2] = t[n+1 .. c-1]
lt_shift:
    STA lm_base+1
    LDA #0
    STA lm_base
    LDA lm_cnt0
    STA lm_len
    LDA lm_cnt0+1
    STA lm_len+1
    LDA lm_dir
    BNE ls_up
    ; down: src = base + n + 1, dst = base + n
    CLC
    LDA lm_base
    ADC P0
    STA lm_dst+1
    LDA lm_base+1
    ADC P1
    STA lm_dst+2
    CLC
    LDA lm_dst+1
    ADC #1
    STA lm_src+1
    LDA lm_dst+2
    ADC #0
    STA lm_src+2
    JMP lm_move
ls_up:
    ; up: src = base + c - 1, dst = base + c
    CLC
    LDA lm_base
    ADC LCOUNT
    STA lm_dst+1
    LDA lm_base+1
    ADC LCOUNT+1
    STA lm_dst+2
    SEC
    LDA lm_dst+1
    SBC #1
    STA lm_src+1
    LDA lm_dst+2
    SBC #0
    STA lm_src+2
    JMP lm_move

; t[i] for i = X/Y (lo/hi) -> SL/SH  ;  set_lt: t[i] = SL/SH
lt_addr:
    STX la_lo+1
    STX la_hi+1
    STX sa_lo+1
    STX sa_hi+1
    TYA
    CLC
    ADC #>LTLO
    STA la_lo+2
    STA sa_lo+2
    ADC #4
    STA la_hi+2
    STA sa_hi+2
    RTS
get_lt:
    JSR lt_addr
la_lo:
    LDA LTLO
    STA SL
la_hi:
    LDA LTHI
    STA SH
    RTS
set_lt:
    JSR lt_addr
    LDA SL
sa_lo:
    STA LTLO
    LDA SH
sa_hi:
    STA LTHI
    RTS

ins_line:
    LDA #1
    STA R0
    LDA LCOUNT+1
    CMP #>MAXLINES
    BCS il_ret
    LDA #0
    STA R0
    ; the free slot after the last line
    LDX LCOUNT
    LDY LCOUNT+1
    JSR get_lt
    LDA SL
    PHA
    LDA SH
    PHA
    ; entries to move: c - n
    SEC
    LDA LCOUNT
    SBC P0
    STA lm_cnt0
    LDA LCOUNT+1
    SBC P1
    STA lm_cnt0+1
    LDA #1
    STA lm_dir
    LDA #>LTLO
    JSR lt_shift
    LDA #1
    STA lm_dir
    LDA #>LTHI
    JSR lt_shift
    PLA
    STA SH
    PLA
    STA SL
    LDX P0
    LDY P1
    JSR set_lt
    JSR clear_slot
    INC LCOUNT
    BNE il_ret
    INC LCOUNT+1
il_ret:
    RTS

del_line:
    JSR line_past
    BCS dl_ret
    JSR slot_of
    LDA SL
    PHA
    LDA SH
    PHA
    ; entries to move: c - n - 1
    SEC
    LDA LCOUNT
    SBC P0
    STA lm_cnt0
    LDA LCOUNT+1
    SBC P1
    STA lm_cnt0+1
    LDA lm_cnt0
    BNE dl_c
    DEC lm_cnt0+1
dl_c:
    DEC lm_cnt0
    LDA #0
    STA lm_dir
    LDA #>LTLO
    JSR lt_shift
    LDA #0
    STA lm_dir
    LDA #>LTHI
    JSR lt_shift
    LDA LCOUNT
    BNE dl_d
    DEC LCOUNT+1
dl_d:
    DEC LCOUNT
    PLA
    STA SH
    PLA
    STA SL
    LDX LCOUNT
    LDY LCOUNT+1
    JMP set_lt
dl_ret:
    RTS

; ---------------------------------------------------------------- recovery (REU bank 7)
save_meta:
    LDX #3
sm_sig:
    LDA sig_text,X
    STA SIG,X
    DEX
    BPL sm_sig
    LDA #$00
    STA RC64
    STA RADR
    STA RADR+1
    STA RLEN
    LDA #$A7
    STA RC64+1
    LDA #7
    STA RBANK
    LDA #1
    STA RLEN+1
    LDA #$90
    JSR reu_go
    JSR meta_lt
    LDA #$90
    JMP reu_go
meta_lt:
    LDA #$00
    STA RC64
    STA RADR
    STA RLEN
    LDA #>LTLO
    STA RC64+1
    LDA #$08
    STA RADR+1
    STA RLEN+1
    RTS

load_meta:
    LDA #$00
    STA RC64
    STA RADR
    STA RADR+1
    STA RLEN
    STA R0
    LDA #$BE
    STA RC64+1
    LDA #7
    STA RBANK
    LDA #1
    STA RLEN+1
    LDA #$91
    JSR reu_go
    LDX #3
lm_sig:
    LDA $BE00+SIG-$A700,X
    CMP sig_text,X
    BNE lm_none
    DEX
    BPL lm_sig
    LDA $BE00+LCOUNT-$A700
    STA LCOUNT
    LDA $BE00+LCOUNT-$A700+1
    STA LCOUNT+1
    LDX #18
lm_fn:
    LDA $BE00+FNLEN-$A700,X
    STA FNLEN,X
    DEX
    BPL lm_fn
    JSR meta_lt
    LDA #$91
    JSR reu_go
    LDA #1
    STA R0
lm_none:
    LDA R0
    RTS
sig_text:
    .byte $55, $42, $36, $34

; ---------------------------------------------------------------- keywords and symbols
kw_lookup:
    LDA #<kw_table
    STA kw_p+1
    LDA #>kw_table
    STA kw_p+2
kw_next:
    LDY #0
    JSR kw_rd
    BEQ kw_none
    CMP IDLEN
    BNE kw_skip
    LDX #0
kw_cmp:
    INY
    JSR kw_rd
    CMP IDBUF,X
    BNE kw_skip
    INX
    CPX IDLEN
    BNE kw_cmp
    INY
    JSR kw_rd
    STA R0
    RTS
kw_skip:
    LDY #0
    JSR kw_rd
    SEC
    ADC #1
    ADC kw_p+1
    STA kw_p+1
    BCC kw_next
    INC kw_p+2
    JMP kw_next
kw_none:
    LDA #0
    STA R0
    RTS
kw_rd:
kw_p:
    LDA $FFFF,Y
    RTS

sym_clear:
    LDA #0
    STA SYMCOUNT
    RTS

; A = symbol -> SYMPTR, sf_p
sym_ptr:
    PHA
    ASL
    ASL
    ASL
    ASL
    STA SYMPTR
    STA sf_p+1
    PLA
    LSR
    LSR
    LSR
    LSR
    CLC
    ADC #>SYMTAB
    STA SYMPTR+1
    STA sf_p+2
    RTS

sym_find:
    LDX #0
sf_loop:
    CPX SYMCOUNT
    BEQ sf_none
    TXA
    JSR sym_ptr
    LDY #0
    JSR sf_rd
    CMP IDLEN
    BNE sf_skip
    STX sf_x
    LDX #0
sf_cmp:
    INY
    JSR sf_rd
    CMP IDBUF,X
    BNE sf_skip2
    INX
    CPX IDLEN
    BNE sf_cmp
    LDA sf_x
    STA R0
    RTS
sf_skip2:
    LDX sf_x
sf_skip:
    INX
    BNE sf_loop
sf_none:
    LDA #$FF
    STA R0
    RTS
sf_rd:
sf_p:
    LDA $FFFF,Y
    RTS
sf_x:
    .byte 0

sym_add:
    LDA SYMCOUNT
    CMP #MAXSYMS
    BCC sa_room
    LDA #$FF
    STA R0
    RTS
sa_room:
    JSR sym_ptr
    LDA SYMPTR
    STA sa_st+1
    LDA SYMPTR+1
    STA sa_st+2
    LDA IDLEN
    LDY #0
    JSR sa_st
    LDX #0
sa_name:
    CPX IDLEN
    BEQ sa_rest
    INY
    LDA IDBUF,X
    JSR sa_st
    INX
    BNE sa_name
sa_rest:
    LDY #12
    LDA P0
    JSR sa_st
    INY
    LDA P1
    JSR sa_st
    INY
    LDA P4
    JSR sa_st
    INY
    LDA P5
    JSR sa_st
    LDA SYMCOUNT
    STA R0
    INC SYMCOUNT
    RTS
sa_st:
    STA $FFFF,Y
    RTS

spaces:
    .fill 80, $20

    .include "tables.asm"
    .include "msgs.asm"
    .include "keywords.asm"
core_end:

* = $9A00
    .include "font.asm"

    .incbin "rt.bin", $A000
rt_img = $A000
stub_img = $8000
