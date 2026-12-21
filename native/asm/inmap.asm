; Ultimate Basic 64 (native) - map load for UB64C (compiler.ub: map_ovl). Assembled by build.py (VMA) to
; inmap.bin, kept in UB64X (REU bank 7). map_ovl fetches it over the compiler's code at $2000, runs it,
; then fetches $2000-$4FFF back from the compiler's image in REU bank 5.
;
; In: the file name at SIDAT (SIDN characters), MDST = where the map goes in the program (REU bank 2).
; The file goes to REU bank 6 (free while compiling), then (like ub's parse_map_file):
;   a Level Editor project ("lv-level", the manifest before "VA-BIN1!" at the end): its
;   screens of 2000 bytes composed by "cells" into one map (empty cells: spaces, colour 14);
;   UBMP v1: "UBMP", 1, flags, width, height (words), 3 colours, the characters, the colours;
;   a VisualAssembler map binary ("kind":"me-map"): 1000 characters, 1000 colours, 40 x 25.
; With MMODE 1 (incbin) the file's bytes from MSKIP, at most MMAX of them (0: all), as they are.
; Out: R0 = 0 done, 1 the file cannot be read, 2 not a map, 3 more than 255 x 255, 4 skip past the end; MINFO (characters,
; colours or 0, width, height, flags: 1 colours 2 multicolor, 3 background colours), MSIZE.
; Uses $FB-$FE (saved), $2000-$4FFF.

R0     = $A70E
SIDAT  = $CBD2
SIDN   = $CBD6
MINFO  = $CBB4
MSIZE  = $CBBE
MDST   = $BDF0
MMODE  = $BDF4          ; 1: incbin (MSKIP bytes skipped, then at most MMAX, 0: all, raw)
MSKIP  = $BDF5
MMAX   = $BDF7
BUF    = $2C00          ; 256 bytes on their way
CEL    = $2D00          ; the screen of each cell ($FF: none)
TXT    = $3000          ; a manifest / the end of a map binary (up to 8 KB)
TXTMAX = $2000
; the variables (RAM after CEL; not part of inmap.bin)
zsave  = $2E00
tsave  = $2E04
FLEN   = $2E05
NB     = $2E07
BIG    = $2E08
ST     = $2E09
CA     = $2E0A
RA     = $2E0C
RB     = $2E0E
LN     = $2E0F
T      = $2E11
SP     = $2E13
DP     = $2E15
REM    = $2E17
MASK   = $2E19
CN     = $2E1A
MLEN   = $2E1C
TEND   = $2E1E
KL     = $2E20
NV     = $2E21
NS     = $2E23
LW     = $2E24
LH     = $2E25
DEF    = $2E26
CI     = $2E27
NEG    = $2E28
GX     = $2E29
GY     = $2E2A
SCR    = $2E2B
SRC    = $2E2C
DROW   = $2E2E
ROW    = $2E30

* = $2000
    JMP im_load

im_load:
    LDX #3
il_zp:
    LDA $FB,X
    STA zsave,X
    DEX
    BPL il_zp
    LDA $D031           ; disk access at 1 MHz
    STA tsave
    AND #$F0
    STA $D031
    LDA #0
    LDX #9
il_clr:
    STA MINFO,X
    DEX
    BPL il_clr
    STA MSIZE
    STA MSIZE+1
    JSR im_read
    BCC il_parse
    LDA #1
    BNE il_end
il_parse:
    LDA MMODE
    BEQ il_map
    JSR raw
    JMP il_end
il_map:
    JSR im_parse
il_end:
    STA R0
    LDA tsave
    STA $D031
    LDX #3
il_zr:
    LDA zsave,X
    STA $FB,X
    DEX
    BPL il_zr
    RTS

; ------------------------------------------------------------------ the file -> REU 6:$0000, FLEN
im_read:
    LDA SIDN
    LDX SIDAT
    LDY SIDAT+1
    JSR $FFBD
    LDA #3
    LDX $BA
    CPX #8
    BCS ir_dev
    LDX #8
ir_dev:
    LDY #2
    JSR $FFBA
    JSR $FFC0
    LDX #3
    JSR $FFC6
    LDA #0
    STA FLEN
    STA FLEN+1
    STA NB
    STA BIG
    STA ST
ir_loop:
    JSR $FFB7
    BNE ir_end
    JSR $FFCF
    LDX NB
    STA BUF,X
    INC NB
    BNE ir_loop
    JSR ir_flush        ; 256 bytes
    JMP ir_loop
ir_end:
    STA ST
    JSR ir_flush
    JSR $FFCC
    LDA #3
    JSR $FFC3
    LDA ST
    AND #$83
    BNE ir_bad
    LDA BIG
    BNE ir_bad
    LDA FLEN
    ORA FLEN+1
    BEQ ir_bad
    CLC
    RTS
ir_bad:
    SEC
    RTS
; BUF (NB bytes, 0: 256 when called from the loop) -> 6:FLEN; FLEN += them
ir_flush:
    LDA FLEN
    STA RA
    LDA FLEN+1
    STA RA+1
    LDA #6
    STA RB
    LDA #<BUF
    STA CA
    LDA #>BUF
    STA CA+1
    LDA NB
    STA LN
    LDA #0
    STA LN+1
    LDA NB
    BNE if_some
    INC LN+1            ; 256
    LDA ST
    BNE if_none         ; (at the end with nothing in BUF)
if_some:
    LDA #$90
    JSR xfer
    CLC
    LDA FLEN
    ADC LN
    STA FLEN
    LDA FLEN+1
    ADC LN+1
    STA FLEN+1
    BCC if_none
    INC BIG             ; past 64 KB
if_none:
    LDA #0
    STA NB
    RTS

; ------------------------------------------------------------------ REU
; command A between C64 CA and REU RB:RA, LN bytes
xfer:
    PHA
    LDA CA
    STA $DF02
    LDA CA+1
    STA $DF03
    LDA RA
    STA $DF04
    LDA RA+1
    STA $DF05
    LDA RB
    STA $DF06
    LDA LN
    STA $DF07
    LDA LN+1
    STA $DF08
    LDA #0
    STA $DF0A
    PLA
    STA $DF01
    RTS

; LN bytes of the file from 6:RA -> BUF (or CA when called at fetch_ca)
fetch:
    LDA #<BUF
    STA CA
    LDA #>BUF
    STA CA+1
fetch_ca:
    LDA #6
    STA RB
    LDA #$91
    JMP xfer

; BUF (LN bytes) -> the program, 2:RA
put:
    LDA #<BUF
    STA CA
    LDA #>BUF
    STA CA+1
    LDA #2
    STA RB
    LDA #$90
    JMP xfer

; ------------------------------------------------------------------ the formats
im_parse:
    ; a Level Editor project: "VA-BIN1!" at the end, the manifest's length before it
    LDA FLEN+1
    BNE ip_lv
    LDA FLEN
    CMP #12
    BCC ip_ub
ip_lv:
    SEC
    LDA FLEN
    SBC #12
    STA RA
    LDA FLEN+1
    SBC #0
    STA RA+1
    LDA #12
    STA LN
    LDA #0
    STA LN+1
    JSR fetch
    LDX #8
    LDY #0
ip_tr:
    LDA BUF+4,Y
    CMP k_trail+1,Y
    BNE ip_ub
    INY
    DEX
    BNE ip_tr
    JSR level
    BCC ip_ub           ; (not lv-level: the other formats)
    RTS
ip_ub:
    ; UBMP
    LDA #0
    STA RA
    STA RA+1
    LDA #13
    STA LN
    LDA #0
    STA LN+1
    JSR fetch
    LDX #3
ip_u:
    LDA BUF,X
    CMP k_ubmp+1,X
    BNE ip_me
    DEX
    BPL ip_u
    JMP ubmp
ip_me:
    JMP memap

; error 2 / 3
bad:
    LDA #2
    RTS
big:
    LDA #3
    RTS

; ------------------------------------------------------------------ incbin: raw bytes
raw:
    SEC
    LDA FLEN
    SBC MSKIP
    STA CN
    LDA FLEN+1
    SBC MSKIP+1
    STA CN+1
    BCC rw_bad          ; (skip past the end)
    LDA MMAX
    ORA MMAX+1
    BEQ rw_all
    LDA CN+1            ; at most MMAX
    CMP MMAX+1
    BCC rw_all
    BNE rw_max
    LDA CN
    CMP MMAX
    BCC rw_all
rw_max:
    LDA MMAX
    STA CN
    LDA MMAX+1
    STA CN+1
rw_all:
    LDA MSKIP
    STA SP
    LDA MSKIP+1
    STA SP+1
    JSR dst_start
    LDA #$FF
    JSR copy
    JMP done            ; (MINFO+6 is 0: MSIZE = CN)
rw_bad:
    LDA #4
    RTS

; ------------------------------------------------------------------ UBMP
ubmp:
    LDA BUF+4           ; version 1, flags 0-3, width / height 1-255
    CMP #1
    BNE bad
    LDA BUF+5
    CMP #4
    BCS bad
    STA MINFO+6
    LDA BUF+7
    ORA BUF+9
    BNE big
    LDA BUF+6
    BEQ bad
    STA MINFO+4
    LDA BUF+8
    BNE far103
    JMP bad
far103:
    STA MINFO+5
    LDX #2
ub_bg:
    LDA BUF+10,X
    AND #15
    STA MINFO+7,X
    DEX
    BPL ub_bg
    JSR cells           ; CN = width * height
    LDA CN              ; the length: 13 + cells (+ cells)
    STA T
    LDA CN+1
    STA T+1
    LDA MINFO+6
    AND #1
    BEQ ub_len
    ASL T
    ROL T+1
ub_len:
    CLC
    LDA T
    ADC #13
    STA T
    LDA T+1
    ADC #0
    STA T+1
    LDA T
    CMP FLEN
    BEQ far102
    JMP bad
far102:
    LDA T+1
    CMP FLEN+1
    BEQ far101
    JMP bad
far101:
    LDA #13
    STA SP
    LDA #0
    STA SP+1
    JSR dst_start
    LDA #$FF
    JSR copy            ; the characters
    LDA MINFO+6
    AND #1
    BEQ ub_done
    JSR col_start
    LDA #15
    JSR copy            ; the colours
ub_done:
    JMP done

; ------------------------------------------------------------------ a map binary of VisualAssembler
memap:
    LDA FLEN+1          ; at least 2000 bytes
    CMP #>2000
    BCC mm_bad
    BNE mm_ok
    LDA FLEN
    CMP #<2000
    BCC mm_bad
mm_ok:
    LDA #<2000          ; its end (after the 2000 bytes, at most 8 KB) -> TXT
    STA RA
    LDA #>2000
    STA RA+1
    JSR text
    LDX #<k_me
    LDY #>k_me
    JSR find
    BCC mm_bad
    LDA #40
    STA MINFO+4
    LDA #25
    STA MINFO+5
    JSR mcflag
    LDA #0
    STA DEF
    JSR colours
    JSR cells
    LDA #0
    STA SP
    STA SP+1
    JSR dst_start
    LDA #$FF
    JSR copy
    JSR col_start
    LDA #15
    JSR copy
    JMP done
mm_bad:
    JMP bad

; ------------------------------------------------------------------ a Level Editor project
; C = 0 when it is not one (no "kind":"lv-level"); else A = the result
level:
    LDA BUF+2           ; the manifest's length (a 32 bit number) -> MLEN, up to 8 KB and the file
    ORA BUF+3
    BNE lv_no
    LDA BUF
    STA MLEN
    LDA BUF+1
    STA MLEN+1
    CMP #>TXTMAX
    BCS lv_no
    SEC
    LDA RA              ; (FLEN - 12)
    SBC MLEN
    STA RA
    LDA RA+1
    SBC MLEN+1
    STA RA+1
    BCC lv_no
    LDA MLEN
    STA LN
    LDA MLEN+1
    STA LN+1
    ORA LN
    BEQ lv_no
    JSR text_ln
    LDX #<k_lv
    LDY #>k_lv
    JSR find
    BCS lv_yes
lv_no:
    CLC
    RTS
lv_yes:
    LDX #<k_w
    LDY #>k_w
    LDA #7
    JSR dim
    BCS lv_err
    STA LW
    LDX #<k_h
    LDY #>k_h
    LDA #11
    JSR dim
    BCS lv_err
    STA LH
    LDX #<k_base
    LDY #>k_base
    JSR findnum
    BCC lv_bad
    JSR lv_screens      ; NS = min(baseLength, FLEN) / 2000
    LDA #0              ; width = LW * 40, height = LH * 25
    LDX LW
lv_w:
    CLC
    ADC #40
    DEX
    BNE lv_w
    STA MINFO+4
    LDA #0
    LDX LH
lv_h:
    CLC
    ADC #25
    DEX
    BNE lv_h
    STA MINFO+5
    JSR mcflag
    LDA #1
    STA DEF
    JSR colours
    JSR lv_cells
    JSR cells
    JSR dst_start
    JSR col_start
    JSR compose
    JSR done
    SEC
    RTS
lv_bad:
    LDA #2
lv_err:
    SEC
    RTS

; the grid's width / height after the key X/Y, 1 to A - 1: C = 0 and A = it, else C = 1 and A = 2 / 3
dim:
    STA NEG
    JSR findnum
    LDA #2
    BCC dm_err
    LDA NV
    BEQ dm_err
    LDX NV+1
    BNE dm_big
    CMP NEG
    BCS dm_big
    CLC
    RTS
dm_big:
    LDA #3
dm_err:
    SEC
    RTS

; NS = min(NV, FLEN) / 2000 (at most 32)
lv_screens:
    LDA NV+1
    CMP FLEN+1
    BCC ls_min
    BNE ls_flen
    LDA NV
    CMP FLEN
    BCC ls_min
ls_flen:
    LDA FLEN
    STA NV
    LDA FLEN+1
    STA NV+1
ls_min:
    LDX #0
ls_div:
    SEC
    LDA NV
    SBC #<2000
    TAY
    LDA NV+1
    SBC #>2000
    BCC ls_done
    STA NV+1
    STY NV
    INX
    BNE ls_div
ls_done:
    STX NS
    RTS

; "cells":[a, b, -1, ...] -> CEL (LW * LH entries; $FF: none or not a screen)
lv_cells:
    LDX #63
    LDA #$FF
lc_clr:
    STA CEL,X
    DEX
    BPL lc_clr
    LDX #<k_cells
    LDY #>k_cells
    JSR find
    BCC lc_done
    LDA #0
    STA CI
lc_item:
    JSR tchar
    BCS lc_done
    CMP #$20            ; (spaces before it)
    BNE lc_nows
    JSR tnext
    JMP lc_item
lc_nows:
    CMP #$5D            ; ]
    BEQ lc_done
    LDX #0
    CMP #$2D            ; -
    BNE lc_pos
    INX
    JSR tnext
lc_pos:
    STX NEG
    JSR number
    BCC lc_skip
    LDA NEG
    BNE lc_skip
    LDA NV+1
    BNE lc_skip
    LDA NV
    CMP NS
    BCS lc_skip
    LDX CI
    CPX #64
    BCS lc_skip
    STA CEL,X
lc_skip:
    INC CI
lc_sep:                 ; to the next , (or the ])
    JSR tchar
    BCS lc_done
    CMP #$5D
    BEQ lc_done
    JSR tnext
    CMP #$2C
    BNE lc_sep
    JMP lc_item
lc_done:
    RTS

; the cells of the grid -> the map: for each, 25 rows of 40 characters and 40 colours
compose:
    LDA #0
    STA CI
    STA GX
    STA GY
cp_cell:
    LDX CI              ; SRC = its screen * 2000
    LDA CEL,X
    STA SCR
    LDA #0
    STA SRC
    STA SRC+1
    LDX SCR
    CPX #$FF
    BEQ cp_dst
    INX
cp_mul:
    DEX
    BEQ cp_dst
    CLC
    LDA SRC
    ADC #<2000
    STA SRC
    LDA SRC+1
    ADC #>2000
    STA SRC+1
    JMP cp_mul
cp_dst:
    LDA GY              ; DROW = GY * 25 * width + GX * 40
    STA T
    LDA #25
    STA T+1
    JSR mul8            ; T = GY * 25 (a byte)
    LDA T
    STA T+1
    LDA MINFO+4
    STA T
    JSR mul8            ; T = rows * width
    LDA T
    STA DROW
    LDA T+1
    STA DROW+1
    LDA GX
    STA T
    LDA #40
    STA T+1
    JSR mul8
    CLC
    LDA DROW
    ADC T
    STA DROW
    LDA DROW+1
    ADC T+1
    STA DROW+1
    LDA #25
    STA ROW
