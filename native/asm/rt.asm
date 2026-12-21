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
T0    = $22
T1    = $23
T2    = $24
T3    = $25
T4    = $26
T5    = $27
SEED  = $28
SAVSP = $2A
PTR   = $FB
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

rt_init:
    TSX
    STX SAVSP
    LDA #0
    STA ESP
    STA PTR
    TAY
    LDX #$C0
ri_page:
    STX PTR+1
ri_byte:
    STA (PTR),Y
    INY
    BNE ri_byte
    INX
    CPX #$CB
    BNE ri_page
    LDA $D012
    ORA #1
    STA SEED
    LDA $DC04
    STA SEED+1
    JMP rt_end

rt_exit:
    LDX SAVSP
    TXS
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
    JSR CHROUT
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
    JSR CHROUT
pn_skip:
    DEX
    BPL pn_digit
    LDA T0
    ORA #$30
    JMP CHROUT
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

rt_end:
