; Ultimate Basic 64 (native) - IDE core: the 80-column half-character screen, source lines in the
; REU, the compiler's output buffer, keyword and symbol lookup. Called by ide.ub through the jump
; table; parameters and results are in the cell page at $A700 (see gen.ub for the names).
;
; Memory of the IDE:
;   $0801-$7FFF the editor (ide.ub) or the compiler (compiler.ub, swapped in from REU bank 5)
;   $8000 swapper image, $8260 tables and messages (IDE only)  $8800-$A0EF this code  $A0F0-$A6FF font
;   $A700 cells / LBUF         $A800-$AFFF line table $B000-$BBFF symbols          $BC00 tokens, operators
;   $BD00-$BEFF fix-ups        $BF00-$BFFF block stack (the compiler's; while the IDE runs: its code)
;   $C000-$C0FF spilled variables, $C100-$C3F7 IDE buffers   $C400-$CBCF shadow text (80 x 25)   $CC00-$CFFF swapper (image at $8000)
;   $D000 colours (RAM under the I/O, written with the I/O banked out)   $E000 bitmap (VIC bank 3)
; REU: banks 0-1 source lines (1024 slots of 128 bytes), 2 program, 3 IDE snapshot, 4 file buffer, 5 compiler,
; 7 recovery ($0000), UB64X ($1001), UB64RT ($2001).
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
GUTBASE = $A7D2          ; 2: line number of shadow row 0 (the first line on the screen, from 0)
THUMB_T = $A7D4          ; scroll bar thumb: first and last text row
THUMB_B = $A7D5
STATCOL = $A7D6          ; colour of the status line (fg << 4 | bg)
HSCROLL = $A7D7          ; first text column shown (even)

LTLO    = $A800
LTHI    = $AC00
SYMTAB  = $B000
SHADOW  = $C400
MATRIX  = $D000
BITMAP  = $E000
STUBADR = $CC00
MAXLINES = 1024
MAXSYMS = 192

; tables only the IDE uses (the compiler may overwrite them: the swapper restores them after it)
* = $8260
    .include "msgs.asm"
ide_tables_end:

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
    JMP out_rt          ; $8833  (unused; the slot keeps the entries after it in place)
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
    JMP mouse_poll      ; $885A  1351 mouse in port 1 -> ui_mx / ui_my / ui_mb (ui_mon = 1 once it moved)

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
    LDA #$FF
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
    JSR key_on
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
    LDA #$00             ; black on black until the rows are drawn (no garbage at start)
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
    LDA #0
    STA $D020
    LDA #$3B
    STA $D011
    RTS

vic_off:
    JSR key_off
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

; ---------------------------------------------------------------- key repeat
; In the IDE only the cursor keys repeat (none in a menu: ui_norpt = 1): the KERNAL's keyboard scan
; goes through key_log (KEYLOG $028F), which sets the repeat flag $028A for the key held (SFDX $CB,
; the keyboard matrix: 2 cursor right / left, 7 cursor down / up). vic_off (a program runs, the IDE
; ends) puts the KERNAL's back.
key_on:
    LDA #<key_log
    LDX #>key_log
    BNE ko_set
key_off:
    LDA #0
    STA $028A
    LDA #$48
    LDX #$EB
ko_set:
    PHP
    SEI
    STA $028F
    STX $0290
    PLP
    RTS
key_log:
    LDA ui_norpt
    BNE kl_none
    LDA $CB
    CMP #2
    BEQ kl_rep
    CMP #7
    BEQ kl_rep
kl_none:
    LDA #$40             ; no repeat
    .byte $2C
kl_rep:
    LDA #0               ; the KERNAL's: the cursor keys repeat
    STA $028A
    JMP $EB48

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

; ---------------------------------------------------------------- the screen (the LZ80N IDE's layout)
; screen row 0      menu bar             <- shadow row 23
; screen rows 1-23  text: line numbers in columns 0-4, text (from HSCROLL) in 6-77, scroll bar in 79
;                                        <- shadow rows 0-22
; screen row 24     status line          <- shadow row 24
; Colours are per 8x8 cell (two characters): set from the syntax class of the first non-space
; character of the cell.
C_TEXT   = $F0           ; light grey
C_KEY    = $30           ; cyan: keywords
C_TYPE   = $D0           ; light green: types
C_FUNC   = $A0           ; light red: built-in functions
C_NUM    = $70           ; yellow: numbers
C_STR    = $80           ; orange: strings
C_COM    = $E0           ; light blue: comments
C_GUT    = $C0           ; grey: line numbers
C_TRACK  = $00           ; the scroll bar track (not shown)
C_THUMB  = $C0           ; grey: the thumb
C_MENU   = $16           ; white on blue
C_MENUHI = $03           ; black on cyan: the open menu, the file's tab
BOXBUF   = $C240         ; menu box text: 20 characters per row
C_SEL    = $1C           ; white on grey: the selection
C_BOX    = $16           ; white on blue: an open menu
C_BOXHI  = $03           ; black on cyan: its chosen item

draw_row:
    STA dr_row
    TAX
    CPX #23
    BCC dr_text
    BEQ dr_menu
    LDA #24              ; status line
    STA dr_scr
    LDA sh_lo,X
    STA dr_src
    LDA sh_hi,X
    STA dr_src+1
    LDA STATCOL
    LDX #39
dr_stc:
    STA colbuf,X
    DEX
    BPL dr_stc
    LDA #$FF
    LDX CUR_ROW
    CPX #24
    BNE dr_st_nc
    LDA CUR_COL
dr_st_nc:
    STA dr_cc
    JMP dr_render
dr_menu:
    LDA #0
    STA dr_scr
    LDA sh_lo,X
    STA dr_src
    LDA sh_hi,X
    STA dr_src+1
    LDX #0
dm_cell:                 ; blue, the open menu's name and the file's tab in cyan
    LDA #C_MENU
    CPX ui_bar_x0
    BCC dm_t
    CPX ui_bar_x1
    BCS dm_t
    LDA #C_MENUHI
dm_t:
    CPX ui_tab_x0
    BCC dm_c
    CPX ui_tab_x1
    BCS dm_c
    LDA #C_MENUHI
dm_c:
    STA colbuf,X
dm_next:
    INX
    CPX #40
    BNE dm_cell
    LDA #$FF
    STA dr_cc
    JMP dr_render

dr_text:
    INX
    STX dr_scr
    DEX
    JSR classify         ; cls[0..79] for shadow row X
    ; the composed line: number, space, text from HSCROLL, space, scroll bar
    LDX dr_row
    LDA sh_lo,X
    CLC
    ADC HSCROLL
    STA dt_rd+1
    LDA sh_hi,X
    ADC #0
    STA dt_rd+2
    LDY #0
dt_copy:
dt_rd:
    LDA $FFFF,Y
    STA line80+6,Y
    INY
    CPY #72
    BNE dt_copy
    LDA #32
    STA line80+5
    STA line80+78
    ; line number = GUTBASE + row + 1, blank past the last line
    CLC
    LDA GUTBASE
    ADC dr_row
    STA dt_n
    LDA GUTBASE+1
    ADC #0
    STA dt_n+1
    STA dt_l+1
    LDA dt_n
    STA dt_l
    LDA ui_gutoff
    BNE dt_gblank
    LDA dt_n
    CMP LCOUNT
    LDA dt_n+1
    SBC LCOUNT+1
    BCC dt_num
dt_gblank:
    LDX #4
    LDA #32
dt_blank:
    STA line80,X
    DEX
    BPL dt_blank
    BMI dt_bar
dt_num:
    INC dt_n
    BNE dt_n1
    INC dt_n+1
dt_n1:
    JSR num5
dt_bar:
    LDA #32              ; track (blank, as in the LZ80N IDE)
    LDX dr_row
    CPX THUMB_T
    BCC dt_tr
    CPX THUMB_B
    BEQ dt_th
    BCS dt_tr
dt_th:
    LDA #127             ; thumb
dt_tr:
    STA line80+79
    ; colours: gutter, text cells by class, scroll bar
    LDA #C_GUT
    STA colbuf
    STA colbuf+1
    STA colbuf+2
    LDX #3
    LDY HSCROLL
dt_col:
    LDA cls,Y            ; left character of the cell (text column Y)
    STA colbuf,X
    INY
    INY
    INX
    CPX #39
    BNE dt_col
    ; a cell whose left character is a space takes the right character's class
    LDX #3
    LDY #6
dt_fix:
    LDA line80,Y
    CMP #32
    BNE dt_fix_n
    TYA
    SEC
    SBC #5               ; text column of the right character, minus HSCROLL
    CLC
    ADC HSCROLL
    STY dt_c
    TAY
    LDA cls,Y
    STA colbuf,X
    LDY dt_c
dt_fix_n:
    INY
    INY
    INX
    CPX #39
    BNE dt_fix
    JSR overlays
    LDA #C_TRACK
    LDX dr_row
    CPX THUMB_T
    BCC dt_tc
    CPX THUMB_B
    BEQ dt_thc
    BCS dt_tc
dt_thc:
    LDA #C_THUMB
dt_tc:
    STA colbuf+39
    ; the open box: ui_box_w characters per row from ui_box_txt, over the composed line (gutter included)
    LDA ui_box_x1
    BEQ dt_nobox
    LDA dr_row
    CMP ui_box_y0
    BCC dt_nobox
    CMP ui_box_y1
    BEQ dt_bx
    BCS dt_nobox
dt_bx:
    SEC
    SBC ui_box_y0
    TAX
    LDA ui_box_txt
    STA dt_bs+1
    LDA ui_box_txt+1
    STA dt_bs+2
dt_bxm:
    DEX
    BMI dt_bxc
    CLC
    LDA dt_bs+1
    ADC ui_box_w
    STA dt_bs+1
    BCC dt_bxm
    INC dt_bs+2
    BNE dt_bxm
dt_bxc:
    LDA ui_box_x0
    ASL
    TAX
    LDY #0
dt_bs:
    LDA $FFFF,Y
    STA line80,X
    INX
    INY
    CPY ui_box_w
    BNE dt_bs
dt_nobox:
    LDA #<line80
    STA dr_src
    LDA #>line80
    STA dr_src+1
    ; cursor: text column -> screen column
    LDA #$FF
    LDX CUR_ROW
    CPX dr_row
    BNE dt_nc
    LDA CUR_COL
    SEC
    SBC HSCROLL
    BCC dt_ncc
    CMP #72
    BCS dt_ncc
    ADC #6              ; (only inverted: its colour cell holds the character beside it too)
    BNE dt_nc
dt_ncc:
    LDA #$FF
dt_nc:
    STA dr_cc

; draw 80 characters from dr_src to screen row dr_scr, colours from colbuf
dr_render:
    LDA dr_src
    STA dr_c1+1
    STA dr_c2+1
    LDA dr_src+1
    STA dr_c1+2
    STA dr_c2+2
    LDX dr_scr
    LDA bm_lo,X
    STA dr_bm+1
    LDA bm_hi,X
    STA dr_bm+2
    LDA mx_lo,X
    STA dr_mx+1
    LDA mx_hi,X
    STA dr_mx+2
    LDA #0
    LDX dr_row
    CPX INVROW
    BNE dr_noinv
    LDA #$FF
dr_noinv:
    STA dr_inv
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
    ; the row's colours into the matrix (RAM under the I/O)
    PHP
    SEI
    LDA #$34
    STA $01
    LDX #39
dr_mxl:
    LDA colbuf,X
dr_mx:
    STA $FFFF,X
    DEX
    BPL dr_mxl
    LDA #$36
    STA $01
    PLP
    RTS

; selection (lines ui_sel_l0..l1, columns c0 / c1) and the open menu's box on a text row
overlays:
    LDA ui_sel_on
    BEQ ov_jbox
    LDA dt_l             ; line < l0: none
    CMP ui_sel_l0
    LDA dt_l+1
    SBC ui_sel_l0+1
    BCC ov_jbox
    LDA ui_sel_l1        ; l1 < line: none
    CMP dt_l
    LDA ui_sel_l1+1
    SBC dt_l+1
    BCS ov_go
ov_jbox:
    JMP ov_box
ov_go:
    LDA #0
    STA ov_a
    LDA #80
    STA ov_b
    LDA dt_l
    CMP ui_sel_l0
    BNE ov_1
    LDA dt_l+1
    CMP ui_sel_l0+1
    BNE ov_1
    LDA ui_sel_c0
    STA ov_a
ov_1:
    LDA dt_l
    CMP ui_sel_l1
    BNE ov_2
    LDA dt_l+1
    CMP ui_sel_l1+1
    BNE ov_2
    LDA ui_sel_c1
    STA ov_b
ov_2:
    LDX #3
    LDA HSCROLL
    STA ov_t
ov_cell:
    LDA ov_t             ; left character in [a, b)?
    CMP ov_a
    BCC ov_r
    CMP ov_b
    BCC ov_sel
ov_r:
    LDA ov_t             ; or the right one
    CLC
    ADC #1
    CMP ov_a
    BCC ov_no
    CMP ov_b
    BCS ov_no
ov_sel:
    LDA #C_SEL
    STA colbuf,X
ov_no:
    INC ov_t
    INC ov_t
    INX
    CPX #39
    BNE ov_cell
ov_box:
    LDA ui_box_x1
    BEQ ov_done
    LDA dr_row
    CMP ui_box_y0
    BCC ov_done
    CMP ui_box_y1
    BEQ ov_in
    BCS ov_done
ov_in:
    LDY #C_BOX
    CMP ui_box_sel
    BNE ov_c
    LDY #C_BOXHI
ov_c:
    TYA
    LDX ui_box_x0
ov_bl:
    STA colbuf,X
    CPX ui_box_x1
    BEQ ov_done
    INX
    BNE ov_bl
ov_done:
    RTS
ov_a:
    .byte 0
ov_b:
    .byte 0
ov_t:
    .byte 0
dt_l:
    .word 0
; cells set by ide.ub (exported to gen.ub as UI_*)
ui_sel_on:
    .byte 0
ui_sel_l0:
    .word 0
ui_sel_c0:
    .byte 0
ui_sel_l1:
    .word 0
ui_sel_c1:
    .byte 0
ui_box_x0:
    .byte 0
ui_box_x1:
    .byte 0              ; 0: no box
ui_box_y0:
    .byte 0
ui_box_y1:
    .byte 0
ui_box_sel:
    .byte $FF
ui_norpt:
    .byte 0              ; 1: no key repeats (a menu)
ui_gutoff:
    .byte 0
ui_box_w:                ; box text: characters per row, and where the rows are
    .byte 20
ui_box_txt:
    .word BOXBUF
ui_bar_x0:               ; menu bar cells in cyan: [x0, x1) and [tab_x0, tab_x1)
    .byte 0
ui_bar_x1:
    .byte 0
ui_tab_x0:
    .byte 0
ui_tab_x1:
    .byte 0

; ---------------------------------------------------------------- the mouse (1351, port 1)
; The pots of port 1 are read while the KERNAL leaves $DC00 = $7F. The mouse counts as present once
; a pot value changes (no mouse: $FF, steady). The pointer is sprite 0 (data at $D400, under the I/O).
mouse_poll:
    LDA $D419
    LDY mo_ox
    JSR mo_delta
    STY mo_ox
    STA mo_d
    STX mo_d+1
    CLC
    LDA mo_px
    ADC mo_d
    STA mo_px
    LDA mo_px+1
    ADC mo_d+1
    STA mo_px+1
    BPL mp_x1
    LDA #0
    STA mo_px
    STA mo_px+1
mp_x1:
    LDA mo_px+1          ; >= 320: 319
    BEQ mp_x2
    LDA mo_px
    CMP #64
    BCC mp_x2
    LDA #63
    STA mo_px
mp_x2:
    LDA $D41A
    LDY mo_oy
    JSR mo_delta
    STY mo_oy
    STA mo_d             ; y grows downwards: subtract
    SEC
    LDA mo_py
    SBC mo_d
    STA mo_py
    LDA mo_py+1
    STX mo_d+1
    SBC mo_d+1
    STA mo_py+1
    BPL mp_y1
    LDA #0
    STA mo_py
    STA mo_py+1
mp_y1:
    LDA mo_py+1
    BNE mp_y2
    LDA mo_py
    CMP #200
    BCC mp_y3
mp_y2:
    LDA #0
    STA mo_py+1
    LDA #199
    STA mo_py
mp_y3:
    ; buttons: port 1 with the keyboard columns off
    PHP
    SEI
    LDA #$FF
    STA $DC00
    LDA $DC01
    LDX #$7F
    STX $DC00
    PLP
    EOR #$FF
    TAX
    LDA #0
    STA ui_mb
    TXA
    AND #$10
    BEQ mp_b1
    LDA #1
    STA ui_mb
mp_b1:
    TXA
    AND #$01
    BEQ mp_b2
    LDA ui_mb
    ORA #2
    STA ui_mb
mp_b2:
    LDA ui_mon
    BNE mp_on
    LDA ui_mb
    STA ui_mb_raw
    LDA #0
    STA ui_mb            ; (no mouse: the joystick port's lines are not buttons)
    RTS
mp_on:
    ; column, row
    LDA mo_px+1
    LSR
    LDA mo_px
    ROR
    LSR
    STA ui_mx
    LDA mo_py
    LSR
    LSR
    LSR
    STA ui_my
    ; the pointer
    CLC
    LDA mo_px
    ADC #24
    STA $D000
    LDA mo_px+1
    ADC #0
    AND #1
    STA mo_d
    LDA $D010
    AND #$FE
    ORA mo_d
    STA $D010
    CLC
    LDA mo_py
    ADC #50
    STA $D001
    RTS

; A = new pot value, Y = old -> A/X = signed 16-bit delta, Y = new (the 1351 method); the first
; change of a value that is not $FF switches the mouse on
mo_delta:
    STA mo_new
    STY mo_old
    CMP #$FF             ; no mouse
    BEQ md_none
    CPY #$FF             ; the first reading: only remember it
    BEQ md_none
    SEC
    SBC mo_old
    AND #$7F
    CMP #$40
    BCS md_neg
    LSR
    BEQ md_none
    PHA
    JSR mo_enable
    PLA
    LDX #0
    LDY mo_new
    RTS
md_neg:
    ORA #$C0
    CMP #$FF
    BEQ md_none
    SEC
    ROR
    PHA
    JSR mo_enable
    PLA
    LDX #$FF
    LDY mo_new
    RTS
md_none:
    LDA #0
    TAX
    LDY mo_new
    RTS

; the first movement: the pointer sprite on
mo_enable:
    LDA ui_mon
    BNE me_done
    LDA #1
    STA ui_mon
    PHP
    SEI
    LDA #$34
    STA $01
    LDX #63
me_cp:
    LDA arrow,X
    STA $D400,X
    DEX
    BPL me_cp
    LDA #$50             ; $C000 + $50 * 64 = $D400
    STA $D3F8
    LDA #$36
    STA $01
    PLP
    LDA #1
    STA $D027
    LDA $D015
    ORA #1
    STA $D015
    LDA $D01B
    AND #$FE
    STA $D01B
    LDA $D01C
    AND #$FE
    STA $D01C
me_done:
    RTS

arrow:
    .byte $C0, $00, $00, $E0, $00, $00, $F0, $00, $00, $F8, $00, $00
    .byte $FC, $00, $00, $FE, $00, $00, $FF, $00, $00, $F8, $00, $00
    .byte $D8, $00, $00, $8C, $00, $00, $0C, $00, $00, $06, $00, $00
    .byte $06, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00
    .byte $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00
    .byte $00, $00, $00, $00
mo_ox:
    .byte $FF
mo_oy:
    .byte $FF
mo_new:
    .byte 0
mo_old:
    .byte 0
mo_d:
    .word 0
mo_px:
    .word 160
mo_py:
    .word 100
ui_mx:
    .byte 0
ui_my:
    .byte 0
ui_mb:
    .byte 0
ui_mb_raw:
    .byte 0
ui_mon:
    .byte 0

; dt_n (1..65535) -> line80[0..4], right-aligned
num5:
    LDX #0
    STX dt_c             ; 1 once a digit was written
n5_pow:
    LDY #48
n5_sub:
    LDA dt_n
    SEC
    SBC n5_lo,X
    PHA
    LDA dt_n+1
    SBC n5_hi,X
    BCC n5_out
    STA dt_n+1
    PLA
    STA dt_n
    INY
    BNE n5_sub
n5_out:
    PLA
    CPY #48
    BNE n5_dig
    LDA dt_c
    BNE n5_dig
    CPX #4
    BEQ n5_dig
    LDY #32
    BNE n5_put
n5_dig:
    LDA #1
    STA dt_c
n5_put:
    TYA
    STA line80,X
    INX
    CPX #5
    BNE n5_pow
    RTS

; classify: shadow row X -> cls[0..79] colours (comments, strings, numbers, names by keyword class)
classify:
    LDA sh_lo,X
    STA cl_rd+1
    STA cl_rd2+1
    LDA sh_hi,X
    STA cl_rd+2
    STA cl_rd2+2
    LDY #0
cl_loop:
    CPY #80
    BCC cl_go
    RTS
cl_go:
    JSR cl_ch
    CMP #35
    BEQ cl_rest
    CMP #$27             ; '
    BEQ cl_rest
    CMP #34
    BEQ cl_str
    CMP #36
    BEQ cl_num
    CMP #37
    BEQ cl_num
    CMP #48
    BCC cl_other
    CMP #58
    BCC cl_num
    JSR cl_letter
    BCS cl_name
cl_other:
    LDA #C_TEXT
    STA cls,Y
    INY
    JMP cl_loop
cl_rest:
    LDA #C_COM
cl_fill:
    STA cls,Y
    INY
    CPY #80
    BNE cl_fill
    RTS
cl_str:
    LDA #C_STR
    STA cls,Y
    INY
    CPY #80
    BEQ cl_done
    JSR cl_ch
    CMP #34
    BNE cl_str
    LDA #C_STR
    STA cls,Y
    INY
    JMP cl_loop
cl_num:
    LDA #C_NUM
    STA cls,Y
    INY
    CPY #80
    BEQ cl_done
    JSR cl_ch
    CMP #48
    BCC cl_loop
    CMP #58
    BCC cl_num
    JSR cl_letter        ; hex digits (and the rest of a word such as 1a)
    BCS cl_num
    JMP cl_loop
cl_done:
    RTS
cl_name:                 ; a name: copy it (lower case) to IDBUF, look it up
    STY cl_start
    LDX #0
cl_nm:
    JSR cl_ch
    JSR cl_letter
    BCS cl_nm_ok
    CMP #48
    BCC cl_nm_end
    CMP #58
    BCS cl_nm_end
cl_nm_ok:
    CPX #15
    BCS cl_nm_skip
    ORA #$20             ; (digits keep their codes: bit 5 is set in them already)
    STA IDBUF,X
    INX
cl_nm_skip:
    INY
    CPY #80
    BNE cl_nm
cl_nm_end:
    CPY #80
    BEQ cl_nm_len
    JSR cl_ch
    CMP #36             ; chr$
    BNE cl_nm_len
    CPX #15
    BCS cl_nm_len
    STA IDBUF,X
    INX
    INY
cl_nm_len:
    STX IDLEN
    STY cl_end
    LDA R0
    PHA
    JSR kw_lookup
    TAX
    PLA
    STA R0
    LDA kw_class,X
    CPX #K_REM_ID
    BNE cl_nm_c
    LDY cl_start
    LDA #C_COM
    JMP cl_fill
cl_nm_c:
    CMP #C_TEXT
    BNE cl_nm_c2
    LDY cl_end           ; a plain name followed by ( : a call
cl_nm_sp:
    CPY #80
    BCS cl_nm_c1
    JSR cl_ch
    CMP #32
    BNE cl_nm_par
    INY
    BNE cl_nm_sp
cl_nm_par:
    CMP #40
    BNE cl_nm_c1
    LDA #C_FUNC
    BNE cl_nm_c2
cl_nm_c1:
    LDA #C_TEXT
cl_nm_c2:
    LDY cl_start
cl_nm_put:
    STA cls,Y
    INY
    CPY cl_end
    BNE cl_nm_put
    JMP cl_loop
; A = character at Y (shadow row)
cl_ch:
cl_rd:
    LDA $FFFF,Y
    RTS
; C = 1 if A is a letter or 95
cl_letter:
    CMP #95
    BEQ cl_yes
    CMP #65
    BCC cl_no
    CMP #91
    BCC cl_yes
    CMP #97
    BCC cl_no
    CMP #123
    BCC cl_yes
cl_no:
    CLC
    RTS
cl_yes:
    SEC
    RTS
cl_rd2:
    LDA $FFFF,Y
    RTS

n5_lo:
    .byte $10, $E8, $64, $0A, $01
n5_hi:
    .byte $27, $03, $00, $00, $00
dr_row:
    .byte 0
dr_scr:
    .byte 0
dr_src:
    .word 0
dr_col:
    .byte 0
dr_inv:
    .byte 0
dr_cc:
    .byte 0
dt_n:
    .word 0
dt_c:
    .byte 0
cl_start:
    .byte 0
cl_end:
    .byte 0
colbuf:
    .fill 40, 0
cls:
    .fill 80, 0
line80:
    .fill 80, 0

; A = character -> A = low, X = high byte of (glyph * 8); 128 is the scroll bar track
glyph:
    CMP #$20
    BCC gl_bad
    CMP #$81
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

out_rt:                 ; (unused: the compiler copies the run-time library from the REU itself)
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
    LDA #$C1             ; the IDE buffers at $C100 (free at the start)
    STA RC64+1
    LDA #7
    STA RBANK
    LDA #1
    STA RLEN+1
    LDA #$91
    JSR reu_go
    LDX #3
lm_sig:
    LDA $C100+SIG-$A700,X
    CMP sig_text,X
    BNE lm_none
    DEX
    BPL lm_sig
    LDA $C100+LCOUNT-$A700
    STA LCOUNT
    LDA $C100+LCOUNT-$A700+1
    STA LCOUNT+1
    LDX #18
lm_fn:
    LDA $C100+FNLEN-$A700,X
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
    .include "keywords.asm"
core_end:

* = $A0F0
    .include "font.asm"

stub_img = $8000
