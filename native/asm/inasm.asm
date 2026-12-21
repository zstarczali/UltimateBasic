; Ultimate Basic 64 (native) - the line assembler of asm { } blocks, for UB64C (compiler.ub).
; Assembled by build.py (VMA) to inasm.bin, kept in UB64HELP. At an asm { the compiler fetches it over
; its own code at $2000 (statement compilers that do not run inside a block: build.py checks that the
; ones that do are not there) and at the } it fetches its code back from its image in REU bank 5.
;
;   $2000  ia_start: a new block (no labels, no fix-ups)
;   $2003  ia_line:  the line in LBUF -> code through the core's out_byte (at OUTPC);
;          R0 = 0 done, 1 the block's } (fix-ups patched), 2 syntax, 3 undefined name (IDBUF / IDLEN),
;          4 branch too far, 5 too many labels or fix-ups
;   $2006  ia_sid:   load sid (the compiler's stmt_loadsid; see there)
;
; The line: [label:] [mnemonic [operand]] [; or // comment], a raw byte line ($xx $xx, %..., 12), or }.
; Operands: #v  v  v,X  v,Y  (v)  (v,X)  (v),Y  A; v = [< or >] term {+ or - term}, a term a number
; ($hex, %binary, decimal), *, a label of the block or a constant of the program. A value of at most
; $FF (and not written with 3 or 4 hex digits, not a label) takes the zero page form.
; Labels are local to the block; forward ones are fixed at the }. No zero page is used.

OUT_BYTE = $8815
OUT_PUT  = $881B
SYM_FIND = $882D
SYM_PTR  = $8857
P0     = $A700
P1     = $A701
OUTPC  = $A70C
R0     = $A70E
IDLEN  = $A710
IDBUF  = $A711
SYMPTR = $A721
SYM_ADD = $8830
P4     = $A704
LBUF   = $A780

; the labels and fix-ups in the compiler's overlay window (the IDE's font, $A0F0-$A6FF: no overlay
; runs while a block is compiled; load sid's SIDBUF is there too, outside a block)
NLAB  = 16
NFIX  = 64
LNAME = $A100           ; 16 labels: length (at most 15), 15 characters
LADL  = $A200
LADH  = $A210
LDEF  = $A220           ; 1: defined
FPCL  = $A230           ; 64 fix-ups: where
FPCH  = $A270
FLAB  = $A2B0           ; the label
FTYP  = $A2F0           ; 0 word, 1 branch, 2 low byte, 3 high byte
FADL  = $A330           ; plus this
FADH  = $A370
; and the rest in the compiler's token area $BCE4-$BCF3 (the lines of a block are not tokenised;
; the asm { line's tokens are used up before ia_start)
NL    = $BCE4
NF    = $BCE5
MN    = $BCE6
MODE  = $BCE7
VL    = $BCE8
VH    = $BCE9
VF    = $BCEA           ; bit 0: a forward label (VFL), bit 1: an address (absolute, not zero page)
VFL   = $BCEB
LOHI  = $BCEC           ; 1 <, 2 >
PCL0  = $BCED
PCH0  = $BCEE
OPC   = $BCEF
TL    = $BCF0
TH    = $BCF1
SAVX  = $BCF2
LLEN  = $BCF3           ; find_label: the name's length (at most 15)

M_IMP  = 0
M_ACC  = 1
M_IMM  = 2
M_ZP   = 3
M_ZPX  = 4
M_ZPY  = 5
M_ABS  = 6
M_ABSX = 7
M_ABSY = 8
M_IND  = 9
M_INDX = 10
M_INDY = 11
M_REL  = 12

* = $2000
    JMP ia_start
    JMP ia_line
    JMP ia_sid

ia_start:
    LDA #0
    STA NL
    STA NF
    RTS

; ---------------------------------------------------------------- errors: back to the compiler
e_syn:
    LDA #2
    BNE e_go
e_undef:
    LDA #3
    BNE e_go
e_branch:
    LDA #4
    BNE e_go
e_full:
    LDA #5
e_go:
    STA R0
    LDX ia_sp
    TXS
    RTS
ia_sp:
    .byte 0

; ---------------------------------------------------------------- a line
ia_line:
    TSX
    STX ia_sp
    LDA OUTPC
    STA PCL0
    LDA OUTPC+1
    STA PCH0
    LDX #0
    JSR at_end
    BCS il_ok
    CMP #$7D            ; }
    BNE il_1
    JMP ia_close
il_1:
    JSR is_num
    BCC il_2
    JMP raw_bytes
il_2:
    JSR read_name
    BCS e_syn
    LDA LBUF,X
    CMP #$3A            ; :
    BNE il_mn
    INX
    STX SAVX
    JSR def_label
    LDX SAVX
    JSR at_end
    BCS il_ok
    JSR is_num          ; name: $xx $xx
    BCC il_3
    JMP raw_bytes
il_3:
    JSR read_name
    BCS e_syn
il_mn:
    JSR find_mn
    JSR operand
    JSR encode
il_ok:
    LDA #0
    STA R0
    RTS

; skip spaces; A = the character, C set at the end of the line or a comment
at_end:
    LDA LBUF,X
    CMP #$20
    BNE ae_1
    INX
    BNE at_end
ae_1:
    CMP #0
    BEQ ae_yes
    CMP #$3B            ; ;
    BEQ ae_yes
    CMP #$2F            ; //
    BNE ae_no
    LDA LBUF+1,X
    CMP #$2F
    BEQ ae_yes
    LDA #$2F
ae_no:
    CLC
    RTS
ae_yes:
    SEC
    RTS

; A = LBUF,X lower case
getlc:
    LDA LBUF,X
lower:
    CMP #$41
    BCC lw_done
    CMP #$5B
    BCS lw_done
    ORA #$20
lw_done:
    RTS

; C set when A starts a number: $ % 0-9
is_num:
    CMP #$24
    BEQ in_yes
    CMP #$25
    BEQ in_yes
is_digit:
    CMP #$30
    BCC in_no
    CMP #$3A
    BCS in_no
in_yes:
    SEC
    RTS
in_no:
    CLC
    RTS

; C clear when A (lower case) can be in a name: a-z 0-9 _
name_ch:
    CMP #$5F
    BEQ nc_yes
    CMP #$61
    BCC nc_dig
    CMP #$7B
    BCC nc_yes
nc_no:
    SEC
    RTS
nc_dig:
    CMP #$30
    BCC nc_no
    CMP #$3A
    BCS nc_no
nc_yes:
    CLC
    RTS

; a name at X -> IDBUF / IDLEN (lower case, at most 15); C set when there is none
read_name:
    JSR getlc
    CMP #$30
    BCC rn_no
    CMP #$3A
    BCC rn_no           ; (a digit does not start a name)
    JSR name_ch
    BCS rn_no
    LDY #0
rn_loop:
    JSR getlc
    JSR name_ch
    BCS rn_end
    CPY #15
    BCS rn_skip
    STA IDBUF,Y
    INY
rn_skip:
    INX
    BNE rn_loop
rn_end:
    STY IDLEN
    CLC
    RTS
rn_no:
    SEC
    RTS

; IDBUF -> MN (a mnemonic), else a syntax error
find_mn:
    LDA IDLEN
    CMP #3
    BNE e_syn2
    LDA #0
    STA MN
    LDY #0
fm_loop:
    LDA mn_names,Y
    CMP IDBUF
    BNE fm_next
    LDA mn_names+1,Y
    CMP IDBUF+1
    BNE fm_next
    LDA mn_names+2,Y
    CMP IDBUF+2
    BEQ fm_done
fm_next:
    INY
    INY
    INY
    INC MN
    LDA MN
    CMP #NMN
    BNE fm_loop
e_syn2:
    JMP e_syn
fm_done:
    RTS

; ---------------------------------------------------------------- the operand -> MODE, VL / VH, VF
operand:
    LDA #0
    STA VL
    STA VH
    STA VF
    STA LOHI
    JSR at_end
    BCC op_some
    LDA #M_IMP
    STA MODE
    RTS
op_some:
    CMP #$23            ; #
    BNE op_paren
    INX
    JSR expr
    LDA #M_IMM
    BNE op_mode
op_paren:
    CMP #$28            ; (
    BNE op_acc
    INX
    JSR expr
    JSR at_end
    CMP #$2C            ; (v,X)
    BNE op_close
    INX
    JSR at_end
    JSR need_x
    JSR at_end
    CMP #$29
    BNE e_syn2
    INX
    LDA #M_INDX
    BNE op_mode
op_close:
    CMP #$29            ; )
    BNE e_syn2
    INX
    JSR at_end
    CMP #$2C            ; (v),Y
    BNE op_ind
    INX
    JSR at_end
    JSR need_y
    LDA #M_INDY
    BNE op_mode
op_ind:
    LDA #M_IND
    BNE op_mode
op_acc:
    JSR getlc           ; A alone: the accumulator
    CMP #$61
    BNE op_val
    LDA LBUF+1,X
    JSR lower
    JSR name_ch
    BCC op_val
    INX
    LDA #M_ACC
    BNE op_mode
op_val:
    JSR expr
    JSR at_end
    CMP #$2C            ; v,X  v,Y
    BNE op_zp
    INX
    JSR at_end
    JSR getlc
    CMP #$78
    BEQ op_x
    JSR need_y
    LDA #M_ZPY
    BNE op_mode
op_x:
    INX
    LDA #M_ZPX
    BNE op_mode
op_zp:
    LDA #M_ZP
op_mode:
    STA MODE
    JSR at_end
    BCC e_syn5          ; something after the operand
    RTS

need_x:
    JSR getlc
    CMP #$78
    BNE e_syn5
    INX
    RTS
need_y:
    JSR getlc
    CMP #$79
    BNE e_syn5
    INX
    RTS
e_syn5:
    JMP e_syn

; [< or >] term {+ or - term} -> VL / VH (VF: see above)
expr:
    JSR at_end
    CMP #$3C            ; <
    BNE ex_hi
    LDA #1
    BNE ex_lohi
ex_hi:
    CMP #$3E            ; >
    BNE ex_first
    LDA #2
ex_lohi:
    STA LOHI
    INX
ex_first:
    JSR term
    LDA TL
    STA VL
    LDA TH
    STA VH
ex_loop:
    JSR at_end
    CMP #$2B            ; +
    BEQ ex_add
    CMP #$2D            ; -
    BNE ex_done
    INX
    LDA VF
    PHA
    JSR term
    PLA
    EOR VF
    AND #1
    BNE e_syn3          ; minus a forward label
    SEC
    LDA VL
    SBC TL
    STA VL
    LDA VH
    SBC TH
    STA VH
    JMP ex_loop
ex_add:
    INX
    JSR term
    CLC
    LDA VL
    ADC TL
    STA VL
    LDA VH
    ADC TH
    STA VH
    JMP ex_loop
ex_done:
    LDA VF
    AND #1
    BNE ex_end          ; a forward label: < > at the fix-up
    LDA LOHI
    BEQ ex_end
    CMP #1
    BEQ ex_lo
    LDA VH
    STA VL
ex_lo:
    LDA #0
    STA VH
    LDA VF
    AND #$FD            ; a byte now (#<label)
    STA VF
ex_end:
    RTS
e_syn3:
    JMP e_syn

; one term -> TL / TH
term:
    LDA #0
    STA TL
    STA TH
    JSR at_end
    CMP #$24            ; $hex
    BNE tm_bin
    INX
    LDY #0
tm_hex:
    JSR getlc
    CMP #$30
    BCC tm_hexend
    CMP #$3A
    BCC tm_hexd
    CMP #$61
    BCC tm_hexend
    CMP #$67
    BCS tm_hexend
    SBC #$56            ; (C clear: - $57) a-f -> 10-15
    JMP tm_hexadd
tm_hexd:
    AND #$0F
tm_hexadd:
    PHA
    JSR shl4
    PLA
    ORA TL
    STA TL
    INY
    INX
    BNE tm_hex
tm_hexend:
    CPY #0
    BEQ e_syn3
    CPY #3
    BCC tm_ret
    LDA VF
    ORA #2              ; $xxxx: absolute
    STA VF
tm_ret:
    RTS
tm_bin:
    CMP #$25            ; %binary
    BNE tm_dec
    INX
tm_binl:
    LDA LBUF,X
    CMP #$30
    BEQ tm_bit
    CMP #$31
    BNE tm_ret
tm_bit:
    LSR A               ; C = the bit
    ROL TL
    ROL TH
    INX
    BNE tm_binl
tm_dec:
    JSR is_digit
    BCC tm_star
tm_decl:
    LDA LBUF,X
    JSR is_digit
    BCC tm_ret
    LDA TL              ; x 10 = x 8 + x 2
    STA OPC
    LDA TH
    PHA
    ASL TL
    ROL TH
    ASL TL
    ROL TH
    CLC
    LDA TL
    ADC OPC
    STA TL
    PLA
    ADC TH
    STA TH
    ASL TL
    ROL TH
    LDA LBUF,X
    AND #$0F
    CLC
    ADC TL
    STA TL
    BCC tm_dnext
    INC TH
tm_dnext:
    INX
    BNE tm_decl
tm_star:
    CMP #$2A            ; *
    BNE tm_name
    INX
    LDA PCL0
    STA TL
    LDA PCH0
    STA TH
    JMP tm_addr
tm_name:
    JSR read_name
    BCS e_syn6
    STX SAVX
    JSR find_label
    BCC tm_label
    JSR SYM_FIND        ; a constant of the program?
    LDA R0
    CMP #$FF
    BEQ tm_new
    JSR SYM_PTR
    LDA SYMPTR
    STA tm_rd+1
    LDA SYMPTR+1
    STA tm_rd+2
    LDY #12
    JSR tm_rd
    CMP #3              ; S_CONST
    BNE tm_new
    LDY #14
    JSR tm_rd
    STA TL
    INY
    JSR tm_rd
    STA TH
    LDX SAVX
    RTS
tm_rd:
    LDA $FFFF,Y
    RTS
tm_new:
    JSR add_label       ; a label of the block further on
tm_label:
    LDX SAVX
    LDA LDEF,Y
    BEQ tm_fwd
    LDA LADL,Y
    STA TL
    LDA LADH,Y
    STA TH
tm_addr:
    LDA VF
    ORA #2
    STA VF
    RTS
tm_fwd:
    LDA VF
    AND #1
    BNE e_syn6          ; two forward labels
    STY VFL
    LDA VF
    ORA #3
    STA VF
    RTS

e_syn6:
    JMP e_syn

shl4:
    LDA TL
    ASL A
    ROL TH
    ASL A
    ROL TH
    ASL A
    ROL TH
    ASL A
    ROL TH
    STA TL
    RTS

; ---------------------------------------------------------------- labels
; IDBUF -> Y = its label, C set when there is none
find_label:
    LDA IDLEN
    CMP #16
    BCC fl_len
    LDA #15
fl_len:
    STA LLEN
    LDY #0
    STY OPC             ; the label's index
fl_loop:
    LDA OPC
    CMP NL
    BCS fl_none
    LDA LNAME,Y
    CMP LLEN
    BNE fl_next
    TYA
    PHA
    LDX #0
fl_cmp:
    LDA LNAME+1,Y
    CMP IDBUF,X
    BNE fl_diff
    INY
    INX
    CPX LLEN
    BNE fl_cmp
    PLA
    LDY OPC
    CLC
    RTS
fl_diff:
    PLA
    TAY
fl_next:
    TYA
    CLC
    ADC #16
    TAY
    INC OPC
    BNE fl_loop
fl_none:
    SEC
    RTS

; a new (undefined) label IDBUF (LLEN characters, from find_label) -> Y
add_label:
    LDY NL
    CPY #NLAB
    BCC al_room
    JMP e_full
al_room:
    LDA #0
    STA LDEF,Y
    LDA NL
    ASL A
    ASL A
    ASL A
    ASL A               ; x 16
    TAY
    LDA LLEN
    STA LNAME,Y
    LDX #0
al_copy:
    LDA IDBUF,X
    STA LNAME+1,Y
    INY
    INX
    CPX LLEN
    BNE al_copy
    LDY NL
    INC NL
    RTS

; name: at the start of the line = PCL0 / PCH0
def_label:
    JSR find_label
    BCC dl_have
    JSR add_label
dl_have:
    LDA LDEF,Y
    BEQ dl_set
    JMP e_syn           ; defined twice
dl_set:
    LDA #1
    STA LDEF,Y
    LDA PCL0
    STA LADL,Y
    LDA PCH0
    STA LADH,Y
    RTS

; ---------------------------------------------------------------- the instruction
encode:
    LDA MODE
    CMP #M_ZP
    BNE en_zp
    LDA MN              ; a branch takes its operand relative
    SEC
    SBC #BR0
    CMP #8
    BCS en_zp
    LDA #M_REL
    STA MODE
    BNE en_find
en_zp:
    LDA MODE            ; zero page forms with an address or a value over $FF: absolute
    CMP #M_ZP
    BCC en_find
    CMP #M_ZPY+1
    BCS en_find
    LDA VF
    AND #2
    ORA VH
    BEQ en_find
    JSR to_abs
en_find:
    JSR find_op
    BCC en_ok
    LDA MODE
    CMP #M_IMP          ; ASL alone: the accumulator
    BNE en_try
    LDA #M_ACC
    STA MODE
    BNE en_find
en_try:
    CMP #M_ZP           ; no zero page form: absolute
    BCC en_bad
    CMP #M_ZPY+1
    BCS en_bad
    JSR to_abs
    JSR find_op
    BCC en_ok
en_bad:
    JMP e_syn
en_ok:
    LDA OPC
    JSR emit
    LDY MODE
    LDA osize,Y
    BEQ en_done
    CMP #2
    BEQ en_word
    CPY #M_REL
    BEQ en_rel
    LDA VF              ; one byte
    AND #1
    BEQ en_byte
    LDA LOHI
    CMP #2
    BEQ en_fhi
    LDA #2
    BNE en_fix1
en_fhi:
    LDA #3
en_fix1:
    JSR fixup
    LDA #0
en_byte:
    LDA VL
    JMP emit
en_word:
    LDA VF
    AND #1
    BEQ en_w2
    LDA #0
    JSR fixup
en_w2:
    LDA VL
    JSR emit
    LDA VH
    JMP emit
en_rel:
    LDA VF
    AND #1
    BEQ en_rk
    LDA #1
    JSR fixup
    LDA #0
    JMP emit
en_rk:
    SEC                 ; the offset from the next instruction (PC0 + 2)
    LDA VL
    SBC PCL0
    STA TL
    LDA VH
    SBC PCH0
    STA TH
    SEC
    LDA TL
    SBC #2
    STA TL
    BCS en_r1
    DEC TH
en_r1:
    JSR in_range
    LDA TL
    JMP emit
en_done:
    RTS

to_abs:
    CLC
    LDA MODE
    ADC #3
    STA MODE
    RTS

; TL / TH a branch offset: else e_branch
in_range:
    LDA TL
    BMI ir_neg
    LDA TH
    BNE ir_bad
    RTS
ir_neg:
    LDA TH
    CMP #$FF
    BNE ir_bad
    RTS
ir_bad:
    JMP e_branch

; MN, MODE -> OPC; C set when the 6502 has no such instruction
find_op:
    LDY #0
fo_loop:
    LDA mn_of,Y
    CMP MN
    BNE fo_next
    JSR mode_of
    CMP MODE
    BEQ fo_found
fo_next:
    INY
    BNE fo_loop
    SEC
    RTS
fo_found:
    STY OPC
    CLC
    RTS

; Y = an opcode -> A = its mode
mode_of:
    CPY #$20
    BEQ mo_abs
    CPY #$6C
    BEQ mo_ind
    CPY #$96
    BEQ mo_zpy
    CPY #$B6
    BEQ mo_zpy
    CPY #$BE
    BEQ mo_absy
    TYA
    AND #$1F
    TAX
    LDA mode32,X
    CMP #13
    BCC mo_done
    BNE mo_14
    CPY #$80            ; 13: immediate from $80, else implied
    LDA #M_IMM
    BCS mo_done
    LDA #M_IMP
    RTS
mo_14:
    CMP #14
    BNE mo_done
    CPY #$80            ; 14: implied from $80, else the accumulator
    LDA #M_IMP
    BCS mo_done
    LDA #M_ACC
mo_done:
    RTS
mo_abs:
    LDA #M_ABS
    RTS
mo_ind:
    LDA #M_IND
    RTS
mo_zpy:
    LDA #M_ZPY
    RTS
mo_absy:
    LDA #M_ABSY
    RTS

; a fix-up of type A at OUTPC for the label VFL, plus VL / VH
fixup:
    LDY NF
    CPY #NFIX
    BCC fx_room
    JMP e_full
fx_room:
    STA FTYP,Y
    LDA OUTPC
    STA FPCL,Y
    LDA OUTPC+1
    STA FPCH,Y
    LDA VFL
    STA FLAB,Y
    LDA VL
    STA FADL,Y
    LDA VH
    STA FADH,Y
    INC NF
    RTS

emit:
    STX SAVX
    JSR OUT_BYTE
    LDX SAVX
    RTS

; operand bytes by mode
osize:
    .byte 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 1, 1, 1

; ---------------------------------------------------------------- $xx $xx ... : raw bytes
raw_bytes:
    JSR at_end
    BCS rb_done
    CMP #$2C            ; ,
    BNE rb_val
    INX
    BNE raw_bytes
rb_val:
    LDA #0
    STA VF
    JSR term
    LDA VF
    AND #1
    BNE e_syn4
    LDA TL
    JSR emit
    JMP raw_bytes
rb_done:
    LDA #0
    STA R0
    RTS
e_syn4:
    JMP e_syn

; ---------------------------------------------------------------- }: the fix-ups
ia_close:
    LDY #0
    STY OPC
cl_loop:
    LDY OPC
    CPY NF
    BCC cl_next
    JMP cl_done
cl_next:
    LDA FPCL,Y
    STA P0
    LDA FPCH,Y
    STA P1
    LDX FLAB,Y
    LDA LDEF,X
    BNE cl_def
    TXA                 ; undefined: its name -> IDBUF
    ASL A
    ASL A
    ASL A
    ASL A
    TAX
    LDA LNAME,X
    STA IDLEN
    LDY #0
cl_name:
    LDA LNAME+1,X
    STA IDBUF,Y
    INX
    INY
    CPY IDLEN
    BNE cl_name
    JMP e_undef
cl_def:
    CLC
    LDA LADL,X
    ADC FADL,Y
    STA TL
    LDA LADH,X
    ADC FADH,Y
    STA TH
    LDA FTYP,Y
    BEQ cl_word
    CMP #2
    BEQ cl_lo
    CMP #3
    BEQ cl_hi
    SEC                 ; a branch: from the byte after the operand
    LDA TL
    SBC P0
    STA TL
    LDA TH
    SBC P1
    STA TH
    LDA TL
    BNE cl_r1
    DEC TH
cl_r1:
    DEC TL
    JSR in_range
cl_lo:
    LDA TL
    JMP cl_put
cl_hi:
    LDA TH
    JMP cl_put
cl_word:
    LDA TL
    JSR OUT_PUT
    INC P0
    BNE cl_w1
    INC P1
cl_w1:
    LDA TH
cl_put:
    JSR OUT_PUT
    INC OPC
    JMP cl_loop
cl_done:
    LDA #1
    STA R0
    RTS

; ---------------------------------------------------------------- load sid
; in:  SIDAT the file name, SIDN its length, SIDEND the address given (0: the file's own), SIDR rt_sid
; out: SIDN 0 done, 1 not a sid file (or none), 2 not between the program and $C000 (checked here: not
;      above $C000), 3 sid_init / sid_play already a name (in IDBUF); SIDAT / SIDEND: where its data is
SIDAT  = $CBD2
SIDEND = $CBD4
SIDN   = $CBD6
SIDR   = $CBD8
SIDV   = $CBDA          ; init, play (words, as rt_sid holds them)
SIDL   = $CBDE          ; where the next bytes go
SIDY   = $CBE0
SIDBUF = $A100          ; the bytes on their way (the IDE's font: free while compiling)

ia_sid:
    LDA SIDN
    LDX SIDAT
    LDY SIDAT+1
    JSR $FFBD
    LDA #3
    LDX $BA
    CPX #8
    BCS ls_dev
    LDX #8
ls_dev:
    LDY #2
    JSR $FFBA
    JSR $FFC0
    LDX #3
    JSR $FFC6
    LDA #16
    JSR ls_rd
    LDA #1
    CPY #16
    BNE ls_bad
    LDX SIDBUF+1
    CPX #$53            ; PSID / RSID
    BEQ ls_ok
ls_bad:
    JMP ls_end
ls_ok:
    LDA SIDBUF+11       ; (big-endian in the header)
    STA SIDV
    LDA SIDBUF+10
    STA SIDV+1
    LDA SIDBUF+13
    STA SIDV+2
    LDA SIDBUF+12
    STA SIDV+3
    LDA SIDBUF+9
    STA SIDL
    LDA SIDBUF+8
    STA SIDL+1
    SEC
    LDA SIDBUF+7        ; the rest of the header
    SBC #16
    JSR ls_rd
    LDA SIDL
    ORA SIDL+1
    BNE ls_have
    LDA #2              ; load address 0: the data's first two bytes
    JSR ls_rd
    LDA SIDBUF
    STA SIDL
    LDA SIDBUF+1
    STA SIDL+1
ls_have:
    LDA SIDEND
    ORA SIDEND+1
    BEQ ls_at
    LDA SIDEND
    STA SIDL
    LDA SIDEND+1
    STA SIDL+1
ls_at:
    LDA SIDL
    STA SIDAT
    LDA SIDL+1
    STA SIDAT+1
ls_loop:
    LDA #255
    JSR ls_rd
    TYA
    BEQ ls_done
    STA $DF07
    LDA #0
    STA $DF08
    LDA #<SIDBUF
    STA $DF02
    LDA #>SIDBUF
    STA $DF03
    LDA SIDL
    STA $DF04
    LDA SIDL+1
    STA $DF05
    LDA #2
    STA $DF06
    LDA #$90
    STA $DF01
    TYA
    CLC
    ADC SIDL
    STA SIDL
    BCC ls_loop
    INC SIDL+1
    BNE ls_loop
    LDA #2              ; past $FFFF
    BNE ls_end
ls_done:
    LDA SIDL
    STA SIDEND
    LDA SIDL+1
    STA SIDEND+1
    LDA #2
    LDX SIDEND+1        ; above $C000?
    CPX #$C0
    BCC ls_names
    BNE ls_end
    LDX SIDEND
    BNE ls_end
ls_names:
    LDA #0              ; sid_init, then sid_play
    JSR ls_name
    BCS ls_dup
    LDA #2
    JSR ls_name
    BCS ls_dup
    LDA #<SIDV          ; init, play -> rt_sid
    STA $DF02
    LDA #>SIDV
    STA $DF03
    LDA SIDR
    STA $DF04
    LDA SIDR+1
    STA $DF05
    LDA #2
    STA $DF06
    LDA #4
    STA $DF07
    LDA #0
    STA $DF08
    LDA #$90
    STA $DF01
    LDA #0
    BEQ ls_end
ls_dup:
    LDA #3
ls_end:
    STA SIDN
    JSR $FFCC
    LDA #3
    JMP $FFC3

; the constant sid_init (A = 0) / sid_play (A = 2) = SIDV / SIDV+2; C set when the name is used
ls_name:
    STA SIDY
    LDX #7
ln_cp:
    LDA ls_nm,X
    STA IDBUF,X
    DEX
    BPL ln_cp
    LDA SIDY
    BEQ ln_i
    LDX #3
ln_pl:
    LDA ls_pl,X
    STA IDBUF+4,X
    DEX
    BPL ln_pl
ln_i:
    LDA #8
    STA IDLEN
    JSR SYM_FIND
    LDA R0
    CMP #$FF
    SEC
    BNE ln_ret
    LDA #3              ; S_CONST
    STA P0
    LDA #0
    STA P1
    LDX SIDY
    LDA SIDV,X
    STA P4
    LDA SIDV+1,X
    STA P4+1
    JSR SYM_ADD
    CLC
ln_ret:
    RTS
ls_nm:
    .byte $73, $69, $64, $5F, $69, $6E, $69, $74
ls_pl:
    .byte $70, $6C, $61, $79

; up to A bytes of file 3 -> SIDBUF; Y = the number read (fewer at the end of the file)
ls_rd:
    STA SIDN
    LDY #0
lr_lp:
    CPY SIDN
    BEQ lr_e
    STY SIDY
    JSR $FFB7           ; READST: the end (or an error) before this byte
    BNE lr_e
    JSR $FFCF
    LDY SIDY
    STA SIDBUF,Y
    INY
    BNE lr_lp
lr_e:
    RTS

; ---------------------------------------------------------------- tables (native/tools/mkinasm.py)
NMN = 56
BR0 = 3
mn_names:
    .byte $61, $64, $63, $61, $6E, $64, $61, $73, $6C, $62, $63, $63
    .byte $62, $63, $73, $62, $65, $71, $62, $6D, $69, $62, $6E, $65
    .byte $62, $70, $6C, $62, $76, $63, $62, $76, $73, $62, $69, $74
    .byte $62, $72, $6B, $63, $6C, $63, $63, $6C, $64, $63, $6C, $69
    .byte $63, $6C, $76, $63, $6D, $70, $63, $70, $78, $63, $70, $79
    .byte $64, $65, $63, $64, $65, $78, $64, $65, $79, $65, $6F, $72
    .byte $69, $6E, $63, $69, $6E, $78, $69, $6E, $79, $6A, $6D, $70
    .byte $6A, $73, $72, $6C, $64, $61, $6C, $64, $78, $6C, $64, $79
    .byte $6C, $73, $72, $6E, $6F, $70, $6F, $72, $61, $70, $68, $61
    .byte $70, $68, $70, $70, $6C, $61, $70, $6C, $70, $72, $6F, $6C
    .byte $72, $6F, $72, $72, $74, $69, $72, $74, $73, $73, $62, $63
    .byte $73, $65, $63, $73, $65, $64, $73, $65, $69, $73, $74, $61
    .byte $73, $74, $78, $73, $74, $79, $74, $61, $78, $74, $61, $79
    .byte $74, $73, $78, $74, $78, $61, $74, $78, $73, $74, $79, $61
mode32:
    .byte $0D, $0A, $02, $0F, $03, $03, $03, $0F, $00, $02, $0E, $0F, $06, $06, $06, $0F
    .byte $0C, $0B, $0F, $0F, $04, $04, $04, $0F, $00, $08, $00, $0F, $07, $07, $07, $0F
mn_of:
    .byte $0C, $22, $FF, $FF, $FF, $22, $02, $FF, $24, $22, $02, $FF, $FF, $22, $02, $FF
    .byte $08, $22, $FF, $FF, $FF, $22, $02, $FF, $0D, $22, $FF, $FF, $FF, $22, $02, $FF
    .byte $1C, $01, $FF, $FF, $0B, $01, $27, $FF, $26, $01, $27, $FF, $0B, $01, $27, $FF
    .byte $06, $01, $FF, $FF, $FF, $01, $27, $FF, $2C, $01, $FF, $FF, $FF, $01, $27, $FF
    .byte $29, $17, $FF, $FF, $FF, $17, $20, $FF, $23, $17, $20, $FF, $1B, $17, $20, $FF
    .byte $09, $17, $FF, $FF, $FF, $17, $20, $FF, $0F, $17, $FF, $FF, $FF, $17, $20, $FF
    .byte $2A, $00, $FF, $FF, $FF, $00, $28, $FF, $25, $00, $28, $FF, $1B, $00, $28, $FF
    .byte $0A, $00, $FF, $FF, $FF, $00, $28, $FF, $2E, $00, $FF, $FF, $FF, $00, $28, $FF
    .byte $FF, $2F, $FF, $FF, $31, $2F, $30, $FF, $16, $FF, $35, $FF, $31, $2F, $30, $FF
    .byte $03, $2F, $FF, $FF, $31, $2F, $30, $FF, $37, $2F, $36, $FF, $FF, $2F, $FF, $FF
    .byte $1F, $1D, $1E, $FF, $1F, $1D, $1E, $FF, $33, $1D, $32, $FF, $1F, $1D, $1E, $FF
    .byte $04, $1D, $FF, $FF, $1F, $1D, $1E, $FF, $10, $1D, $34, $FF, $1F, $1D, $1E, $FF
    .byte $13, $11, $FF, $FF, $13, $11, $14, $FF, $1A, $11, $15, $FF, $13, $11, $14, $FF
    .byte $07, $11, $FF, $FF, $FF, $11, $14, $FF, $0E, $11, $FF, $FF, $FF, $11, $14, $FF
    .byte $12, $2B, $FF, $FF, $12, $2B, $18, $FF, $19, $2B, $21, $FF, $12, $2B, $18, $FF
    .byte $05, $2B, $FF, $FF, $FF, $2B, $18, $FF, $2D, $2B, $FF, $FF, $FF, $2B, $18, $FF
