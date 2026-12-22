; Ultimate Basic 64 (native) - run-time library.
; The compiler on the C64 copies the BASIC line and the jump table to $0801 at the start of every program;
; the generated code follows them and calls the routines through the table; at the end the compiler
; appends only the regions the program calls (rt_link in compiler.ub, rtlink.bin from build.py).
;
; Evaluation stack: ESP counts the entries, low bytes at $CB00+, high bytes at $CB80+, so the
; top of the stack is at $CAFF+ESP / $CB7F+ESP. Binary operators take the right operand in A/Y
; (low/high) and the left one on the stack top, and leave the result there.
; Variables live at $C000-$C1FF, arrays at $C200-$CAFF (zeroed by rt_init); $CC00-$CFFF holds the
; IDE's swapper while a program runs from the IDE.

ESP   = $02
ARGL  = $57             ; getargs: up to 8 arguments, low bytes ($57-$5E) and high bytes ($5F-$66)
ARGH  = $5F
GXL   = $67             ; graphics: the pixel gpix plots (x 16-bit, y 16-bit) and how
GXH   = $68
GY    = $69
GYH   = $6A
GMODE = $6B             ; 0 set, 1 erase, 2 xor
RX1L  = $6C             ; rect: its corners
RX1H  = $6D
RY1   = $6E
RX2L  = $6F
RX2H  = $70
RY2   = $71
RYT   = $72
DXL   = $07             ; line / circle work (BASIC's temporaries $07-$10; $73-$8A is BASIC's CHRGET)
DXH   = $08
DYL   = $09
DYH   = $0A
ERRL  = $0B
ERRH  = $0C
E2L   = $0D
E2H   = $0E
SX    = $0F
SY    = $10
T0    = $22
T1    = $23
T2    = $24
T3    = $25
T4    = $26
T5    = $27
SEED  = $28
SAVSP = $2A
PTR   = $FB
SACC  = $CA00           ; strings: the work string (256 bytes, see s_mark)
SL    = $FD             ; its length
SOUT  = $FE             ; bit 7: prnum appends to the work string instead of printing
STLO  = $CAFF
STHI  = $CB7F
CHROUT = $FFD2
GETIN  = $FFE4

* = $0801
    .byte $0B, $08, $0A, $00, $9E, $32, $30, $36, $31, $00, $00, $00
    JMP rt_init         ; $080D
    .word rt_init       ; $0810: where the generated code starts (the routines follow it)
    JMP push            ; $0812
    JMP pop             ; $0815
    JMP popz            ; $0818
    JMP op_add          ; $081B
    JMP op_sub          ; $081E
    JMP op_mul          ; $0821
    JMP op_div          ; $0824
    JMP op_mod          ; $0827
    JMP op_and          ; $082A
    JMP op_or           ; $082D
    JMP op_xor          ; $0830
    JMP op_shl          ; $0833
    JMP op_shr          ; $0836
    JMP op_eq           ; $0839
    JMP op_ne           ; $083C
    JMP op_lt           ; $083F
    JMP op_gt           ; $0842
    JMP op_le           ; $0845
    JMP op_ge           ; $0848
    JMP op_neg          ; $084B
    JMP op_not          ; $084E
    JMP f_peek          ; $0851
    JMP f_peek16        ; $0854
    JMP f_rnd           ; $0857
    JMP f_inkey         ; $085A
    JMP f_getch         ; $085D
    JMP f_joy           ; $0860
    JMP aget            ; $0863
    JMP agetw           ; $0866
    JMP aset            ; $0869
    JMP asetw           ; $086C
    JMP s_poke          ; $086F
    JMP s_poke16        ; $0872
    JMP prnum           ; $0875
    JMP prstr           ; $0878
    JMP s_cursor        ; $087B
    JMP s_delay         ; $087E
    JMP s_raster        ; $0881
    JMP s_sys           ; $0884
    JMP s_sysa          ; $0887
    JMP s_spc           ; $088A
    JMP rt_exit         ; $088D
    JMP f_abs           ; $0890
    JMP prsnum          ; $0893
    JMP op_sdiv         ; $0896  INTEGER (signed) versions
    JMP op_smod         ; $0899
    JMP op_sshr         ; $089C
    JMP op_slt          ; $089F
    JMP op_sgt          ; $08A2
    JMP op_sle          ; $08A5
    JMP op_sge          ; $08A8
    JMP s_sound         ; $08AB  sound, sprites, graphics (arguments on the stack, first one deepest)
    JMP s_sfx           ; $08AE
    JMP s_sidvol        ; $08B1
    JMP s_sidstop       ; $08B4
    JMP s_sprite        ; $08B7
    JMP s_spron         ; $08BA
    JMP s_sproff        ; $08BD
    JMP s_sprcol        ; $08C0
    JMP s_sprmc         ; $08C3
    JMP s_sprxx         ; $08C6
    JMP s_spryy         ; $08C9
    JMP s_sprpri        ; $08CC
    JMP s_sprframe      ; $08CF
    JMP f_sprhit        ; $08D2
    JMP f_sprbg         ; $08D5
    JMP f_boxhit        ; $08D8
    JMP s_gon           ; $08DB
    JMP s_goff          ; $08DE
    JMP s_gcls          ; $08E1
    JMP s_dispon        ; $08E4
    JMP s_dispoff       ; $08E7
    JMP s_plot          ; $08EA
    JMP s_plote         ; $08ED
    JMP s_plotx         ; $08F0
    JMP s_line          ; $08F3
    JMP s_linee         ; $08F6
    JMP s_linex         ; $08F9
    JMP s_rect          ; $08FC
    JMP s_recte         ; $08FF
    JMP s_rectx         ; $0902
    JMP s_circle        ; $0905
    JMP s_wait          ; $0908
    JMP s_mark          ; strings (see s_mark)
    JMP s_lit
    JMP s_var
    JMP s_num
    JMP s_snum
    JMP s_num3
    JMP s_chr
    JMP s_left
    JMP s_right
    JMP s_mid
    JMP s_print
    JMP s_store
    JMP s_len
    JMP s_val
    JMP s_asc
    JMP s_cmp
    JMP s_inline
    JMP s_read          ; data / read
    JMP s_ainit
    JMP s_load          ; disk: load / save / open / close / print#
    JMP s_save
    JMP s_open
    JMP s_close
    JMP s_chkout
    JMP s_clrch
    JMP s_mplay         ; music play / stop / pause / resume
    JMP s_mstop
    JMP s_mpause
    JMP s_mres
    JMP s_gonm          ; graphics on multicolor, mplot, paint
    JMP s_mplot
    JMP s_paint
    JMP f_sin           ; sin(a), cos(a)
    JMP f_cos
    JMP s_fill          ; fill addr, len, value / memcopy from, to, len
    JMP s_mcopy
    JMP s_cls           ; cls, cls fast, scroll x / y
    JMP s_clsf
    JMP s_scrx
    JMP s_scry
    JMP s_gond          ; graphics on double, flip
    JMP s_flip
    JMP f_abs8          ; abs of a byte
    JMP s_screen
    JMP f_min
    JMP f_max
    JMP f_mousex
    JMP f_mousey
    JMP f_mousebtn
    JMP f_mousexh
    JMP s_reust         ; reu stash / fetch / swap, reu_present()
    JMP s_reufe
    JMP s_reusw
    JMP f_reupres
    JMP s_mapld         ; map load (the VIC part), draw, set, color; map_tile(), map_color()
    JMP s_mapdraw
    JMP s_mapset
    JMP s_mapcol
    JMP f_maptile
    JMP f_mapcolor
    JMP s_vara          ; an element of a string array (A/Y the array, the index on the stack)
    JMP s_stoa
    JMP s_mapview       ; map view x, y
    JMP fl_load         ; floating point (float_lib.asm and the fr_* routines); the operators from fr_or and
    ; from fl_addp to fl_int in the order of their codes (compiler.ub f_apply)
    JMP fl_store
    JMP fl_push
    JMP fr_cmpx
    JMP fr_or
    JMP fr_xor
    JMP fr_and
    JMP fr_not
    JMP fl_addp
    JMP fr_sub
    JMP fl_mulp
    JMP fr_div
    JMP fr_mod
    JMP fl_neg
    JMP fr_pow
    JMP fl_sqr
    JMP fl_exp
    JMP fl_log
    JMP fl_atn
    JMP fl_tan
    JMP fl_fix
    JMP fl_sgn
    JMP fr_cint
    JMP fl_sin
    JMP fl_cos
    JMP fl_abs
    JMP fl_int
    JMP fl_fromu16
    JMP fl_froms16
    JMP fr_toint
    JMP fl_rnd
    JMP fr_lit
    JMP fr_print
    JMP fr_str
    JMP fr_aaddr
    JMP fr_astore
    JMP fr_val
    JMP fr_for
    JMP fr_pst
    JMP fr_using
    JMP s_inadr         ; irq, chain, charset
    JMP s_irq
    JMP s_ciat
    JMP s_irqx
    JMP s_chain
    JMP s_chrset
    JMP s_chrdef
    JMP s_stof          ; types: a string field, the start values
    JMP s_srep
    JMP s_gonb          ; block graphics
    JMP s_plot4
    JMP s_plot4e
    JMP s_circ4
    JMP s_colscr        ; color screen, scroll, hex, bin, dec
    JMP s_scrow
    JMP s_scrmd
    JMP s_hex
    JMP s_bin
    JMP s_dec
    JMP s_pen           ; color pen, fill color
    JMP s_fillcol
    JMP s_uci           ; palette
    JMP s_palc
rt_data:
    .word 0             ; the program's data bytes (the compiler writes their address here)
rt_dptr:
    .word 0             ; the next byte read reads
rt_sid:
    .word 0, 0          ; load sid: init and play (the compiler writes them here)
rt_map:                 ; map load: the characters, the colours (0: none), width, height, flags (1
    .word 0, 0          ; colours, 2 multicolor), 3 background colours (the compiler writes them)
    .byte 0, 0, 0, 0, 0, 0
rt_alow:
    .word $C000         ; the lowest array (the compiler writes it): rt_init zeroes from it to $CAFF
rt_rom:
    .byte 0             ; 1: the program reaches $A000 or has arrays below $C000: BASIC ROM off ($01 = $36)

rt_init:
    TSX
    STX SAVSP
    LDA rt_rom
    BEQ ri_rom
    LDA $01
    AND #$FE
    STA $01
ri_rom:
    LDA #0
    STA ESP
    STA PTR
    LDY rt_alow
    LDX rt_alow+1
ri_page:
    STX PTR+1
ri_byte:
    STA (PTR),Y
    INY
    BNE ri_byte
    INX
    CPX #$CB
    BNE ri_page
    STA SL
    STA SOUT
    LDA rt_data
    STA rt_dptr
    LDA rt_data+1
    STA rt_dptr+1
    LDA $D012
    ORA #1
    STA SEED
    LDA $DC04
    STA SEED+1
    JMP rt_end

rt_exit:
rt_xh:
    NOP                 ; (irq / cia_timer make this JSR irq_off)
    NOP
    NOP
    LDX SAVSP
    TXS
    LDA $01             ; (BASIC ROM back on)
    ORA #$01
    STA $01
    RTS

push:
    INC ESP
    LDX ESP
    STA STLO,X
    TYA
    STA STHI,X
    RTS

pop:
    LDX ESP
    DEC ESP
    LDA STLO,X
    LDY STHI,X
    RTS

popz:
    LDX ESP
    DEC ESP
    LDA STLO,X
    ORA STHI,X
    RTS

op_add:
    LDX ESP
    CLC
    ADC STLO,X
    STA STLO,X
    TYA
    ADC STHI,X
    STA STHI,X
    RTS

op_sub:
    STA T0
    STY T1
    LDX ESP
    SEC
    LDA STLO,X
    SBC T0
    STA STLO,X
    LDA STHI,X
    SBC T1
    STA STHI,X
    RTS

op_and:
    LDX ESP
    AND STLO,X
    STA STLO,X
    TYA
    AND STHI,X
    STA STHI,X
    RTS

op_or:
    LDX ESP
    ORA STLO,X
    STA STLO,X
    TYA
    ORA STHI,X
    STA STHI,X
    RTS

op_xor:
    LDX ESP
    EOR STLO,X
    STA STLO,X
    TYA
    EOR STHI,X
    STA STHI,X
    RTS

op_shl:
    LDX ESP
    TAY
    BEQ shl_done
shl_loop:
    ASL STLO,X
    ROL STHI,X
    DEY
    BNE shl_loop
shl_done:
    RTS

op_shr:
    LDX ESP
    TAY
    BEQ shr_done
shr_loop:
    LSR STHI,X
    ROR STLO,X
    DEY
    BNE shr_loop
shr_done:
    RTS

; 16 x 16 -> 16 bit product
op_mul:
    STA T0
    STY T1
    LDX ESP
    LDA STLO,X
    STA T2
    LDA STHI,X
    STA T3
    LDA #0
    STA T4
    STA T5
    LDY #16
mul_loop:
    LSR T1
    ROR T0
    BCC mul_skip
    CLC
    LDA T4
    ADC T2
    STA T4
    LDA T5
    ADC T3
    STA T5
mul_skip:
    ASL T2
    ROL T3
    DEY
    BNE mul_loop
    LDA T4
    STA STLO,X
    LDA T5
    STA STHI,X
    RTS

; T2/T3 / T0/T1 -> quotient T2/T3, remainder T4/T5 (x / 0 = $FFFF, x mod 0 = x)
divmod_tos:
    STA T0
    STY T1
    LDX ESP
    LDA STLO,X
    STA T2
    LDA STHI,X
    STA T3
divmod:
    LDA T0
    ORA T1
    BNE dm_go
    LDA T2
    STA T4
    LDA T3
    STA T5
    LDA #$FF
    STA T2
    STA T3
    RTS
dm_go:
    LDA #0
    STA T4
    STA T5
    LDY #16
dm_loop:
    ASL T2
    ROL T3
    ROL T4
    ROL T5
    LDA T4
    SEC
    SBC T0
    PHA
    LDA T5
    SBC T1
    BCC dm_no
    STA T5
    PLA
    STA T4
    INC T2
    BCS dm_next
dm_no:
    PLA
dm_next:
    DEY
    BNE dm_loop
    RTS

op_div:
    JSR divmod_tos
    LDX ESP
    LDA T2
    STA STLO,X
    LDA T3
    STA STHI,X
    RTS

op_mod:
    JSR divmod_tos
    LDX ESP
    LDA T4
    STA STLO,X
    LDA T5
    STA STHI,X
    RTS

; unsigned compare of the stack top (left) with A/Y (right): C = left >= right, Z = equal
cmp_tos:
    STA T0
    STY T1
    LDX ESP
    LDA STHI,X
    CMP T1
    BNE ct_done
    LDA STLO,X
    CMP T0
ct_done:
    RTS

op_eq:
    JSR cmp_tos
    BEQ set_true
    BNE set_false
op_ne:
    JSR cmp_tos
    BNE set_true
    BEQ set_false
op_lt:
    JSR cmp_tos
    BCC set_true
    BCS set_false
op_ge:
    JSR cmp_tos
    BCS set_true
    BCC set_false
op_gt:
    JSR cmp_tos
    BEQ set_false
    BCS set_true
    BCC set_false
op_le:
    JSR cmp_tos
    BEQ set_true
    BCC set_true
set_false:
    LDA #0
    BEQ set_bool
set_true:
    LDA #1
set_bool:
    LDX ESP
    STA STLO,X
    LDA #0
    STA STHI,X
    RTS

op_not:
    LDX ESP
    LDA STLO,X
    ORA STHI,X
    BEQ set_true
    BNE set_false

op_neg:
    LDX ESP
    SEC
    LDA #0
    SBC STLO,X
    STA STLO,X
    LDA #0
    SBC STHI,X
    STA STHI,X
    RTS

f_abs:
    LDX ESP
    LDA STHI,X
    BMI op_neg
    RTS

; abs of a byte: bit 7 is the sign (216 -> 40)
f_abs8:
    LDX ESP
    LDA STLO,X
    BPL ab8_ok
    EOR #$FF
    CLC
    ADC #1
    STA STLO,X
ab8_ok:
    LDA #0
    STA STHI,X
    RTS

f_peek:
    LDX ESP
    LDA STLO,X
    STA PTR
    LDA STHI,X
    STA PTR+1
    LDY #0
    LDA (PTR),Y
    STA STLO,X
    TYA
    STA STHI,X
    RTS

f_peek16:
    LDX ESP
    LDA STLO,X
    STA PTR
    LDA STHI,X
    STA PTR+1
    LDY #1
    LDA (PTR),Y
    STA STHI,X
    DEY
    LDA (PTR),Y
    STA STLO,X
    RTS

; rnd(n): 0 .. n-1 (n = 0: 0 .. 255); 16-bit xorshift
f_rnd:
    LDA SEED+1
    LSR
    LDA SEED
    ROR
    EOR SEED+1
    STA SEED+1
    ROR
    EOR SEED
    STA SEED
    EOR SEED+1
    STA SEED+1
    LDX ESP
    LDA STLO,X
    STA T0
    LDA STHI,X
    STA T1
    ORA T0
    BNE rnd_mod
    LDA SEED
    STA STLO,X
    RTS
rnd_mod:
    LDA SEED
    STA T2
    LDA SEED+1
    STA T3
    JSR divmod
    LDX ESP
    LDA T4
    STA STLO,X
    LDA T5
    STA STHI,X
    RTS

f_inkey:
    JSR GETIN
    LDY #0
    JMP push

f_getch:
    JSR GETIN
    BEQ f_getch
    LDY #0
    JMP push

; joy(n): bits 0-4 = up, down, left, right, fire (port 1 = $DC01, otherwise port 2 = $DC00)
f_joy:
    LDX ESP
    LDA STLO,X
    CMP #1
    BEQ joy1
    LDA $DC00
    JMP joy_set
joy1:
    LDA $DC01
joy_set:
    EOR #$FF
    AND #$1F
    STA STLO,X
    LDA #0
    STA STHI,X
    RTS

; array base in A/Y, index on the stack top -> element on the stack top
aget:
    STA PTR
    STY PTR+1
    LDX ESP
    CLC
    LDA PTR
    ADC STLO,X
    STA PTR
    LDA PTR+1
    ADC STHI,X
    STA PTR+1
    LDY #0
    LDA (PTR),Y
    STA STLO,X
    TYA
    STA STHI,X
    RTS

agetw:
    JSR word_elem
    LDY #1
    LDA (PTR),Y
    STA STHI,X
    DEY
    LDA (PTR),Y
    STA STLO,X
    RTS

; PTR = A/Y + 2 * stack top (X = ESP)
word_elem:
    STA PTR
    STY PTR+1
    LDX ESP
    LDA STLO,X
    STA T0
    LDA STHI,X
    ASL T0
    ROL
    STA T1
    CLC
    LDA PTR
    ADC T0
    STA PTR
    LDA PTR+1
    ADC T1
    STA PTR+1
    RTS

; array base in A/Y, stack: index, value (top) -> both popped
aset:
    STA PTR
    STY PTR+1
    LDX ESP
    LDA STLO,X
    STA T2
    DEX
    CLC
    LDA PTR
    ADC STLO,X
    STA PTR
    LDA PTR+1
    ADC STHI,X
    STA PTR+1
    DEX
    STX ESP
    LDY #0
    LDA T2
    STA (PTR),Y
    RTS

asetw:
    PHA
    LDX ESP
    LDA STLO,X
    STA T2
    LDA STHI,X
    STA T3
    DEC ESP
    PLA
    JSR word_elem
    DEC ESP
    LDY #0
    LDA T2
    STA (PTR),Y
    INY
    LDA T3
    STA (PTR),Y
    RTS

; poke: value in A, address popped
s_poke:
    STA T0
    JSR pop
    STA PTR
    STY PTR+1
    LDY #0
    LDA T0
    STA (PTR),Y
    RTS

s_poke16:
    STA T0
    STY T1
    JSR pop
    STA PTR
    STY PTR+1
    LDY #0
    LDA T0
    STA (PTR),Y
    INY
    LDA T1
    STA (PTR),Y
    RTS

; print A/Y as a signed number
prsnum:
    CPY #$80
    BCC prnum
    STA T0
    LDA #$2D
    JSR pnout
    SEC
    LDA #0
    SBC T0
    PHA
    LDA #0
    STY T1
    SBC T1
    TAY
    PLA
; print A/Y as an unsigned decimal number
prnum:
    STA T0
    STY T1
    LDA #0
    STA T4
    LDX #3
pn_digit:
    LDY #0
pn_sub:
    LDA T0
    SEC
    SBC pow_lo,X
    PHA
    LDA T1
    SBC pow_hi,X
    BCC pn_out
    STA T1
    PLA
    STA T0
    INY
    BNE pn_sub
pn_out:
    PLA
    TYA
    ORA T4
    BEQ pn_skip
    STA T4
    TYA
    ORA #$30
    JSR pnout
pn_skip:
    DEX
    BPL pn_digit
    LDA T0
    ORA #$30
pnout:
    BIT SOUT
    BMI sapp
    JMP CHROUT
; append A to the work string (cut at 255 characters); keeps X and Y
s_chr:
sapp:
    STX T5
    LDX SL
    CPX #$FF
    BEQ sa_full
    STA SACC,X
    INC SL
sa_full:
    LDX T5
    RTS
pow_lo:
    .byte $0A, $64, $E8, $10
pow_hi:
    .byte $00, $00, $03, $27

; print the zero-terminated text after the JSR
prstr:
    PLA
    STA PTR
    PLA
    STA PTR+1
ps_next:
    INC PTR
    BNE ps_get
    INC PTR+1
ps_get:
    LDY #0
    LDA (PTR),Y
    BEQ ps_end
    JSR CHROUT
    JMP ps_next
ps_end:
    LDA PTR+1
    PHA
    LDA PTR
    PHA
    RTS

; cursor: row in A, column popped
s_cursor:
    STA T0
    JSR pop
    TAY
    LDX T0
    CLC
    JMP $FFF0

; delay: A = PAL frames
s_delay:
    TAX
    BEQ dl_done
dl_frame:
    LDA $D012
    CMP #200
    BNE dl_frame
dl_wait:
    LDA $D012
    CMP #200
    BEQ dl_wait
    DEX
    BNE dl_frame
dl_done:
    RTS

s_raster:
    STA T0
rs_wait:
    LDA $D012
    CMP T0
    BNE rs_wait
    RTS

s_sys:
    STA PTR
    STY PTR+1
    JMP (PTR)

s_sysa:
    STA T0
    JSR pop
    STA PTR
    STY PTR+1
    LDA T0
    JMP (PTR)

s_spc:
    TAX
    BEQ sp_done
sp_loop:
    LDA #$20
    JSR CHROUT
    DEX
    BNE sp_loop
sp_done:
    RTS

; ---- INTEGER (signed 16-bit): division truncates toward zero, mod has the sign of the dividend,
; shr is arithmetic, comparisons see -32768..32767
sdiv_prep:
    STA T0
    STY T1
    LDX ESP
    LDA STLO,X
    STA T2
    LDA STHI,X
    STA T3
    STA sg_left
    EOR T1
    STA sg_res
    LDA T3
    BPL sp_left
    SEC
    LDA #0
    SBC T2
    STA T2
    LDA #0
    SBC T3
    STA T3
sp_left:
    LDA T1
    BPL sp_right
    SEC
    LDA #0
    SBC T0
    STA T0
    LDA #0
    SBC T1
    STA T1
sp_right:
    JMP divmod

op_sdiv:
    JSR sdiv_prep
    LDA sg_res
    BPL sd_store
    SEC
    LDA #0
    SBC T2
    STA T2
    LDA #0
    SBC T3
    STA T3
sd_store:
    LDX ESP
    LDA T2
    STA STLO,X
    LDA T3
    STA STHI,X
    RTS

op_smod:
    JSR sdiv_prep
    LDA sg_left
    BPL sm_store
    SEC
    LDA #0
    SBC T4
    STA T4
    LDA #0
    SBC T5
    STA T5
sm_store:
    LDX ESP
    LDA T4
    STA STLO,X
    LDA T5
    STA STHI,X
    RTS

op_sshr:
    LDX ESP
    TAY
    BEQ ss_done
ss_loop:
    LDA STHI,X
    CMP #$80
    ROR STHI,X
    ROR STLO,X
    DEY
    BNE ss_loop
ss_done:
    RTS

; signed compare of the stack top (left) with A/Y (right): C = left >= right, Z = equal
scmp_tos:
    STA T0
    TYA
    EOR #$80
    STA T1
    LDX ESP
    LDA STHI,X
    EOR #$80
    CMP T1
    BNE sc_done
    LDA STLO,X
    CMP T0
sc_done:
    RTS

op_slt:
    JSR scmp_tos
    BCS sl_false
    JMP set_true
sl_false:
    JMP set_false

op_sge:
    JSR scmp_tos
    BCC sg_false
    JMP set_true
sg_false:
    JMP set_false

op_sgt:
    JSR scmp_tos
    BEQ st_false
    BCC st_false
    JMP set_true
st_false:
    JMP set_false

op_sle:
    JSR scmp_tos
    BEQ sle_true
    BCC sle_true
    JMP set_false
sle_true:
    JMP set_true

sg_left:
    .byte 0
sg_res:
    .byte 0


; ---------------------------------------------------------------- arguments
; getargs: X = count; pops them into ARGL/ARGH (the first argument at index 0)
getargs:
    DEX
ga_loop:
    LDY ESP
    LDA STLO,Y
    STA ARGL,X
    LDA STHI,Y
    STA ARGH,X
    DEC ESP
    DEX
    BPL ga_loop
    RTS

; wait n: n changes of the raster line
s_wait:
    JSR pop
    TAX
    BEQ wt_done
wt_line:
    LDA $D012
wt_same:
    CMP $D012
    BEQ wt_same
    DEX
    BNE wt_line
wt_done:
    RTS

; ---------------------------------------------------------------- sound
; voice ARGL (0-2) -> Y = its register offset (0, 7, 14)
voice:
    LDA ARGL
    AND #3
    TAY
    LDA vofs,Y
    TAY
    LDA #$0F
    STA $D418
    RTS
vofs:
    .byte 0, 7, 14, 14

; sound ch, freq, frames: triangle with attack 0 / decay 9 / sustain 15, waits (blocking), gate off
s_sound:
    LDX #3
    JSR getargs
    JSR voice
    LDA #$09
    STA $D405,Y
    LDA #$F0
    STA $D406,Y
    LDA ARGL+1
    STA $D400,Y
    LDA ARGH+1
    STA $D401,Y
    LDA #$11
    STA $D404,Y
    LDX ARGL+2
    BEQ snd_off
snd_frame:
    LDA $D012
    CMP #200
    BNE snd_frame
snd_wait:
    LDA $D012
    CMP #200
    BEQ snd_wait
    DEX
    BNE snd_frame
snd_off:
    LDA #$10
    STA $D404,Y
    RTS

; sfx ch, freq, frames [, wave]: decay from the frames, sustain 0: returns at once
s_sfx:
    LDX #4
    JSR getargs
    JSR voice
    LDX #0
sfx_dec:
    LDA ARGL+2
    CMP sfx_tab,X
    BCC sfx_got
    INX
    CPX #11
    BNE sfx_dec
sfx_got:
    INX
    TXA
    STA $D405,Y
    LDA #0
    STA $D406,Y
    STA $D402,Y
    LDA #8
    STA $D403,Y
    LDA ARGL+1
    STA $D400,Y
    LDA ARGH+1
    STA $D401,Y
    LDA ARGL+3
    LDX ARGH+3
    BEQ sfx_w
    LDA #$20
sfx_w:
    STA $D404,Y
    ORA #1
    STA $D404,Y
    RTS
sfx_tab:
    .byte 2, 4, 5, 8, 10, 12, 14, 27, 57, 98, 136

s_sidvol:
    JSR pop
    STA $D418
    RTS

s_sidstop:
    LDX #24
    LDA #0
sst_loop:
    STA $D400,X
    DEX
    BPL sst_loop
    RTS

; ---------------------------------------------------------------- sprites
; sprite number (ARGL) -> X, and its bit in A
spr_n:
    LDA ARGL
    AND #7
    TAX
    LDA bits_lo,X
    RTS
bits_lo:
    .byte $01, $02, $04, $08, $10, $20, $40, $80

; sprite n, x, y [, address]
s_sprite:
    LDX #4
    JSR getargs
    JSR spr_n
    STA T0
    TXA
    ASL A
    TAX
    LDA ARGL+1
    STA $D000,X
    LDA ARGL+2
    STA $D001,X
    LDA ARGH+1
    LSR A
    LDA $D010
    ORA T0
    BCS spr_msb
    EOR T0
spr_msb:
    STA $D010
    LDA ARGH+3
    CMP #$FF
    BEQ spr_done
    LDA ARGL+3
    STA T0
    LDA ARGH+3
    ASL T0
    ROL A
    ASL T0
    ROL A
    PHA
    JSR spr_n
    PLA
    STA $07F8,X
spr_done:
    RTS

; sprite on n / sprite off n
s_spron:
    JSR pop
    STA ARGL
    JSR spr_n
    ORA $D015
    STA $D015
    RTS
s_sproff:
    JSR pop
    STA ARGL
    JSR spr_n
    EOR #$FF
    AND $D015
    STA $D015
    RTS

; sprite color n, c
s_sprcol:
    LDX #2
    JSR getargs
    JSR spr_n
    LDA ARGL+1
    STA $D027,X
    RTS

; sprite multicolor / expand x / expand y / priority n, on|off: one bit of a VIC register
s_sprmc:
    LDA #$1C
    JMP spr_bit
s_sprxx:
    LDA #$1D
    JMP spr_bit
s_spryy:
    LDA #$17
    JMP spr_bit
s_sprpri:
    LDA #$1B
spr_bit:
    STA T1
    LDX #2
    JSR getargs
    JSR spr_n
    STA T0
    LDX T1
    LDA $D000,X
    ORA T0
    LDY ARGL+1
    BNE spb_set
    EOR T0
spb_set:
    STA $D000,X
    RTS

; sprite_frame n, address  /  sprite_frame n, base, frame (base + frame * 64)
s_sprframe:
    LDX #3
    JSR getargs
    LDA ARGL+1
    STA T0
    LDA ARGH+1
    ASL T0
    ROL A
    ASL T0
    ROL A
    LDX ARGH+2
    CPX #$FF
    BEQ sfr_set
    CLC
    ADC ARGL+2
sfr_set:
    PHA
    JSR spr_n
    PLA
    STA $07F8,X
    RTS

f_sprhit:
    LDA $D01E
    JMP push0
f_sprbg:
    LDA $D01F
push0:
    LDY #0
    JMP push

; box_hit(l1, t1, r1, b1, l2, t2, r2, b2): 1 if the two boxes overlap
f_boxhit:
    LDX #8
    JSR getargs
    LDA ARGL+6
    CMP ARGL
    BCC box_no
    LDA ARGL+2
    CMP ARGL+4
    BCC box_no
    LDA ARGL+7
    CMP ARGL+1
    BCC box_no
    LDA ARGL+3
    CMP ARGL+5
    BCC box_no
    LDA #1
    JMP push0
box_no:
    LDA #0
    JMP push0

; ---------------------------------------------------------------- graphics
; 320 x 200 hires: the bitmap at $E000 (RAM under the KERNAL), its colours at $D000 (RAM under the
; I/O), VIC bank 3. The program's own memory ($0801-$CFFF) stays whole.
s_gon:
    LDA #$E0            ; drawing into the one bitmap (after graphics on double too)
    LDX #$D0
    JSR gd_set
    LDA $D011
    AND #$EF
    STA $D011
    LDA $DD00
    AND #$FC
    STA $DD00
    LDA #$48
    STA $D018
    LDA $D016
    AND #$EF
    STA $D016
    LDA $D011
    ORA #$20
    STA $D011
    RTS

s_goff:
    LDA $D011
    AND #$EF
    STA $D011
    LDA $D016
    AND #$EF
    ORA #$08
    STA $D016
    LDA #$14
    STA $D018
    LDA $DD00
    ORA #$03
    STA $DD00
    LDA #$1B
    STA $D011
    RTS

; ---------------------------------------------------------------- the Ultimate's palette
; A command to the Ultimate Command Interface ($DF1C control / status, $DF1D commands, $C9 there when it
; is on; without it nothing happens), as ub's u64pal.rs. s_uci: after the JSR its length and its bytes.
s_uci:
    PLA
    STA T0
    PLA
    STA T1
    LDY #1
    LDA (T0),Y
    STA T2
    CLC
    LDA T0
    ADC #2
    STA PTR
    LDA T1
    ADC #0
    STA PTR+1
    SEC                 ; back to the last byte
    LDA T0
    ADC T2
    TAX
    LDA T1
    ADC #0
    PHA
    TXA
    PHA
uc_send:
    LDA $DF1D
    CMP #$C9
    BNE uc_out
uc_idle:
    LDA $DF1C           ; idle? (an answer left there is accepted)
    AND #$30
    BEQ uc_go
    AND #$20
    BEQ uc_idle
    LDA #$02
    STA $DF1C
    BNE uc_idle
uc_go:
    LDY #0
uc_byte:
    LDA (PTR),Y
    STA $DF1D
    INY
    CPY T2
    BNE uc_byte
    LDA #$01
    STA $DF1C
uc_busy:
    LDA $DF1C
    AND #$30
    CMP #$10
    BEQ uc_busy
    LDA #$02
    STA $DF1C
uc_out:
    RTS

; palette i, r, g, b
s_palc:
    LDX #4
    JSR getargs
    LDA ARGL
    AND #$0F
    STA pc_cmd+2
    LDA ARGL+1
    STA pc_cmd+3
    LDA ARGL+2
    STA pc_cmd+4
    LDA ARGL+3
    STA pc_cmd+5
    LDA pc_adr          ; (the linker moves whole addresses only)
    STA PTR
    LDA pc_adr+1
    STA PTR+1
    LDA #6
    STA T2
    JMP uc_send
pc_adr:
    .word pc_cmd
pc_cmd:
    .byte $04, $53, 0, 0, 0, 0

; ---------------------------------------------------------------- block graphics: 80 x 50
; graphics on block: the text screen at $0400 with the ROM's characters; its 16 quarter-block characters are
; the 16 ways to set the 2 x 2 blocks of a cell (ub makes a character set at $2800 for them: here
; the program is there). The display stays off until display on, as with ub.
s_gonb:
    LDA #0
    LDX #$04
    JSR gd_set
    LDA #$0B
    STA $D011
    LDA #0
    STA $D015
    LDA $D016
    AND #$EF
    ORA #$08
    STA $D016
    LDA $DD00
    ORA #$03
    STA $DD00
    LDA #$14
    STA $D018
    RTS

s_plot4e:
    LDA #1
    BNE b4_plot
s_plot4:
    LDA #0
b4_plot:
    STA GMODE
    LDX #2
    JSR getargs
    LDA ARGH
    ORA ARGH+1
    BNE b4_out
    LDA ARGL
    STA GXL
    LDA ARGL+1
    STA GY
; the block at GXL, GY: set (GMODE 0) or erased (1); nothing outside 0-79 x 0-49
b4_pix:
    LDA GXL
    CMP #80
    BCS b4_out
    LDA GY
    CMP #50
    BCS b4_out
    LSR A
    ASL A
    ASL A
    ASL A               ; row * 8
    STA T0
    STA PTR
    LDA #0
    STA PTR+1
    ASL PTR
    ROL PTR+1
    ASL PTR
    ROL PTR+1
    CLC
    LDA PTR
    ADC T0
    STA PTR
    LDA PTR+1
    ADC #$04
    STA PTR+1
    LDA GY
    AND #1
    STA T1
    LDA GXL
    LSR A
    TAY
    ROL T1
    LDX T1
    LDA b4_mask,X
    STA T2
    LDA (PTR),Y
    LDX #15
b4_find:
    CMP b4_char,X
    BEQ b4_found
    DEX
    BNE b4_find         ; (another character: an empty cell)
b4_found:
    LDA GMODE
    BNE b4_erase
    TXA
    ORA T2
    BNE b4_set
b4_erase:
    TXA
    ORA T2
    EOR T2
b4_set:
    TAX
    LDA b4_char,X
    STA (PTR),Y
b4_out:
    RTS
b4_mask:
    .byte 8, 4, 2, 1
b4_char:                ; bit 3 top left, 2 top right, 1 bottom left, 0 bottom right
    .byte $20, $6C, $7B, $62, $7C, $E1, $FF, $FE, $7E, $7F, $61, $FC, $E2, $FB, $EC, $A0

; circle4 x, y, r: the same blocks as ub's
s_circ4:
    LDX #3
    JSR getargs
    LDA #0
    STA GMODE
    STA DYL
    LDA ARGL+2
    STA DXL
    SEC
    LDA #1
    SBC DXL
    STA ERRL
c4_loop:
    LDA DXL
    LDX DYL
    JSR c4_four
    LDA DYL
    LDX DXL
    JSR c4_four
    LDA DYL
    CMP DXL
    BCS b4_out2
    INC DYL
    LDA ERRL
    BMI c4_neg
    DEC DXL
    SEC
    LDA DYL
    SBC DXL
    JMP c4_add
c4_neg:
    LDA DYL
c4_add:
    ASL A
    CLC
    ADC #1
    CLC
    ADC ERRL
    STA ERRL
    JMP c4_loop
b4_out2:
    RTS
c4_four:
    STA E2L
    STX E2H
    CLC
    ADC ARGL
    STA GXL
    JSR c4_two
    SEC
    LDA ARGL
    SBC E2L
    STA GXL
c4_two:
    CLC
    LDA ARGL+1
    ADC E2H
    STA GY
    JSR b4_pix
    SEC
    LDA ARGL+1
    SBC E2H
    STA GY
    JMP b4_pix

; gcls: bitmap $E000-$FFFF to 0, colours $D000-$D3FF to $10 (white on black)
s_gcls:
    LDA gbase
    BNE gc_hires
    TAX                 ; graphics on block: the text screen, spaces, white
gc_blk:
    LDA #$20
    STA $0400,X
    STA $0500,X
    STA $0600,X
    STA $0700,X
    LDA #1
    STA $D800,X
    STA $D900,X
    STA $DA00,X
    STA $DB00,X
    INX
    BNE gc_blk
    RTS
gc_hires:
    PHP
    SEI
    LDA $01
    PHA
    LDA #$34
    STA $01
    LDA gbase           ; the bitmap being drawn: 31 pages and 64 bytes
    CLC
    ADC #$1F
    STA T0
    LDA #0
    STA PTR
    TAY
    LDX gbase
gc_bm:
    STX PTR+1
gc_bmb:
    STA (PTR),Y
    INY
    BNE gc_bmb
    INX
    CPX T0
    BNE gc_bm
    STX PTR+1
