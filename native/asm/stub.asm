; Ultimate Basic 64 (native) - the swapper at $CC00-$CFFF (programs built on the C64 leave it alone).
; The IDE copies it there at start. Every entry first saves $0002-$CFFF (the whole IDE) to REU bank 3,
; uses $0801+ for the job, then brings the IDE back with one REU fetch done at the entry's own stack
; depth (no JSR in flight), so the restored stack page holds the IDE's return address unchanged.
;   $CC00 run     - program from REU bank 2 to $0801, JSR $080D; RESTORE (NMI) comes back too
;   $CC03 savep   - save REU bank 2 $0801.. as a PRG
;   $CC06 loadf   - read a SEQ file into REU bank 4 at $0801..; RES = length
;   $CC09 saves   - write REU bank 4 $0801.. (LEN bytes) to a SEQ file
;   $CC0C comp    - the compiler (REU bank 5, LEN bytes) to $0801, JSR $080D; its result block
;                   $A7E0-$A7FF goes to REU bank 7 $FFE0 (the IDE fetches it after the restore)
;   $CC0F loadc   - LOAD the PRG named in NAMEBUF to $0801 and keep it in REU bank SBANK (at S_XHI * 256 + 1); RES = length
; Results (written after the restore): RES_LO/RES_HI, RES_ERR (1 = error, code in RES_LO).

NAMEBUF = $02A7          ; file name (with ",S,R" / ",S,W")
NAMELEN = $02C0
DEV     = $02C1
LEN     = $02C2          ; 2 bytes: bytes to move / save
RES_LO  = $02C4
RES_HI  = $02C5
RES_ERR = $02C6
SAVSP   = $02C7
SBANK   = $02C8          ; loadc: the REU bank that keeps the file
PTR     = $FB
CNT     = $FD

* = $CC00
    JMP run
    JMP savep
    JMP loadf
    JMP saves
    JMP comp
    JMP loadc
nmi_ignore:
    RTI                  ; $CC0C: the IDE's NMI vector (RESTORE does nothing)

; stash (A = $90) / fetch (A = $91) LEN bytes between $0801 and REU bank X, offset $0801
xfer:
    STX $DF06
    LDX #$01
    STX $DF02
    STX $DF04
    LDX #$08
    STX $DF03
    LDX #$08             ; REU address hi: S_XHI, the IDE changes it around a loadc
    STX $DF05
    LDX LEN
    STX $DF07
    LDX LEN+1
    STX $DF08
    STA $DF01
    RTS

; snap: save $0002-$CFFF to REU bank 3 and return (V = 1).
; back: bring the IDE back from bank 3 (X, Y and C are the results; V = 0) and return to it. The fetch
; runs with SP where the entry left it, so the stack page comes back with the IDE's return address.
snap:
    BIT $CC00            ; the JMP opcode $4C has bit 6 set: V = 1
    LDA #$90
    BNE swap
back:
    CLV
    LDA #$91
swap:
    STA swc+1
    LDA #$02
    STA $DF02
    STA $DF04
    LDA #$00
    STA $DF03
    STA $DF05
    LDA #$03
    STA $DF06
    LDA #$FE
    STA $DF07
    LDA #$CF
    STA $DF08
swc:
    LDA #$90
    STA $DF01
    BVC restored
    RTS
restored:
    STX RES_LO
    STY RES_HI
    LDA #0
    ROL
    STA RES_ERR
    CLI
    RTS

setnam:
    LDA NAMELEN
    LDX #<NAMEBUF
    LDY #>NAMEBUF
    JMP $FFBD

run:
    TSX
    STX SAVSP
    JSR snap
    LDA #$91
    LDX #2
    JSR xfer
    SEI
    LDA #<run_nmi
    STA $0318
    LDA #>run_nmi
    STA $0319
    LDA #$37
    STA $01
    CLI
    JSR $080D
    LDA #$37             ; the program ended: wait for a key so its screen can be read
    STA $01
    CLI
    LDA #0
    STA $C6
run_key:
    JSR $FFE4
    BEQ run_key
run_back:
    LDX SAVSP
    TXS
    SEI
    LDA #$37
    STA $01
    LDA #0
    STA $D01A
    STA $D015
    LDX #$18
run_sid:
    STA $D400,X
    DEX
    BPL run_sid
    JSR $FDA3            ; IOINIT: CIAs (keyboard, timer IRQ), VIC bank
    CLC
    JMP back
run_nmi:
    JMP run_back

savep:
    TSX
    STX SAVSP
    JSR snap
    LDA #$91
    LDX #2
    JSR xfer
    JSR setnam
    LDA #1
    LDX DEV
    LDY #0
    JSR $FFBA
    LDA #$01
    STA PTR
    LDA #$08
    STA PTR+1
    CLC
    LDA #$01
    ADC LEN
    TAX
    LDA #$08
    ADC LEN+1
    TAY
    LDA #PTR
    JSR $FFD8
    TAX
    JMP back

loadf:
    TSX
    STX SAVSP
    JSR snap
    JSR open2
    BCS lf_err
    LDX #2
    JSR $FFC6            ; CHKIN
    BCS lf_err
lf_byte:
    JSR $FFCF
    LDY #0
    STA (PTR),Y
    INC PTR
    BNE lf_st
    INC PTR+1
lf_st:
    LDA PTR+1
    CMP #$CC
    BCS lf_end
    LDA $90
    BEQ lf_byte
lf_end:
    JSR close2
    LDA $90
    AND #$BF
    BNE lf_err
    SEC
    LDA PTR
    SBC #$01
    STA LEN
    TAX
    LDA PTR+1
    SBC #$08
    STA LEN+1
    TAY
    LDA #$90
    STX CNT
    LDX #4
    JSR xfer
    LDX CNT
    CLC
    JMP back
lf_err:
    PHA
    JSR close2
    PLA
    TAX
    SEC
    JMP back

saves:
    TSX
    STX SAVSP
    JSR snap
    LDA #$91
    LDX #4
    JSR xfer
    JSR open2
    BCS lf_err
    LDX #2
    JSR $FFC9            ; CHKOUT
    BCS lf_err
sv_byte:
    LDA LEN
    ORA LEN+1
    BEQ sv_end
    LDY #0
    LDA (PTR),Y
    JSR $FFD2
    INC PTR
    BNE sv_cnt
    INC PTR+1
sv_cnt:
    LDA LEN
    BNE sv_lo
    DEC LEN+1
sv_lo:
    DEC LEN
    JMP sv_byte
sv_end:
    JSR close2
    LDX #0
    CLC
    JMP back

; OPEN 2,DEV,2,name ; PTR = $0801
open2:
    LDA #$01
    STA PTR
    LDA #$08
    STA PTR+1
    JSR setnam
    LDA #2
    LDX DEV
    LDY #2
    JSR $FFBA
    JMP $FFC0

close2:
    JSR $FFCC
    LDA #2
    JMP $FFC3

comp:
    TSX
    STX SAVSP
    JSR snap
    LDA #$91
    LDX #5
    JSR xfer
    LDA #$36
    STA $01
    JSR $080D
    LDA #$36             ; (an Ultimate Basic program may end with the BASIC ROM banked in)
    STA $01
    LDA #$E0             ; result block -> REU bank 7 $FFE0
    STA $DF02
    STA $DF04
    LDA #$A7
    STA $DF03
    LDA #$FF
    STA $DF05
    LDA #7
    STA $DF06
    LDA #32
    STA $DF07
    LDA #0
    STA $DF08
    LDA #$90
    STA $DF01
    LDX SAVSP
    TXS
    LDX #0
    CLC
    JMP back

loadc:
    TSX
    STX SAVSP
    JSR snap
    JSR setnam
    LDA #1
    LDX DEV
    LDY #0
    JSR $FFBA
    LDA #0
    LDX #$01
    LDY #$08
    JSR $FFD5            ; LOAD to $0801
    BCS lc_err
    SEC
    TXA
    SBC #$01
    STA LEN
    TYA
    SBC #$08
    STA LEN+1
    LDA #$90
    LDX SBANK
    JSR xfer
    LDX LEN
    LDY LEN+1
    CLC
    JMP back
lc_err:
    TAX
    SEC
    JMP back