cp_row:
    LDA #40
    STA LN
    LDA #0
    STA LN+1
    LDA SCR             ; the characters
    CMP #$FF
    BEQ cp_fc
    LDA SRC
    STA RA
    LDA SRC+1
    STA RA+1
    JSR fetch
    JMP cp_pc
cp_fc:
    LDA #$20
    JSR fill40
cp_pc:
    JSR cp_ra
    JSR put
    LDA SCR             ; the colours
    CMP #$FF
    BEQ cp_fk
    CLC
    LDA SRC
    ADC #<1000
    STA RA
    LDA SRC+1
    ADC #>1000
    STA RA+1
    JSR fetch
    LDX #39
cp_and:
    LDA BUF,X
    AND #15
    STA BUF,X
    DEX
    BPL cp_and
    JMP cp_pk
cp_fk:
    LDA #14
    JSR fill40
cp_pk:
    JSR cp_ra
    CLC
    LDA RA
    ADC CN
    STA RA
    LDA RA+1
    ADC CN+1
    STA RA+1
    JSR put
    CLC                 ; the next row
    LDA SRC
    ADC #40
    STA SRC
    BCC cp_s
    INC SRC+1
cp_s:
    CLC
    LDA DROW
    ADC MINFO+4
    STA DROW
    BCC cp_d
    INC DROW+1
cp_d:
    DEC ROW
    BEQ far2
    JMP cp_row
far2:
    INC CI              ; the next cell
    INC GX
    LDA GX
    CMP LW
    BCC cp_next
    LDA #0
    STA GX
    INC GY
    LDA GY
    CMP LH
    BCS cp_done
cp_next:
    JMP cp_cell
cp_done:
    RTS

cp_ra:
    CLC
    LDA MDST
    ADC DROW
    STA RA
    LDA MDST+1
    ADC DROW+1
    STA RA+1
    RTS

fill40:
    LDX #39
f4_lp:
    STA BUF,X
    DEX
    BPL f4_lp
    RTS

; T (low) * T+1 -> T (16 bit)
mul8:
    LDA #0
    LDX #8
    LSR T
m8_lp:
    BCC m8_no
    CLC
    ADC T+1
m8_no:
    ROR A
    ROR T
    DEX
    BNE m8_lp
    STA T+1
    RTS

; ------------------------------------------------------------------ shared
; CN = width * height
cells:
    LDA MINFO+4
    STA T
    LDA MINFO+5
    STA T+1
    JSR mul8
    LDA T
    STA CN
    LDA T+1
    STA CN+1
    RTS

; the characters go to MDST (DP), the colours after them
dst_start:
    LDA MDST
    STA MINFO
    STA DP
    LDA MDST+1
    STA MINFO+1
    STA DP+1
    RTS
col_start:
    CLC
    LDA MDST
    ADC CN
    STA MINFO+2
    STA DP
    LDA MDST+1
    ADC CN+1
    STA MINFO+3
    STA DP+1
    RTS

; CN bytes of the file from SP -> the program at DP (AND A); SP and DP move on
copy:
    STA MASK
    LDA CN
    STA REM
    LDA CN+1
    STA REM+1
cy_lp:
    LDA REM
    ORA REM+1
    BNE far1
    JMP cy_done
far1:
    LDA #0              ; LN = min(256, REM)
    STA LN
    LDA #1
    STA LN+1
    LDA REM+1
    BNE cy_n
    LDA REM
    STA LN
    LDA #0
    STA LN+1
cy_n:
    LDA SP
    STA RA
    LDA SP+1
    STA RA+1
    JSR fetch
    LDA MASK
    CMP #$FF
    BEQ cy_put
    LDX #0
cy_and:
    LDA BUF,X
    AND MASK
    STA BUF,X
    INX
    BNE cy_and
cy_put:
    LDA DP
    STA RA
    LDA DP+1
    STA RA+1
    JSR put
    CLC
    LDA SP
    ADC LN
    STA SP
    LDA SP+1
    ADC LN+1
    STA SP+1
    CLC
    LDA DP
    ADC LN
    STA DP
    LDA DP+1
    ADC LN+1
    STA DP+1
    SEC
    LDA REM
    SBC LN
    STA REM
    LDA REM+1
    SBC LN+1
    STA REM+1
    JMP cy_lp
cy_done:
    RTS

; the background colours: "bgColor", "mc1Color", "mc2Color" (missing: 0, or 6, 5, 13 when DEF is 1)
colours:
    LDX #2
co_def:
    LDA #0
    LDY DEF
    BEQ co_set
    LDA co_lv,X
co_set:
    STA MINFO+7,X
    DEX
    BPL co_def
    LDA #2
    STA CI
co_key:
    LDX CI
    LDA co_kl,X
    LDY co_kh,X
    TAX
    JSR findnum
    BCC co_next
    LDA NV
    AND #15
    LDX CI
    STA MINFO+7,X
co_next:
    DEC CI
    BPL co_key
    RTS
co_kl:
    .byte <k_bg, <k_mc1, <k_mc2
co_kh:
    .byte >k_bg, >k_mc1, >k_mc2
co_lv:
    .byte 6, 5, 13

; MINFO+6 = 1 (colours), 3 with "multicolor":true
mcflag:
    LDX #<k_mc
    LDY #>k_mc
    JSR find
    LDA #0
    ROL A
    ASL A
    ORA #1
    STA MINFO+6
    RTS

; MSIZE = CN (+ CN with colours); A = 0
done:
    LDA CN
    STA MSIZE
    LDA CN+1
    STA MSIZE+1
    LDA MINFO+6
    AND #1
    BEQ dn_end
    ASL MSIZE
    ROL MSIZE+1
dn_end:
    LDA #0
    RTS

; ------------------------------------------------------------------ text
; the file from RA to its end, at most TXTMAX bytes of its end -> TXT; TEND
text:
    SEC
    LDA FLEN
    SBC RA
    STA LN
    LDA FLEN+1
    SBC RA+1
    STA LN+1
    CMP #>TXTMAX
    BCC text_ln
    SEC                 ; the last TXTMAX bytes
    LDA FLEN
    SBC #<TXTMAX
    STA RA
    LDA FLEN+1
    SBC #>TXTMAX
    STA RA+1
    LDA #<TXTMAX
    STA LN
    LDA #>TXTMAX
    STA LN+1
; LN bytes from RA -> TXT
text_ln:
    LDA #<TXT
    STA CA
    LDA #>TXT
    STA CA+1
    JSR fetch_ca
    CLC
    LDA #<TXT
    ADC LN
    STA TEND
    LDA #>TXT
    ADC LN+1
    STA TEND+1
    RTS

; find the key at X/Y (length, characters) in TXT: C = 1 and $FB after it, or C = 0
find:
    STX $FD
    STY $FE
    LDA #<TXT
    STA $FB
    LDA #>TXT
    STA $FC
    LDY #0
    LDA ($FD),Y
    STA KL
fd_pos:
    JSR tend
    BCS fd_no
    LDY #0
fd_cmp:
    LDA ($FB),Y
    INY
    CMP ($FD),Y
    BNE fd_next
    CPY KL
    BNE fd_cmp
    CLC
    LDA $FB
    ADC KL
    STA $FB
    BCC fd_yes
    INC $FC
fd_yes:
    SEC
    RTS
fd_next:
    INC $FB
    BNE fd_pos
    INC $FC
    JMP fd_pos
fd_no:
    CLC
    RTS

; C = 1 when $FB is at TEND or past it
tend:
    LDA $FC
    CMP TEND+1
    BNE te_r
    LDA $FB
    CMP TEND
te_r:
    RTS

; the character at $FB (C = 1: the end); tnext: past it
tchar:
    JSR tend
    BCS tc_r
    LDY #0
    LDA ($FB),Y
    CLC
tc_r:
    RTS
tnext:
    INC $FB
    BNE tn_r
    INC $FC
tn_r:
    RTS

; findnum: the number after the key X/Y; number: the number at $FB, after anything that is not a digit
; -> NV; C = 0 when there is none
findnum:
    JSR find
    BCC nm_r
number:
    LDA #0
    STA NV
    STA NV+1
nm_skip:
    JSR tchar
    BCS nm_none
    CMP #$30
    BCC nm_sk
    CMP #$3A
    BCC nm_dig
nm_sk:
    CMP #$2C            ; (a , or ] ends a cell's number)
    BEQ nm_none
    CMP #$5D
    BEQ nm_none
    JSR tnext
    JMP nm_skip
nm_dig:
    JSR tchar
    BCS nm_yes
    CMP #$30
    BCC nm_yes
    CMP #$3A
    BCS nm_yes
    AND #15
    PHA
    ASL NV              ; NV * 10
    ROL NV+1
    LDA NV
    LDX NV+1
    ASL NV
    ROL NV+1
    ASL NV
    ROL NV+1
    CLC
    ADC NV
    STA NV
    TXA
    ADC NV+1
    STA NV+1
    PLA
    CLC
    ADC NV
    STA NV
    BCC nm_n
    INC NV+1
nm_n:
    JSR tnext
    JMP nm_dig
nm_yes:
    SEC
    RTS
nm_none:
    CLC
nm_r:
    RTS

; ------------------------------------------------------------------ data
k_trail:
    .byte 8, $56, $41, $2D, $42, $49, $4E, $31, $21
k_lv:
    .byte 4, $22, $6C, $76, $2D
k_me:
    .byte 8, $22, $6D, $65, $2D, $6D, $61, $70, $22
k_w:
    .byte 3, $22, $77, $22
k_h:
    .byte 3, $22, $68, $22
k_base:
    .byte 12, $22, $62, $61, $73, $65, $4C, $65, $6E, $67, $74, $68, $22
k_cells:
    .byte 9, $22, $63, $65, $6C, $6C, $73, $22, $3A, $5B
k_mc:
    .byte 14, $22, $6D, $75, $6C, $74, $69, $63, $6F, $6C, $6F, $72, $22, $3A, $74
k_bg:
    .byte 8, $62, $67, $43, $6F, $6C, $6F, $72, $22
k_mc1:
    .byte 9, $6D, $63, $31, $43, $6F, $6C, $6F, $72, $22
k_mc2:
    .byte 9, $6D, $63, $32, $43, $6F, $6C, $6F, $72, $22
k_ubmp:
    .byte 4, $55, $42, $4D, $50
