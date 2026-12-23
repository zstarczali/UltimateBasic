# NUltimate Basic

Current version: **1.8.0** (1.8.0 = BASIC spellings, keywords as names, whole-program checks, local variables, struct variables, `option integer`, `string * n` (see *Names, spellings, checks*), string results of `fn`, `bye` keeps the screen; 1.7.1 = music keeps the KERNAL interrupt (`JMP $EA31`, stop / pause restore `$0314`), inline-asm `(label),y` size fix, upper-case file names (`file_name_byte`), `save` names in PETSCII; 1.7.0 = `upic` pictures for the C64 Ultimate at 64 MHz (`compiler/upic.rs`), arrays behind code at `$C000` (`array_clash`); 1.6.9 = `let` as an alias of `var` (lexer `"let" => Token::Var`); 1.6.8 = `sprite multicolor` alias of `sprite multi`, compile errors (`check_errors`) for a non-constant / out-of-range sprite number (`sprite_const_id`, was a panic) and for an inline-asm branch out of range / undefined label (`assemble_inline_checked`); 1.6.7 = `palette` for the Ultimate 64 palette (`compiler/u64pal.rs`), struct defaults / nested types / struct parameters, `option strings`, byte-overflow warnings, 16-bit signed division, `$` literals over `$FFFF`; 1.6.6 = `PRINT USING` (`parse_using_format`, `f_using`), string `<` `>` (`Helper::Order`), float `RND` / `MOD`, floats in IRQ/NMI handlers (`emit_flt_handler_state`), on-demand float runtime (`float_lib::prune`), unsigned 32768-65535 literals in float statements (`stmt_is_real`), 16-bit / signed `mod` (`emit_word_mod`), arithmetic `shr`, opt-in `--basic-print`; 1.6.5 = 16-bit address expressions: `eval_addr16` / `split_const_plus_byte` in codegen.rs used by peek/poke/peek16/poke16/fill/memcopy/drawmem/save/reu, `const + byte` → `LDA/STA base,Y`; 1.6.4 = SINGLE/DOUBLE real 5-byte floating point (`codegen/float.rs` codegen, `codegen/float_lib.rs` runtime assembled by `codegen/rtasm.rs`), variables spilled to RAM when zero page runs out (`compiler/spill.rs`), 12 KB arrays at `$A000-$CFFF` with BASIC banked out, `%` binary literals, unary-minus precedence fix; 1.6.3 = QBasic-style syntax: `dim … as …` scalars and arrays of every type, `function`/`sub` with `as` types, return-by-name, `end sub`/`end if`, bare sub calls, `print a; b`, ELSEIF / DO-LOOP / WHILE-WEND / SELECT CASE, runtime strings (`codegen/strings.rs`), signed INTEGER, 16-bit for loops, recursion check; deferred work in `ROADMAP.md`; 1.6.2 = `tune` instrument modulation: `imod` / `ifilt` / `igate` / `itab`, frame-based player in `compiler/tune.rs`; 1.6.1 = `map view` smooth scrolling, `compiler/map_view.rs`, `map load` of Level Editor projects and to an address; 1.6.0 = optimised 6502 codegen, `codegen/opt.rs`; release notes in `whatnews.txt`, user docs in `README.md` / `MANUAL.md`).

A custom BASIC-like language compiler targeting the Commodore 64 and Commodore 64 Ultimate. Produces `.prg` files runnable in VICE or on real hardware.

## Build & Run

```bash
cargo build --release
cargo test
ub build demo.ub -o demo.prg
ub build demo.ub --debug       # also generate .sym, .dbg and .vs debugger files
ub build demo.ub --asm         # also generate a readable 6502 codegen listing
ub build demo.ub --d64 disk.d64
ub build demo.ub --d64          # auto: demo.d64
ub build demo.ub --d64 disk.d64 --add music.prg --add loader.prg
```

## IMPORTANT: regenerate MANUAL.pdf whenever MANUAL.md changes

`MANUAL.pdf` is committed and copied as-is into the release packages (`package.yml`); nothing
rebuilds it. **Every change to `MANUAL.md` must be followed by regenerating `MANUAL.pdf`** and
both files go into the same commit; the same goes for `README.md` / `README.pdf`. The PDFs are printed
by a headless Edge / Chrome (Markdown → HTML by `marked` through `npx`, style: `pdf.css`), no Docker needed:

```bash
node scripts/make-pdf.mjs              # MANUAL.pdf and README.pdf, a few seconds
node scripts/make-pdf.mjs MANUAL.md    # only one; BROWSER=<path> picks the browser
```

## Project Structure

```
src/
  lib.rs               – public API: compile()
  main.rs              – CLI entry point
  compiler/
    mod.rs             – compile() + CompileOptions + CompileResult
    lexer.rs           – tokeniser  (Lexer → Vec<Token>)
    parser.rs          – AST builder (Parser → Vec<Stmt>)
    ast.rs             – Expr, Stmt, BinOp, ColorTarget, VarType enums
    codegen.rs         – 6502 code generator (Codegen)
    codegen/opt.rs     – optimised paths: conditions, operands, mul/div, arrays, for, A-reuse
    codegen/strings.rs – runtime strings: concat, left$/right$/mid$, number↔text, compare, input conversion
    codegen/float.rs   – SINGLE/DOUBLE codegen: typing (is_real_expr), eval into FAC, hooks into the integer paths
    codegen/float_lib.rs – floating-point runtime (6502 assembly source, MFLPT format) + to_mflpt/from_mflpt
    codegen/rtasm.rs   – strict two-pass 6502 assembler used for the float runtime
    u64pal.rs          – Ultimate 64 palette: UCI routine + palette-file reader (`palette`)
    upic.rs            – `upic` pictures: file formats, the $1000-$BFFF block; upic/driver.asm → driver.bin (built with VMA)
    scopes.rs          – local variables of sub / fn: renames tokens to `routine@name`, `global.x`, scope warnings
    soft_words.rs      – keywords as names (`soften`, run at the end of `Lexer::tokenize`)
    check.rs           – whole-program checks on the AST: arguments, duplicates, types of assignments
    spill.rs           – which variables move to RAM when zero page runs out (SpillPlan)
examples/
  features.ub          – original feature demo
  new_features.ub      – arrays, word vars, sub params, string vars demo
  array2d_demo.ub      – multi-dimensional (2D) byte/word arrays, row-major indexing
  bitmap_demo.ub       – 320×200 bitmap, plot, circle, line
  block_demo.ub        – 80×50 block graphics, plot4, circle4, graphics on block
  joystick_demo.ub     – joystick reading, sprite movement
  mux_demo.ub          – raster sprite multiplexer (3 windows × 8 sprites)
  orbit_demo.ub        – 24-sprite orbit with pulsating radius
  plasma_demo.ub       – plasma-effect bitmap with raster bar animation
  sprite_data.ub       – sprdef shape data (included by other demos)
  sprite_mux_orbit.ub  – 24-sprite orbit with sprdef + precomputed positions
  sprite_orbit_demo.ub – 8 hardware sprites in circular orbit via sin/cos
  reu_bitmap_demo.ub   – REU stash/fetch with full-width (0-319) bitmap graphics
  cube_demo.ub         – tumbling 3D wireframe cube, double-buffered (graphics on double + flip)
  wide_x_demo.ub       – verifies plot/line/circle/rect reach X 256-319 (full 320 width)
  tenprint.ub          – 5 TENPRINT maze implementations with menu; demos lowercase charset mode
  text_scroll_demo.ub – hardware horizontal fine scroll text scroller
  fn_demo.ub          – text scroller rewritten with fn + typed string params
  function_demo.ub    – fn return value demo (square, add, max, clamp)
  dim_demo.ub         – DIM … AS … scalars and arrays (integer, string, double)
  qbasic_demo.ub      – QBasic-style FUNCTION / SUB / IF-ELSEIF / DO-LOOP / SELECT CASE / strings / signed INTEGER
  float_demo.ub       – SINGLE / DOUBLE floating point: ^, SQR, SIN, ATN, EXP, LOG, FOR STEP 0.5, AS DOUBLE function
  upic_demo.ub – UPIC picture (64 MHz C64 Ultimate)
  u64_palette_demo.ub – Ultimate 64 palette: palette "file.vpl", run-time fade, palette reset
```

## Architecture

```
.ub source
  → Lexer::tokenize()  → Vec<Token>
  → Parser::parse()    → Vec<Stmt>
  → Codegen::compile() → Vec<u8>  (raw machine code)
  → mod.rs             → PRG = BASIC stub + machine code
```

### Two-Pass Compilation

1. **Pass 1** – every statement except `SubDef` / `FnDef` → main program body
2. `RTS` — end of main program  
3. **Pass 2** – only `SubDef` / `FnDef` statements → subroutines/functions appended after main

Sub bodies are never executed at startup. Forward references (`Call` to an
unknown name, `Goto` to an unknown label) are recorded and patched by
`patch_forward_refs()` at the end.

### Pre-Scan

Before either pass, `pre_scan()` walks the AST to:
- Allocate zero-page slots for every subroutine's and function's parameters
- Register arrays and assign their base addresses (`$C000+`)
- Allocate a 2-byte ZP return-value slot (`fn_ret_zp`) if any `fn` has a `: word` or `: float` return type

### Zero Page Layout

| Range | Purpose |
|---|---|
| `$00–$01` | CPU I/O port — never touch |
| `$02–$4F` | **Permanent**: variables, loop counters, for-limit/step, sub params (`perm_zp`) |
| `$50–$7F` | **Scratch**: expression evaluation, reset before each statement (`tmp_zp`) |
| `$FB` | RNG seed (LCG) |
| `$FC–$FD` | `fn_ret_zp` (2 bytes, if word/float fn present), else free |
| `$FE` | free |

`tmp_zp` is reset to `$50` at the start of every statement in `gen_stmts()`.
This prevents zero-page overflow into the KERNAL area (`$7A–$7B` = BASIC
current-line pointer).

### PRG Format

```
[01 08]            – load address header ($0801)
[0B 08][0A 00]     – BASIC line link ($080B), line number 10
[9E]               – SYS token
[32 30 36 31]      – "2061" (= $080D decimal)
[00][00 00]        – end of BASIC program
<machine code>     – loaded at $080D
```

### Array Storage

Arrays (`var a = array(N)`) are allocated from `$C000` upward — free RAM on
the C64 with no ROM overlay when no cartridge is present. All arrays are **zeroed
at program entry** (`emit_zero_arrays`, one shared loop over the whole array region),
because C64 RAM powers up with a garbage pattern.


1.6.4: when arrays (+ paint stack, spill homes, float slots) need more than 4 KB, `pre_scan`
starts the area at `$A000` (`basic_rom_out`): `emit_basic_rom(false)` at program start,
`emit_basic_rom(true)` before every return to BASIC (`end`, `bye`, `chain`, final RTS). The
test CPU models `$01` (reads of `$A000-$BFFF` give `$AA` while BASIC is visible) and asserts
that BASIC is visible at the final RTS. `collect_array_decls` also finds arrays inside
subs / blocks (they used to overlap at `$C000`).

### Floating point (1.6.4)

`VarType::Real` / `RealArray` (parser: `as single|double`). `pre_scan`: `program_uses_reals`
(Debug-text scan) allocates the runtime's 2-byte ZP pointer `flt_zp`; `scan_reals` finds typed
real vars, untyped `var x = <real expr>`, `AS DOUBLE` fn results (`real_fns`) and params
(`real_params`, no ZP slot: `sub_params` entry `(0, Some(Real))`); `place_reals` gives them
5-byte slots after the arrays (`real_range`, zeroed with the arrays). Codegen hooks (all no-ops
when `flt_zp` is None, so programs without floats compile byte-identically): `gen_real_stmt`
at the top of `gen_stmt_inner`, `real_eval_byte` / `real_eval_word` at the top of `eval_expr` /
`eval_expr_word` / `gen_word_assign` (round via `f_rndu16`), `real_print`, `real_number_text`
(strings), `real_param_store`, real compare arms in `gen_cond_jump`. `is_real_expr`: real
var/array/fn, `^`, real builtins, decimal literals once floats are on. `eval_real` leaves the
value in FAC (simple right operands straight from memory, else `f_push` / `f_*p`). Runtime calls
are `JSR` patched in `emit_float_runtime` (appended before `patch_forward_refs`; only the
chunks reached from the called entries are assembled — `float_runtime_for` / `prune`); constants are
pooled 5-byte MFLPT after it. Parser: `Token::FixedLit(q88, exact, real_only)`, `Token::Caret`,
`parse_power`; constant folding only folds exact results within i16 (`7/2`, `300*300` stay
BinOps; `ast::fold_int` gives integer contexts the old wrapped value). A 32768-65535 literal (`Token::Addr`) in a
statement that `Parser::stmt_is_real` (SINGLE/DOUBLE name from `pre_scan_real_names`, `^`, real-only
literal, float builtin) becomes `FixedLit(_, v, true)`; elsewhere it stays `Number(v as i16)`.
IRQ/NMI handler subs that reach floating point save/restore the runtime state (`flt_handler_hook`,
`emit_flt_handler_state`); the test CPU simulates IRQs with `Cpu::irq()` (`JMP $EA81` returns).
`rnd`/`rnd()` in a float statement → `FnCall("rnd")` → `f_rnd` (0 <= x < 1); `mod` with a real operand →
`f_mod`/`f_modp` (fmod: `a - b*fix(a/b)`, `x mod 0 = x`).
`print using "fmt"; …`: `Parser::parse_print_using` / `parse_using_format` lower it to `Stmt::Print` text and
string fields (`left$(v + spaces, w)`) plus `Stmt::PrintUsingNum` → `f_using` (A positions, X decimals, Y flags
1 comma / 2 plus / 4 trailing minus / 8 point; text in `ubuf`).
---

## Language Reference

### Compile-time flags

```bash
ub build foo.ub --explicit    # require :type on every var / sub-param / fn-param
```

`--basic-print` (or a line `option basic print` in the source) switches PRINT to C64 BASIC
spacing: a number prints with a leading space (or its `-`) and a trailing space (`print 5` →
` 5 `), a `,` between items moves to the next 10-column zone (KERNAL PLOT read, then spaces),
and a trailing `,` keeps the line. Strings, `spc`/`tab`/`hex`/`bin`/`dec`/`chr$`/`str$` print as
before; without the flag nothing changes. Implementation: `Parser::take_option_directives`,
`Expr::PrintZone` (parser, for `,`), `Codegen::print_basic_item` (number text via the string
engine's `emit_number_text`; constants at compile time); `CompileOptions::basic_print`.

`STR$` with BASIC spacing is the C64 text (`" 7"`, `"-42"`, `emit_basic_strn`); without it a byte
keeps `"007"`. `option strings n[, m]` sets the string variable / array element length
(`SourceOptions` → `Codegen::set_source_options`: `str_cap`, `str_slot`).

Warnings: `CompileResult::warnings` (CLI prints them, never fatal) — `check_byte_overflow` in
`gen_stmt`: a byte variable given a constant outside -128..255 or an expression with one.

`END` in a QBasic routine: lexer `Token::EndRoutine` (`end sub|function`) / `Token::EndBlock`
(`end if|select`, `wend`) are `End` for the grammar (`Parser::token_at`); in a routine closed by
`EndRoutine` (`qb_routine`) a bare `end` alone on its line is `EndProgramMark` → `EndProgram`.
`END` / `bye` inside any routine restore the entry SP first (`exit_sp_zp`, saved with `TSX`).

`--explicit` is a CLI flag (not a source-level keyword). When passed to `ub build`,
the parser refuses `var name = expr` and `sub foo(a, b)` / `fn foo(a, b)` without
explicit `: int|word|float|string` annotations. Arrays (`array(N)`, `array_word(N)`)
and `const NAME = value` are unaffected — their type is implicit in the declaration
form.

### Variables and Constants

```basic
var x = 10               # 8-bit integer (default)
var ptr: word = $0400    # 16-bit (two ZP bytes, lo/hi)
var f: float = 3.5       # Q8.8 fixed-point (hi=integer, lo=fraction)
var msg = "HELLO"        # string (inferred from literal)
var s: string = "TEXT"   # string (explicit type)
var scores = array(10)   # byte array, 10 elements at $C000+
var moments  = array_word(8) # word array, 8 word elements at $C000+
const SCRADDR = $0400    # compile-time constant (substituted inline)
let y = 5                # `let` = `var` (lexer: "let" => Token::Var)
```

All keywords and identifiers are **case-insensitive**. The lexer lowercases everything;
most keywords can be declared as names, too (`soft_words.rs`; structural words cannot).

**Types**

| Type | Width | Notes |
|---|---|---|
| `int` | 8-bit | default for numeric vars |
| `word` | 16-bit | two ZP bytes; usable as address in `poke`/`peek` |
| `float` | 16-bit Q8.8 | hi byte = integer part (0–255), lo byte = fraction |
| `string` | pointer | ZP pair → null-terminated PETSCII in code segment |
| `array(N)` | N bytes | byte elements; lives at `$C000+`, not ZP |
| `array_word(N)` | N×2 bytes | word (16-bit) elements; lives at `$C000+`, not ZP |
| `array(R, C, …)` | ∏dims bytes | multi-dimensional (row-major); index `arr[r, c]` |
| `array_word(R, C, …)` | ∏dims×2 bytes | multi-dimensional word array (row-major) |

#### BASIC-style declarations: `dim … as …`

`dim name as type` is an alternative spelling of `var name: type` — same storage, same code:

```basic
DIM kor AS INTEGER          # signed 16-bit, starts at 0
DIM nev AS STRING           # string, starts as ""
DIM fizetes AS DOUBLE       # 5-byte floating point, starts at 0
DIM x, y AS BYTE            # several names, all get the type
DIM pont AS INTEGER = 1000, cim AS STRING = "C64"   # initializers, mixed types
```

| `as …` | Ultimate Basic type |
|---|---|
| `byte`, `int` | `int` (8-bit, 0–255) |
| `integer` | signed 16-bit (−32768 … 32767) — QBasic INTEGER |
| `word` | `word` (unsigned 16-bit, 0–65535) |
| `single`, `double` | `VarType::Real` — 5-byte floating point in RAM (1.6.4) |
| `float` | `float` (Q8.8 — 0–255.99) |
| `string` | `string` |

- Without `= value`, numbers start at 0 and strings at `""`.
- `dim a, b as integer` gives **both** names the type (VB.NET style, not QBasic).
  Only a single name may have an initializer.
- `as` and the BASIC type names are context words, not reserved — they remain usable as names.
- `dim p as TName` / `dim t(9) as TName` (structs) and `string * n` work since 1.8.0; `as long` is an error.
- With `--explicit`, a `dim` without `as` is an error.
- String assignment has value semantics: `s = "TEXT"` points at the literal, `t = s` and
  computed values are copied into `t`'s own buffer (see *Strings at runtime*). Before
  1.6.3, `s = "TEXT"` after the declaration stored a garbage byte into the pointer.

#### Arrays with `dim`: `dim name(u1, u2, …) as type`

```basic
DIM tabla(2, 3) AS INTEGER     ' 3 × 4 elements: tabla(0..2, 0..3)
DIM kocka(1, 2, 3) AS BYTE     ' any number of dimensions
DIM ar(9) AS DOUBLE            ' 10 floating-point values (RealArray, 5 bytes each)
DIM nevek(4) AS STRING         ' 5 strings, all start as ""
DIM v(9)                       ' no AS → byte array

tabla(2, 3) = 999              ' QBasic-style index with ( )
tabla[2, 3] = 999              ' … or the usual [ ]
nevek(0) = "ZSOLT"
PRINT tabla(2, 3); " "; nevek(0); " "; ar(1)
```

- Every bound is the **highest index** (BASIC rule): `dim t(2, 3)` has 3 × 4 elements.
  (`var t = array(3, 4)` takes element counts — same array.)
- Element types: `byte`/`int` → 1 byte, `integer` (signed) / `word` → 2 bytes,
  `float` → 2-byte Q8.8, `single`/`double` → 5-byte float, `string` → 2-byte pointer. Bounds
  must be compile-time constants; arrays live in `$C000-$CFFF`, or `$A000-$CFFF` (12 KB, BASIC
  ROM banked out) when they need more than 4 KB (checked).
- String-array elements start as `""`; `nevek(i) = "TEXT"` / `= s` / `= a + b`,
  `n = nevek(i)`, printing, `+`, passing to a `string` parameter and `input nevek(i)` all
  work (non-literal values are copied into a 31-character slot per element).
- `name(i)` indexing also works for arrays declared with `var a = array(…)`.
- One array per `dim` group: `dim a(3) as byte, n as integer` is fine,
  `dim n, a(3) as integer` is an error. No initializer — use `data name: …`.

Implementation: `Parser::parse_dim_array` (bounds + 1 → `array_dims`, size check) lowers to
`VarDecl` with `Array` / `WordArray` / `FloatArray` / `StrArray`; `paren_index_to_brackets`
rewrites `name(` … `)` to `[` … `]` for names in `array_names` (pre-scanned from `dim x(` and
`var x = array…`). Codegen keeps float/string arrays as word arrays (`word_arrays`) plus
`float_arrays` / `str_arrays`: print (`print_fixed` / `print_str_via_ptr`), int-literal →
Q8.8 promotion, string literal → `emit_inline_string` address, `emit_str_array_fill` points all
elements at a shared `""`. Word-array elements now print as 16-bit and load both bytes in
`eval_expr_word` (both broken before). Tests: `dim_arrays_all_types`,
`word_array_print_and_arithmetic`, `string_array_elements_as_values`.

Implementation: `Token::Dim` (lexer); `Parser::parse_dim` lowers to `Stmt::VarDecl`. Extra
names are handled by splicing synthetic `dim` tokens back into the token stream (`dim a, b as T`
→ `dim a as T dim b as T`; a trailing `, c as U` comma is rewritten to `dim`), so every block
parser sees ordinary statements. `pre_scan_var_decls` registers every name after `dim` / a
top-level comma. Tests: `dim_*` and `string_var_reassignment` in `tests/codegen_semantics.rs`.

### Arithmetic & Bitwise

```basic
x = x + 1
y = a * b - c / 2
r = x mod 3              # 8-bit modulo (remainder); result 0–(divisor-1)
z = x and 15             # bitwise AND  ($25 AND zp)
w = a or b               # bitwise OR   ($05 ORA zp)
v = a xor b              # bitwise XOR  ($45 EOR zp)
m = x shl 3              # shift left 3 bits (unrolled ASL loop)
n = x shr 2              # shift right 2 bits (unrolled LSR loop)
```

`and` / `or` / `xor` / `shl` / `shr` are **bitwise**, consistent with C64 BASIC convention.
`not x` is **logical NOT** (0 → 1, non-zero → 0) — for bitwise complement use `x xor 255`.
`*` by a constant is shifts / shift-add (`x * 8` → 3× `ASL`), otherwise a ≤8-round shift-add loop.
`/` and `mod` by a power of two are `LSR` / `AND #(n-1)`, otherwise an 8-round shift-subtract
loop (no longer proportional to the quotient). With a word / INTEGER operand (or a negative
constant) `mod` is a 16-bit remainder with the sign of the dividend (`-7 mod 3` = -1,
`emit_word_divmod`; `/` with a 16-bit / signed / negative divisor uses the same 16÷16 routine,
`div_needs_16`; sign = xor of the operand signs), and `shr` of an INTEGER is arithmetic (`-8 shr 1` = -4, `emit_shr_hi`). Division by zero is defined: `x / 0 = 255`,
`x mod 0 = x` (it hung before 1.6.0).

### Increment / Decrement

```basic
inc x                    # x = x + 1  (INC zp — single 6502 instruction)
dec x                    # x = x - 1  (DEC zp — single 6502 instruction)
```

For `word` variables, 16-bit carry is handled automatically:
- `inc`: `INC lo; BNE skip; INC hi` — wraps correctly through 0→1 in the high byte
- `dec`: `LDA lo; BNE skip; DEC hi; DEC lo` — borrows correctly from the high byte

### Compound Assignments

```basic
x += 5                   # x = x + 5
x -= 3                   # x = x - 3
x *= 2                   # x = x * 2
x /= 4                   # x = x / 4
x and= 15                # x = x and 15   (bitwise AND)
x or= 64                 # x = x or 64    (bitwise OR)
x xor= 255               # x = x xor 255  (bitwise XOR)
x shl= 2                 # x = x shl 2    (shift left)
x shr= 1                 # x = x shr 1    (shift right)
```

All compound assignments generate the same code as the expanded form. They are syntax sugar only; any valid expression is accepted on the right side.

### Comparison

```basic
if x == 10 then
if x != 0 then
if x < 5 then
if x >= 20 then
```

Comparisons return 1 (true) or 0 (false) in the accumulator.

### Print

```basic
print "HELLO"
print x
print x, y, "text"            # any mix of vars, numbers, strings
print "Score: ", score, "!"
print                          # blank line (newline only)

# Spacing / cursor control in print
print spc(5)                  # print 5 space characters
print tab(20), "VALUE"        # move cursor to column 20, then print
print "A", spc(3), "B"        # mix freely with other print args

# String concatenation with +
print "Hello " + "World"      # compile-time fold → single literal
print s1 + s2                 # runtime: prints s1 then s2 (no alloc)
print "Name: " + name         # literal + string var
print "Score: " + n           # string literal + numeric var
print n, " items" + " left"   # mixed — works in any order
```

`spc(n)` emits n space characters (`$20`) via CHROUT. If n = 0, nothing is printed.
`tab(n)` moves the cursor to absolute column n using KERNAL PLOT (`$FFF0`); column n is 0-based (0–39).

String `+` in a **print context**:
- `StringLit + StringLit` → folded at **compile time** to one literal (zero extra code)
- Any operand containing a string var → both sides printed **sequentially** at runtime
- `num + num` → still performs **numeric addition** (prints the sum)

### Branching

```basic
if x == 1 then
  print "YES"
else
  print "NO"
end
```

### Select / Case

```basic
select x
  case 1:
    print "ONE"
  case 2:
    print "TWO"
  else:
    print "OTHER"
end
```

`select expr` evaluates the expression once and compares it against each `case` value in order. The first matching case body is executed and control jumps to after `end` (subsequent cases are skipped). The optional `else:` body runs if no case matches. Any number of `case` arms is supported; `else:` must come last. All values must be 8-bit (0–255).

### Loops

```basic
loop 5               # counted loop (5 iterations)
  print "HI"
end

loop                 # infinite loop
  x = x + 1
  if x == 5 then continue end  # skip to next iteration
  if x == 100 then break end
end

for i = 1 to 10      # for..next (preferred syntax)
  if i == 5 then continue end  # skip to increment step
  print i
next

for i = 0 to 20 step 2
  print i
next i               # variable name after 'next' is optional

for i = 10 to 1 step -1   # counting down: negative constant step is supported
  print i
next

for i = 20 to 0 step -2   # terminates correctly at 0 (11 iterations) — no infinite loop
  print i
next
# note: `for i = 10 to 1` (no step) is a compile-time error — use `step -1` explicitly.
# Codegen (opt.rs gen_for_loop): rotated loop — `JMP test` (omitted when constant
# bounds guarantee a first pass), body, `var += step`, test at the bottom branching
# back to the body. The step exits on 8-bit wrap-around in both directions
# (`INC/BEQ`, `ADC/BCS` up; `LDA/BEQ/DEC`, `SBC/BCC` down), so `for i = 0 to 255`
# runs 256 times and stops. Constant limits/steps are immediates (no ZP); a
# non-constant limit/step is snapshotted once in permanent ZP. Non-constant
# `step` is treated as positive.

loop i = 1 to 10     # legacy syntax — still works, identical code
  print i
end

while x < 100
  x = x + 1
end

repeat               # do-while: body executes at least once
  x = x + 1
until x == 100       # loop back if condition is false, exit when true
```

### Labels and Goto

```basic
label main_loop
  x = x + 1
  if x < 10 then goto main_loop end
```

Forward `goto` (label defined later) is supported via patch-on-emit.

### Subroutines

```basic
sub greet()
  print "HELLO!"
end

sub set_color(col)
  color border col
  color text   col
end

sub add(a, b)
  var result = a + b
  print result
end

call greet           # call keyword
greet()              # or bare name with parens
set_color(6)
add(10, 20)
```

Parameters are passed via dedicated zero-page slots (allocated in pre-scan).
Recursion is **not** supported (ZP slots are static) — since 1.6.3 `Parser::check_recursion`
reports any call cycle as a compile error.

Typed parameters are preserved end-to-end:
```basic
sub copy(src:string)    # src gets 2-byte ZP pointer pair
  var c = src[i]        # string indexing → LDA (ptr),Y
end
```

### Functions (fn)

```basic
fn square(x)
  return x * x
end

fn add(a, b)
  return a + b
end

fn clamp(val, lo, hi)
  if val < lo then return lo end
  if val > hi then return hi end
  return val
end

var s = square(9)         # fn call as expression, result in A
print add(10, 20)         # usable inline in print
var c: word = get_ptr()   # word return type supported
```

Functions support optional `: word` or `: float` return type annotation. 16-bit
return values are stored in a dedicated ZP pair (`fn_ret_zp`, allocated in pre-scan)
before RTS. The caller reads from that pair after JSR.

`fn` is emitted in pass 2 (same as `sub`), so function bodies are never executed
at startup. Forward references are fully supported.


#### QBasic-style `FUNCTION` / `SUB`

```basic
FUNCTION Negyzet (szam AS INTEGER) AS INTEGER
    Negyzet = szam * szam          ' return value = assign to the function name
END FUNCTION

FUNCTION Nagyobb (a AS BYTE, b AS BYTE) AS BYTE
    Nagyobb = a
    IF b > a THEN
        Nagyobb = b
        EXIT FUNCTION              ' return now, with the value assigned so far
    END IF
END FUNCTION

SUB Koszont (nev AS STRING)
    PRINT "Üdvözöllek, "; nev; "!"
END SUB

n = Negyzet(30)
Koszont "Zsolt"                    ' call without parentheses
Koszont("Zsolt")                   ' ... or with them
CALL Koszont("Zsolt")
```

- `function` is a synonym for `fn`; `p AS type` works in parameter lists and `AS type`
  after `)` gives the return type (same type names as `dim`). `: type` still works.
- Assigning to the function name stores into a hidden `<name>__result` variable that is
  returned at `END FUNCTION` / `EXIT FUNCTION`; `return expr` still works too.
- `END SUB`, `END FUNCTION`, `END IF`, `END SELECT` are accepted (the second word is
  optional); `EXIT SUB` / `EXIT FUNCTION` return (plain `exit` is still `bye`).
- A sub/fn can be called without parentheses: `Koszont "Zsolt"`, `Rajzol x, y`.
- `PRINT a; b; c` — `;` joins items without spaces; a trailing `;` suppresses the newline.
  A `;` followed by a statement (`print x; y = 1`) still separates statements.
- Accented letters in string literals print as their base letter (`ü` → `u`, `ő` → `o`);
  the C64 charset has no accents.
- Word/float parameters now receive both bytes, and a string literal passed to a
  `string` parameter works (before, only the lo byte / a string variable worked).
- No recursion (parameters live in static zero-page slots); since 1.6.3 a recursive call
  is a compile error instead of silently wrong results.

Implementation: lexer `"function" => Token::Fn`; `normalize_basic_block_words` (end of
`tokenize`) drops `sub|fn|if|select` right after `end` and turns `exit sub|fn` into
`return`. Parser: `peek_is_as` / `parse_type_name` (shared with `dim`), `fn_result`
(name, hidden var, used) while parsing a fn body — `name = expr` becomes an assign to
the hidden var, a bare `return` returns it, and if used the body gets a leading
`VarDecl` and a trailing `Return`. `sub_names` / `fn_names` (pre-scanned) drive bare calls
and `semicolon_continues_print`. Codegen: `emit_param_stores` (shared by `Stmt::Call` and
both `Expr::FnCall` paths), `ascii_to_petscii` folds accents. Tests: `qbasic_*`,
`word_and_string_literal_params`, `print_semicolon_forms`.


#### More QBasic syntax (1.6.3)

The QBasic forms below compile next to the original syntax (`==`, `end`, `loop`, `#`
comments all keep working).

```basic
' comment (QBasic style, like #)
IF x = 3 THEN PRINT "three"            ' single-line IF: no END IF needed
IF x <> 3 THEN PRINT "no" ELSE PRINT "yes"
IF n < 0 THEN
    PRINT "negative"
ELSEIF n = 0 THEN
    PRINT "zero"
ELSE
    PRINT "positive"
END IF

DO WHILE i < 10 : i = i + 1 : LOOP     ' also DO UNTIL c … LOOP,
DO : i = i - 1 : LOOP UNTIL i = 0      ' DO … LOOP WHILE c, DO … LOOP (endless)
WHILE k <> 5 : k = k + 1 : WEND
FOR i = 1 TO 100
    IF i = 12 THEN EXIT FOR             ' EXIT DO / EXIT FOR / EXIT WHILE
NEXT

SELECT CASE n
    CASE 1, 2, 3       : PRINT "small"
    CASE 10 TO 20      : PRINT "teen"
    CASE IS > 1000     : PRINT "big"
    CASE ELSE          : PRINT "other"
END SELECT

END                                     ' ends the program (screen is kept)
```

- **Conditions:** inside `IF` / `ELSEIF` / `WHILE` / `UNTIL` / `LOOP WHILE|UNTIL`, a single `=`
  compares. `<>` means not equal everywhere (same as `!=`).
- **Single-line IF:** a statement right after `THEN` makes a single-line IF that ends with
  the line, or with an `end` on the same line (`if c then x = 1 end`, as before). A
  multi-line IF needs a line break after `THEN`. As in QBasic, everything after `THEN` on
  that line belongs to the IF (`… THEN EXIT FOR : NEXT` would swallow the `NEXT`).
- **`END` on its own:** an `END` that does not close a block ends the program, like
  QBasic. A surplus `end` therefore no longer shows up as an error.
- **`DO` blocks:** inside a `DO`, a `LOOP` at the end of a line closes it (the original
  `loop N … end` / `loop i = … end` loops still work inside).
- **`SELECT CASE`:** the old `select x` / `case n:` form is unchanged. `SELECT CASE` is
  lowered to an IF chain over a hidden `select__N` variable.

#### Strings at runtime (1.6.3)

```basic
DIM s AS STRING, t AS STRING
s = "Pont: " + pont + "!"            ' numbers become text (16-bit, signed for INTEGER)
t = s                                ' a copy: changing s later does not change t
s = s + "?"
PRINT LEFT$(s, 4); RIGHT$(s, 2); MID$(s, 7, 3); MID$(s, 7)
PRINT LEN(s + t), VAL("1234") + 1, STR$(pont)
IF s = "ABC" OR t <> "" THEN PRINT "compare with = / <>"
```

- **Buffers:** a string variable that gets a computed value (`+`, `left$`, `right$`, `mid$`,
  numbers, another variable) owns an 80-character buffer; longer results are cut at 80.
  Assigning a literal still just points at it.
- **String arrays:** elements that get a non-literal value (or `input`) get their own
  32-byte slot (31 characters), so `input nevek(i)` in a loop keeps every name.
- **`STR$` / `VAL`:** `STR$` of a 16-bit or signed value has no leading zeros (`"-42"`). For
  compatibility, `STR$` of a byte keeps the 3-digit form (`"007"`). `VAL` reads 16-bit
  signed numbers (`VAL("1234") + 1` = 1235).
- **Comparison:** `=` / `<>` (and `==` / `!=`), and `<` `>` `<=` `>=` in PETSCII
  byte order (a prefix sorts first: `"AB" < "ABC"`), like C64 BASIC (`Helper::Order`,
  `emit_str_order`).

#### Signed INTEGER, INPUT, DOUBLE (1.6.3)

- **INTEGER is signed:** `DIM x AS INTEGER` is signed 16-bit (−32768 … 32767, like QBasic):
  printing, `<` `>` comparisons, `/` (truncates toward zero), `ABS`, text conversion,
  `INPUT` and `FOR` loops through zero (`FOR i = 3 TO -3 STEP -2`) all follow the sign.
  `WORD` stays unsigned 0 … 65535. Unary minus works anywhere (`a < -10`, `x * -2`).
- **`FOR` with a 16-bit counter** (`INTEGER` / `WORD`) is a real 16-bit loop. It used
  to wrap at 256, so `FOR k = 0 TO 300` ran 45 times.
- **`INPUT`:** into an INTEGER / WORD reads up to 6 characters (with `-` for INTEGER), into
  a DOUBLE accepts `12.5` (two decimals). `INPUT t(i)` reads into an array element, and
  `INPUT "prompt"; x` works too.
- **DOUBLE ÷ DOUBLE** is exact now (`7.5 / 2.5 = 3.00`); before, only the divisor's integer
  part was used. DOUBLE × DOUBLE was already supported.
- **Arrays over 256 bytes** (`DIM t(200) AS INTEGER`, `DIM g(19, 19)`) work with variable
  indices; the index used to wrap at 256 and write into the wrong element.
- **Recursion** (a sub/function calling itself, directly or through others) is a compile
  error. It used to compile and return wrong results, because parameters live in fixed
  zero-page slots.

Implementation (1.6.3 round 2): lexer `'` comments, `<>` → `NotEq`, `elseif`/`do`/`wend`(→`End`)
tokens, `exit do|for|while` → `Break`, `StrFn("left$"|"right$"|"mid$")` → `Expr::FnCall`.
Parser: `parse_condition` (`in_condition` makes `Assign` an `Eq`), `parse_if_rest`
(single-line IF, ELSEIF chain; extra `statement_lines` entries keep codegen's line map in
step), `parse_do_loop`, `parse_select_case` (hidden `select__N` + IF chain in a
`Stmt::Block`), stray `End` → `Stmt::EndProgram`, `input arr(i)` → `Block[VarDecl hidden,
Input, ArraySet]`, `record_calls` / `check_recursion` (call graph, run from `compile()`).
`ast::flatten_blocks` splices every `Block` away before codegen; `ast::extract_signed`
turns `Int16`/`Int16Array` into `Word`/`WordArray` and fills `Codegen::signed_vars` /
`signed_fns`. Codegen: `codegen/strings.rs` (runtime string engine: ZP block `str_zp`, routines
emitted once inline behind a JMP — append, skip, len, utoa/itoa, atoi, compare; per-var
80-char buffers, per-depth scratch buffers, per-param buffers, 32-byte string-array slots;
`emit_input_number` for 16-bit / Q8.8 input), `gen_for_loop_word` (opt.rs),
`emit_big_array_ptr` for arrays > 256 bytes, exact Q8.8 ÷ Q8.8 in `eval_expr_word`, signed
compare (EOR #$80 on both high bytes), signed print/division/abs. `patch_bxx`
debug-asserts the branch range. Test harness: `run_src_with_input` feeds BASIN ($FFCF).
Tests: `word_for_loops`, `big_arrays_with_variable_index`, `recursion_is_a_compile_error`,
`qbasic_control_structures`, `single_line_if_forms`, `end_statement_ends_program`,
`runtime_strings`, `input_kinds`, `signed_integers`, `float_mul_div`, `qbasic_demo_runs`.

### Arrays

```basic
var scores = array(8)    # allocates 8 bytes at $C000

scores[0] = 100          # constant index → STA $C000
scores[i] = 99           # variable index → STA (ptr),Y

var v = scores[0]        # constant index → LDA $C000
var v = scores[i]        # variable index → LDA (ptr),Y

print scores[2]          # inline in print

var moments = array_word(8)  # allocates 16 bytes (8×2) at $C000+

moments[0] = $1234         # constant index → STA $C000 (lo), STA $C001 (hi)
moments[i] = $1234         # variable index → ASL A for stride; (ptr),Y × 2

var t: word = moments[0]   # constant index → LDA $C000, LDA $C001
var t: word = moments[i]   # variable index → ASL A; LDA (ptr),Y × 2
```

**Multi-dimensional arrays** — declare with a comma-separated dimension list;
stored **row-major**, total size = product of dimensions. Index with a
comma-separated subscript list:

```basic
var grid = array(8, 8)   # 8×8 = 64 bytes at $C000

grid[1, 0] = 11          # row 1, col 0 → flat 1*8+0 = 8  → STA $C008
grid[0, 1] = 22          # row 0, col 1 → flat 1          → STA $C001
grid[r, c] = 33          # variable → r*8 + c, then STA (ptr),Y
var v = grid[r, c]       # LDA (ptr),Y
grid[10] = 99            # single subscript = flat/linear index (still allowed)

var wm = array_word(4, 4)  # 4×4 word array = 32 bytes
wm[1, 2] = $ABCD           # element 1*4+2 = 6 → bytes $C00C/$C00D

const ROWS = 3
const COLS = 5
var m = array(ROWS, COLS)  # dimensions may be compile-time constants
```

Multi-dimensional indexing is resolved entirely in the **parser**: `grid[i, j]`
folds to a single flat index expression `i*stride + j` (constant-folded when all
subscripts are constants), so codegen is unchanged. `stride` for dimension `k`
is the product of the dimensions after it. Dimensions must be compile-time
constants, and an array must be declared before it is indexed. Indexing with a
subscript count that is neither 1 nor equal to the declared rank is a
compile-time error.

### Struct types (`type ... endtype`)

```basic
type TEntity
  var x:  int         # 1 byte
  var y:  int         # 1 byte
  var hp: word        # 2 bytes → element size = 4
endtype

const N = 4
var enemies: TEntity = array(N)  # N × 4 = 16 bytes at $C000

enemies[0].x = 5                 # constant idx → STA absolute
enemies[0].y = 10
enemies[i].hp = enemies[i].hp + 1  # variable idx → shift-add mul + (ptr),Y
```

Field types are `int` (1 byte), `word` (2 bytes LE), or `float` (2 bytes Q8.8).
Element size is the sum of field widths (declaration order, no padding). The
parser records the type table and per-array element type; `arr[i].field` is
resolved into `Stmt::StructSet` / `Expr::StructGet` nodes carrying
`(field_offset, field_kind, elem_size)`, and codegen emits either an absolute
LDA/STA (constant index) or a `(ptr),Y` sequence prefixed by a shift-and-add
multiplier for `idx * elem_size` (variable index).

Float fields store Q8.8 fixed-point values (hi byte = integer part, lo byte =
fraction × 256). Reading a float field into a `float` variable works via
`gen_word_assign`; printing a float field uses `print_fixed`.

1.6.7: the parser keeps `struct_layouts` (`StructField`: flattened name, `FieldKind`,
default bytes); `parse_struct_field` reads `int|byte|word|integer|float|string [* n]` or a
nested struct type (fields `pos.x`, …) and `= default`; QBasic field lines `name AS type` and
`END TYPE` (lexer `End TypeKw` → `EndType`) work. Defaults become a `Stmt::ArrayData` image after
the struct array's `VarDecl` (constant count). `FieldKind::Str(n)`: fixed-length text inside the
element — `emit_struct_field_addr` (string source), `emit_struct_str_store` (build + `Append`
with ROOM = n). Struct parameters (`p: TName` / `p AS TName`, `pending_struct_params` →
`struct_vars`) are word params holding the element address; `p.f` is `StructGet/StructSet`
with `arr = p`, and `emit_struct_ptr` loads the pointer from the variable when `arr` is not an
array. `arr[i]` of a struct array alone is `Expr::StructAddr`. `emit_struct_ptr` computes
`idx * elem_size` in 16 bits (it wrapped at 256). Word/float fields are 16-bit values
(`can_be_word_result`, `eval_expr_word`). Not supported: multi-dimensional struct arrays.

See `examples/type_demo.ub`.

### 16-bit Variables (word)

```basic
var ptr: word = $0400    # stored as two ZP bytes (lo, hi)
var reg: word = $D020

poke reg, 6              # STA (reg),Y — full 16-bit address
var v = peek(reg)        # LDA (reg),Y
```

16-bit products are exact (fixed in 1.5.7): `score += 300 * level`, `w = w + 100 * l` and
`w = 100 * l + 900` are evaluated with `eval_expr_word` (16-bit multiplier) when the destination is a
`word`; an 8-bit multiplier with a constant above 255 used to be truncated to 8 bits.

### String Variables

```basic
var msg = "PLAYER ONE"   # JMP over PETSCII data; ZP pair → string
var sep = "=========="

print msg                # prints via LDA (ptr),Y loop
print msg + sep          # sequential print (no heap alloc)
```

String data is stored inline in the code segment, preceded by a `JMP` to
skip over it. The ZP pair points to the start of the PETSCII bytes.

### Screen

```basic
cls                      # KERNAL CLS ($E544)
cls fast                 # fast fill: screen RAM + color RAM + HOME
color text 14            # text color: $0286
color border 6           # border:     $D020
color bg 0               # background: $D021
graphics on              # VIC-II hires bitmap mode (320×200)
graphics on multi        # VIC-II multicolor bitmap mode (160×200, 4 colors/cell)
graphics off             # back to text mode
display on               # re-enable VIC display ($D011 bit4 = DEN → 1)
display off              # blank display  ($D011 bit4 = DEN → 0)

lowercase                # CHR$(14) → switch VIC-II to lowercase/uppercase charset
uppercase                # CHR$(142) → switch VIC-II back to uppercase/graphics charset

scroll x 3               # horizontal fine scroll: $D016 bits 0-2 = 3 (range 0-7)
scroll y 2               # vertical fine scroll:   $D011 bits 0-2 = 2 (range 0-7)
scroll x n               # value can be a variable or expression (masked to bits 0-2)
scroll x 7 narrow        # set fine scroll and force 38-column mode (hide edge column)
scroll x 0 wide          # set fine scroll and restore 40-column mode
scroll row 12 left       # shift screen RAM row 12 left by one character
```

`lowercase` emits `LDA #$0E; JSR $FFD2` (KERNAL CHROUT) at runtime to activate the
lowercase/uppercase charset. String literals after `lowercase` are automatically
encoded with swapped case so that source `"Hello World"` displays as **Hello World**
on screen: uppercase source chars are stored as `$41+0x20` (→ PETSCII lowercase slot)
and lowercase source chars as `$61−0x20` (→ PETSCII uppercase slot).
`uppercase` emits `LDA #$8E; JSR $FFD2` and restores normal uppercase/graphics charset
(source case-encoding reverts to direct mapping). `cls` does **not** reset the charset mode.

`scroll x n` computes `(n AND 7)` and writes it into bits 0-2 of `$D016` (preserving bits 3-7).
`scroll x n narrow` writes the fine-scroll bits and clears `$D016` bit 3 (38-column mode).
`scroll x n wide` writes the fine-scroll bits and sets `$D016` bit 3 (40-column mode).
`scroll y n` computes `(n AND 7)` and writes it into bits 0-2 of `$D011` (preserving bits 3-7).
`scroll row R left` shifts one constant screen row left; write the new rightmost character with `screen 39, R, ch`.
Useful for smooth hardware scrolling: decrement each frame from 7 to 0, then shift screen RAM and reset to 7.

### Code layout: `org`

```basic
sub a() ... end          # subs/fns are placed one after another from the end of the main body
org $4000                # the next subs/fns continue at $4000; $xxxx-$3FFF stays zero-filled
sub b() ... end
incbin "font.bin", $3800 # data can live in the gap ($3800-$3FFF is a whole VIC charset slot)
```

`org addr` goes **between sub/fn definitions** (it is ignored in the main body and only acts in
the second pass). Subroutines never fall through into each other, so the skipped bytes are
just zero-filled and reserved: an `incbin "f", addr` that lies wholly inside the gap is written
into it, and `charset on` does not count the gap as code. The zero bytes are part of the `.prg`.
`org` below the current code end is a compile-time error. Everything generated after the last
sub (helpers, `data` tables) follows the last sub, i.e. lands above the gap.

### Custom charset

```basic
charset $2800            # chardef destination + base for `charset on` (default $3800)
chardef 1                # 8 bytes copied to charset_base + id*8 at runtime
  $FF,$81,$BD,$BD,$BD,$BD,$81,$FF
end
charset on               # $D018 bits 1-3 := base/$800 (screen bits kept)
charset off              # back to ROM set ($1000; $1800 after `lowercase`)
```

`charset addr` is a compile-time directive (no code). `chardef` does not clear the rest of the
set. `charset on` requires a multiple of `$800` inside VIC bank 0, else a compile-time error;
it uses the `charset addr` compiled last (keep it in the main body — subs compile after it).
`%01010101` binary literals are supported since 1.6.4 (lexer).
The program code must not overlap the charset: `charset on` claims the 2 KB set and `chardef` its 8 bytes, and a compile-time error is reported if the generated code reaches into them (e.g. a big program with `charset $2800` — use `charset $3800`, above the code).

### Ultimate 64 — CPU Speed

```basic
speed 4              # set U64 CPU to 4 MHz (RMW $D031 bits 0-3)
speed 48             # 48 MHz  (max U64; 64 MHz on Elite-II)
speed max            # alias: index 15 (fastest available)
speed off            # alias: index 0  (1 MHz — back to normal)

badlines on          # enable badline timing  ($D031 bit 7 = 0)
badlines off         # disable badline timing ($D031 bit 7 = 1)

var t = turbo()      # 1 if turbo active (bits 0-3 of $D031 != 0), 0 if at 1 MHz
```

Register `$D031` (U64 Turbo Control):
- bits 0-3: speed index (0=1MHz … 15=48MHz on U64, 15=64MHz on Elite-II)
- bit 7: badlines timing (0=enabled / 1=disabled)
- bits 4-6: unused — preserved by RMW

Available MHz values and their indices:
`1(0), 2(1), 3(2), 4(3), 5(4), 6(5), 8(6), 10(7), 12(8), 14(9), 16(10), 20(11), 24(12), 32(13), 40(14), 48(15)`

For constant MHz values: compile-time floor-lookup (`speed 7` → index 5 = 6 MHz).
For variable values: raw index (0–15) OR'd into bits 0-3 via read-modify-write.

Requires U64 Turbo Control mode set to `U64 Turbo Registers` or `Turbo Enable Bit` in the U64 config menu.
On a plain C64, writes to `$D031` are harmless (open bus / ignored).

### Ultimate 64 — Palette

```basic
palette "colodore.vpl"   # 16 colours from a palette file (compile time)
palette 6, $3050C0       # one colour, constant
palette i, r, g, b       # one colour, run-time values
palette reset            # the Ultimate menu's palette
```

Ultimate Command Interface (`$DF1C` control / status, `$DF1D` command / id `$C9`, firmware 3.15+),
`compiler/u64pal.rs`: `uci_bytes` (59-byte routine + command, byte-identical to VisualAssembler
`_u64UciBytes` / VMA `src/u64pal.rs`: skip when `$DF1D` != `$C9`, wait for idle accepting leftover
data, write, push, wait while busy, accept), `palette_data` (`$04 $52` + 16 × RGB), `palette_colors`
(the VA / VMA `_u64PalColors` reader: GIMP `.gpl`, `#`/`$`/`0x` RRGGBB list, VICE `.vpl`, `.act`).
Lexer `Token::Palette`; `Parser::parse_palette` reads the file (base dir, errors `cannot read` /
`has no 16 colours`) and splits a lone `$RRGGBB` literal into three `Expr::Number` bytes
(`Stmt::PaletteColor { index, r, g, b }`, so no `FixedLit` reaches the AST and floats stay off);
`Stmt::PaletteLoad` / `PaletteReset`. Codegen `emit_uci`: run-time operands are evaluated first and
stored (`STA`, patched) into the command bytes, the index masked with `AND #$0F`. `read_hex` turns a
`$` literal over `$FFFF` into `FixedLit(_, v, true)` like a decimal one (it was 0). Tests
`tests/u64_palette.rs`; the test CPU models the interface (`Cpu::uci`, `Uci`) and has a GETIN key
queue (`Cpu::keys`).

### C64 Ultimate — `upic` (1.7.0)

`upic load "f"` → `Stmt::Incbin` at `$1000` (zeros to `$1AFF`, driver `$1B00`, picture `$2000`-`$BFFF`), `upic on / show / off` →
`Stmt::Sys` `$1B00 / $1B03 / $1B06`, `upic()` → `Expr::Peek($1B09)`: no AST of its own (`Parser::parse_upic`, `at_upic`:
`upic` is contextual, not a keyword). `set_upic`: without an `org` the subs go to `$C000` (`org_to`). The driver is
`src/compiler/upic/driver.asm`, assembled with VMA (`vma build driver.asm --raw`, then the 2 byte header dropped) into
`driver.bin`; rebuild it when VMA's `src/upic.rs` changes. Cycle-exactness is measured by VisualAssembler's
`tests/helpers/upic-machine.js`; here `tests/upic.rs` checks layout, calls and errors.

`graphics on` and `graphics on multi` leave the display **blanked** (DEN=0). Call `display on`
screen 10, 5, ch         # col 10, row 5 — col/row can be variables
screen 5, 3, 42, 7       # char 42 at col 5, row 3, color 7 (also writes to color RAM $D800)
screen x, y, ch, col     # all four arguments as variables
```

`screen col, row, char [, color]` writes directly to screen RAM (`$0400 + row*40 + col`) and
optionally to color RAM (`$D800 + row*40 + col`). For constant col/row the address is computed
at compile time (a single `STA abs`); for variable col/row the address is computed at runtime.

`graphics on` and `graphics on multi` leave the display **blanked** (DEN=0). Call `display on`
after `gcls` and drawing to show the result without the initial bitmap-RAM flash.

### Keyboard

```basic
var key = getch()        # busy-loop on $FFE4 until keypress; returns PETSCII code
var k   = inkey()        # non-blocking $FFE4: returns PETSCII code, or 0 if no key pressed
var j = joy(2)           # read joystick port 2 (CIA1 $DC00); returns inverted bits 0-4
var j = joy(1)           # read joystick port 1 (CIA1 $DC01)
                         # bit0=up(1), bit1=down(2), bit2=left(4), bit3=right(8), bit4=fire(16)
var mx = mouse_x()       # 1351 mouse X position (SID POT X, $D419); 0-255
var my = mouse_y()       # 1351 mouse Y position (SID POT Y, $D41A); 0-255
var mb = mouse_btn()     # mouse buttons: bit0=left (fire, $DC01 bit4), bit1=right (up-pin, $DC01 bit0)
```

`getch()` busy-loops until a key is pressed. `inkey()` returns immediately with 0 if no key is available — use it in game loops.

### Timing

```basic
wait 50                  # wait 50 raster-line transitions (~3.2 ms at 1 MHz)
wait raster 100          # spin until $D012 == 100 (raster line 100)
delay 1                  # wait 1 PAL frame (1/50 s); delay 20 ≈ 0.4 s
delay n                  # n can be a variable or expression (8-bit, 0–255)
```

`wait N` counts N changes in `$D012`. Each change ≈ 1 raster line ≈ 64 cycles.
`wait raster N` busy-polls until `$D012 == N`; useful for raster-split effects.
`delay N` waits exactly N full PAL frames by watching raster line 200 as the frame boundary — each frame is ≈ 20 ms (50 Hz PAL). Uses 1 scratch ZP byte and a 14-byte inline loop.

### Exit

```basic
bye                      # clear stop-key flag, RTS — clean return to BASIC; screen kept (`cls` first to clear it)
exit                     # alias for bye
```

### SID Sound

```basic
sound 0, $1CAD, 25       # voice 0, freq $1CAD (≈ middle C on PAL), 25 PAL frames
sound 1, freq_word, 50   # voice 1, freq from word var, 50 frames (1 s)
sound 2, 0, 0            # voice 2, silence (gate on/off immediately)

sid volume 15            # master volume full ($D418 = $0F); range 0-15
sid volume 0             # silence (master volume = 0)
sid stop                 # zero all 25 SID registers ($D400-$D418) — complete silence
```

Syntax: `sound <channel>, <freq>, <duration>` — **blocking**: the program waits `duration` frames
(counted on raster line 200 like `delay`; the loop once watched line 0, which `$D012` shows twice per
frame, so notes were half as long and a wrong branch patch crashed non-zero durations — fixed in 1.5.7).
Use `sfx` (below) inside a game loop.

| Parameter  | Type   | Notes |
|---|---|---|
| `channel`  | const  | 0, 1, or 2 (compile-time only) |
| `freq`     | 16-bit | constant, `word` var, or 8-bit expr (hi=0) |
| `duration` | 8-bit  | PAL frames (1/50 s each); 0 = immediate gate off |

SID note frequencies (PAL, 985 248 Hz): freq = note_hz × 16.78. E.g. middle C (261.63 Hz) ≈ $1CAD.
Fixed ADSR: attack/decay = `$09`, sustain/release = `$F0`, waveform = sawtooth.
Master volume (`$D418`) is always set to `$0F`.

`sid volume N` writes N directly to `$D418`. Bits 0-3 = volume (0-15), bits 4-7 = filter mode.
`sid stop` emits a 10-byte zero-fill loop (`LDX #24; LDA #0; STA $D400,X; DEX; BPL`) — faster than 25 individual pokes.

### Non-blocking sound effects (`sfx`)

```basic
sound 0, $2000, 25            # BLOCKS: the program waits 25 frames here
sfx 0, $2000, 25              # returns at once; the note fades out by itself
sfx 1, $0500, 8, 128          # optional wave: 16 triangle, 32 saw (default), 64 pulse, 128 noise
sfx 0, freq_word, 4, 16       # freq may be a constant, a word var or an 8-bit expression
```

`sfx <channel>, <freq>, <frames> [, <wave>]` programs one SID voice and returns immediately,
so it is safe inside a game loop. There is no gate-off timer: the envelope is set to
attack 0 / sustain 0 / release 0 and the **decay** is chosen at compile time from `frames`
(1 frame = 20 ms, nearest SID decay time: 6, 24, 48, 72, 114, 168, 204, 240, 300, 750,
1500, 2400 ms ...), so the note dies away over roughly that time. It re-triggers the voice
each call (gate off, then on) and sets master volume `$0F`.
`channel` (0-2), `frames` (1-255) and `wave` must be compile-time constants.

### Music Playback

High-level `music play/stop/pause/resume` commands built on top of `load sid` and CIA1 timer A.

```basic
load sid "tune.sid"           # embed SID file; defines sid_init / sid_play

music play                    # init sub-tune 0, start CIA1 timer A IRQ at 50 Hz PAL
music play 1                  # start from sub-tune 1 (0-based song index)
music stop                    # disable CIA1 IRQ + zero all 25 SID registers
music pause                   # disable CIA1 timer A IRQ (SID output frozen, not zeroed)
music resume                  # re-enable CIA1 timer A IRQ (resume from pause point)
```

| Statement | Code emitted |
|---|---|
| `music play [n]` | `LDA #n; JSR sid_init`; CIA1 timer A setup at 19 656 cycles; `$0314`/`$0315` → wrapper |
| `music stop` | `SEI`, `$0314/$0315` = `$EA31` (the KERNAL's interrupt), `CLI` + SID zero-fill loop (`$D400–$D418`) |
| `music pause` | `SEI`, `$0314/$0315` = `$EA31`, `CLI` (SID output frozen) |
| `music resume` | `SEI`, `$0314/$0315` = wrapper, `LDA #$81; STA $DC0D; CLI` |

`music play` generates a shared IRQ **wrapper** (emitted once in post-code):
```asm
  LDA $DC0D      ; ACK CIA1 timer A IRQ (read)
  JSR sid_play   ; advance one frame of music
  JMP $EA31      ; the KERNAL's interrupt: keyboard scan, clock, then $EA81
```

Since 1.7.1 the wrapper ends with `JMP $EA31` (it was `$EA81`, so the keyboard was never scanned while
the music played) and `music stop` / `pause` hand the interrupt back to the KERNAL instead of switching
the CIA interrupt off (after them `getch()` waited for ever).

Requires a prior `load sid` statement (to define `sid_init` / `sid_play`). Calling `music play` without `load sid` emits a JSR to address 0.

`bye` (same code as `end`) is `LDA #0; STA $C6; SEI; LDA #$FF; STA $91; CLI; RTS`; since 1.8.0 it keeps the screen.
Clearing `$91` prevents BASIC from printing "BREAK IN 10" if the user pressed RUN/STOP during
the program.

### Sprites

```basic
sprite 0, x, y, $2000    # sprite 0: set X, Y position and data pointer
sprite 0, x, y           # without data pointer (keeps existing)
sprite on  0             # enable sprite 0 ($D015 |= bit0)
sprite off 0             # disable sprite 0 ($D015 &= ~bit0)
sprite color 0, 7        # sprite 0 color = yellow ($D027)
sprite multicolor 0, on  # enable multicolor mode for sprite 0 ($D01C |= bit0)
sprite multicolor 0, off # disable multicolor mode ($D01C &= ~bit0)
sprite expand x 0, on    # double width for sprite 0 ($D01D |= bit0)
sprite expand x 0, off   # normal width ($D01D &= ~bit0)
sprite expand y 0, on    # double height for sprite 0 ($D017 |= bit0)
sprite expand y 0, off   # normal height ($D017 &= ~bit0)
sprite priority 0, on    # sprite behind background ($D01B |= bit0)
sprite priority 0, off   # sprite in front of background ($D01B &= ~bit0)
var h = sprite_hit()     # sprite–sprite collision ($D01E, cleared on read)
var b = sprite_bg_hit()  # sprite–background collision ($D01F, cleared on read)
var h2 = box_hit(l1,t1,r1,b1,l2,t2,r2,b2) # software AABB; no VIC side effects
sprite_frame 0, $2000, frame # frame N from consecutive 64-byte animation slots

sprdef 0                 # inline sprite data: 63 bytes, 64-byte aligned, sets $07F8+id
  %00111100,0            # 3 bytes per row × 21 rows = 63 bytes total
  ...
end
```

`sprdef id ... end` embeds 63 sprite bytes at the next 64-byte-aligned address in the code segment (preceded by a `JMP` to skip over it), then writes `addr>>6` to `$07F8+id` at runtime. Fewer than 63 bytes are zero-padded. Values must be compile-time constants; use `%` prefix for binary literals.

`sprite_frame id, base, frame` is the sprite-animation frame selector: call it from the
program's animation loop to select frame `frame` at `base + frame*64`. It changes only the
sprite data pointer; it does not move, enable, time, or automatically advance the sprite.
The original `sprite_frame id, addr` form still selects one absolute static sprite image.
`box_hit()` tests two inclusive 8-bit AABBs and returns 1/0.
It is independent of the read-clears-on-access `$D01E/$D01F` collision registers.

| Concept | Notes |
|---|---|
| Sprite ID | compile-time constant 0–7 |
| X | 8-bit const or `word` var (9-bit: values 256–319 set $D010 MSB bit at runtime) |
| Y | 8-bit expression, 0–255 |
| `data_addr` | 64-byte-aligned address; stored as `addr>>6` at `$07F8+id` |
| Multicolor | shared colors in `$D025` / `$D026`; set individually via `poke` |
| Expand | doubles sprite size in X (`$D01D`) or Y (`$D017`) direction |
| Priority | `on` = sprite behind background, `off` = sprite in front |

**VIC-II sprite registers:**

| Register | Description |
|---|---|
| `$D000+id×2` | Sprite X low byte |
| `$D001+id×2` | Sprite Y |
| `$D010` | Sprite X MSB (bit per sprite) |
| `$D015` | Sprite enable (bit per sprite) |
| `$D017` | Sprite expand Y (bit per sprite) |
| `$D01B` | Sprite priority / bg collision (bit per sprite) |
| `$D01C` | Sprite multicolor enable |
| `$D01D` | Sprite expand X (bit per sprite) |
| `$D01E` | Sprite–sprite collision (read-clears) |
| `$D01F` | Sprite–background collision (read-clears) |
| `$D027+id` | Sprite color (0–15) |
| `$07F8+id` | Sprite data pointer (value = addr >> 6) |

### Character tile maps

```basic
map load "level.ubmap"       # compile-time validation + embed writable map data
map draw map_x, map_y        # render 40x25 viewport to $0400 and optional $D800
var tile = map_tile(x, y)
map set x, y, tile
var color = map_color(x, y)
map color x, y, color
```

`map load` also accepts VisualAssembler `me-map` `.bin` exports directly. Their
first 1000 bytes are the 40x25 character map, the next 1000 are cell colors, and
normal/multicolor settings come from the embedded metadata trailer.

UBMP v1 header: `UBMP`, version byte, flags (bit0=color data, bit1=multicolor),
little-endian width/height, three VIC background colors, row-major character data,
then optional row-major color data. Width and height are 1–255. Multicolor maps set
`$D016` bit 4 and `$D021-$D023`; normal maps clear the MCM bit. `map draw` has no
clipping, so its 40x25 viewport must remain inside the map.

1.6.1: `map load` also reads VisualAssembler Level Editor projects (`"kind":"lv-level"`,
`parse_level_file`: library screens of 2000 bytes composed by the `cells` grid, max
255x255), and `map load "f", addr` stores chars+colors via `addressed_incbins`
(`MapLoad.address`). `map view x, y` (`Stmt::MapView`) evaluates x/y as words into
`TMP_BASE..+3` and JSRs one helper generated by `compiler/map_view.rs` (own tiny
assembler with range-checked branches): buffers `$0400` / `$3C00`, prediction +
half builds, color RAM halves around the swap, sprite pointers copied to `$3FF8`.
`errors()` rejects code inside `$3C00-$3FFF` when `map view` is used.

1.6.1 word fix: `gen_word_assign` sends `+`/`-` expressions that contain a `*` or `shl`
(`has_mul_or_shl`) to the 16-bit `eval_expr_word` (before: `py = cy * 8 + fy` fell back to
8 bits), a top-level `shl` too; the 16×8 multiply puts a >255 constant on the multiplicand
side. `can_be_word_result` is unchanged on purpose — it also drives `var` type inference
(`var x = a * 4` stays a byte). Tests: `word_assign_of_byte_products_keeps_16_bits`,
`level_scroll_demo_scrolls_down_past_256_pixels`.

### Koala Painter images

```basic
koala load "picture.kla"  # standard 10003-byte or raw 10001-byte file
koala show                # bitmap $2000, screen $0400, colors $D800
koala hide                # restore normal text mode
```

Files are resolved relative to the source and validated at compile time. The payload
is embedded at `$6000-$8710`; code/helpers must end below `$2000`. Koala import and
`load sid` are currently mutually exclusive.

### Memory

```basic
poke $D020, 2            # STA $D020 (absolute)
poke addr_var, 6         # STA (addr_var),Y  if addr_var is word type
var v = peek($D012)      # LDA $D012
var v = peek(addr_var)   # LDA (addr_var),Y  if addr_var is word type

var w: word = peek16($C000)   # read 16-bit little-endian: lo=$C000, hi=$C001
poke16 $0314, $EA81           # write 16-bit little-endian: lo→$0314, hi→$0315
poke16 ptr, w                 # word var as address; word var as value
```

`peek16(addr)` reads two consecutive bytes (lo, hi) and returns them as a 16-bit `word`. In an 8-bit context (e.g. assigned to an `int` var) only the low byte is returned.

1.6.5: address operands go through `eval_addr16(expr, lo, hi)`: `split_const_plus_byte`
(`const + byte` / `byte + const`, byte side not `can_be_word_result`) → `CLC; ADC #<c; LDA #>c;
ADC #0`; `can_be_word_result` / real / top-level `+ - * shl` → `eval_expr_word`; else 8-bit with
hi = 0. `peek`/`peek16`/`poke` use `LDA/STA base,Y` for `const + byte`; `peek(byte var)` is
`LDY zp; LDA $0000,Y`. Before, these arms used `eval_expr` + hi = 0 (`$07F8 + k` → `$00F8 + k`).
Tests: `const_plus_byte_addresses_are_16_bit`, `word_ptr_plus_index_address`,
`const_plus_byte_address_uses_base_y`.
`poke16 addr, val` writes two bytes: lo(val) → addr, hi(val) → addr+1. Both `addr` and `val` may be constants, `word` variables, or expressions.

### String Functions

```basic
var n = len(msg)         # length of null-terminated string var (0–255); byte-count loop
var c = asc(msg)         # PETSCII code of first character (0 if empty string)
var c = asc("A")         # compile-time: returns constant PETSCII code
var n = val(s)           # runtime: parse decimal PETSCII string → 8-bit int ("042" → 42)
var c = msg[i]           # string index: PETSCII code of character at index i (LDA (ptr),Y)
```

`len(s)` walks the string until it finds a `$00` byte and returns the count in A.
`asc(s)` loads the first byte of the string via `(ptr),Y` with Y=0. Both accept string literals (compile-time constant) or string variables (runtime).
`val(s)` iterates the null-terminated string accumulating `result = result*10 + digit` for each `'0'`–`'9'` PETSCII byte; stops at null or non-digit. Returns 8-bit result.
`s[i]` for a string variable loads the byte at index `i`: constant index emits `LDY #i; LDA (ptr),Y`; variable index evaluates `i` into A then `TAY; LDA (ptr),Y`.

### Float / Fixed-Point (Q8.8)

```basic
var f: float = 3.5       # hi=3, lo=128 (= 0x0380); prints as "3.50"
var g: float = 0         # integer literal promoted to 0.0 (hi=0, lo=0)

f = 1.5                  # literal Q8.8 assignment
f = f + 1.5              # 16-bit Q8.8 addition

var n = int(f)           # extract integer part (hi byte) → 8-bit int
print f                  # prints as "N.DD" (always 2 fractional digits)
```

- Q8.8 format: `hi_byte = integer_part`, `lo_byte = frac * 256` (rounded)
- Integer assignment (`f = 5`) stores `hi=5, lo=0` (= 5.0) automatically
- `int(f)` emits `LDA zp+1` (hi byte)
- `print f` calls `print_fixed(zp)`: prints hi via `print_decimal`, then `.`, then `(lo*100)>>8` as 2-digit zero-padded decimal via Russian Peasant multiply
- Arithmetic uses the same 16-bit path as `word` vars (`eval_expr_word` / `gen_word_assign`)
- float × float (16×16 shift-add) and exact float ÷ float (24÷16, since 1.6.3) are supported
- `print` of an arithmetic expression involving a float (`print a / 10`) goes through `eval_expr_word` + `print_fixed`, so it prints `N.DD` (it printed the raw Q8.8 integer before 1.5.7). The fraction is truncated, not rounded (`1/10` → `0.09`)

### Math Functions

```basic
var a = abs(x - 20)      # two's-complement absolute value
var b = min(x, 39)       # 8-bit minimum
var c = max(x, 0)        # 8-bit maximum
var s = sgn(score)       # 0 = zero, 1 = positive (1–127), $FF = negative (128–255)
var r = rnd()            # LCG pseudo-random 0–255; seed from raster line
var r = rnd(10)          # LCG pseudo-random 0–9 (rnd() mod n; result 0..n-1)
var s = sin(angle)       # sine lookup: angle 0-255 (full circle), returns 0-255 (center=128)
var c = cos(angle)       # cosine = sin(angle+64); same scale
```

### Number Formatting

```basic
print hex(n)             # print n as 2 uppercase hex digits (e.g. 255 → "FF")
print bin(n)             # print n as 8-bit binary string  (e.g.  10 → "00001010")
print "val: ", hex(x)   # works in mixed print lists
print dec(n, 4)          # right-justified decimal in a field of 4 chars (e.g. 42 → "  42")
print dec(n, width)      # width can be a variable or expression
```

`hex(n)` and `bin(n)` are print-context functions; in expression context they evaluate to `n` unchanged.
`dec(n, width)` pads with spaces on the left to fill `width` characters. If the number has more digits than `width`, it prints without padding (no truncation). In expression context it evaluates to `n` unchanged.

### REU (RAM Expansion Unit)

```basic
var ok = reu_present()               # 1 if REU detected, 0 if not

reu stash $4000, 0, $0000, 16384  # copy 16 KB from C64:$4000  → REU bank 0:$0000
reu fetch $4000, 0, $0000, 16384  # copy 16 KB from REU bank 0:$0000 → C64:$4000
reu swap  $4000, 0, $0000, 256    # swap 256 bytes between C64 and REU
```

`reu_present()` is a built-in expression (like `getch()`). It performs a write/read-back test
on `$DF04` (REU C64 base-address-lo register) using `$55` then `$AA`. Returns 1 if both
read-backs match (REU present), 0 otherwise. No ZP scratch, 31 bytes inline 6502.

Syntax: `reu <op> c64_addr, reu_bank, reu_offset, length`

| Parameter | Width | Description |
|---|---|---|
| `c64_addr` | 16-bit | C64 RAM start (constant, `word` var, or 8-bit expr) |
| `reu_bank` | 8-bit | REU bank number (0–7 for 512 KB unit) |
| `reu_offset` | 16-bit | Offset within REU bank |
| `length` | 16-bit | Bytes to transfer (0 = 65536 in REU) |

REU register mapping: $DF02/$DF03 = C64 addr, $DF04/$DF05 = REU offset, $DF06 = bank,
$DF07/$DF08 = length, $DF01 = command ($B0=stash, $B1=fetch, $B2=swap).

Requires a real REU or emulated REU (VICE: enable Georam/REU). The transfer is synchronous
(CPU halted during DMA).

### Comments

```basic
# hash comment (existing)
rem this is also a comment
var x = 5  # inline comment
poke $D020, 6 : color border 6  # colon separates two statements on one line
```

`rem` and `#` are comments — everything to end of line is ignored.
`:` separates multiple statements on one line (like C64 BASIC).

### Compile-time File Embedding

```basic
incbin "sprites.bin"     # embed raw binary bytes at current code position
incbin "font.prg", $3C00, 2       # at an address, skipping the first 2 bytes (a .prg load address)
incbin "big.bin", $4000, 16, 256  # skip 16 bytes, then take at most 256
include "defs.ub"        # inline another .ub source file (lexed+parsed in place)
```

### Disk I/O (runtime)

```basic
load "PROGRAM"           # KERNAL LOAD from device 8, to file's own load address
load "DATA", $C000       # load to specific address (secondary address = 0)
chain "GAME"             # load another program over this one and RUN it (1.5.9)
chain "GAME", 9          # ... from drive 9; continues after chain only if the load failed
load "DATA", ptr         # address from word variable

save "DATA", $C000, 4096 # KERNAL SAVE from $C000, 4096 bytes → device 8
save "PROG", start, len  # addr and len from word/int variables
```

Calls `SETNAM` ($FFBD) + `SETLFS` ($FFBA, device 8) + `LOAD` ($FFD5) or `SAVE` ($FFD8).
`save` requires both `addr` and `len`. The `addr` is stored in a scratch ZP pair; KERNAL SAVE receives that ZP address in A, end address (addr+len) in X/Y.
`load` without address uses secondary 1 (file header address), with address secondary 0 (X/Y) — swapped before 1.5.9.

`chain` (Stmt::Chain) inlines a 46-byte position-independent loader + PETSCII name (jumped over),
resets the I/O (SEI, $D01A=0, $D418=0, $D019=$FF, JSR $FDA3 IOINIT, JSR $FF8A RESTOR, $01=$37, CLI),
copies loader+name to $033C (LDX #n-1 / LDA stub,X / STA $033C,X / DEX / BPL) and JSR $033C.
Loader: SETNAM (name at $036A), SETLFS 1,$BA or 8,1, LOAD, BCS err, STX $2D, STY $2E,
JSR $E453, JSR $E3BF, JSR $A659, JMP $A7AE; err: RTS (carry set → program continues).
An optional device expression is stored to $BA first.

### SID Music

```basic
load sid "tune.sid"            # embed SID music at its native load address
load sid "tune.sid", $2000     # override: embed at $2000 regardless of SID header
```

`load sid` reads a PSID or RSID file at **compile time**, strips the header, and appends the raw music bytes to the output `.prg` at the specified load address (padded with zeros if necessary). After `load sid`, two compile-time constants are automatically defined:

| Constant   | Value | Description |
|---|---|---|
| `sid_init` | init address from SID header | Call once to initialise the tune (A = song number, 0-based) |
| `sid_play` | play address from SID header | Call every frame (50 Hz PAL) to advance playback |

Both constants can be used anywhere a constant address is accepted: `sys`, `irq`, `poke`, expressions, etc.

**Typical usage with a raster IRQ:**

```basic
load sid "music.sid"          # embeds tune, defines sid_init / sid_play

sub music_irq()
  poke $D019, $FF             # ACK VIC raster IRQ
  sys sid_play                # advance one frame of playback
  irq_exit                    # JMP $EA81: restore A/X/Y + RTI (proper IRQ exit)
end

sys sid_init, 0               # initialise SID chip: A=0 → first sub-tune
irq music_irq, $C0            # fire the IRQ at raster line $C0 (50 Hz)

poke $D418, $0F               # master volume on
```

**Notes:**
- The load address from the SID header is used by default; the optional `, addr` overrides it.
- `sid_init` / `sid_play` are substituted at parse time, so they work in `sys`, `irq`, `asm { LDA #<sid_play }`, etc.
- The SID data is placed **after** all generated code, padded with zeros from the code end to the SID load address. The compiler aborts (with a warning) if the SID load address would overlap generated code.
- PSID v1 (`data_offset = $76`) and PSID v2 (`data_offset = $7C`) are both supported. If the SID header's load address field is 0, the load address is taken from the first two bytes of the data section (PRG-style, little-endian).
- Only one `load sid` per program is meaningful (the last one wins if multiple are present).



```basic
open 1, 8, 2, "MYFILE"  # open logical file 1, device 8, secondary 2, name "MYFILE"
open 2, 4, 7             # open printer (device 4), no filename
open ch, dev, sec        # channel, device, secondary from variables

print# 1, "HELLO"        # send "HELLO"+CR to logical file 1
print# ch, x, "text"     # any mix of vars, strings — same as print but to file

close 1                  # close logical file 1
close ch                 # channel from variable
```

`open` calls `SETNAM` ($FFBD) + `SETLFS` ($FFBA) + `OPEN` ($FFC0). Without a filename, SETNAM is called with length 0.
`print#` routes output to the given logical file via `CHKOUT` ($FFC9), then calls `CHROUT` for each character (and a trailing CR), then restores output via `CLRCHN` ($FFCC).
`close` puts the channel number in A and calls `CLOSE` ($FFC3).

| KERNAL | Address | Description |
|---|---|---|
| `SETNAM` | `$FFBD` | Set filename (A=len, X/Y=ptr) |
| `SETLFS` | `$FFBA` | Set logical/physical/secondary (A/X/Y) |
| `OPEN`   | `$FFC0` | Open logical file |
| `CLOSE`  | `$FFC3` | Close logical file (A=channel) |
| `CHKOUT` | `$FFC9` | Direct output to channel (X=channel) |
| `CLRCHN` | `$FFCC` | Restore default I/O channels |

### Cursor Positioning

```basic
cursor 20, 10            # move cursor to column 20, row 10 (KERNAL PLOT $FFF0)
cursor x, y              # column from variable x (0-39), row from y (0-24)
```

Calls KERNAL PLOT (`$FFF0`) with carry **clear** (C=0 = SET position; C=1 = READ position).
PLOT expects X = row, Y = column. `cursor col, row` maps: col → Y register, row → X register.

`print at col, row` combines cursor positioning and printing in one statement:

```basic
print at 20, 10, "HELLO"          # move to col 20, row 10, then print
print at x, y, "Score:", score    # any mix of exprs — same as print, but positioned
print at 0, 0                     # move cursor only (no text, no newline)
```

`print at` does **not** emit a trailing newline — the cursor is left at the end of the printed text.
This avoids accidental screen scroll when printing at row 24 (the last visible row).
`print col, row, "text"` without `at` still prints col and row **as values** (existing behaviour).

### Input

```basic
input score              # read up to 3 digits from keyboard → 8-bit int var
input "Name: ", name     # optional prompt string, then read line → string var
input "Score: ", score   # prompt + int input
```

`input` uses KERNAL BASIN (`$FFCF`) for blocking, echoed line input with DEL support.
- **Int var**: accepts only `0`–`9`, max 3 chars; converts digit string → 8-bit value on CR.
- **Word / signed / float var** (1.6.3): 6 chars (`-` if signed, `.` if float), converted by
  `emit_input_number` (atoi helper; Q8.8 fraction via a 100-entry round-up table).
- **String var**: accepts up to 30 chars; stores as null-terminated string in inline buffer; pointer stored in the string var's ZP pair.

### Memory Utilities

```basic
fill $0400, 1000, 32     # fill 1000 bytes starting at $0400 with value 32
fill addr, 256, 0        # addr can be word var; len 256 = exactly one full page
fill ptr, len_word, val  # all operands can be expressions / word vars

memcopy $C000, $0400, 256   # copy 256 bytes from $C000 → $0400
memcopy src_ptr, dst_ptr, 40 # word vars for source and destination

drawmem $C000, $0400, 8, 10, 40 # blit 8×10 rect from $C000 → screen at $0400, stride 40
drawmem src_ptr, dst_ptr, w, h, 40 # word vars for src/dst
```

Both `fill` and `memcopy` support 16-bit lengths (0–65535). When `len` is a numeric literal,
its high byte = page count, low byte = partial count. For 8-bit expressions, only up to 255
bytes are copied per call (high byte = 0). Use `word` variables for lengths > 255.

`drawmem src, dst, width, height, stride` copies a 2-D rectangular block. `src` is read
linearly (packed rows); `dst` advances by `stride` bytes between rows — use `40` ($28) for
the C64 screen or color RAM (40 columns). Width, height and stride are all 8-bit values.
`src` and `dst` may be constants, `word` variables, or 8-bit expressions.

### Raster IRQ

```basic
irq my_handler           # set raster IRQ at line 0, handler = sub or address
irq my_handler, 100      # set raster IRQ at raster line 100
irq $C800, 200           # handler at fixed address $C800, line 200
irq addr_word            # handler address from a word variable
```

Sets up a raster IRQ via the BASIC soft vector (`$0314`/`$0315`):
1. SEI — disable interrupts during setup
2. Disable CIA1 timer IRQ (`$DC0D = $7F`) — prevents CIA1 from competing
3. ACK pending VIC IRQ (`$D019`)
4. Clear raster bit 8 (`$D011 &= $7F`) — restricts trigger lines to 0–255
5. Write raster line → `$D012`
6. Enable VIC raster IRQ (`$D01A = $01`)
7. Write handler lo/hi → `$0314`/`$0315`
8. CLI — re-enable interrupts

**Handler requirements:** The routine pointed to by `$0314` must end with `JMP $EA81`
(KERNAL end-of-IRQ — restores A/X/Y and executes RTI). Using plain `RTI` will corrupt
the stack because the KERNAL's own IRQ entry code already pushed A/X/Y before calling
the `$0314` vector. The handler should also ACK the VIC IRQ before any other work:
```basic
sub my_handler()
  poke $D019, $FF      # ACK VIC IRQ (write 1s to clear flags)
  # ... your IRQ work here ...
  irq_exit             # JMP $EA81: restore A/X/Y + RTI (proper IRQ handler exit)
end
```

Forward references are supported: `irq my_handler` works even when `my_handler` is defined
after the `irq` statement (same forward-ref mechanism as `call`).
Paths are relative to the current working directory.

`include` inlines the parsed statements of another source file. Constants defined in the
included file are visible after the include point.

### NMI Handler

```basic
nmi my_nmi               # set NMI vector $0318/$0319 to handler sub or address
nmi $C800                # fixed address

sub my_nmi()
  # ... NMI work here ...
  nmi_exit               # JMP $FE47 — proper NMI exit (restores A/X/Y + RTI)
end
```

`nmi handler` writes the handler address to the NMI soft vector (`$0318`/`$0319`) with SEI/CLI. The hardware NMI vector `$FFFA` points to the KERNAL NMI routine which branches through `$0318`. The handler **must** end with `nmi_exit` (emits `JMP $FE47`). Forward references supported.

### CIA1 Timer IRQ

```basic
cia_timer 19656, my_handler   # CIA1 timer A: period 19656 cycles (~50 Hz PAL)
cia_timer period, handler      # period can be a word variable or expression
```

Sets up CIA1 timer A as a periodic IRQ via the BASIC soft vector (`$0314`/`$0315`):
1. SEI
2. `$DC0D = $7F` — disable all CIA1 IRQs
3. Load 16-bit period lo→`$DC04`, hi→`$DC05`
4. Write handler lo/hi → `$0314`/`$0315`
5. `$DC0D = $81` — enable CIA1 timer A IRQ
6. `$DC0E = $01` — start timer A continuous
7. CLI

The handler must end with `irq_exit` (or `sys $EA81`) and should ACK the CIA1 IRQ:
```basic
sub my_handler()
  poke $DC0D, $01      # ACK CIA1 timer A IRQ
  # ... work ...
  irq_exit             # JMP $EA81: restore A/X/Y + RTI
end
```

PAL timing: clock = 985 248 Hz. Period for 50 Hz ≈ 19 705 cycles (`$4CC9`). Forward references supported.

### Error Handling

```basic
onerr goto err_handler   # where the program goes on when a disk command fails
```

A failed `load` / `save` / `open` / `chain` / `print#` (carry set) continues at the label with the
stack pointer of the `onerr goto`. `emit_onerr_routine` (program start, only when `onerr` is used) holds
the cells (vector, SP) and the routine; `emit_onerr_check` puts `BCC +3 / JSR` after each KERNAL call.
Forward references are supported; unresolved labels are compile-time errors. (Before 1.7.1 the label
went to `$0300`, BASIC's error vector, which the KERNAL never uses.)

```basic
onerr goto disk_err
load "MISSING", $C000    # if this fails, on at disk_err
...
label disk_err
  print "DISK ERROR"
  bye
```

```basic
data 1, 2, 3, 255        # constant byte table (compiled inline, after all code)
read varname             # load next byte from table into varname (declared; `read a, b[i]` / `restore` too)
```

All `data` values are collected at compile time into a single block. A 2-byte ZP data
pointer is automatically allocated and initialized at program start. Each `read` advances
the pointer. Values must be byte-sized constants (0–255).

```basic
var sinus = array(8)
data sinus: 128, 218, 255, 218   # initial contents of a declared array (new in 1.5.8)
data sinus: 128, 37, 0, 37       # further lines append
```

`data name: …` (identifier + colon after `data`) parses to `Stmt::ArrayData`, not `Stmt::Data`,
so it never feeds the `read` stream. `collect_array_inits` (run right after `pre_scan`) builds one
byte image per array (word arrays: lo, hi per value) and reports unknown names / overflow via
`array_init_errors`. `emit_array_init_copies` emits a `($52),Y → ($50),Y` page+remainder copy
loop per array right after `emit_zero_arrays`; the source address is patched when the images are
emitted after the code (`ub_init_<name>` data regions in the listing).

### Bitmap Graphics

```basic
graphics on              # VIC-II hires bitmap mode (320×200), bitmap at $2000
graphics on multi        # VIC-II multicolor bitmap mode (160×200, 4 colors per 8×8 cell)
graphics on double       # double-buffered hires (320×200); drawing targets the hidden buffer
graphics off             # back to text mode
gcls                     # clear bitmap (zero-fill); in double mode clears the hidden buffer
flip                     # double buffer: show drawn buffer, redirect drawing to the other
plot x, y                # set pixel at (x, y);  x: 0-319, y: 0-199
plot erase x, y          # clear pixel at (x, y) — AND ~mask into byte
plot xor x, y            # toggle (XOR) pixel at (x, y) — EOR mask into byte
circle x, y, r           # midpoint circle centered at (x, y) with radius r; clips off-screen points
line x1, y1, x2, y2      # Bresenham line from (x1,y1) to (x2,y2); x: 0-319, y: 0-199
line erase x1, y1, x2, y2  # clear pixels along the line (AND ~mask)
line xor x1, y1, x2, y2    # toggle pixels along the line (EOR mask)
rect x1, y1, x2, y2      # draw rectangle outline (4 edges); x: 0-319, y: 0-199
rect erase x1, y1, x2, y2  # clear rectangle outline (AND ~mask)
rect xor x1, y1, x2, y2    # XOR rectangle outline (EOR mask)
paint x, y               # 4-connected flood fill from (x, y); fills clear pixels bounded by set ones
mplot x, y, color        # set multicolor pixel at (x: 0-159, y: 0-199), color 0-3 (requires graphics on multi)
```

All `graphics on` variants blank the VIC display during setup ($D011 DEN bit) to prevent
mode-switch glitches. Call `display on` after `gcls` and drawing to unblank.

**Hires (standard) bitmap**: each pixel is 0 or 1; foreground/background per 8×8 cell from color RAM.
**Multicolor bitmap**: each pixel is 2 bits → 4 colors per 8×8 cell (effective 160×200 resolution).

`gcls` in hires/multicolor mode clears bitmap $2000-$3FFF + fills video matrix.
`plot` emits a compact helper subroutine once per program (all `plot` calls share it via `JSR`).
`plot erase` and `plot xor` each emit their own helper (only if used); all three share the same ZP block.
`paint` emits a scanline flood-fill helper (assembled with `rtasm`, 1.7.1; it filled a pixel at a time and overran its stack) + 512 bytes of run stack at `$C000+` (170 runs, a full stack drops a run).
`mplot` emits a shared ~115-byte helper (emitted once in post-code). The helper:
1. Computes byte address: `$2000 + (y>>3)*320 + (x>>2)*8 + (y&7)` (same row formula as hires)
2. Computes pair index `x&3` and shift count `(3-pair)*2` (6, 4, 2, or 0)
3. Builds `and_mask = ~($03 << shift_count)` and `set_bits = (color&3) << shift_count`
4. Read-Modify-Write: `LDA (ptr),Y; AND and_mask; ORA set_bits; STA (ptr),Y`

X supports the full 320-pixel width. For x ≤ 255 the high byte is 0; for x = 256–319 it is 1, which the helper adds as an extra +256 to the byte address. `word` variables work directly as x.

Pixel byte formula: `$2000 + (y>>3)*320 + (x and $1F8) + (y and 7)`,  bit: `$80 >> (x and 7)`

**Double buffering** (`graphics on double` + `flip`): keeps two complete hires bitmaps and
shows only finished frames (flicker-free, no XOR needed).

- Buffer A = bitmap `$2000` / matrix `$0400` (VIC bank 0, `$DD00` low = `%11`).
- Buffer B = bitmap `$6000` / matrix `$4400` (VIC bank 1, `$DD00` low = `%10`).
- `$D018` stays `$18` for both (same offsets within each bank); only `$DD00` selects which
  is shown. All pixel helpers and `gcls` write through a **runtime draw base** — two ZP
  bytes (`db_base_zp` = bitmap hi, `db_mtx_zp` = matrix hi) allocated in `pre_scan` whenever
  bitmap graphics are used, and initialised to `$20`/`$04` (single-buffer layout) in the
  prologue. `ADC #$20` in the plot/erase/xor/paint helpers becomes `ADC db_base`; `gcls`'s
  `LDA #$20`/`LDA #$04` become `LDA db_base`/`LDA db_mtx` (all same length, so branch offsets
  are unchanged).
- `graphics on double` pre-clears both buffers, shows A, points the draw base at B.
- `flip` waits for raster ≥ 251 (lower border) then swaps `$DD00` and repoints the draw base
  at the now-hidden buffer — tear-free. `emit_graphics_on` resets the base to `$20`/`$04`.
- Hires only. Back buffer occupies `$4000-$7FFF`, so program code must stay below `$4400`.
- `double` is parsed as a plain identifier after `graphics on` (NOT a reserved keyword), so
  it remains usable as a normal name elsewhere (e.g. `fn double(...)`).

### Block Graphics (80×50)

```basic
graphics on block        # 80×50 block-pixel mode (text mode + custom 4-pixel charset @ $2800)
graphics off             # back to text mode
gcls                     # clear block playfield: screen RAM $0400-$07FF + color RAM $D800-$DBFF

plot4 x, y               # set block pixel at (x, y);  x: 0-79, y: 0-49
plot4 erase x, y         # clear block pixel at (x, y)
circle4 x, y, r          # draw midpoint circle in block pixels; clips to 80×50
```

Block mode is a chunky low-res mode layered on standard 40×25 text mode. A 16-character custom
charset is built and copied to `$2800`; each character encodes a 2×2 quadrant grid
(bit3=top-left, bit2=top-right, bit1=bottom-left, bit0=bottom-right). Each text cell therefore
holds 2×2 block pixels → an effective 80×50 grid. No bitmap RAM is used (`$2000-$3FFF` stays
free), making it faster than hires bitmap.

`emit_graphics_on_block()`:
1. Blanks display (`$D011` DEN), disables all sprites and clears sprite MCM/expand/priority
2. Forces 40-column mode (`$D016`), VIC bank 0 (`$DD00`), and clears MCM/ECM/BMM
3. Builds the 16-char charset inline (`JMP` over 128 bytes) and copies it to `$2800`
4. Sets `$D018 = $1A` (screen `$0400`, charset `$2800`), `$D011 = $0B`

`plot4 x, y` computes the cell address `$0400 + (y>>1)*40 + (x>>1)`, derives the quadrant bit
from `(x&1, y&1)`, and OR's it into the cell so overlapping block pixels accumulate.
`plot4 erase` AND's the inverse mask. Both share a helper using ZP `$FB/$FC/$FD`.
`circle4 x, y, r` uses an 8-bit midpoint circle helper and plots through the same `plot4` helper.
It clips generated points outside the 80×50 block-pixel playfield.

`gcls` in block mode clears screen RAM (`$0400-$07FF`) and color RAM (`$D800-$DBFF`) with
forward `INX/BNE` page loops. (Earlier versions used a descending `LDX #231 / DEX / BPL` loop
that only ran once — bit 7 of `$E7` is set, so `BPL` exits immediately — leaving the bottom
~6 rows holding KERNAL `$20` spaces that rendered as black/garbage blocks. Always use forward
`INX/BNE` page loops for ≥128-byte fills.)

See `examples/block_demo.ub`.

### chr$

```basic
print chr$(65)           # output PETSCII character 65 = 'A'
print chr$(13)           # output carriage return ($0D)
var c = chr$(n)          # store PETSCII code n in variable c (same as n)
print ">" + chr$(42)     # works in string concat context
```

`chr$(n)` is the character-by-code function (like C64 BASIC `CHR$`). In print context it calls CHROUT directly. In other contexts it evaluates to the raw byte value of n.

### Inline Assembly

```basic
sys $FFD2                # JSR $FFD2
sys $FFD2, 7             # LDA #7 ; JSR $FFD2  (pass byte value in A register)
irq_exit                 # JMP $EA81 — proper IRQ handler exit (restore A/X/Y + RTI)
asm $EA, $EA             # inline raw bytes (NOP NOP) — legacy form
asm {
  ; Full 6502 mnemonics and addressing modes
  LDA #$07               ; immediate
  STA $0286              ; absolute
  LDA $50                ; zero-page  ($50 ≤ $FF → ZP auto-selected)
  STA $0400,X            ; absolute,X indexed
  LDA ($50),Y            ; (indirect),Y
  LDA ($50,X)            ; (indirect,X)
  JSR $FFD2              ; subroutine call
  JMP $C000              ; absolute jump
  JMP ($FFFC)            ; indirect jump

  CLC
  ADC #1                 ; 16-bit carry: ADC lo then ADC #0
  SEC
  SBC #1

  TAX                    ; implied / transfer
  ASL A                  ; accumulator (also just: ASL)
  LSR A
  ROL
  ROR

  ; Branches — operand is an absolute address; offset is computed automatically
  BNE loop               ; forward or backward branch to local label
  BEQ done

loop:
  NOP
done:
  RTS

  ; #<label / #>label — lo / hi byte of a label address
  LDA #<handler
  STA $0314
  LDA #>handler
  STA $0315

  ; * — current assembly location
  JMP *

  ; Raw hex bytes (backward-compatible with old asm { $xx ... } syntax)
  $EA $EA                ; two NOP bytes
}
```

**Addressing modes supported:**

| Syntax | Mode | Bytes | Example |
|---|---|---|---|
| (no operand) | Implied | 1 | `NOP`, `RTS` |
| `A` | Accumulator | 1 | `ASL A`, `LSR` |
| `#value` | Immediate | 2 | `LDA #$07` |
| `$zz` (0–255) | Zero-page | 2 | `LDA $50` |
| `$zz,X` | ZP,X | 2 | `LDA $50,X` |
| `$zz,Y` | ZP,Y | 2 | `LDX $50,Y` |
| `$xxxx` | Absolute | 3 | `LDA $0400` |
| `$xxxx,X` | Absolute,X | 3 | `LDA $0400,X` |
| `$xxxx,Y` | Absolute,Y | 3 | `LDA $0400,Y` |
| `($xxxx)` | Indirect | 3 | `JMP ($FFFC)` |
| `($zz,X)` | (Indirect,X) | 2 | `LDA ($50,X)` |
| `($zz),Y` | (Indirect),Y | 2 | `LDA ($50),Y` |
| `label` | Relative | 2 | `BNE label` (branches only) |

**Notes:**
- `$zz` (1–2 hex digits, value ≤ 255) selects zero-page if the instruction supports it; otherwise auto-upgrades to absolute. Use `$00xx` (4 digits) to force absolute.
- Branch operands are absolute addresses; the relative byte offset is computed by the assembler.
- Local labels (`name:`) are scoped to the `asm { }` block. Forward branches are resolved in pass 2.
- `#<label` / `#>label` yield the lo / hi byte of a label's address.
- `*` yields the current instruction address, so `JMP *` assembles as a self-loop.
- Lines starting with `$`, `%`, or a digit are emitted as raw bytes (backward-compatible with the old `asm { $A9 $07 }` form).
- Inside `asm { }`, comments are `;` or `//` to end of line. (`#` is the immediate prefix, not a comment.)
- The `asm $EA, $EA` single-line raw-byte form is unchanged.

**Mixing `asm { }` with subroutine parameters**

Parameter names are **not accessible** inside `asm { }` blocks — only the compiler knows their
zero-page addresses. Use UltimateBasic statements to move parameter values into known
locations *before* the `asm { }` block:

```basic
sub set_colors(border_col, bg_col)
  poke $D020, border_col   # UltimateBasic resolves the ZP address
  poke $D021, bg_col
  asm {
    ; values are already in $D020 / $D021
    LDA $D020
    ; ...
  }
end
```

For routines whose entire body is assembly — especially IRQ handlers that cross-reference
each other — put **all** handlers in a single top-level `asm { }` block in the main
program.  Labels defined in the same block are all in scope, so `irq1` and `irq2` can
reference each other freely.  See `examples/raster_irq_demo.ub`.

### String ↔ Integer

```basic
numstr score, $0340      # writes "042\0" to $0340 (always 3 digits, zero-padded)
var n = str_to_int("42") # compile-time: Expr::Number(42)

print str$(score)                # print 8-bit int as 3-digit decimal string ("000"–"255")
print "Score: " + str$(score)   # usable in string concat print context
var s: string = str$(n)          # assign to string var (shared static buffer)
```

`numstr` converts an 8-bit variable to a 3-character decimal ASCII string (always 3 digits, e.g. `5` → `"005"`) stored at the given absolute address, followed by a null terminator. The keyword is `numstr` (not `int_to_str`).

`str$(n)` is the expression form: converts an 8-bit value to a 3-digit null-terminated decimal string and returns a pointer to it (stored in a permanent ZP pair). Always 3 digits with leading zeros (`"000"`–`"255"`). Uses a single shared 4-byte static buffer — calling `str$(n)` again overwrites the previous result.

---

## C64 Memory Map (key addresses)

| Address | Description |
|---|---|
| `$0286` | Cursor / text colour |
| `$0400–$07E7` | Screen RAM (1000 chars) |
| `$D800–$DBE7` | Colour RAM |
| `$D011` | VIC-II control (BMM bit = bitmap mode) |
| `$D012` | Raster line counter |
| `$D018` | VIC-II memory layout register |
| `$D020` | Border colour |
| `$D021` | Background colour |
| `$C000–$CFFF` | Free RAM — used for arrays |
| `$E544` | KERNAL CLS |
| `$E566` | KERNAL HOME (cursor reset) |
| `$FFD2` | KERNAL CHROUT (output character) |
| `$FFE4` | KERNAL GETIN (read key, no wait) |
| `$FFF0` | KERNAL PLOT (get/set cursor position; C=0=SET, C=1=READ) |
| `$FFF3` | KERNAL IOBASE (returns CIA1 base address $DC00 in X/Y) |

---

## CLI Reference

```
ub build <input.ub> [OPTIONS]

  -o, --output <file>   Output .prg file (default: <input>.prg)
  -v, --verbose         Show full ZP layout + code hex dump after build
  --no-stub             Skip the BASIC SYS stub (code loads at $0801)
  --debug               Also produce .sym, .dbg and .vs debugger files
  --asm                 Also produce a readable 6502 codegen .asm listing
  --d64 [file]          Also produce a .d64 disk image;
                          without a filename defaults to <output>.d64
  --add <file>          Add an extra file to the .d64 disk image;
                          may be repeated for multiple files
  --explicit            Require :type on every var / sub-param / fn-param
  --basic-print         C64 BASIC PRINT spacing (spaces around numbers, ',' zones)
  -h, --help            Show help
```

A memory map is always printed on successful build (variables, subroutines, arrays,
load address). `--verbose` additionally shows the internal ZP allocation (plot helper,
data pointer) and a full hex dump of the generated machine code.

`--debug` writes three files next to the `.prg`, using the output file's stem:

- `.sym`: KickAssembler-compatible importable symbols
- `.dbg`: C64Debugger/RetroDebugger segment and address labels
- `.vs`: VICE monitor `al` commands, loadable with `-moncommands` or `ll`

The exports include program boundaries, variables, arrays, subroutines, and BASIC
labels. The `.dbg` format does not yet include instruction-to-source-line mappings.

---

## Adding a New Feature — Quick Guide

1. **Token** — `lexer.rs`: add variant to `Token` enum + match arm in `read_ident()` / `tokenize()`
2. **AST** — `ast.rs`: add variant to `Expr` or `Stmt`
3. **Parser** — `parser.rs`: handle the new token in `parse_stmt()` or `parse_primary()`
4. **Codegen** — `codegen.rs`: implement in `gen_stmt()` or `eval_expr()`
5. **Tests** — each file has a `#[cfg(test)]` section; add unit tests there and integration tests in `tests/integration_tests.rs`

### Syntax errors in the parser

`Parser::syntax_error` reports one error per line (consequences are dropped); `expect_name`,
`expect_const`, `expect_filename`, `expect_on_off`, `check_closed` (block open at the end of the file),
`parse_call_args`, `at_stmt_end`. `parse_primary` reports a missing value and leaves newlines / closers
to the caller, so a new statement only needs `parse_expr` for its operands. `loop_depth` guards
`break` / `continue`. Tests: `tests/compile_checks.rs`. The `--asm` listing must reassemble to the PRG
bytes in KickAssembler and VMA (`asm_listing.rs`: `Names`, `.abs`, BASIC line). CRT: `build_magic_desk_crt`
starts the program from `$0100` with BASIC set up and `$A474` (READY) as return address.

### Names, spellings, checks (1.8.0)

- `soft_words::soften`: a non-structural keyword (`HARD` lists the structural ones) that the program declares
  becomes `Token::Ident` where it stands for the name; `is_command_word` keeps `<command> <word>` pairs. A new
  statement with a sub-word (`foo bar`) needs a line there, a new structural word one in `HARD`.
- `Parser::parse_target` → `Target` (variable / element / field) is the store target of assignments, `op=`,
  `inc` / `dec`, `read`, `swap`; `settle_target` evaluates an impure index once. `is_plain_statement`: contextual
  statement words (`restore`, `swap`, `locate`). `parse_select` lowers everything but one byte per case.
- `PRELUDE` (parser.rs): `instr`, `ucase$`, `lcase$`, `hex$`, `inkey$` written in UB, appended when called.
- `check::check` runs on the flattened AST before `extract_signed`; it reports certain mistakes only
  (`Kind::Unknown` / `Value::Unknown` pass). Lowering that makes extra statements must push the same number of
  `statement_lines` entries, else every later line number shifts.
- `Codegen::emit_fn_call`: every call inside an expression; saves scratch ZP and, inside a string build
  (`str_building`), DST / ROOM. String results: pointer in `fn_ret_zp` (`emit_str_return`), copied at once by the
  caller; routines reachable from a `fn` have their own scratch buffers (`fn_routines`, `str_tmp_bufs`).
- Locals (`scopes.rs`): `Parser::parse` makes a trial pass (records routine spans per file, includes too), then
  `Scopes::new` decides and `apply` renames a routine's `var` / `dim` / `for` names to `routine@name`, but only when
  another region declares the same name (other programs compile as before); `restore_names` cleans messages. `Token::Let`
  is separate from `Var`: `let` in a routine assigns to an existing global. A routine's variable used by the main program is an error.
- Struct variables: a one-element struct array in `struct_scalars` (`declare_struct`, index 0); a whole struct is
  `Expr::StructAddr`, a copy `Stmt::Memcopy` (`whole_struct`, `parse_struct_copy`). Struct params have `idx = Var(param)`.
- `passes_byte` / `needs_word_math` / `byte_expr_max` (codegen.rs): byte sums are 16-bit in `gen_word_assign` and `print`;
  conditions and `var c = a + b` stay bytes (`check_byte_overflow` warns). `option integer`: `wide_default`, `default_type`.
- `string * n`: `Parser::str_lens` → `SourceOptions::str_lens` → `cap_of` / `tmp_cap` (strings.rs).
- `check::unreachable`: statements after a top-level `end`.
- Tests: `tests/basic_syntax.rs`.

### Codegen tests

- `tests/common/cpu6502.rs` — full 6502 emulator (KERNAL calls trapped, `CHROUT` captured).
- `tests/codegen_semantics.rs` — runs compiled programs and checks variable values against
  Rust-computed results (every operator × value pairs, conditions, loops, arrays). Behaviour
  tests: keep them green when changing codegen.
- `tests/codegen_opt.rs` — exact byte shape / cycle bounds of the optimised code paths.
- `tests/differential_fuzz.rs` (`#[ignore]`) — random programs compiled with this tree and a
  reference `ub` (e.g. a build of an older commit), results compared on the emulator:
  `UB_REFERENCE=path/ub.exe cargo test --release --test differential_fuzz -- --ignored`

### Codegen optimisation notes (codegen/opt.rs)

- Conditions (`if`/`while`/`until`/`select`) compile via `gen_cond_jump` to `CMP` + branch;
  `x > n` → `>= n+1`; `and`/`or` of comparisons short-circuit only when the right side is
  side-effect free (`is_pure`). `while`/`until` keep their "value == 1 is true" rule for plain
  values (`Truth::EqualsOne`), `if` uses non-zero. `while` is rotated (condition at the bottom).
- Constants / byte variables are used directly as operands (`ADC #n`, `CMP zp`); evaluation
  order is left-to-right unless the reordered side is pure.
- `x = x ± 1|2` → `INC`/`DEC` (word: ±1). Arrays with a variable index use `base,Y` (indices
  are 8-bit). Back branches fall back to `JMP` when out of range.
- `a_cache`: after `STA x` of a byte assignment, the next statement's leading `LDA x` is
  skipped — only if the value's code ends with a flag-setting op on A, and the next statement
  is one whose first byte can't be a jump target (`may_reuse_a`). The policy lives in
  `gen_stmt` so the top-level pass-1 loop obeys it too.

---

## Known Limitations

| Feature | Limitation |
|---|---|
| Integer arithmetic | `var`/`byte` 8-bit unsigned, wraps (`var c = a + b` stays a byte by design — see `can_be_word_result`; it warns); a constant that cannot fit warns (`check_byte_overflow`); `integer` signed 16-bit (`signed_vars`), `word` unsigned 16-bit |
| Zero page budget | Permanent ZP is `$02–$4F` (78 bytes): every variable and sub/fn parameter takes 2 bytes, every running `for` loop 2 more (freed when the loop ends, if its body declared no variables). Since 1.6.4 `compile()` retries with variables spilled to RAM (`spill.rs`, `spill_enter`/`spill_exit` proxy slots); "out of zero page" only when even that fails |
| Subroutines | No recursion — ZP parameter slots are statically allocated |
| `END` in QBasic routines | In a routine closed by `END SUB` / `END FUNCTION` a bare `end` alone on its line is program end (`qb_routine`), so its blocks must close QBasic-style |
| Local variables | Static storage, not per call (`option recursion`) |
| Struct types | One subscript per struct array; element ≤ 256 bytes (fields use an 8-bit Y offset; checked in the `type` parser); `word` fields unsigned, `integer` signed (`FieldKind::Integer`); string fields fixed-length (≤ 254); struct params by reference |
| String vars | Computed values: 80-char buffer per variable (cut at 80), string-array element values: 31-char slots — `option strings n, m` (`str_cap` / `str_slot`); no heap; ordering is PETSCII byte order (no locale) |
| `rnd()` | Simple LCG, not cryptographic; period = 256 |
| `abs()` / `sgn()` / `min()` / `max()` | 8-bit values only; `abs`/`sgn` treat values as signed (bit 7 = negative → `abs` two's-complements, `sgn` returns `$FF`); `min`/`max` are unsigned (0–255) |
| `plot` | Out-of-range pixels are silently clipped (CheckPlot: Y ≥ 200 or X ≥ 320 → skip) |
| `mplot` | No bounds checking — x must be 0–159, y must be 0–199 |
| `rect` | No bounds checking — x: 0–319, y: 0–199; x1≤x2 and y1≤y2 not enforced (degenerate/inverted rects produce undefined output) |
| `plot4` | No bounds checking — x must be 0–79, y must be 0–49 (block mode) |
| `circle4` | Clips off-screen block pixels; useful radius is roughly 0–49 in 80×50 block mode |
| `chr$` | No PETSCII↔ASCII mapping — n is passed as-is to CHROUT |
| `music play` | Requires `load sid`; emits one shared wrapper (last `music play` wins if called multiple times) |
| Error reporting | Compile-time only; `onerr goto` handles failed disk commands at runtime |
| `fn` return values | 16-bit (`: word` / `as integer`) and float returns are word results everywhere since 1.6.3 (`can_be_word_result` knows `fn_ret_types`); a 16-bit result in a pure 8-bit expression still uses the lo byte |
| `fn` bodies inside `sub` | Not scanned recursively by pre_scan helpers (has_plot_stmt, etc.) — any required ZP helpers must be detected at the top level |