gc_last:
    STA (PTR),Y         ; (only to $xF3F: at $FF40 the CPU's vectors are above)
    INY
    CPY #$40
    BNE gc_last
    LDA gmtx            ; its colours: 4 pages
    CLC
    ADC #4
    STA T0
    LDY #0
    LDA #$10
    LDX gmtx
gc_mx:
    STX PTR+1
gc_mxb:
    STA (PTR),Y
    INY
    BNE gc_mxb
    INX
    CPX T0
    BNE gc_mx
    PLA
    STA $01
    PLP
    RTS

s_dispon:
    LDA $D011
    ORA #$10
    STA $D011
    RTS
s_dispoff:
    LDA $D011
    AND #$EF
    STA $D011
    RTS

; gaddr: the pixel at GXL/GXH, GY/GYH -> its byte at (PTR),Y and its bit (bits_hi,X); C set when
; it is outside 0-319 x 0-199
gaddr:
    LDA GYH
    BNE ga_out
    LDA GY
    CMP #200
    BCS ga_out
    LDA GXL
    CMP #$40
    LDA GXH
    SBC #$01
    BCS ga_out
    LDA GY
    LSR A
    LSR A
    LSR A
    TAX
    LDA #0
    STA T1
    TXA
    ASL A
    ASL A
    ASL A
    ASL A
    ROL T1
    ASL A
    ROL T1
    ASL A
    ROL T1
    STA T0
    LDA GXL
    AND #$F8
    CLC
    ADC T0
    STA PTR
    TXA
    ADC T1
    ADC GXH
    ADC gbase
    STA PTR+1
    LDA GY
    AND #7
    TAY
    LDA GXL
    AND #7
    TAX
    CLC
    RTS
ga_out:
    SEC
    RTS

; the bitmap the program draws into (hi byte) and its colours: graphics on double changes them
gbase:
    .byte $E0
gmtx:
    .byte $D0
gd_set:
    STA gbase
    STX gmtx
    RTS

; gpix: the pixel at GXL/GXH, GY/GYH by GMODE; nothing outside 0-319 x 0-199
gpix:
    JSR gaddr
    BCS gp_out
    PHP
    SEI
    LDA $01
    PHA
    LDA #$35
    STA $01
    LDA GMODE
    BEQ gp_set
    LSR A
    BCC gp_xor
    LDA bits_hi,X
    EOR #$FF
    AND (PTR),Y
    JMP gp_st
gp_xor:
    LDA (PTR),Y
    EOR bits_hi,X
    JMP gp_st
gp_set:
    LDA (PTR),Y
    ORA bits_hi,X
    LDX penc
    BNE gp_pen
gp_st:
    STA (PTR),Y
    PLA
    STA $01
    PLP
gp_out:
    RTS
gp_pen:                 ; color pen: the cell's colour too (PTR - the bitmap) / 8 + the matrix
    STA (PTR),Y
    LDA #$34
    STA $01
    SEC
    LDA PTR+1
    SBC gbase
    LSR A
    ROR PTR
    LSR A
    ROR PTR
    LSR A
    ROR PTR
    CLC
    ADC gmtx
    STA PTR+1
    LDY #0
    LDA (PTR),Y
    EOR penc
    AND #$0F
    EOR penc
    JMP gp_st
penc:                   ; color pen n: n * 16 + 1 (0: no pen, the colours stay)
    .byte 0

s_pen:
    ASL A
    ASL A
    ASL A
    ASL A
    ORA #1
    STA penc
    RTS

; fill color c: the 1000 colours of the text screen
s_fillcol:
    JSR pop
    LDX #0
fc_loop:
    STA $D800,X
    STA $D900,X
    STA $DA00,X
    STA $DB00,X
    INX
    BNE fc_loop
    RTS
bits_hi:
    .byte $80, $40, $20, $10, $08, $04, $02, $01

; plot [erase | xor] x, y
s_plot:
    LDA #0
    JMP plot_c
s_plote:
    LDA #1
    JMP plot_c
s_plotx:
    LDA #2
plot_c:
    STA GMODE
    LDX #2
    JSR getargs
    LDA ARGL
    STA GXL
    LDA ARGH
    STA GXH
    LDA ARGL+1
    STA GY
    LDA ARGH+1
    STA GYH
    JMP gpix

; line [erase | xor] x1, y1, x2, y2
s_line:
    LDA #0
    JMP line_c
s_linee:
    LDA #1
    JMP line_c
s_linex:
    LDA #2
line_c:
    STA GMODE
    LDX #4
    JSR getargs
; gline: from ARG0, ARGL+1 to ARG2, ARGL+3 (y 0-255), Bresenham
gline:
    LDA #0
    STA GYH
    SEC
    LDA ARGL+2
    SBC ARGL
    STA DXL
    LDA ARGH+2
    SBC ARGH
    STA DXH
    LDX #1
    BCS gl_sxp
    LDA #0
    SEC
    SBC DXL
    STA DXL
    LDA #0
    SBC DXH
    STA DXH
    LDX #$FF
gl_sxp:
    STX SX
    SEC
    LDA ARGL+3
    SBC ARGL+1
    LDX #1
    BCS gl_syp
    EOR #$FF
    ADC #1
    LDX #$FF
gl_syp:
    STX SY
    EOR #$FF
    CLC
    ADC #1
    STA DYL
    LDA #$FF
    ADC #0
    STA DYH
    CLC
    LDA DXL
    ADC DYL
    STA ERRL
    LDA DXH
    ADC DYH
    STA ERRH
    LDA ARGL
    STA GXL
    LDA ARGH
    STA GXH
    LDA ARGL+1
    STA GY
gl_loop:
    JSR gpix
    LDA GXL
    CMP ARGL+2
    BNE gl_go
    LDA GXH
    CMP ARGH+2
    BNE gl_go
    LDA GY
    CMP ARGL+3
    BNE gl_go
    RTS
gl_go:
    LDA ERRL
    ASL A
    STA E2L
    LDA ERRH
    ROL A
    STA E2H
    SEC                 ; x steps when e2 + |dy| > 0 (like ub's line)
    LDA E2L
    SBC DYL
    STA T0
    LDA E2H
    SBC DYH
    BMI gl_nox
    ORA T0
    BEQ gl_nox
    CLC
    LDA ERRL
    ADC DYL
    STA ERRL
    LDA ERRH
    ADC DYH
    STA ERRH
    LDA SX
    BMI gl_xdec
    INC GXL
    BNE gl_nox
    INC GXH
    JMP gl_nox
gl_xdec:
    LDA GXL
    BNE gl_xd
    DEC GXH
gl_xd:
    DEC GXL
gl_nox:
    SEC                 ; y steps when e2 < dx
    LDA DXL
    SBC E2L
    STA T0
    LDA DXH
    SBC E2H
    BMI gl_back
    ORA T0
    BEQ gl_back
    CLC
    LDA ERRL
    ADC DXL
    STA ERRL
    LDA ERRH
    ADC DXH
    STA ERRH
    CLC
    LDA GY
    ADC SY
    STA GY
gl_back:
    JMP gl_loop

; rect [erase | xor] x1, y1, x2, y2: the four edges, every pixel once
s_rect:
    LDA #0
    JMP rect_c
s_recte:
    LDA #1
    JMP rect_c
s_rectx:
    LDA #2
rect_c:
    STA GMODE
    LDX #4
    JSR getargs
    LDA ARGL
    STA RX1L
    LDA ARGH
    STA RX1H
    LDA ARGL+1
    STA RY1
    LDA ARGL+2
    STA RX2L
    LDA ARGH+2
    STA RX2H
    LDA ARGL+3
    STA RY2
    LDA RY1
    JSR rc_hline
    LDA RY2
    CMP RY1
    BEQ rc_sides
    JSR rc_hline
rc_sides:
    LDA RY1
    CLC
    ADC #1
    CMP RY2
    BCS rc_done
    STA RYT
    LDA RX1L
    LDX RX1H
    JSR rc_vline
    LDA RX2L
    CMP RX1L
    BNE rc_right
    LDA RX2H
    CMP RX1H
    BEQ rc_done
rc_right:
    LDA RX2L
    LDX RX2H
; x = A/X, y = RYT .. RY2 - 1
rc_vline:
    STA ARGL
    STA ARGL+2
    STX ARGH
    STX ARGH+2
    LDA RYT
    STA ARGL+1
    LDX RY2
    DEX
    STX ARGL+3
    JMP gline
; y = A, x = x1 .. x2
rc_hline:
    STA ARGL+1
    STA ARGL+3
    LDA RX1L
    STA ARGL
    LDA RX1H
    STA ARGH
    LDA RX2L
    STA ARGL+2
    LDA RX2H
    STA ARGH+2
    JMP gline
rc_done:
    RTS

; circle x, y, r: x = r, y = 0, a = r; plot the 8 points; until y >= x: y + 1, a - y, if a < 0: x - 1, a + x
s_circle:
    LDA #0
    STA GMODE
    LDX #3
    JSR getargs
    LDA ARGL+2
    STA DXL             ; DXL/DXH: x
    STA ERRL            ; ERRL/ERRH: a
    LDA ARGH+2
    STA DXH
    STA ERRH
    LDA #0
    STA DYL             ; DYL/DYH: y
    STA DYH
ci_loop:
    LDA DXL
    LDX DXH
    LDY DYL
    JSR ci_four
    LDA DYL
    LDX DYH
    LDY DXL
    JSR ci_four
    LDA DYL
    CMP DXL
    LDA DYH
    SBC DXH
    BCS ci_done
    INC DYL
    BNE ci_y
    INC DYH
ci_y:
    SEC
    LDA ERRL
    SBC DYL
    STA ERRL
    LDA ERRH
    SBC DYH
    STA ERRH
    BPL ci_loop
    LDA DXL
    BNE ci_xd
    DEC DXH
ci_xd:
    DEC DXL
    CLC
    LDA ERRL
    ADC DXL
    STA ERRL
    LDA ERRH
    ADC DXH
    STA ERRH
    JMP ci_loop
ci_done:
    RTS
; the four points cx +- (A/X), cy +- Y
ci_four:
    STA E2L
    STX E2H
    STY SY
    CLC
    LDA ARGL
    ADC E2L
    STA GXL
    LDA ARGH
    ADC E2H
    STA GXH
    JSR ci_two
    SEC
    LDA ARGL
    SBC E2L
    STA GXL
    LDA ARGH
    SBC E2H
    STA GXH
ci_two:
    CLC
    LDA ARGL+1
    ADC SY
    STA GY
    LDA #0
    ADC #0
    STA GYH
    JSR gpix
    SEC
    LDA ARGL+1
    SBC SY
    STA GY
    LDA #0
    SBC #0
    STA GYH
    JMP gpix

; ---------------------------------------------------------------- strings
; A string expression is built in the work string SACC (SL characters). Its code starts with s_mark,
; which pushes SL; the pieces are appended after it; the routine that uses the value pops the mark,
; works on SACC[mark..SL) and sets SL back to the mark. left$ / right$ / mid$ mark again and cut
; their piece in place. A comparison marks before both strings.
s_mark:
    LDA SL
    LDY #0
    JMP push

; the 0-terminated text after the JSR
s_lit:
    PLA
    STA PTR
    PLA
    STA PTR+1
sl_next:
    INC PTR
    BNE sl_get
    INC PTR+1
sl_get:
    LDY #0
    LDA (PTR),Y
    BEQ sl_end
    JSR sapp
    JMP sl_next
sl_end:
    LDA PTR+1
    PHA
    LDA PTR
    PHA
    RTS

; the string variable at A/Y (0-terminated)
s_var:
    STA PTR
    STY PTR+1
    LDY #0
sv_loop:
    LDA (PTR),Y
    BEQ sv_end
    JSR sapp
    INY
    BNE sv_loop
sv_end:
    RTS

; a number as text: A/Y unsigned, signed, or a byte with 3 digits (str$ of a byte)
s_num:
    LDX #$80
    STX SOUT
    JSR prnum
    JMP sn_off
s_snum:
    LDX #$80
    STX SOUT
    JSR prsnum
    JMP sn_off
s_num3:
    LDX #$80
    STX SOUT
    STA T0
    STY T1
    LDA #$30
    STA T4
    LDX #1
    JSR pn_digit
sn_off:
    LDA #0
    STA SOUT
    RTS

; T2 bytes from SACC+X to SACC+Y, then SL = the end
smove:
    LDA T2
    BEQ sm_end
sm_loop:
    LDA SACC,X
    STA SACC,Y
    INX
    INY
    DEC T2
    BNE sm_loop
sm_end:
    STY SL
    RTS

; the length of the piece from the mark (popped) in A, the mark in T0
spiece:
    JSR pop
    STA T0
    LDA SL
    SEC
    SBC T0
    RTS

; left$: A/Y = n
s_left:
    STA T2
    STY T3
    JSR spiece
    LDX T3
    BNE lf_done
    CMP T2
    BCC lf_done
    LDA T0
    CLC
    ADC T2
    STA SL
lf_done:
    RTS

; right$: A/Y = n
s_right:
    STA T2
    STY T3
    JSR spiece
    LDX T3
    BNE lf_done
    CMP T2
    BCC lf_done
    LDA SL
    SEC
    SBC T2
    TAX
    LDY T0
    JMP smove

; mid$: A/Y = count ($FFFF: the rest), the start (from 1) popped, then the mark
s_mid:
    STA T2
    TYA
    BEQ md_m
    LDA #$FF
    STA T2
md_m:
    JSR pop
    STA T1
    TYA
    BEQ md_p
    LDA #$FF
    STA T1
md_p:
    LDA T1
    BEQ md_s0
    DEC T1
md_s0:
    JSR spiece
    SEC
    SBC T1
    BCC md_empty
    BEQ md_empty
    CMP T2
    BCS md_cnt
    STA T2
md_cnt:
    LDA T0
    CLC
    ADC T1
    TAX
    LDY T0
    JMP smove
md_empty:
    LDA T0
    STA SL
    RTS

; print the piece
s_print:
    JSR pop
    STA T0
    TAX
pr_l:
    CPX SL
    BEQ ps_back
    LDA SACC,X
    JSR CHROUT
    INX
    BNE pr_l
ps_back:
    LDA T0
    STA SL
    RTS

; string arrays: 32 bytes an element (31 characters). PTR += the index (popped) * 32
sa_ptr:
    JSR pop
    STY T1
    LDX #5
sa_sh:
    ASL A
    ROL T1
    DEX
    BNE sa_sh
    CLC
    ADC PTR
    STA PTR
    LDA T1
    ADC PTR+1
    STA PTR+1
    RTS

; the element of the string array at A/Y (the index on the stack) as a piece
s_vara:
    STA PTR
    STY PTR+1
    JSR sa_ptr
    LDY #0
    JMP sv_loop

; the piece (at most 31 characters) to the element of the string array at A/Y (the index under the mark)
s_stoa:
    STA PTR
    STY PTR+1
    JSR pop
    PHA
    JSR sa_ptr
    PLA
    STA T0
    TAX
    LDY #0
    LDA #31
    BNE st_go

; the piece (at most A characters) to the string field whose address is under the mark
s_stof:
    STA T2
    JSR pop
    STA T0
    JSR pop
    STA PTR
    STY PTR+1
    LDX T0
    LDY #0
    LDA T2
    BNE st_go

; var a: T = array(n), its first element filled (X bytes, its address on the stack): the others, A/Y bytes
s_srep:
    STA T0
    STY T1
    STX T2
    JSR pop
    STA PTR
    STY PTR+1
sr_loop:
    LDA T0
    ORA T1
    BEQ sr_end
    LDY #0
    LDA (PTR),Y
    LDY T2
    STA (PTR),Y
    INC PTR
    BNE sr_1
    INC PTR+1
sr_1:
    LDA T0
    BNE sr_2
    DEC T1
sr_2:
    DEC T0
    JMP sr_loop
sr_end:
    RTS

; the piece (at most 80 characters) to the string variable at A/Y
s_store:
    STA PTR
    STY PTR+1
    JSR pop
    STA T0
    TAX
    LDY #0
    LDA #80
st_go:
    STA T2
st_l:
    CPX SL
    BEQ st_e
    CPY T2
    BEQ st_e
    LDA SACC,X
    STA (PTR),Y
    INX
    INY
    BNE st_l
st_e:
    LDA #0
    STA (PTR),Y
    JMP ps_back

; len: the length of the piece (pushed)
s_len:
    JSR spiece
    LDX T0
    STX SL
    LDY #0
    JMP push

; asc: its first character, 0 when it is empty (pushed)
s_asc:
    JSR pop
    TAX
    LDA #0
    CPX SL
    BEQ as_e
    LDA SACC,X
as_e:
    STX SL
    LDY #0
    JMP push

; val: the number at its start: spaces, a sign, digits (pushed)
s_val:
    JSR pop
    STA T0
    TAX
    LDA #0
    STA T1
    STA T2
    STA T3
vl_sp:
    CPX SL
    BEQ vl_end
    LDA SACC,X
    CMP #$20
    BNE vl_sign
    INX
    BNE vl_sp
vl_sign:
    CMP #$2D
    BNE vl_dig
    STA T3
    INX
vl_dig:
    CPX SL
    BEQ vl_end
    LDA SACC,X
    SEC
    SBC #$30
    CMP #10
    BCS vl_end
    PHA
    ASL T1
    ROL T2
    LDA T1
    STA T4
    LDA T2
    STA T5
    ASL T1
    ROL T2
    ASL T1
    ROL T2
    LDA T1
    CLC
    ADC T4
    STA T1
    LDA T2
    ADC T5
    STA T2
    PLA
    CLC
    ADC T1
    STA T1
    BCC vl_nc
    INC T2
vl_nc:
    INX
    BNE vl_dig
vl_end:
    LDA T0
    STA SL
    LDA T3
    BEQ vl_pos
    SEC
    LDA #0
    SBC T1
    STA T1
    LDA #0
    SBC T2
    STA T2
vl_pos:
    LDA T1
    LDY T2
    JMP push

; compare two pieces (marks popped: the second, then the first); X = 1 = 2 <> 3 < 4 > 5 <= 6 >=;
; 1 or 0 pushed
s_cmp:
    STX T4
    JSR pop
    STA T1
    JSR pop
    STA T0
    TAX
    LDY T1
cm_l:
    CPX T1
    BEQ cm_aend
    CPY SL
    BEQ cm_gt
    LDA SACC,X
    CMP SACC,Y
    BCC cm_lt
    BNE cm_gt
    INX
    INY
    BNE cm_l
cm_aend:
    CPY SL
    BEQ cm_eq
cm_lt:
    LDA #1
    BNE cm_res
cm_gt:
    LDA #2
    BNE cm_res
cm_eq:
    LDA #4
cm_res:
    LDX T4
    AND cm_mask-1,X
    BEQ cm_f
    LDA #1
cm_f:
    LDX T0
    STX SL
    LDY #0
    JMP push
cm_mask:
    .byte 4, 3, 1, 2, 5, 6

; input: the characters of a line (BASIN) appended, without the RETURN (at most 80)
s_inline:
    LDX #80
il_loop:
    STX T3
    JSR $FFCF
    LDX T3
    CMP #13
    BEQ il_end
    CPX #0
    BEQ il_loop
    JSR sapp
    DEX
    JMP il_loop
il_end:
    RTS

; read: A = the next byte of the program's data, Y = 0
s_read:
    LDA rt_dptr
    STA PTR
    LDA rt_dptr+1
    STA PTR+1
    LDY #0
    LDA (PTR),Y
    INC rt_dptr
    BNE sd_done
    INC rt_dptr+1
sd_done:
    RTS

; data name: JSR s_ainit, .word the array, .word the number of bytes, the bytes: copies them into the
; array and returns after them
s_ainit:
    PLA
    STA PTR
    PLA
    STA PTR+1
    LDY #1
    LDA (PTR),Y
    STA ai_st+1
    INY
    LDA (PTR),Y
    STA ai_st+2
    INY
    LDA (PTR),Y
    STA T0
    INY
    LDA (PTR),Y
    STA T1
    CLC
    LDA PTR
    ADC #4
    STA PTR
    BCC ai_loop
    INC PTR+1
ai_loop:
    LDA T0
    ORA T1
    BEQ ai_done
    LDY #1
    LDA (PTR),Y
ai_st:
    STA $FFFF
    INC ai_st+1
    BNE ai_1
    INC ai_st+2
ai_1:
    INC PTR
    BNE ai_2
    INC PTR+1
ai_2:
    LDA T0
    BNE ai_3
    DEC T1
ai_3:
    DEC T0
    JMP ai_loop
ai_done:
    LDA PTR+1
    PHA
    LDA PTR
    PHA
    RTS

; ---------------------------------------------------------------- disk (KERNAL, device 8)
; a file name is a string argument: its mark (the start in the work string) as the argument
; fname: SETNAM with the text of argument X; the work string ends at its mark again
fname:
    LDY ARGL,X          ; lower case letters -> upper case (the IDE writes names that way)
fn_up:
    CPY SL
    BEQ fn_set
    LDA SACC,Y
    CMP #$61
    BCC fn_next
    CMP #$7B
    BCS fn_next
    AND #$DF
    STA SACC,Y
fn_next:
    INY
    BNE fn_up
fn_set:
    LDA SL
    SEC
    SBC ARGL,X          ; the length
    PHA
    LDA ARGL,X
    STA SL
    TAX                 ; (SACC is at $CA00: the mark is the low byte of the name)
    LDY #>SACC
    PLA
    JMP $FFBD

; load name [, address]: to the address (secondary 0), else to the file's own (secondary 1)
s_load:
    LDX #2
    JSR getargs
    LDX #0
    JSR fname
    LDY #1
    LDA ARGH+1
    CMP #$FF
    BEQ ld_own
    DEY
ld_own:
    LDA #1
    LDX #8
    JSR $FFBA
    LDA #0
    LDX ARGL+1
    LDY ARGH+1
    JMP $FFD5

; save name, address, length
s_save:
    LDX #3
    JSR getargs
    LDX #0
    JSR fname
    LDA #1
    LDX #8
    LDY #0
    JSR $FFBA
    LDA ARGL+1
    STA PTR
    LDA ARGH+1
    STA PTR+1
    CLC
    LDA ARGL+1
    ADC ARGL+2
    TAX
    LDA ARGH+1
    ADC ARGH+2
    TAY
    LDA #PTR
    JMP $FFD8

; open file, device, secondary [, name]
s_open:
    LDX #4
    JSR getargs
    LDX #3
    LDA ARGH+3
    CMP #$FF
    BEQ op_noname
    JSR fname
    JMP op_lfs
op_noname:
    LDA #0
    JSR $FFBD
op_lfs:
    LDA ARGL
    LDX ARGL+1
    LDY ARGL+2
    JSR $FFBA
    JMP $FFC0

; close file
s_close:
    JSR pop
    JMP $FFC3

; print# file: the output goes to the file until s_clrch
s_chkout:
    JSR pop
    TAX
    JMP $FFC9

s_clrch:
    JMP $FFCC

; ---------------------------------------------------------------- interrupts
; irq handler, line / cia_timer cycles, handler: a routine of the program as the handler runs through
; ri_irq, which keeps what the interrupted code has in zero page (the evaluation stack goes on above it),
; acknowledges the interrupt and leaves by $EA81; a plain address goes into $0314 as it is.

; the JMP after the JSR (to the routine): ri_irq's; the address of ri_irq on the stack
s_inadr:
    PLA
    STA T0
    PLA
    STA T1
    CLC
    LDA T0
    ADC #1
    STA ri_call+1
    LDA T1
    ADC #0
    STA ri_call+2
    CLC
    LDA T0
    ADC #3
    TAX
    LDA T1
    ADC #0
    PHA
    TXA
    PHA
    LDA ri_vec
    LDY ri_vec+1
    JMP push
ri_vec:
    .word ri_irq
ri_offv:
    .word irq_off
ri_sv:
    .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
ri_sp:
    .byte 0

ri_irq:
    LDA ESP
    STA ri_sv+0
    LDA T0
    STA ri_sv+1
    LDA T1
    STA ri_sv+2
    LDA T2
    STA ri_sv+3
    LDA T3
    STA ri_sv+4
    LDA T4
    STA ri_sv+5
    LDA T5
    STA ri_sv+6
    LDA PTR
    STA ri_sv+7
    LDA PTR+1
    STA ri_sv+8
    LDA SL
    STA ri_sv+9
    LDA SOUT
    STA ri_sv+10
    LDA ARGL+0
    STA ri_sv+11
    LDA ARGL+1
    STA ri_sv+12
    LDA ARGL+2
    STA ri_sv+13
    LDA ARGL+3
    STA ri_sv+14
    LDA ARGL+4
    STA ri_sv+15
    LDA ARGL+5
    STA ri_sv+16
    LDA ARGL+6
    STA ri_sv+17
    LDA ARGL+7
    STA ri_sv+18
    LDA ARGL+8
    STA ri_sv+19
    LDA ARGL+9
    STA ri_sv+20
    LDA ARGL+10
    STA ri_sv+21
    LDA ARGL+11
    STA ri_sv+22
    LDA ARGL+12
    STA ri_sv+23
    LDA ARGL+13
    STA ri_sv+24
    LDA ARGL+14
    STA ri_sv+25
    LDA ARGL+15
    STA ri_sv+26
    INC ESP             ; (the interrupted code may be in push or pop: its entry stays)
    INC SL
    LDA #0
    STA SOUT
    LDA $D019
    STA $D019
    LDA $DC0D
    TSX
    STX ri_sp
ri_call:
    JSR ri_end
    JMP ri_end
s_irqx:                 ; irq_exit: from anywhere in the handler
    LDX ri_sp
    TXS
ri_end:
    LDA ri_sv+0
    STA ESP
    LDA ri_sv+1
    STA T0
    LDA ri_sv+2
    STA T1
    LDA ri_sv+3
    STA T2
    LDA ri_sv+4
    STA T3
    LDA ri_sv+5
    STA T4
    LDA ri_sv+6
    STA T5
    LDA ri_sv+7
    STA PTR
    LDA ri_sv+8
    STA PTR+1
    LDA ri_sv+9
    STA SL
    LDA ri_sv+10
    STA SOUT
    LDA ri_sv+11
    STA ARGL+0
    LDA ri_sv+12
    STA ARGL+1
    LDA ri_sv+13
    STA ARGL+2
    LDA ri_sv+14
    STA ARGL+3
    LDA ri_sv+15
    STA ARGL+4
    LDA ri_sv+16
    STA ARGL+5
    LDA ri_sv+17
    STA ARGL+6
    LDA ri_sv+18
    STA ARGL+7
    LDA ri_sv+19
    STA ARGL+8
    LDA ri_sv+20
    STA ARGL+9
    LDA ri_sv+21
    STA ARGL+10
    LDA ri_sv+22
    STA ARGL+11
    LDA ri_sv+23
    STA ARGL+12
    LDA ri_sv+24
    STA ARGL+13
    LDA ri_sv+25
    STA ARGL+14
    LDA ri_sv+26
    STA ARGL+15
    JMP $EA81

s_irq:
    JSR pop             ; the line
    STA T2
    JSR pop
    SEI
    STA $0314
    STY $0315
    LDA #$7F
    STA $DC0D
    LDA $DC0D
    LDA #$FF
    STA $D019
    LDA $D011
    AND #$7F
    STA $D011
    LDA T2
    STA $D012
    LDA #1
    STA $D01A
irq_set:
    LDA #$20
    STA rt_xh
    LDA ri_offv
    STA rt_xh+1
    LDA ri_offv+1
    STA rt_xh+2
    CLI
    RTS

s_ciat:
    JSR pop
    STA T2
    STY T3
    JSR pop
    SEI
    STA $DC04
    STY $DC05
    LDA #$7F
    STA $DC0D
    LDA T2
    STA $0314
    LDA T3
    STA $0315
    LDA #$81
    STA $DC0D
    LDA #1
    STA $DC0E
    JMP irq_set

; the interrupts as BASIC has them (at the end of the program, before chain)
irq_off:
    SEI
    LDA #0
    STA $D01A
    LDA #$FF
    STA $D019
    LDA #$31
    STA $0314
    LDA #$EA
    STA $0315
    JSR $FDA3           ; IOINIT
    CLI
    RTS

; chain name [, drive]: another program over this one; one that UB made starts at $080D with this one's
; return address, another by RUN. Goes on after chain when the file cannot be loaded.
s_chain:
    LDX #2
    JSR getargs
    LDX #0
    JSR fname
    LDX ARGL+1
    LDA ARGH+1
    CMP #$FF
    BNE ch_dev
    LDX $BA
    CPX #8
    BCS ch_dev
    LDX #8
ch_dev:
    LDA #1
    LDY #1
    JSR $FFBA
    JSR irq_off
    LDA #0
    STA $D418
    LDA #$37
    STA $01
    LDX #0
ch_copy:
    LDA ch_code,X
    STA $033C,X
    INX
    CPX #65
    BNE ch_copy
    JSR $033C
    LDA rt_rom
    BEQ ch_back
    LDA $01
    AND #$FE
    STA $01
ch_back:
    RTS
ch_code:                ; (runs at $033C: no address of its own)
    LDA #0
    JSR $FFD5
    BCC ch_ok
    RTS
ch_ok:
    STX $2D
    STY $2E
    LDX SAVSP
    TXS
    LDA $0805
    CMP #$9E
    BNE ch_run
    LDA $0806
    CMP #$32
    BNE ch_run
    LDA $0807
    CMP #$30
    BNE ch_run
    LDA $0808
    CMP #$36
    BNE ch_run
    LDA $0809
    CMP #$31
    BNE ch_run
    JMP $080D
ch_run:
    JSR $E453
    JSR $E3BF
    JSR $A659
    JMP $A7AE

; ---------------------------------------------------------------- charset, chardef
s_chrset:               ; charset on / off: A = the bits of $D018
    STA T0
    LDA $D018
    AND #$F1
    ORA T0
    STA $D018
    RTS

; chardef: after the JSR the address and the 8 bytes for it
s_chrdef:
    PLA
    STA T0
    PLA
    STA T1
    LDY #1
    LDA (T0),Y
    STA PTR
    INY
    LDA (T0),Y
    STA PTR+1
    LDX #8
cd_loop:
    INY
    LDA (T0),Y
    STY T2
    LDY #0
    STA (PTR),Y
    INC PTR
    LDY T2
    DEX
    BNE cd_loop
    CLC
    LDA T0
    ADC #10
    TAX
    LDA T1
    ADC #0
    PHA
    TXA
    PHA
    RTS

; ---------------------------------------------------------------- music (load sid): like ub
; music play n: init(n), then play 50 times a second from CIA 1 timer A; the player goes on into the
; KERNAL's interrupt ($EA31: keyboard, clock); stop / pause give the interrupt back to the KERNAL
s_mplay:
    JSR pop
    JSR mp_init
    SEI
    LDA #$C8            ; 19656 cycles
    STA $DC04
    LDA #$4C
    STA $DC05
    LDA #$01
    STA $DC0E
    JMP s_mres
mp_init:
    JMP (rt_sid)
mp_vec:
    .word mp_irq
mp_irq:
    JSR mp_play
    JMP $EA31
mp_play:
    JMP (rt_sid+2)

s_mstop:
    JSR s_mpause
    LDX #$18
    LDA #0
ms_sid:
    STA $D400,X
    DEX
    BPL ms_sid
    RTS

s_mpause:
    SEI
    LDA #$31
    STA $0314
    LDA #$EA
    STA $0315
    CLI
    RTS

s_mres:
    SEI
    LDA mp_vec
    STA $0314
    LDA mp_vec+1
    STA $0315
    LDA #$81
    STA $DC0D
    CLI
    RTS

; ---------------------------------------------------------------- multicolour bitmap, paint
; graphics on multicolor: the bitmap of graphics on, 160 x 200 with 4 colours (2 bits a pixel)
s_gonm:
    JSR s_gon
    LDA $D016
    ORA #$10
    STA $D016
    RTS

; mplot x, y, c: x 0-159, y 0-199, colour 0-3 (0 background, 1 / 2 the matrix's high / low
; nybble, 3 the colour RAM)
s_mplot:
    LDX #3
    JSR getargs
    LDA ARGL
    ASL A
    STA GXL
    LDA ARGH
    ROL A
    STA GXH
    LDA ARGL+1
    STA GY
    LDA ARGH+1
    STA GYH
    JSR gaddr
    BCS mq_ret
    LDA ARGL+2
    AND #3
    STA T0              ; the colour, moved to its pair
    LDA #3
    STA T1              ; its mask
    LDA ARGL
    AND #3
    TAX
mq_sh:
    CPX #3
    BEQ mq_go
    ASL T0
    ASL T0
    ASL T1
    ASL T1
    INX
    BNE mq_sh
mq_go:
    PHP
    SEI
    LDA $01
    PHA
    LDA #$35
    STA $01
    LDA T1
    EOR #$FF
    AND (PTR),Y
    ORA T0
    STA (PTR),Y
    PLA
    STA $01
    PLP
mq_ret:
    RTS

; paint x, y: fills the clear pixels around x, y up to the set ones (4 directions), a run of a
; row at a time. The runs to do wait on the 6502 stack (x, y: 3 bytes); when it is nearly full
; one is left out (that part stays unfilled) rather than the stack overflowing.
PT_SP = $07             ; the stack at the start (DXL: line work, free here)
PT_RL = $08             ; ppush: its return address
PT_RH = $09
s_paint:
    LDX #2
    JSR getargs
    PHP
    SEI
    LDA $01
    PHA
    LDA #$35
    STA $01
    TSX
    STX PT_SP
    LDA ARGL
    PHA
    LDA ARGH
    PHA
    LDA ARGL+1
    PHA
    LDA ARGH+1          ; y over 255: nothing
    BNE pt_drop
pt_next:
    TSX
    CPX PT_SP
    BEQ pt_done
    PLA
    STA GY
    PLA
    STA GXH
    PLA
    STA GXL
    LDA #0
    STA GYH
    JSR ptest
    BNE pt_next
pt_left:
    LDA GXL
    ORA GXH
    BEQ pt_span
    JSR xdec
    JSR ptest
    BEQ pt_left
    JSR xinc
pt_span:
    LDA #0
    STA SX              ; 1: the row above / below has a clear run that is already waiting
    STA SY
pt_run:
    JSR ptest
    BNE pt_next
    LDA (PTR),Y
    ORA bits_hi,X
    STA (PTR),Y
    LDA GY
    BEQ pt_below
    DEC GY
    JSR ptest
    BNE pt_ab0
    LDA SX
    BNE pt_ab1
    JSR ppush
    LDA #1
    STA SX
    BNE pt_ab1
pt_ab0:
    LDA #0
    STA SX
pt_ab1:
    INC GY
pt_below:
    LDA GY
    CMP #199
    BCS pt_inc
    INC GY
    JSR ptest
    BNE pt_be0
    LDA SY
    BNE pt_be1
    JSR ppush
    LDA #1
    STA SY
    BNE pt_be1
pt_be0:
    LDA #0
    STA SY
pt_be1:
    DEC GY
pt_inc:
    JSR xinc
    JMP pt_run
pt_drop:
    PLA
    PLA
    PLA
pt_done:
    PLA
    STA $01
    PLP
    RTS

; Z set when the pixel GXL/GXH, GY is clear (outside: set); PTR / Y / X as gaddr
ptest:
    JSR gaddr
    BCS pe_out
    LDA (PTR),Y
    AND bits_hi,X
    RTS
pe_out:
    LDA #1
    RTS

; the pixel GXL/GXH, GY waits on the stack (under ppush's return address)
ppush:
    TSX
    CPX #$40
    BCC pp_full
    PLA
    STA PT_RL
    PLA
    STA PT_RH
    LDA GXL
    PHA
    LDA GXH
    PHA
    LDA GY
    PHA
    LDA PT_RH
    PHA
    LDA PT_RL
    PHA
pp_full:
    RTS

xdec:
    LDA GXL
    BNE xd_lo
    DEC GXH
xd_lo:
    DEC GXL
    RTS
xinc:
    INC GXL
    BNE xi_ret
    INC GXH
xi_ret:
    RTS

; ---------------------------------------------------------------- sin, cos
; a 0-255 is the whole circle; the value is 128 + 127 * sin (the table ub uses)
f_cos:
    JSR pop
    CLC
    ADC #64
    JMP sn_go
f_sin:
    JSR pop
sn_go:
    TAY                 ; the table holds a quarter: the rest mirrors it
    AND #63
    STA T0
    TYA
    AND #64
    BEQ sn_q
    LDA #64
    SEC
    SBC T0
    STA T0
sn_q:
    LDX T0
    LDA sintab,X
    CPY #128
    BCC sn_p
    EOR #$FF            ; the lower half: 256 - value
    CLC
    ADC #1
sn_p:
    JMP push0

; fill addr, len, value
s_fill:
    LDX #3
    JSR getargs
    LDA ARGL
    STA PTR
    LDA ARGH
    STA PTR+1
    LDA ARGL+2
    LDY #0
    LDX ARGH+1
    BEQ fl_part
fl_page:
    STA (PTR),Y
    INY
    BNE fl_page
    INC PTR+1
    DEX
    BNE fl_page
fl_part:
    LDX ARGL+1
    BEQ fl_ret
fl_b:
    STA (PTR),Y
    INY
    DEX
    BNE fl_b
fl_ret:
    RTS

; memcopy from, to, len (from the first byte up)
s_mcopy:
    LDX #3
    JSR getargs
    LDA ARGL
    STA PTR
    LDA ARGH
    STA PTR+1
    LDA ARGL+1
    STA T0
    LDA ARGH+1
    STA T1
    LDY #0
    LDX ARGH+2
    BEQ mc_part
mc_page:
    LDA (PTR),Y
    STA (T0),Y
    INY
    BNE mc_page
    INC PTR+1
    INC T1
    DEX
    BNE mc_page
mc_part:
    LDX ARGL+2
    BEQ mc_ret
mc_b:
    LDA (PTR),Y
    STA (T0),Y
    INY
    DEX
    BNE mc_b
mc_ret:
    RTS

s_cls:
    JMP $E544

; cls fast: spaces in $0400-$07FF, white in the colour RAM, the cursor home (as ub)
s_clsf:
    LDX #0
cf_loop:
    LDA #32
    STA $0400,X
    STA $0500,X
    STA $0600,X
    STA $0700,X
    LDA #1
    STA $D800,X
    STA $D900,X
    STA $DA00,X
    STA $DB00,X
    INX
    BNE cf_loop
    JMP $E566

; scroll x n / scroll y n: the fine scroll (n and 7) of $D016 / $D011
s_scrx:
    LDY #$16
    BNE sc_go
s_scry:
    LDY #$11
sc_go:
    STY T1
    JSR pop             ; (pop uses X)
    AND #7
    STA T0
    LDX T1
    LDA $D000,X
    AND #$F8
    ORA T0
    STA $D000,X
    RTS

; graphics on double: two bitmaps; the program draws into the hidden one and flip shows it.
; A: bitmap $E000, colours $D000 (VIC bank 3); B: bitmap $A000, colours $8C00 (bank 2), so the
; program must end below $8C00
s_gond:
    JSR s_gon
    LDA #$A0
    LDX #$8C
    JSR gd_set
    JSR s_gcls
    LDA #$E0
    LDX #$D0
    JSR gd_set
    JSR s_gcls
    LDA #$A0
    LDX #$8C
    JMP gd_set

; flip: in the lower border, show the bitmap just drawn and draw into the other one
s_flip:
    LDA $D012
    CMP #251
    BCC s_flip
    LDA gbase
    CMP #$A0
    BEQ fp_b
    LDA $DD00           ; drew A: show A, draw into B
    AND #$FC
    STA $DD00
    LDA #$48
    STA $D018
    LDA #$A0
    LDX #$8C
    JMP gd_set
fp_b:
    LDA $DD00           ; drew B: show B, draw into A
    AND #$FC
    ORA #$01
    STA $DD00
    LDA #$38
    STA $D018
    LDA #$E0
    LDX #$D0
    JMP gd_set

; screen col, row, ch [, color]: ch into the screen at $0400 + row * 40 + col (and color into $D800 + ...)
s_screen:
    LDX #4
    JSR getargs
    JSR scr_adr
    LDY #0
    LDA ARGL+2
    STA (PTR),Y
    LDA ARGH+3          ; no color: $FFFF
    CMP #$FF
    BEQ scr_done
    LDA ARGL+3
scr_col:
    PHA
    LDA PTR+1           ; $0400 -> $D800
    CLC
    ADC #$D4
    STA PTR+1
    PLA
    LDY #0
    STA (PTR),Y
scr_done:
    RTS

; color screen col, row, c
s_colscr:
    LDX #3
    JSR getargs
    JSR scr_adr
    LDA ARGL+2
    JMP scr_col

; scroll row A left: the 40 characters of the row
s_scrow:
    STA ARGL+1
    LDA #0
    STA ARGL
    JSR scr_adr
sw_loop:
    INY
    LDA (PTR),Y
    DEY
    STA (PTR),Y
    INY
    CPY #39
    BNE sw_loop
    RTS

; scroll x n narrow / wide: A = 0 / 8, the 38 / 40 columns
s_scrmd:
    STA T0
    LDA $D016
    AND #$F7
    ORA T0
    STA $D016
    RTS

; print hex(A), bin(A), dec(n, A)
s_hex:
    PHA
    LSR A
    LSR A
    LSR A
    LSR A
    JSR hx_digit
    PLA
    AND #$0F
hx_digit:
    CMP #10
    BCC hx_out
    ADC #6
hx_out:
    ADC #$30
    JMP CHROUT
s_bin:
    STA T0
    LDX #8
bn_loop:
    LDA #$18
    ASL T0
    ROL A
    JSR CHROUT
    DEX
    BNE bn_loop
    RTS
s_dec:
    STA T5
    JSR pop
    STA T2
    STY T3
    LDX #1              ; its digits
    LDY #0
dc_len:
    LDA T2
    CMP dc_lo,Y
    LDA T3
    SBC dc_hi,Y
    BCC dc_pad
    INX
    INY
    CPY #4
    BNE dc_len
dc_pad:
    CPX T5
    BCS dc_num
    LDA #$20
    JSR CHROUT
    INX
    BNE dc_pad
dc_num:
    LDA T2
    LDY T3
    JMP prnum
dc_lo:
    .byte 10, 100, $E8, $10
dc_hi:
    .byte 0, 0, 3, $27

; the screen address of ARGL (column), ARGL+1 (row) -> PTR; Y = 0
scr_adr:
    LDA ARGL+1          ; row * 8
    STA T0
    LDA #0
    STA T1
    ASL T0
    ROL T1
    ASL T0
    ROL T1
    ASL T0
    ROL T1
    LDA T0
    STA PTR
    LDA T1
    STA PTR+1
    ASL T0              ; row * 32
    ROL T1
    ASL T0
    ROL T1
    CLC
    LDA PTR
    ADC T0
    STA PTR
    LDA PTR+1
    ADC T1
    STA PTR+1
    CLC                 ; + col + $0400
    LDA PTR
    ADC ARGL
    STA PTR
    LDA PTR+1
    ADC #$04
    STA PTR+1
    LDY #0
    RTS

; min(a, b) / max(a, b): of the low bytes (like ub: 8-bit, unsigned)
f_min:
    LDX #2
    JSR getargs
    LDA ARGL
    CMP ARGL+1
    BCC mm_a
    LDA ARGL+1
mm_a:
    JMP push0
f_max:
    LDX #2
    JSR getargs
    LDA ARGL
    CMP ARGL+1
    BCS mm_a
    LDA ARGL+1
    JMP push0

; the 1351 mouse in port 1 (like ub's mouse helper): mouse_x() reads the POT lines twice and moves
; ms_x / ms_xh / ms_y by the change (the first call puts the pointer at 152, 100); mouse_y(),
; mouse_x_hi() give what the last mouse_x() found
f_mousex:
    LDA ms_init
    BNE mx_go
    JSR ms_charge
    LDA #152
    STA ms_x
    LDA #0
    STA ms_xh
    LDA #100
    STA ms_y
    LDA $D419
    STA ms_px
    LDA $D41A
    STA ms_py
    INC ms_init
    BNE mx_ret
mx_go:
    LDA #2
    STA ms_n
mx_pass:
    JSR ms_charge
    LDA $D419
    STA ms_t
    LDX $D41A
    SEC
    SBC ms_px
    AND #$7F
    CMP #$40
    BCS mx_neg
    LSR A
    BEQ mx_xd
    CLC
    ADC ms_x
    STA ms_x
    BCC mx_xs
    INC ms_xh
    BCS mx_xs
mx_neg:
    ORA #$C0
    CMP #$FF
    BEQ mx_xd
    SEC
    ROR A
    CLC
    ADC ms_x
    STA ms_x
    BCS mx_xs
    DEC ms_xh
mx_xs:
    LDA ms_t
    STA ms_px
mx_xd:
    TXA
    SEC
    SBC ms_py
    AND #$7F
    CMP #$40
    BCS my_neg
    LSR A
    BEQ my_d
    BNE my_add
my_neg:
    ORA #$C0
    CMP #$FF
    BEQ my_d
    SEC
    ROR A
my_add:
    EOR #$FF            ; the Y axis is the other way round
    SEC
    ADC ms_y
    STA ms_y
    STX ms_py
my_d:
    DEC ms_n
    BNE mx_pass
mx_ret:
    LDA ms_x
    JMP push0
f_mousey:
    LDA ms_y
    JMP push0
f_mousexh:
    LDA ms_xh
    JMP push0
; power the mouse (the POT line high) and wait for the SID to sample it
ms_charge:
    LDA $DC00
    AND #$3F
    ORA #$40
    STA $DC00
    LDX #$67
msc_wait:
    DEX
    BNE msc_wait
    RTS
ms_init:
    .byte 0
ms_x:
    .byte 0
ms_xh:
    .byte 0
ms_y:
    .byte 0
ms_px:
    .byte 0
ms_py:
    .byte 0
ms_t:
    .byte 0
ms_n:
    .byte 0

; mouse_btn(): bit 0 the left button (port 1 fire), bit 1 the right one (port 1 up)
f_mousebtn:
    LDA $DC01
    EOR #$FF
    AND #$10
    LSR A
    LSR A
    LSR A
    LSR A
    STA T0
    LDA $DC01
    EOR #$FF
    AND #$01
    ASL A
    ORA T0
    JMP push0

; ---------------------------------------------------------------- maps (rt_map)
; map load: multicolor on or off ($D016 bit 4) and the background colours $D021-$D023
s_mapld:
    LDA rt_map+6
    AND #2
    ASL A
    ASL A
    ASL A
    STA T0
    LDA $D016
    AND #$EF
    ORA T0
    STA $D016
    LDA rt_map+7
    STA $D021
    LDA rt_map+8
    STA $D022
    LDA rt_map+9
    STA $D023
    RTS

; PTR = the map's characters (X = 0) or colours (X = 2) + ARGL+1 * width + ARGL; Y = 0
mp_ptr:
    LDA rt_map,X
    STA PTR
    LDA rt_map+1,X
    STA PTR+1
    LDX ARGL+1
    BEQ mp_x
mp_row:
    CLC
    LDA PTR
    ADC rt_map+4
    STA PTR
    BCC mp_r
    INC PTR+1
mp_r:
    DEX
    BNE mp_row
mp_x:
    CLC
    LDA PTR
    ADC ARGL
    STA PTR
    BCC mp_y
    INC PTR+1
mp_y:
    LDY #0
    RTS

f_maptile:
    LDX #2
    JSR getargs
    LDX #0
    JSR mp_ptr
    LDA (PTR),Y
    JMP push0
f_mapcolor:
    LDX #2
    JSR getargs
    LDA rt_map+3
    BEQ mc_none
    LDX #2
    JSR mp_ptr
    LDA (PTR),Y
    AND #15
mc_none:
    JMP push0
s_mapset:
    LDX #3
    JSR getargs
    LDX #0
ms_put:
    JSR mp_ptr
    LDA ARGL+2
    STA (PTR),Y
    RTS
s_mapcol:
    LDX #3
    JSR getargs
    LDA ARGL+2
    AND #15
    STA ARGL+2
    LDX #2
    LDA rt_map+3
    BNE ms_put
    RTS

; map draw x, y: 40 x 25 of the map from x, y -> the screen ($0400) and the colour RAM
MD_S = $5F              ; (ARGH: the characters, the colours, the screen, the colour RAM)
MD_C = $61
MD_D = $63
MD_K = $65
s_mapdraw:
    LDX #2
    JSR getargs
    LDX #0
    JSR mp_ptr
    LDA PTR
    STA ARGH
    LDA PTR+1
    STA ARGH+1
    LDX #2
    JSR mp_ptr
    LDA PTR
    STA ARGH+2
    LDA PTR+1
    STA ARGH+3
    LDA #$00
    STA ARGH+4
    STA ARGH+6
    LDA #$04
    STA ARGH+5
    LDA #$D8
    STA ARGH+7
    LDA #25
    STA T0
md_row:
    LDY #0
md_col:
    LDA (MD_S),Y
    STA (MD_D),Y
    LDA rt_map+3
    BEQ md_nc
    LDA (MD_C),Y
    AND #15
    STA (MD_K),Y
md_nc:
    INY
    CPY #40
    BNE md_col
    LDX #0
md_add:
    LDA rt_map+4
    CPX #4
    BCC md_w
    LDA #40
md_w:
    CLC
    ADC ARGH,X
    STA ARGH,X
    BCC md_n
    INC ARGH+1,X
md_n:
    INX
    INX
    CPX #8
    BNE md_add
    DEC T0
    BNE md_row
    RTS

; ---------------------------------------------------------------- map view x, y
; Pixel-smooth, tear-free scrolling of the map (rt_map), as ub's helper (src/compiler/map_view.rs)
; but for any map: two screens in VIC bank 0, $0400 and $3C00, XSCROLL / YSCROLL with 38 columns /
; 24 rows. Each call waits for the frame boundary (raster line 250), applies what the last call
; decided (fine scroll or the swap of the screens), then takes the new position, two frames ahead:
; the hidden screen is built for the next character cell in two halves (13 + 12 rows, one a call).
; The colour RAM rows 0-12 are copied behind the beam (from line 70), rows 13-24 right after the
; swap. The sprite pointers $07F8-$07FF are copied to $3FF8-$3FFF every call.
; its variables at $02C9-$02F2 (unused by the KERNAL and BASIC, after the IDE swapper's $02A7-$02C8;
; not relocated)
mv_cam   = $02C9 ; the position shown (x, y)
mv_req   = $02CD ; asked for
mv_w     = $02D1 ; worked on
mv_max   = $02D5
mv_nc    = $02D9 ; its cells (x at +0, y at +2)
mv_vx    = $02DD
mv_vy    = $02DE
mv_shx   = $02DF ; the cell shown
mv_shy   = $02E0
mv_tx    = $02E1 ; the cell of the hidden screen
mv_ty    = $02E2
mv_bst   = $02E3 ; the hidden screen: 0 nothing, 1 its first half, 2 ready
mv_dosw  = $02E4
mv_swd   = $02E5
mv_tv    = $02E6
mv_nxy   = $02E7
mv_vwx   = $02E8
mv_brow  = $02E9
mv_bend  = $02EA
mv_bhi   = $02EB
mv_bd18  = $02EC
mv_ccr   = $02ED
mv_cce   = $02EE
mv_dl    = $02EF
mv_dh    = $02F0
mv_init  = $02F1
mv_cs    = $02F2
s_mapview:
    LDX #2
    JSR getargs
    SEC                 ; the largest positions: (width - 40) * 8, (height - 25) * 8
    LDA rt_map+4
    SBC #40
    LDX #0
    JSR mv_mset
    SEC
    LDA rt_map+5
    SBC #25
    LDX #2
    JSR mv_mset
    LDA ARGL            ; the position asked for, clamped
    STA mv_req
    LDA ARGH
    STA mv_req+1
    LDA ARGL+1
    STA mv_req+2
    LDA ARGH+1
    STA mv_req+3
    LDX #0
    JSR mv_clamp
    LDX #2
    JSR mv_clamp
    LDA mv_init
    BNE mv_run
    JMP mv_first
mv_run:
    LDA mv_dosw
    BEQ mv_wout
mv_w70:                 ; colour rows 0-12 behind the beam: start between lines 70 and 89
    LDA $D011
    BMI mv_w70
    LDA $D012
    CMP #70
    BCC mv_w70
    CMP #90
    BCS mv_w70
    PHP
    SEI
    LDA #0
    STA mv_ccr
    LDA #13
    STA mv_cce
    JSR mv_cols
    PLP
mv_wout:
    JSR mv_inwin
    BCS mv_wout
mv_win:
    JSR mv_inwin
    BCC mv_win
    LDA mv_dosw
    STA mv_swd
    LDA #0
    STA mv_dosw
    LDA mv_swd
    BEQ mv_fine
    PHP
    SEI
    LDA mv_bd18
    STA $D018
    JSR mv_setf
    LDA #13
    STA mv_ccr
    LDA #25
    STA mv_cce
    JSR mv_cols
    PLP
    LDA mv_bhi
    EOR #$38            ; $04 <-> $3C
    STA mv_bhi
    LDA mv_bd18
    EOR #$E0            ; $10 <-> $F0
    STA mv_bd18
    LDA mv_tx
    STA mv_shx
    LDA mv_ty
    STA mv_shy
    LDA #0
    STA mv_bst
    JMP mv_spr
mv_fine:
    JSR mv_setf
mv_spr:
    JSR mv_sprites
    SEC                 ; the speed: asked for - now (the low bytes)
    LDA mv_req
    SBC mv_cam
    STA mv_vx
    SEC
    LDA mv_req+2
    SBC mv_cam+2
    STA mv_vy
    JSR mv_rtow
    LDA mv_nc
    CMP mv_shx
    BNE mv_cross
    LDA mv_nc+2
    CMP mv_shy
    BNE mv_cross
    JSR mv_scam         ; the same cell: move, and get the next cell ready
    LDA mv_swd
    BNE mv_done
    JSR mv_step
    JSR mv_same
    BNE mv_prep
    JSR mv_step
    JSR mv_same
    BEQ mv_done
mv_prep:
    JMP mv_want
mv_cross:               ; a new cell: swap at the next boundary when it is ready, else build it
    LDA mv_bst
    CMP #2
    BNE mv_cb
    LDA mv_tx
    CMP mv_nc
    BNE mv_cb
    LDA mv_ty
    CMP mv_nc+2
    BNE mv_cb
    JSR mv_scam
    LDA #1
    STA mv_dosw
    RTS
mv_cb:
    LDA mv_swd
    BNE mv_done
    JMP mv_want
mv_done:
    RTS

; Z = 1 when the cell of w is the one shown
mv_same:
    LDA mv_nc
    CMP mv_shx
    BNE ms_r
    LDA mv_nc+2
    CMP mv_shy
ms_r:
    RTS

; the first call: the view into $0400
mv_first:
    LDA #1
    STA mv_init
    LDA $D018
    AND #$0F
    STA mv_cs
    ORA #$F0
    STA mv_bd18
    JSR mv_rtow
    JSR mv_scam
    LDA mv_nc
    STA mv_shx
    STA mv_tx
    STA mv_vwx
    LDA mv_nc+2
    STA mv_shy
    STA mv_ty
    STA mv_nxy
    LDA #$04
    STA mv_bhi
    LDA #0
    STA mv_brow
    STA mv_ccr
    STA mv_bst
    STA mv_dosw
    STA mv_swd
    LDA #25
    STA mv_bend
    STA mv_cce
    JSR mv_build
    JSR mv_cols
    LDA mv_cs
    ORA #$10
    STA $D018
    JSR mv_setf
    LDA #$3C
    STA mv_bhi
    JMP mv_sprites

; mv_max,X = A (borrow: 0) * 8
mv_mset:
    BCS mm_pos
    LDA #0
mm_pos:
    STA mv_max,X
    LDA #0
    STA mv_max+1,X
    ASL mv_max,X
    ROL mv_max+1,X
    ASL mv_max,X
    ROL mv_max+1,X
    ASL mv_max,X
    ROL mv_max+1,X
    RTS

; mv_req,X: below 0 -> 0, above mv_max,X -> it
mv_clamp:
    LDA mv_req+1,X
    BMI mc_zero
    CMP mv_max+1,X
    BCC mc_ok
    BNE mc_set
    LDA mv_req,X
    CMP mv_max,X
    BCC mc_ok
mc_set:
    LDA mv_max,X
    STA mv_req,X
    LDA mv_max+1,X
    STA mv_req+1,X
    RTS
mc_zero:
    LDA #0
    STA mv_req,X
    STA mv_req+1,X
mc_ok:
    RTS

; C = 1 while the raster is at line 250 or past 255
mv_inwin:
    LDA $D011
    BMI iw_y
    LDA $D012
    CMP #250
    RTS
iw_y:
    SEC
    RTS

mv_sprites:
    LDX #7
mp_s:
    LDA $07F8,X
    STA $3FF8,X
    DEX
    BPL mp_s
    RTS

mv_scam:
    LDX #3
sc_l:
    LDA mv_w,X
    STA mv_cam,X
    DEX
    BPL sc_l
    RTS

; w = the position asked for, then its cells
mv_rtow:
    LDX #3
rw_l:
    LDA mv_req,X
    STA mv_w,X
    DEX
    BPL rw_l
    BMI mv_cells

; w += the speed (signed), clamped; then its cells
mv_step:
    LDX #0
    LDA mv_vx
    JSR mv_addc
    LDX #2
    LDA mv_vy
    JSR mv_addc
mv_cells:
    LDX #2
ce_l:
    LDA mv_w+1,X
    STA mv_tv
    LDA mv_w,X
    LSR mv_tv
    ROR A
    LSR mv_tv
    ROR A
    LSR mv_tv
    ROR A
    STA mv_nc,X
    DEX
    DEX
    BPL ce_l
    RTS

; mv_w,X += A (signed), between 0 and mv_max,X
mv_addc:
    STA mv_tv
    TAY
    BEQ ad_r
    BPL ad_pos
    CLC
    LDA mv_w,X
    ADC mv_tv
    STA mv_w,X
    LDA mv_w+1,X
    ADC #$FF
    STA mv_w+1,X
    BPL ad_r
    LDA #0
    STA mv_w,X
    STA mv_w+1,X
    RTS
ad_pos:
    CLC
    LDA mv_w,X
    ADC mv_tv
    STA mv_w,X
    LDA mv_w+1,X
    ADC #0
    STA mv_w+1,X
    CMP mv_max+1,X
    BCC ad_r
    BNE ad_set
    LDA mv_w,X
    CMP mv_max,X
    BCC ad_r
ad_set:
    LDA mv_max,X
    STA mv_w,X
    LDA mv_max+1,X
    STA mv_w+1,X
ad_r:
    RTS

; XSCROLL / YSCROLL = 7 - (position and 7), 38 columns / 24 rows
mv_setf:
    LDA mv_cam
    AND #7
    EOR #7
    STA mv_tv
    LDA $D016
    AND #$F0
    ORA mv_tv
    STA $D016
    LDA mv_cam+2
    AND #7
    EOR #7
    STA mv_tv
    LDA $D011
    AND #$70
    ORA mv_tv
    STA $D011
    RTS

; the hidden screen for the cell of w, one half a call
mv_want:
    LDA mv_bst
    BEQ wc_new
    LDA mv_tx
    CMP mv_nc
    BNE wc_new
    LDA mv_ty
    CMP mv_nc+2
    BNE wc_new
    LDA mv_bst
    CMP #2
    BEQ wc_r
    LDA #13
    STA mv_brow
    LDA #25
    STA mv_bend
    JSR mv_build
    LDA #2
    STA mv_bst
    RTS
wc_new:
    LDA mv_nc
    STA mv_tx
    STA mv_vwx
    LDA mv_nc+2
    STA mv_ty
    STA mv_nxy
    LDA #0
    STA mv_brow
    LDA #13
    STA mv_bend
    JSR mv_build
    LDA #1
    STA mv_bst
wc_r:
    RTS

; rows mv_brow .. mv_bend - 1 of the hidden screen
mv_build:
    LDA mv_brow
    CMP mv_bend
    BEQ bd_r
    TAY
    LDA mv_m40l,Y
    STA mv_dl
    CLC
    LDA mv_m40h,Y
    ADC mv_bhi
    STA mv_dh
    TYA
    CLC
    ADC mv_nxy
    TAX
    LDY #0
    JSR mv_row
    INC mv_brow
    JMP mv_build
bd_r:
    RTS

; colour RAM rows mv_ccr .. mv_cce - 1 (none without colours)
mv_cols:
    LDA rt_map+3
    BEQ co_r
co_l:
    LDY mv_ccr
    LDA mv_m40l,Y
    STA mv_dl
    CLC
    LDA mv_m40h,Y
    ADC #$D8
    STA mv_dh
    TYA
    CLC
    ADC mv_nxy
    TAX
    LDY #2
    JSR mv_row
    INC mv_ccr
    LDA mv_ccr
    CMP mv_cce
    BNE co_l
co_r:
    RTS

; 40 bytes of map row X from column mv_vwx (Y = 0 the characters, 2 the colours) to mv_dl / mv_dh
mv_row:
    LDA rt_map,Y
    STA mr_src+1
    LDA rt_map+1,Y
    STA mr_src+2
    STX T0              ; + X * width
    LDA rt_map+4
    STA T1
    LDA #0
    LDX #8
    LSR T0
mr_m:
    BCC mr_n
    CLC
    ADC T1
mr_n:
    ROR A
    ROR T0
    DEX
    BNE mr_m
    TAX
    CLC
    LDA T0
    ADC mr_src+1
    STA mr_src+1
    TXA
    ADC mr_src+2
    STA mr_src+2
    CLC
    LDA mr_src+1
    ADC mv_vwx
    STA mr_src+1
    BCC mr_d
    INC mr_src+2
mr_d:
    LDA mv_dl
    STA mr_dst+1
    LDA mv_dh
    STA mr_dst+2
    LDY #39
mr_src:
    LDA $FFFF,Y
mr_dst:
    STA $FFFF,Y
    DEY
    BPL mr_src
    RTS

mv_m40l:
    .byte 0, 40, 80, 120, 160, 200, 240, 24, 64, 104, 144, 184, 224, 8, 48, 88, 128, 168, 208, 248
    .byte 32, 72, 112, 152, 192
mv_m40h:
    .byte 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3

; reu stash / fetch / swap c64, bank, offset, length. The IDE keeps its things in REU banks 0-5
; and 7, so the program's banks 0-7 are banks 8-15 on a REU of 1 MB or more, and bank 6 (the one
; the IDE leaves free; a transfer stops at its end) on a 512 KB REU
s_reust:
    LDA #$B0
    BNE ru_go
s_reufe:
    LDA #$B1
    BNE ru_go
s_reusw:
    LDA #$B2
ru_go:
    PHA
    LDX #4
    JSR getargs
    JSR ru_mode
    LDA ARGL
    STA $DF02
    LDA ARGH
    STA $DF03
    LDA ARGL+2
    STA $DF04
    LDA ARGH+2
    STA $DF05
    LDA ARGL+1
    AND #7
    LDX ru_m
    CPX #1
    BEQ ru_small
    ORA #8
    BNE ru_bank
ru_small:
    SEC                 ; room = $10000 - offset (0: the whole bank)
    LDA #0
    SBC ARGL+2
    STA ru_rl
    LDA #0
    SBC ARGH+2
    STA ru_rh
    ORA ru_rl
    BEQ ru_six
    LDA ARGL+3
    ORA ARGH+3
    BEQ ru_cut          ; a length of 0 is 65536: more than the room
    LDA ARGL+3
    CMP ru_rl
    LDA ARGH+3
    SBC ru_rh
    BCC ru_six
ru_cut:
    LDA ru_rl
    STA ARGL+3
    LDA ru_rh
    STA ARGH+3
ru_six:
    LDA #6
ru_bank:
    STA $DF06
    LDA ARGL+3
    STA $DF07
    LDA ARGH+3
    STA $DF08
    LDA #0
    STA $DF0A
    PLA
    STA $DF01
    RTS

; ru_m: 1 on a 512 KB REU (bank 14 is bank 6 there), 2 on a larger one; found at the first transfer
ru_mode:
    LDA ru_m
    BNE rm_done
    LDA #$55
    LDX #6
    JSR rm_one
    LDA #$AA
    LDX #14
    JSR rm_one
    LDA #$B1
    LDX #6
    JSR rm_xfer
    LDX #2
    LDA ARGL+7
    CMP #$AA
    BNE rm_set
    DEX
rm_set:
    STX ru_m
rm_done:
    RTS
rm_one:                 ; A to X:$0000
    STA ARGL+7
    LDA #$B0
rm_xfer:                ; command A, one byte between ARGL+7 and X:$0000
    STX $DF06
    LDX #ARGL+7
    STX $DF02
    LDX #0
    STX $DF03
    STX $DF04
    STX $DF05
    STX $DF08
    STX $DF0A
    INX
    STX $DF07
    STA $DF01
    RTS
ru_m:
    .byte 0
ru_rl:
    .byte 0
ru_rh:
    .byte 0

; reu_present(): 1 when the REU's registers keep what is written to them
f_reupres:
    LDX #0
    LDA #$55
    STA $DF04
    CMP $DF04
    BNE rp_no
    LDA #$AA
    STA $DF04
    CMP $DF04
    BNE rp_no
    INX
rp_no:
    TXA
    JMP push0

sintab:
    .byte $80, $83, $86, $89, $8C, $90, $93, $96, $99, $9C, $9F, $A2, $A5, $A8, $AB, $AE
    .byte $B1, $B3, $B6, $B9, $BC, $BF, $C1, $C4, $C7, $C9, $CC, $CE, $D1, $D3, $D5, $D8
    .byte $DA, $DC, $DE, $E0, $E2, $E4, $E6, $E8, $EA, $EB, $ED, $EF, $F0, $F1, $F3, $F4
    .byte $F5, $F6, $F8, $F9, $FA, $FA, $FB, $FC, $FD, $FD, $FE, $FE, $FE, $FF, $FF, $FF
    .byte $FF

; ---------------------------------------------------------------- floating point
; float_lib.asm is the PC compiler's runtime (src/compiler/codegen/float_lib.rs; its entries renamed
; fl_*, by build.py): 5-byte numbers, the accumulator FAC, memory operands at A/Y, its own stack of 16
; numbers, its RAM at $CE60-$CFD8 (after the IDE's swapper) and the pointer FPTR. The compiler goes from
; left to right, so a binary operator finds its left operand on the float stack and the right one in
; FAC: fr_sub, fr_div, fr_mod, fr_pow, fr_cmp (A = $FF / 0 / 1: left < = > right).
fr_sub:
    JSR fl_poparg
    JSR fl_swap
    JMP fl_subarg
fr_div:
    JSR fl_poparg
    JSR fl_swap
    JMP fl_divarg
fr_mod:
    JSR fl_poparg
    JSR fl_swap
    JMP fl_modarg
fr_cmp:
    JSR fl_poparg
    JSR fl_swap
    JMP fl_cmparg
fr_pow:
    JSR fl_poparg
    JSR fl_push
    JSR fl_argfac
    JMP fl_powp

; FAC = 1 when the comparison (left on the float stack, right in FAC) gives a bit of X (1 <, 2 =, 4 >),
; else 0
fr_cmpx:
    STX T5
    JSR fr_cmp
    TAX
    INX
    LDA fr_bits,X
    AND T5
fr_bool:
    BEQ fr_b0
    LDA #1
fr_b0:
    LDY #0
    JMP fl_fromu16
fr_bits:
    .byte 1, 2, 4

; logical and / or / not of FAC (and the float stack): 1 or 0
fr_and:
    JSR fr_nz
    STA T5
    JSR fl_poparg
    JSR fl_argfac
    JSR fr_nz
    AND T5
    JMP fr_bool
fr_or:
    JSR fr_nz
    STA T5
    JSR fl_poparg
    JSR fl_argfac
    JSR fr_nz
    ORA T5
    JMP fr_bool
fr_xor:
    JSR fr_nz
    STA T5
    JSR fl_poparg
    JSR fl_argfac
    JSR fr_nz
    EOR T5
    JMP fr_bool
fr_not:
    JSR fr_nz
    EOR #1
    JMP fr_bool
fr_nz:
    JSR fl_sgn
    JSR fl_tos16
    AND #1
    RTS

; FAC rounded to the evaluation stack: 0-65535, or signed when it is negative
fr_toint:
    JSR fl_push
    JSR fl_sgn
    JSR fl_tos16
    PHA
    JSR fl_poparg
    JSR fl_argfac
    PLA
    BMI ft_neg
    JSR fl_rndu16
    JMP push
ft_neg:
    JSR fl_rnds16
    JMP push

; FAC = the constant after the JSR: a flag (0: not read yet), its 5 bytes, its text and a 0. The
; first call reads the text (fl_in) into the 5 bytes; the return goes past the text
fr_lit:
    PLA
    STA T0
    PLA
    STA T1
    LDY #1
    LDA (T0),Y
    BNE fl_have
    TYA
    STA (T0),Y
    CLC
    LDA T0
    ADC #7
    PHA
    LDA T1
    ADC #0
    TAY
    PLA
    JSR fl_in
    JSR fl_litad
    JSR fl_store
    JMP fl_past
fl_have:
    JSR fl_litad
    JSR fl_load
fl_past:
    LDY #7
fl_skip:
    LDA (T0),Y
    BEQ fl_end
    INY
    BNE fl_skip
fl_end:
    TYA
    CLC
    ADC T0
    TAX
    LDA T1
    ADC #0
    PHA
    TXA
    PHA
    RTS
fl_litad:
    CLC
    LDA T0
    ADC #2
    PHA
    LDA T1
    ADC #0
    TAY
    PLA
    RTS

; print FAC (as ub does: the text of fl_out); fr_str appends it to the work string
fr_using:                ; print using: A positions, X decimals, Y flags
    JSR fl_using
    JMP fp_text
fr_print:
    JSR fl_out
fp_text:
    STA T0
    STY T1
    LDY #0
fp_loop:
    LDA (T0),Y
    BEQ fp_end
    JSR pnout
    INY
    BNE fp_loop
fp_end:
    RTS
fr_str:
    LDX #$80
    STX SOUT
    JSR fr_print
    JMP sn_off

; A/Y = the element of a SINGLE / DOUBLE array (A/Y its address, the index on the stack): base + 5 * i;
; fr_astore: FAC to the address on the stack
fr_aaddr:
    STA T2
    STY T3
    JSR pop
    STA T0
    STY T1
    ASL
    STA T4
    TYA
    ROL
    STA T5
    ASL T4
    ROL T5
    CLC
    LDA T4
    ADC T0
    STA T4
    LDA T5
    ADC T1
    STA T5
    CLC
    LDA T4
    ADC T2
    PHA
    LDA T5
    ADC T3
    TAY
    PLA
    RTS
fr_cint:
    JSR fl_addhalf
    JMP fl_fix

; a parameter: the number on the float stack -> A/Y
fr_pst:
    STA T2
    STY T3
    JSR fl_poparg
    JSR fl_argfac
    LDA T2
    LDY T3
    JMP fl_store

; FAC = the number in the work string from the mark on the stack, which goes (val, input)
fr_val:
    LDX SL
    LDA #0
    STA SACC,X
    JSR pop
    STA SL
    LDY #>SACC
    JMP fl_in

; a FOR loop's test: FAC its variable, A/Y its limit and then its step; A = 1 when it is past the limit
fr_for:
    STA T2
    STY T3
    JSR fl_cmp
    LDX #$01
    PHA
    LDY #6
    LDA (T2),Y          ; the step's sign (bit 7 of its first mantissa byte)
    BPL ff_up
    LDX #$FF
ff_up:
    STX T5
    PLA
    EOR T5
    BEQ ff_out
    LDA #0
    RTS
ff_out:
    LDA #1
    RTS

fr_astore:
    JSR pop
    JMP fl_store

    .include "float_lib.asm"

rt_end:
