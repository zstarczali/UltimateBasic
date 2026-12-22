"""Builds the native Ultimate Basic 64 IDE (native/ide.prg + ide.d64).

  python native/build.py            (needs VMA: ../VMA/target/release/vma(.exe) or `vma` on PATH,
                                     and this repo's `ub`: target/release/ub(.exe), built if missing)

Steps: font + tables + messages + keywords -> asm/*.asm; rt.asm, stub.asm, core.asm -> *.bin (VMA);
gen.ub (constants shared by ide.ub and the assembly); ide.ub -> ide.prg (ub).
The keyword and message lists below are the single source of their numbers.
"""
from concurrent.futures import ThreadPoolExecutor
import os
import re
import tempfile
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ASM = os.path.join(HERE, "asm")
ROOT = os.path.dirname(HERE)

KEYWORDS = [
    "var", "let", "dim", "as", "const", "print", "if", "then", "else", "elseif",
    "end", "endif", "while", "wend", "for", "to", "step", "next", "loop", "repeat",
    "until", "do", "break", "continue", "exit", "label", "goto", "sub", "fn", "function",
    "return", "call", "poke", "cls", "color", "border", "bg", "text", "inc", "dec",
    "rem", "and", "or", "xor", "not", "mod", "shl", "shr", "peek", "rnd",
    "inkey", "getch", "joy", "chr$", "cursor", "at", "wait", "delay", "sys", "bye",
    "array", "array_word", "word", "int", "byte", "integer", "raster", "poke16", "peek16", "spc",
    "select", "case", "is", "abs", "data", "read", "restore", "gosub", "true", "false",
    "graphics", "gcls", "plot", "erase", "line", "rect", "circle", "display", "on", "off",
    "sprite", "multicolor", "multi", "expand", "priority", "sprite_frame", "sprite_hit", "sprite_bg_hit", "box_hit", "sound",
    "sfx", "sid", "volume", "stop", "sprdef", "sprhit", "sprbghit", "left$", "right$", "mid$",
    "str$", "len", "val", "asc", "string", "input", "asm",
    "load", "save", "open", "close", "music", "play", "pause", "resume",
    "lowercase", "uppercase", "mplot", "paint", "sin", "cos", "fill", "memcopy", "fast", "scroll", "double", "flip",
    "screen", "min", "max", "mouse_x", "mouse_y", "mouse_btn", "mouse_x_hi",
    "reu", "stash", "fetch", "swap", "reu_present", "reudet", "include", "type", "endtype", "map", "map_tile", "map_color", "incbin",
    "sqr", "exp", "log", "atn", "tan", "fix", "sgn", "cint", "single", "float", "using",
    "irq", "irq_exit", "cia_timer", "chain", "charset", "chardef", "block", "plot4", "circle4", "hex", "bin", "palette",   # (sqr-cint: in this order)
]

# Statements and functions the compiler takes from a table (CTAB, see stmt_table in compiler.ub): the
# words (keywords; "x" / "y" are the names x and y), the fewest and most arguments (a missing optional
# one is $FFFF), the run-time routine (it pops the arguments; a function pushes its value), function?
TABLE = [
    (["graphics", "on", "multicolor"], 0, 0, "s_gonm"), (["graphics", "on", "double"], 0, 0, "s_gond"), (["graphics", "on", "block"], 0, 0, "s_gonb"), (["graphics", "on"], 0, 0, "s_gon"), (["graphics", "off"], 0, 0, "s_goff"), (["gcls"], 0, 0, "s_gcls"),
    (["display", "on"], 0, 0, "s_dispon"), (["display", "off"], 0, 0, "s_dispoff"),
    (["plot", "erase"], 2, 2, "s_plote"), (["plot", "xor"], 2, 2, "s_plotx"), (["plot"], 2, 2, "s_plot"),
    (["line", "erase"], 4, 4, "s_linee"), (["line", "xor"], 4, 4, "s_linex"), (["line"], 4, 4, "s_line"),
    (["rect", "erase"], 4, 4, "s_recte"), (["rect", "xor"], 4, 4, "s_rectx"), (["rect"], 4, 4, "s_rect"),
    (["circle"], 3, 3, "s_circle"), (["circle4"], 3, 3, "s_circ4"),
    (["plot4", "erase"], 2, 2, "s_plot4e"), (["plot4"], 2, 2, "s_plot4"),
    (["sprite", "on"], 1, 1, "s_spron"), (["sprite", "off"], 1, 1, "s_sproff"),
    (["sprite", "color"], 2, 2, "s_sprcol"), (["sprite", "multicolor"], 2, 2, "s_sprmc"),
    (["sprite", "expand", "x"], 2, 2, "s_sprxx"),
    (["sprite", "expand", "y"], 2, 2, "s_spryy"), (["sprite", "priority"], 2, 2, "s_sprpri"),
    (["sprite"], 3, 4, "s_sprite"), (["sprite_frame"], 2, 3, "s_sprframe"),
    (["sound"], 3, 3, "s_sound"), (["sfx"], 3, 4, "s_sfx"),
    (["sid", "volume"], 1, 1, "s_sidvol"), (["sid", "stop"], 0, 0, "s_sidstop"),
    (["wait"], 1, 1, "s_wait"),
    (["sprite_hit"], 0, 0, "f_sprhit", True), (["sprite_bg_hit"], 0, 0, "f_sprbg", True),
    (["box_hit"], 8, 8, "f_boxhit", True),
    (["mplot"], 3, 3, "s_mplot"), (["paint"], 2, 2, "s_paint"),
    (["sin"], 1, 1, "f_sin", True), (["cos"], 1, 1, "f_cos", True),
    (["reu", "stash"], 4, 4, "s_reust"), (["reu", "fetch"], 4, 4, "s_reufe"), (["reu", "swap"], 4, 4, "s_reusw"),
    (["reu_present"], 0, 0, "f_reupres", True),
    (["map_tile"], 2, 2, "f_maptile", True), (["map_color"], 2, 2, "f_mapcolor", True),
    (["fill", "color"], 1, 1, "s_fillcol"), (["fill"], 3, 3, "s_fill"), (["memcopy"], 3, 3, "s_mcopy"),
    (["screen"], 3, 4, "s_screen"), (["min"], 2, 2, "f_min", True), (["max"], 2, 2, "f_max", True),
    (["mouse_x"], 0, 0, "f_mousex", True), (["mouse_y"], 0, 0, "f_mousey", True),
    (["mouse_btn"], 0, 0, "f_mousebtn", True), (["mouse_x_hi"], 0, 0, "f_mousexh", True),
    (["flip"], 0, 0, "s_flip"), (["cls", "fast"], 0, 0, "s_clsf"), (["cls"], 0, 0, "s_cls"),
]
HELPREU = 0x8301            # UB64HELP in REU bank 5 (defs.ub HELPREU)
RTREU = 0x2001              # UB64RT (rtlink.bin + rt.bin) in REU bank 7, after UB64X
XREU = 0x1001               # UB64X (the compiler's modules: inmap.bin) in REU bank 7 (above the recovery data)
ASM_HOFF = 0x1700           # inasm.bin in UB64HELP after the compiler's parts (compiler.ub: ASM_HOFF) ...
ASM_ROOM = 0x0B00           # ... in this much room, then the overlays (OVL_HOFF)
OVL_HOFF = ASM_HOFF + ASM_ROOM
OVL_LEN = 0x0610            # an overlay: CHI_LNK-$A6FF (compiler.ub: OVL_LEN)
OVL_RE = re.compile(r"^# overlay (\w+)\n(.*?)^# end overlay\n", re.M | re.S)


PARK = 0x8800                # the other overlays while one is compiled at CHI_LNK (dropped): between the
PARK_END = 0xA0F0            # third part and the window, where UB64C has nothing ...
PARK_AT = "\norg CHI_LNK\n"
PARK2 = 0xB000               # ... and those that do not fit there between the fourth and the second part
PARK2_END = 0xC280
PARK2_AT = "\norg CHI_ORG\n"
PARK3 = 0xCB00               # ... and after everything else


def parked(a):
    # (what is past $FFFF there goes on at $0000: it is dropped, only its place must not be UB64C's)
    return PARK <= a < PARK_END or PARK2 <= a < PARK2_END or a >= PARK3 or a < 0x0801


def overlay_source(src, keep):
    """compiler.ub with overlay `keep` (index) of its "# overlay" sections at its place (CHI_LNK) and the
    others parked at PARK ($8800-$A0EF, after the third part: never part of UB64C). Every overlay stays
    in every build, so the compiler sees the same program (which variables go to RAM, ...)."""
    secs = OVL_RE.findall(src)
    n = [0]

    def one(m):
        i = n[0]
        n[0] += 1
        return m.group(0) if i == keep else ""
    out = OVL_RE.sub(one, src)
    # by their sizes in the last build (with room to grow), each into the first park where it fits
    sizes = ovl_slots(secs)
    p1, p2, p3, used, used2 = "", "", "", 0, 0
    for i, sec in enumerate(secs):
        if i == keep:
            continue
        text = "# overlay %s\n%s# end overlay\n" % sec
        if used + sizes[i] + 128 <= PARK_END - PARK:
            p1 += text
            used += sizes[i]
        elif used2 + sizes[i] + 128 <= 0xC000 - PARK2:   # (its RAM variables: $C000)
            p2 += text
            used2 += sizes[i]
        else:
            p3 += text
    if PARK_AT not in out or PARK2_AT not in out:
        sys.exit("compiler.ub: no org CHI_LNK / CHI_ORG")
    out = out.replace(PARK_AT, "\norg $%04X\n%s%s" % (PARK, p1, PARK_AT), 1)
    if p2:
        out = out.replace(PARK2_AT, "\norg $%04X\n%s%s" % (PARK2, p2, PARK2_AT), 1)
    if p3:
        out += "\norg $%04X\n%s" % (PARK3, p3)
    return out


def parked_calls(lst):
    """jsr / jmp into the parked overlays from outside them"""
    labs = labels_of(lst)
    bad = []
    for m in re.finditer(r"^\s+(jsr|jmp)\s+([a-z_][a-z_0-9]*)\s*; \$([0-9A-F]{4}):", lst, re.M):
        at, to = int(m.group(3), 16), labs.get(m.group(2))
        if to is not None and to >= 0xFF81:     # the KERNAL's jump table: its call, not the overlay's there
            continue
        if to is not None and not m.group(2).startswith("loc_") and parked(to) and not parked(at):
            bad.append("%s at $%04X" % (m.group(2), at))
    return bad
CTAB_SIZE = 0x180           # the tables at $C100 (statements, 256 bytes) and FTAB $C200 (functions, 128)
TOKENS = 0x8210             # the compiler's token arrays (defs.ub: TT), after its first part
CHI_MID = 0x8300            # the compiler's third part: $8300-$87FF
CHI_LNK = 0xA0F0            # the compiler's linker: an overlay over the IDE's font ($A0F0-$A6FF)
CHI_P4 = 0xA800             # the compiler's fourth part: over the IDE's line table ($A800-$AFFF)


LOGO_SIZE = 5 * 160

HELPLN = 512 + 48 * 20 + 16 * 80   # the help lines in UB64HELP (ide.ub HELPLN)


def help_lines_bytes(hl):
    """The help lines from HELPLN: a table of n + 1 offsets (words, from HELPLN) and the lines without their
    trailing spaces; line i is offset[i] .. offset[i + 1] (bit 15: it starts with 2 spaces, not stored)."""
    tab = bytearray()
    txt = bytearray()
    base = 2 * (len(hl) + 1)
    for line in hl:
        if len(line) > 80:
            sys.exit("help.txt: a line over 80 characters: " + line)
        line = line.rstrip()
        ind = line.startswith("  ")         # the 2 leading spaces: bit 15 of the offset (ide.ub help_draw)
        tab += (base + len(txt) + (0x8000 if ind else 0)).to_bytes(2, "little")
        txt += (line[2:] if ind else line).encode("ascii")
    tab += (base + len(txt)).to_bytes(2, "little")
    return bytes(tab + txt)


def logo_bytes():
    """logo.txt (40 rows of 160 pixels) -> 5 bitmap strips of 20 cells: the 160 bytes of one text
    row of the box, in the order of the bitmap (a cell's 8 bytes, then the next cell)"""
    rows = open(os.path.join(HERE, "logo.txt"), encoding="utf-8").read().splitlines()
    if len(rows) != 40 or any(len(r) != 160 for r in rows):
        sys.exit("logo.txt: 40 rows of 160 characters")
    out = bytearray()
    for cr in range(5):
        for c in range(20):
            for y in range(8):
                bits = rows[cr * 8 + y][c * 8:c * 8 + 8]
                out.append(sum(0x80 >> i for i, ch in enumerate(bits) if ch == "#"))
    assert len(out) == LOGO_SIZE
    return bytes(out)

def table_bytes(rt_entries):
    """CTAB: the statements of TABLE (256 bytes), then FTAB: its functions (128 bytes); 5 bytes an entry"""
    tabs = [bytearray(), bytearray()]
    for t in TABLE:
        words, lo, hi, entry = t[:4]
        fn = len(t) > 4
        w = [250 if x == "x" else 251 if x == "y" else KEYWORDS.index(x) + 1 for x in words] + [0, 0]
        a = (rt_entries[entry] - 0x0812) // 3      # the routine's place in rt's jump table
        assert 0 <= a < 256 and 0 <= hi - lo < 8 and hi < 16
        tabs[fn] += bytes(w[:3] + [(0x80 if fn else 0) | (hi - lo) << 4 | hi, a])
    for t, room, name in ((tabs[0], 0x100, "statements"), (tabs[1], 0x80, "functions")):
        t.append(0)
        if len(t) > room:
            sys.exit("TABLE has too many %s" % name)
    return bytes(tabs[0].ljust(0x100, b"\0") + tabs[1].ljust(0x80, b"\0"))

MESSAGES = [
    ("SYNTAX", "syntax error"),
    ("UNKNOWN", "unknown statement"),
    ("EXP_EQ", "expected ="),
    ("EXP_RPAR", "expected )"),
    ("EXP_EXPR", "expected an expression"),
    ("UNDEF", "undefined name: "),
    ("KIND", "wrong kind of name: "),
    ("SYMFULL", "too many names"),
    ("NEST", "blocks nested too deep"),
    ("NOBLOCK", "end without a block"),
    ("NEXT", "next without for"),
    ("LOOP", "loop without do"),
    ("OPEN", "block not closed, opened in line "),
    ("ARRMEM", "out of array memory"),
    ("TOOBIG", "program too large"),
    ("DBLARR", "flip: the arrays reach $A000"),
    ("STRING", "strings are not supported here"),
    ("VARS", "too many variables"),
    ("DUP", "name already used: "),
    ("EXP_THEN", "expected then"),
    ("EXP_TO", "expected to"),
    ("FIXUPS", "too many forward references"),
    ("ARGS", "wrong number of arguments"),
    ("BREAK", "break outside a loop"),
    ("SUBNEST", "sub inside a block"),
    ("EXP_NAME", "expected a name"),
    ("COMPLEX", "expression too complex"),
    ("UNTIL", "until without repeat"),
    ("WEND", "wend without while"),
    ("ELSE", "else without if"),
    ("CASE", "case without select"),
    ("EXP_CONST", "expected a constant"),
    ("LINES", "too many lines (1024)"),
    ("LONGLINE", "line would be too long"),
    ("NOVALUE", "sub has no value: "),
    ("DATA", "too much data"),
    ("COMPILING", "compiling..."),
    ("OK", "ok - bytes: "),
    ("FNAME", "file name: "),
    ("LOADING", "loading..."),
    ("SAVING", "saving..."),
    ("SAVED", "saved"),
    ("DISKERR", "disk error "),
    ("NOREU", "needs a reu (512 kb or more)"),
    ("GOTO", "go to line: "),
    ("ERRLINE", " - line "),
    ("LOADED", "loaded - lines: "),
    ("LN", "ln "),
    ("RECOVERED", "source recovered from the reu"),
    ("PRGNAME", "prg name: "),
    ("RETURN", "return without gosub"),
    ("NOTSUP", "not supported by ub64: "),
    ("NOCOMP", "the compiler (ub64c) was not found on the start disk"),
    ("BRANCH", "branch too far"),
    ("ASMOPEN", "asm { without }"),
    ("NOSID", "no sid file"),
    ("INCNEST", "include inside an include"),
    ("NOINC", "cannot read the include file"),
    ("NOMAP", "cannot read the file"),
    ("SKIP", "skip is past the end of the file"),
    ("SMALLMAP", "map view needs a map of at least 40 x 25"),
    ("MVIEW", "map view: the program reaches $3C00"),
    ("BADMAP", "not a map file"),
    ("BIGMAP", "the map is too large"),
    ("SIDPLACE", "sid / map / incbin overlaps the program"),
    ("NOPAL", "no 16 colours in the palette file"),
]

# keywords that are another spelling of one before them (the same number: the compiler sees one word)
ALIASES = {"multi": "multicolor", "sprhit": "sprite_hit", "sprbghit": "sprite_bg_hit", "reudet": "reu_present"}

TABLES_ROWS = 25
TYPE_WORDS = {"word", "int", "byte", "integer", "array", "array_word", "as", "string"}
FUNC_WORDS = {"peek", "peek16", "rnd", "inkey", "getch", "joy", "chr$", "abs", "spc", "true", "false", "on", "off",
              "sprite_hit", "sprite_bg_hit", "box_hit", "sprhit", "sprbghit", "sin", "cos", "min", "max",
              "mouse_x", "mouse_y", "mouse_btn", "mouse_x_hi", "reu_present", "reudet", "map_tile", "map_color",
              "left$", "right$", "mid$", "str$", "len", "val", "asc"}


def write(path, text):
    with open(path, "w", newline="\n") as f:
        f.write(text)


def byte_lines(data):
    out = []
    for i in range(0, len(data), 16):
        out.append("    .byte " + ", ".join("$%02X" % b for b in data[i:i + 16]))
    return out


def gen_asm():
    # tables: shadow row and bitmap row addresses
    sh = [0xC400 + r * 80 for r in range(TABLES_ROWS)]
    bm = [0xE000 + r * 320 for r in range(TABLES_ROWS)]
    mx = [0xD000 + r * 40 for r in range(TABLES_ROWS)]
    t = ["; generated by native/build.py"]
    # syntax colour of every keyword number (0: not a keyword)
    cls = [0xF0] + [0x50 if k in TYPE_WORDS else 0xA0 if k in FUNC_WORDS else 0x30 for k in KEYWORDS]
    t.append("K_REM_ID = %d" % (KEYWORDS.index("rem") + 1))
    t.append("kw_class:")
    t += byte_lines(cls)
    for name, vals in (("sh", sh), ("bm", bm), ("mx", mx)):
        t.append(name + "_lo:")
        t += byte_lines([v & 0xFF for v in vals])
        t.append(name + "_hi:")
        t += byte_lines([v >> 8 for v in vals])
    # (the messages' addresses are here, not with the texts: $8260-$87FF is full)
    t += ["msg_tab:", "    .word 0"]
    for i, _ in enumerate(MESSAGES):
        t.append("    .word msg_%d" % (i + 1))
    write(os.path.join(ASM, "tables.asm"), "\n".join(t) + "\n")

    m = ["; generated by native/build.py"]
    for i, (_, text) in enumerate(MESSAGES):
        m.append("msg_%d:" % (i + 1))
        m += byte_lines(list(text.encode("ascii")) + [0])
    write(os.path.join(ASM, "msgs.asm"), "\n".join(m) + "\n")

    k = ["; generated by native/build.py: length, name, number", "kw_table:"]
    for i, kw in enumerate(KEYWORDS):
        k += byte_lines([len(kw)] + list(kw.encode("ascii")) + [KEYWORDS.index(ALIASES.get(kw, kw)) + 1])
    k.append("    .byte 0")
    write(os.path.join(ASM, "keywords.asm"), "\n".join(k) + "\n")


OVL_SIZES = os.path.join(ASM, "ovl_sizes.txt")


def ovl_slots(ovl_names):
    """the room of each overlay in UB64HELP: its size in the last build (asm/ovl_sizes.txt) and a
    little more, in steps of 32 bytes (OVL_LEN when it is not known)"""
    known = {}
    if os.path.exists(OVL_SIZES):
        for line in open(OVL_SIZES):
            nm, n = line.split()
            known[nm] = int(n)
    return [(known[nm] + 64) // 32 * 32 if nm in known else OVL_LEN for nm, _ in ovl_names]


def ovl_offsets(ovl_names):
    out, off = [], 0
    for n in ovl_slots(ovl_names):
        out.append(off)
        off += n
    return out


def find_vma():
    for p in (os.path.join(ROOT, "..", "VMA", "target", "release", "vma.exe"),
              os.path.join(ROOT, "..", "VMA", "target", "release", "vma")):
        if os.path.exists(p):
            return os.path.abspath(p)
    p = shutil.which("vma")
    if p:
        return p
    sys.exit("vma not found (build ../VMA or put vma on PATH)")


def find_ub():
    for p in (os.path.join(ROOT, "target", "release", "ub.exe"), os.path.join(ROOT, "target", "release", "ub")):
        if os.path.exists(p):
            return p
    subprocess.check_call(["cargo", "build", "--release"], cwd=ROOT)
    return find_ub()


def vma(vma_exe, name):
    prg = os.path.join(ASM, name + ".prg")
    r = subprocess.run([vma_exe, "build", name + ".asm", "--raw", "-o", prg],
                       cwd=ASM, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit("vma %s.asm failed:\n%s%s" % (name, r.stdout, r.stderr))
    # (--sym is only written without --raw)
    tmp = os.path.join(ASM, name + ".tmp.prg")
    subprocess.run([vma_exe, "build", name + ".asm", "-o", tmp, "--sym", name + ".sym"],
                   cwd=ASM, capture_output=True, text=True, check=True)
    os.remove(tmp)
    data = open(prg, "rb").read()
    load = data[0] | data[1] << 8
    write_bin = os.path.join(ASM, name + ".bin")
    with open(write_bin, "wb") as f:
        f.write(data[2:])
    os.remove(prg)
    return load, data[2:]


def symbols(name):
    syms = {}
    for line in open(os.path.join(ASM, name + ".sym")):
        mm = re.match(r"\s*\.label\s+(\w+)\s*=\s*\$([0-9A-Fa-f]+)", line)
        if mm:
            syms[mm.group(1)] = int(mm.group(2), 16)
    return syms


def jump_table(name, first, stop_label):
    """`JMP target ; $addr` lines from the top of an asm file, until stop_label."""
    entries = []
    for line in open(os.path.join(ASM, name + ".asm")):
        if line.startswith(stop_label + ":"):
            break
        mm = re.match(r"\s+JMP\s+(\w+)", line)
        if mm:
            entries.append(mm.group(1))
    return [(e, first + 3 * i) for i, e in enumerate(entries)]

# 6502 instruction lengths by opcode (rt_link_data decodes rt.bin for relative branches)
OPLEN = [1] * 256
for _m, _n in ((0x00, 1), (0x20, 3), (0x40, 1), (0x60, 1)):
    OPLEN[_m] = _n
for _op in range(256):
    _a, _b, _c = _op >> 5, (_op >> 2) & 7, _op & 3
    if _c == 1:
        OPLEN[_op] = 2 if _b in (0, 1, 2, 4, 5) else 3
    elif _c == 2 and _op not in (0x82, 0xC2, 0xE2):
        OPLEN[_op] = {0: 2, 1: 2, 2: 1, 3: 3, 4: 1, 5: 2, 6: 1, 7: 3}[_b]
        if _op == 0xA2:
            OPLEN[_op] = 2
    elif _c == 0:
        if _b == 4:
            OPLEN[_op] = 2          # branches
        elif _b in (1, 5):
            OPLEN[_op] = 2
        elif _b in (3, 7):
            OPLEN[_op] = 3
        elif _b == 0 and _a >= 5:
            OPLEN[_op] = 2          # LDY/CPY/CPX #
        elif _b in (2, 6):
            OPLEN[_op] = 1


RTLINK = 0xB000      # rtlink.bin while the compiler runs (see rt_link in compiler.ub): it is kept at the end
                     # of UB64HELP (REU bank 5) and fetched into the IDE's screen shadow, which the swapper
                     # restores after the compile


RT_SHARED = {"s_save", "s_open", "s_close", "s_chkout", "s_clrch", "s_mstop", "s_mpause", "s_mres", "s_mplot", "f_sin", "s_mcopy", "s_clsf", "s_scrx", "s_scry", "s_flip"}


FPTR = 0x14                 # the floating-point runtime's zero-page pointer (BASIC's LINNUM)
FDATA = 0xCE60              # ... and its RAM: after the IDE's swapper ($CC00-$CE5F; stub.bin is checked)


def float_asm(base, name):
    """asm/<name>: the PC compiler's floating-point runtime (ub float-runtime) assembled at `base`, as
    .byte lines with its f_* entries as fl_* = address; returns its length, its <> bytes (offset, kind 1
    low / 2 high, the whole value) and its RAM size"""
    ub = find_ub()
    binf, symf = os.path.join(ASM, "_float.bin"), os.path.join(ASM, "_float.sym")
    subprocess.run([ub, "float-runtime", "%04X" % base, "%02X" % FPTR, "%04X" % FDATA, binf, symf], check=True)
    code = open(binf, "rb").read()
    lines = ["; generated by native/build.py (float_asm) from the PC compiler's floating-point runtime"]
    refs, data = [], 0
    for line in open(symf):
        m = re.match(r"(f_\w+) = \$([0-9A-F]{4})", line)
        if m:
            lines.append("fl_%s = $%s" % (m.group(1)[2:], m.group(2)))
        m = re.match(r"; byte (\d+) (\d) (\d+)", line)
        if m:
            refs.append((int(m.group(1)), int(m.group(2)), int(m.group(3))))
        m = re.match(r"; data (\d+)", line)
        if m:
            data = int(m.group(1))
    os.remove(binf)
    os.remove(symf)
    lines += byte_lines(code)
    write(os.path.join(ASM, name), "\n".join(lines) + "\n")
    return len(code), refs, data


def rt_link_data(vma_exe, rt, rsyms, fbase, frefs):
    """Relocation data so the compiler copies only the run-time routines a program calls.

    The image is cut into regions at every jump-table target (region 0 = BASIC line + jump
    table, always in the program). rt.asm is assembled a second time at another origin: the
    bytes that differ are the absolute addresses inside the image (all of them 16-bit)."""
    src = open(os.path.join(ASM, "rt.asm")).read()
    shift = 0x1101
    float_asm(fbase + shift, "float_shift.asm")
    open(os.path.join(ASM, "rt_shift.asm"), "w", newline="\n").write(
        src.replace("* = $0801", "* = $%04X" % (0x0801 + shift), 1).replace('.include "float_lib.asm"',
                                                                          '.include "float_shift.asm"', 1))
    _, rt2 = vma(vma_exe, "rt_shift")
    for f in ("rt_shift.asm", "rt_shift.bin", "rt_shift.sym", "float_shift.asm"):
        if os.path.exists(os.path.join(ASM, f)):
            os.remove(os.path.join(ASM, f))
    assert len(rt2) == len(rt)
    base = 0x0801
    end = base + len(rt)
    # rt_end (what the arrays' zeroing and the linker's "end" mean) must close the file: code after it
    # would be linked into every program and pull in what it calls
    if not re.search(r"^rt_end:\s*\Z", open(os.path.join(ASM, "rt.asm"), encoding="utf-8").read(), re.M):
        sys.exit("rt.asm: rt_end must be its last line")
    # addresses from the image itself (VMA's .sym of rt.asm is off by the BASIC line's 12 bytes):
    # JMP rt_init at $080D, the jump table from $0812
    nent = len(jump_table("rt", 0x080D, "rt_init")) - 1
    init_addr = rt[0x0D] | rt[0x0E] << 8
    targets = [rt[0x12 + 3 * e] | rt[0x13 + 3 * e] << 8 for e in range(nent)]
    # entries that share the region of the one before them (a program that calls one gets all: they
    # are small, and every region costs rtlink.bin about 17 bytes)
    names = [e for e, _ in jump_table("rt", 0x080D, "rt_data")][1:]
    assert len(names) == nent
    starts = sorted({init_addr} | {t for t, nm in zip(targets, names) if nm not in RT_SHARED})
    regions = [(base, starts[0])] + [(a, b) for a, b in zip(starts, starts[1:] + [end])]
    # a relative branch from one region into another needs them side by side: merge the regions
    # it spans (the code is decoded straight through; data decoded as code only merges more)
    merged = True
    while merged:
        merged = False
        for r in range(1, len(regions)):
            a, b = regions[r]
            i = a
            while i < b:
                op = rt[i - base]
                ln = OPLEN[op]
                if (op & 0x1F) == 0x10 and i + 1 < base + len(rt):
                    d = rt[i + 1 - base]
                    t = i + 2 + (d - 256 if d >= 128 else d)
                    if not a <= t < b and base <= t < end:   # (data decoded as code can point anywhere)
                        lo = min(r, next(k for k, (x, y) in enumerate(regions) if x <= t < y))
                        hi = max(r, next(k for k, (x, y) in enumerate(regions) if x <= t < y))
                        if lo == 0:
                            sys.exit("rt.asm: a branch at $%04X leaves the routines" % i)
                        regions[lo:hi + 1] = [(regions[lo][0], regions[hi][1])]
                        merged = True
                        break
                i += ln
            if merged:
                break

    def region_of(addr):
        for i, (a, b) in enumerate(regions):
            if a <= addr < b:
                return i
        return 255 if addr == end else None

    relocs = []
    # the floating-point runtime's <label / >label bytes (float_asm): their whole values
    brefs = {fbase - base + off: (kind, v) for off, kind, v in frefs if base <= v < end}
    i = 0
    while i < len(rt):
        if i in brefs:
            kind, v = brefs[i]
            tr = region_of(v)
            relocs.append((region_of(base + i), i | kind << 14, v - base, tr))
            i += 1
        elif rt[i] != rt2[i]:
            w1 = rt[i] | rt[i + 1] << 8
            w2 = rt2[i] | rt2[i + 1] << 8
            if w2 - w1 != shift:
                sys.exit("rt.asm: address at $%04X is not a whole word" % (base + i))
            tr = region_of(w1)
            if tr is None:
                sys.exit("rt.asm: $%04X points outside the image" % w1)
            relocs.append((region_of(base + i), i, w1 - base if tr != 255 else 0xFFFF, tr))
            i += 2
        else:
            i += 1
    # dependencies: references, and falling through into the next region
    n = len(regions)
    deps = [{r} for r in range(n)]
    for sr, _, _, tr in relocs:
        # region 0 (BASIC line, jump table, rt_data) is always in the program, and its jumps are not
        # dependencies: the compiler adds the regions of the entries a program calls
        if tr != 255 and sr != 0:
            deps[sr].add(tr)
    for r, (a, b) in enumerate(regions[:-1]):
        body = rt[a - base:b - base]
        ends = body[-1] == 0x60 or (len(body) >= 3 and body[-3] in (0x4C, 0x6C))
        if r > 0 and not ends:
            deps[r].add(r + 1)
    changed = True
    while changed:
        changed = False
        for r in range(n):
            new = set().union(*(deps[d] for d in deps[r]))
            if new != deps[r]:
                deps[r] = new
                changed = True
    # two parts, each fetched to RTLINK in its turn (compiler.ub rt_link): first what every region
    # needs (bit masks, mb bytes each) and every entry's region; then the regions (offset, length)
    # and the addresses to fix
    mb = (n + 7) // 8
    out = bytearray()
    for r in range(n):
        out += sum(1 << d for d in deps[r]).to_bytes(mb, "little")
    ent = len(out)
    for t in targets:
        out.append(region_of(t))
    alen = len(out)
    for a, b in regions:
        out += bytes([(a - base) & 255, (a - base) >> 8, (b - a) & 255, (b - a) >> 8])
    rel = len(out) - alen
    # 5 bytes each: where (offset), what it points at (offset), that region; in the order of the
    # offsets, so the linker follows the source region as it goes (it is not stored)
    assert [r[1] & 0x3FFF for r in relocs] == sorted(r[1] & 0x3FFF for r in relocs) and len(rt) < 0x4000
    for sr, so, to, tr in relocs:
        out += bytes([so & 255, so >> 8, to & 255, to >> 8, tr])
    open(os.path.join(ASM, "rtlink.bin"), "wb").write(out)
    init = region_of(init_addr)
    blen = rel
    print("rtlink.bin %d bytes: %d regions, %d addresses (parts: %d, %d of %d; the addresses in pieces)" %
          (len(out), n, len(relocs), nent, blen, 0xBD00 - RTLINK))
    # compiler.ub: each part up to RL_BASE $BD00, 2 bytes a region to RL_USED $BEE0, its bit mask to
    # $BF00; the addresses are fetched 50 at a time to RT_BUF $BF00
    if RTLINK + max(nent, blen) > 0xBD00 or 0xBD00 + 2 * n > 0xBEE0 or mb > 0x20 or nent > 0xFF:   # (RL_USEDE: a bit each, 32 bytes)
        sys.exit("rtlink.bin is too long (or too many regions / entries)")
    return ["const RL_NREG = %d" % n, "const RL_MSK = $%04X" % RTLINK, "const RL_REG = $%04X" % RTLINK,
            "const RL_ENT = $%04X" % RTLINK, "const RL_EOFF = %d" % ent, "const RL_RELOFF = %d" % (alen + rel),
            "const RL_NREL = %d" % len(relocs), "const RL_INIT = %d" % init,
            "const RT_NENT = %d" % nent, "const RL_MB = %d" % mb, "const RL_RSZ = 4",
            "const RT_CODE = $%04X" % init_addr, "const RL_ALEN = %d" % alen, "const RL_BOFF = %d" % alen,
            "const RL_BLEN = %d" % blen, "const RL_LEN = %d" % len(out),
            "const RL_R0LEN = %d" % (regions[0][1] - regions[0][0])]


def main():
    sys.path.insert(0, os.path.join(HERE, "tools"))
    import mkfont  # noqa: F401  (writes asm/font.asm)
    gen_asm()
    vma_exe = find_vma()

    # the run-time library with the floating-point runtime at its end (before rt_end): first to learn
    # where that is, then with it assembled there
    flen, frefs, fdata = float_asm(0x1000, "float_lib.asm")
    _, rt = vma(vma_exe, "rt")
    fbase = 0x0801 + len(rt) - flen
    float_asm(fbase, "float_lib.asm")
    _, rt = vma(vma_exe, "rt")
    _, frefs, _ = float_asm(fbase, "float_lib.asm")
    if FDATA + fdata > 0xD000:
        sys.exit("the floating-point runtime's RAM reaches $D000")
    _, stub = vma(vma_exe, "stub")
    asm_w, inasm = vma(vma_exe, "inasm")          # the line assembler of asm { } (see inasm.asm)
    map_w, inmap = vma(vma_exe, "inmap")          # map load (see inmap.asm), in UB64X
    if map_w != asm_w:
        sys.exit("inmap.asm does not start where inasm.asm does")
    if len(rt) > 0x3C00:              # (rtlink.bin: offsets below $4000)
        sys.exit("rt.bin too large: %d" % len(rt))
    if len(stub) > 0x400:
        sys.exit("stub.bin too large: %d" % len(stub))
    load, core = vma(vma_exe, "core")
    assert load == 0x8260, hex(load)
    csyms = symbols("core")
    code_end = csyms["core_end"]
    print("rt.bin %d bytes, stub.bin %d bytes, core code $8800-$%04X, core.bin $8260-$%04X" %
          (len(rt), len(stub), code_end - 1, 0x8260 + len(core) - 1))
    if csyms["ide_tables_end"] > 0x8800:
        sys.exit("the IDE's tables at $8260 reach the core at $8800")
    print("IDE tables $8260-$%04X" % (csyms["ide_tables_end"] - 1))
    if code_end > 0xA0F0:
        sys.exit("core code reaches the font at $A0F0")
    if len(stub) > 0x260:
        sys.exit("stub.bin reaches the core at $8800")
    ssyms = symbols("stub")
    rsyms = symbols("rt")

    g = ["# generated by native/build.py - do not edit", ""]
    g.append("# run-time library (rt.asm) entries")
    rt_entries = {}
    for e, a in jump_table("rt", 0x080F, "rt_init")[1:]:
        g.append("const RT_%s = $%04X" % (e.upper(), a))
        rt_entries[e] = a
    g.append("const CTAB = $C100")
    g.append("const FTAB = $C200     # (the functions of TABLE)")
    g.append("const CHI_ORG = $%04X" % (0xC100 + CTAB_SIZE))
    g.append("const CHI_MID = $%04X" % CHI_MID)
    g.append("const CHI_LNK = $%04X" % CHI_LNK)
    g.append("const CHI_P4 = $%04X" % CHI_P4)
    g.append("const ASM_W = $%04X       # the line assembler (inasm.asm), over the compiler's code" % asm_w)
    g.append("const ASM_LEN = %d" % len(inasm))
    ovl_names = OVL_RE.findall(open(os.path.join(HERE, "compiler.ub"), encoding="utf-8").read())
    for (name, _), off in zip(ovl_names, ovl_offsets(ovl_names)):
        g.append("const OVL_%s = $%04X      # an overlay in UB64RT (after OVLREU)" % (name.upper(), off))
    g.extend(rt_link_data(vma_exe, rt, rsyms, fbase, frefs))
    ovlreu = RTREU + os.path.getsize(os.path.join(ASM, "rtlink.bin")) + len(rt)
    g.append("const OVLREU = $%04X     # the compiler's overlays: REU bank 7, after UB64RT's library" % ovlreu)
    g.append("")
    g.append("# IDE core (core.asm) entries")
    for e, a in jump_table("core", 0x8800, "init"):
        g.append("const C_%s = $%04X" % (e.upper(), a))
    for lab in sorted(k for k in csyms if k.startswith("ui_")):
        g.append("const %s = $%04X" % (lab.upper(), csyms[lab]))
    g.append("")
    g.append("# swapper (stub.asm) entries")
    for e, a in jump_table("stub", 0xCC00, "nmi_ignore"):
        g.append("const S_%s = $%04X" % (e.upper(), a))
    g.append("const S_NMI_IGNORE = $%04X" % ssyms["nmi_ignore"])
    # xfer's REU address hi operand (LDX #$08 / STX $DF03 / LDX #$08 / STX $DF05)
    xi = bytes(stub).find(bytes([0xA2, 0x08, 0x8E, 0x03, 0xDF, 0xA2, 0x08, 0x8E, 0x05, 0xDF]))
    if xi < 0:
        sys.exit("stub.asm: xfer's REU address code not found")
    g.append("const S_XHI = $%04X" % (0xCC00 + xi + 6))
    g.append("")
    # the IDE keeps UB64C and UB64HELP in REU bank 5 across a reset: this id (from their sources) at
    # $FFFC-$FFFF of the bank says that they are there and of this build
    bid = build_id()
    hlines = open(os.path.join(HERE, "help.txt"), encoding="utf-8").read().splitlines()
    hl_end = HELPLN + len(help_lines_bytes(hlines))
    lang = next((i for i, l in enumerate(hlines) if l.startswith("# The Ultimate Basic language")), None)
    if lang is None:
        sys.exit("help.txt: no '# The Ultimate Basic language' section")
    g.append("const HELP_LANG = %d     # the help line of the language section (Help / Language)" % lang)
    g.append("const LOGO_HOFF = %d     # the opening screen's logo in UB64HELP: after the help lines" % hl_end)
    g.append("const RTREU = $%04X      # UB64RT in REU bank 7 (after UB64X): rtlink.bin," % RTREU)
    g.append("const RT_ROFF = %d       # ... then rt.bin" % os.path.getsize(os.path.join(ASM, "rtlink.bin")))
    g.append("const XREU = $%04X       # UB64X in REU bank 7: the compiler's modules, run at ASM_W" % XREU)
    g.append("const MAP_XOFF = 0       # ... inmap.bin (map load)")
    g.append("const MAP_LEN = %d" % len(inmap))
    g.append("const CHI_HOFF = %d      # the compiler's second part in UB64HELP: after the logo" % (hl_end + LOGO_SIZE))
    g.append("const BUILD_ID = $%04X" % (bid & 0xFFFF))
    g.append("const BUILD_ID2 = $%04X" % (bid >> 16))
    g.append("")
    g.append("# keywords")
    for i, kw in enumerate(KEYWORDS):
        g.append("const K_%s = %d" % (kw.replace("$", "S").upper(), i + 1))
    g.append("")
    g.append("# messages")
    for i, (name, _) in enumerate(MESSAGES):
        g.append("const M_%s = %d" % (name, i + 1))
    write(os.path.join(HERE, "gen.ub"), "\n".join(g) + "\n")

    # splash.txt + help.txt -> ub64help.prg ($0801 like every file loadc loads; the IDE keeps it in
    # REU bank 5 at $8301, above the compiler): 11 rows of 40 characters of the opening screen, the number of help lines (word)
    # at 440, the texts of texts.txt from 512, the help lines from HELPLN
    sp = open(os.path.join(HERE, "splash.txt"), encoding="utf-8").read().splitlines()
    if len(sp) > 11 or any(len(l) > 40 for l in sp):
        sys.exit("splash.txt: at most 11 lines of 40 characters")
    hb = bytearray(b" " * 440)
    for i, line in enumerate(sp):
        hb[i * 40:i * 40 + len(line)] = line.encode("ascii")
    hl = open(os.path.join(HERE, "help.txt"), encoding="utf-8").read().splitlines()
    hb += len(hl).to_bytes(2, "little") + bytes(70)
    # 512: 48 menu items (0-47) of 20 characters, then 16 messages (200-215) of 80, byte 79 = the length
    tx = bytearray(b" " * (48 * 20 + 16 * 80))
    for line in open(os.path.join(HERE, "texts.txt"), encoding="utf-8").read().splitlines():
        if not line or line.startswith("#"):
            continue
        num, text = line.split(" ", 1)
        num = int(num)
        if 0 <= num < 48 and len(text) <= 20:
            tx[num * 20:num * 20 + len(text)] = text.encode("ascii")
        elif 200 <= num < 216 and len(text) <= 79:
            o = 960 + (num - 200) * 80
            tx[o:o + len(text)] = text.encode("ascii")
            tx[o + 79] = len(text)
        else:
            sys.exit("texts.txt: bad line: " + line)
    hb += tx
    assert len(hb) == HELPLN
    hb += help_lines_bytes(hl)
    hb += logo_bytes()                           # the logo of the opening screen (LOGO_HOFF)
    # the compiler's run-time linking data and the run-time library: UB64RT, REU bank 7 at RTREU
    rtf = open(os.path.join(ASM, "rtlink.bin"), "rb").read() + rt
    if RTREU + len(rtf) > 0xFFE0:
        sys.exit("ub64rt.prg is too long: $%X bytes over" % (RTREU + len(rtf) - 0xFFE0))
    rtprg = os.path.join(HERE, "ub64rt.prg")
    open(rtprg, "wb").write(b"\x01\x08" + rtf)
    xf = inmap                                   # UB64X, REU bank 7 at XREU (below the result block at $FFE0)
    if XREU + len(xf) > RTREU:
        sys.exit("ub64x.prg is too long: it reaches UB64RT")
    xprg = os.path.join(HERE, "ub64x.prg")
    open(xprg, "wb").write(b"\x01\x08" + xf)

    # the compiler: the subs before "org $C100" are UB64C ($0801-$87FF); the rest (from $C100) goes at
    # the end of UB64HELP (CHI_HOFF), and UB64C fetches it from the REU when it starts
    ub = find_ub()
    comp = os.path.join(HERE, "ub64c.prg")
    csrc = open(os.path.join(HERE, "compiler.ub"), encoding="utf-8").read()
    vsrc = os.path.join(HERE, "_compiler_ovl.ub")
    write(vsrc, overlay_source(csrc, 0))
    r = subprocess.run([ub, "build", "_compiler_ovl.ub", "-o", comp, "--asm"], capture_output=True, text=True, cwd=HERE)
    if r.returncode != 0:
        print(r.stdout[-3000:], r.stderr[-3000:])
        sys.exit("ub build compiler.ub failed")
    if os.environ.get("UB64_LISTING"):
        write(os.environ["UB64_LISTING"] + ".map", r.stdout)
    spill = [int(a, 16) for a in re.findall(r"RAM:\$([0-9A-F]{4})", r.stdout)]
    if spill and max(spill) + 2 > 0xC080:
        sys.exit("the compiler's RAM variables reach MDTAB at $C080")
    lst = open(comp[:-4] + ".asm", encoding="utf-8", errors="replace").read()
    if os.environ.get("UB64_LISTING"):           # the compiler's listing kept there (for looking at sizes)
        shutil.copy(comp[:-4] + ".asm", os.environ["UB64_LISTING"])
    os.remove(comp[:-4] + ".asm")
    ins = [(int(a, 16), len(b.split())) for a, b in
           re.findall(r"^\s+(?!brk)[a-z]{3}\b.*; \$([0-9A-F]{4}): ((?:[0-9A-F]{2} ?)+)$", lst, re.M)]
    prg = open(comp, "rb").read()
    full = prg[2:]
    org = 0xC100 + CTAB_SIZE
    if 0x0801 + len(full) <= org:
        sys.exit("compiler.ub: no second part at CHI_ORG")
    lo_end = max(a + n for a, n in ins if a < CHI_MID)
    mid_end = max([a + n for a, n in ins if CHI_MID <= a < PARK] or [CHI_MID])
    lnk_end = max([a + n for a, n in ins if CHI_LNK <= a < CHI_P4] or [CHI_LNK])
    p4_end = max([a + n for a, n in ins if CHI_P4 <= a < 0xB000] or [CHI_P4])
    hi_end = max(a + n for a, n in ins if org <= a < PARK3)
    hi = full[org - 0x0801:hi_end - 0x0801]
    mid = full[CHI_MID - 0x0801:mid_end - 0x0801]
    lnk = full[CHI_LNK - 0x0801:lnk_end - 0x0801]
    p4 = full[CHI_P4 - 0x0801:p4_end - 0x0801]
    print("ub64c.prg $0801-$%04X, third part $%04X-$%04X, linker $%04X-$%04X, fourth part $%04X-$%04X, "
          "second part $%04X-$%04X" % (lo_end - 1, CHI_MID, mid_end - 1, CHI_LNK, lnk_end - 1, CHI_P4,
                                       p4_end - 1, org, org + len(hi) - 1))
    if lo_end > TOKENS:
        sys.exit("the compiler's first part reaches its token arrays at $%04X" % TOKENS)
    if mid_end > 0x8800:
        sys.exit("the compiler's third part reaches the core at $8800")
    if lnk_end > 0xA700:
        sys.exit("the compiler's linker reaches the core's variables at $A700")
    if p4_end > 0xB000:
        sys.exit("the compiler's fourth part reaches the symbols at $B000")
    if len(hi) > 0x0A00 - CTAB_SIZE:
        sys.exit("the compiler's second part reaches $CB00")
    open(comp, "wb").write(prg[:2] + full[:lo_end - 0x0801])
    src = open(os.path.join(HERE, "compiler.ub"), encoding="utf-8").read()
    if ("const ASM_HOFF = $%04X" % ASM_HOFF) not in src or ("const OVL_LEN = $%04X" % OVL_LEN) not in src:
        sys.exit("compiler.ub: ASM_HOFF / OVL_LEN do not match build.py")
    if len(inasm) > ASM_ROOM:
        sys.exit("inasm.bin is longer than its room in UB64HELP (ASM_ROOM)")
    # the overlays: the compiler once more with each one; only the window may change
    ovls = [lnk]

    def build_ovl(i):
        name = "_compiler_ovl%d" % i
        write(os.path.join(HERE, name + ".ub"), overlay_source(csrc, i))
        r = subprocess.run([ub, "build", name + ".ub", "-o", os.path.join(HERE, name + ".prg"), "--asm"],
                           capture_output=True, text=True, cwd=HERE)
        os.remove(os.path.join(HERE, name + ".ub"))
        return r
    with ThreadPoolExecutor(max_workers=min(6, max(1, (os.cpu_count() or 2) // 2))) as pool:
        builds = dict(zip(range(1, len(ovl_names)), pool.map(build_ovl, range(1, len(ovl_names)))))
    for i in range(len(ovl_names)):
        if i > 0:
            vprg = os.path.join(HERE, "_compiler_ovl%d.prg" % i)
            r = builds[i]
            if r.returncode != 0:
                print(r.stdout[-3000:], r.stderr[-3000:])
                sys.exit("ub build compiler.ub with overlay %s failed" % ovl_names[i][0])
            vl = open(vprg[:-4] + ".asm", encoding="utf-8", errors="replace").read()
            vfull = open(vprg, "rb").read()[2:]
            os.remove(vprg[:-4] + ".asm")
            os.remove(vprg)
            vins = [(int(a, 16), len(b.split())) for a, b in
                    re.findall(r"^\s+(?!brk)[a-z]{3}\b.*; \$([0-9A-F]{4}): ((?:[0-9A-F]{2} ?)+)$", vl, re.M)]
            vend = max([a + n for a, n in vins if CHI_LNK <= a < CHI_P4] or [CHI_LNK])
            if vend > 0xA700:
                sys.exit("overlay %s is too long: it reaches $%04X" % (ovl_names[i][0], vend))
            print("overlay %s $%04X-$%04X" % (ovl_names[i][0], CHI_LNK, vend - 1))
            w0, w1 = CHI_LNK - 0x0801, 0xA700 - 0x0801
            p0, p1 = PARK - 0x0801, PARK_END - 0x0801
            q0, q1, r0 = PARK2 - 0x0801, PARK2_END - 0x0801, PARK3 - 0x0801
            if parked_calls(vl):
                sys.exit("overlay %s: calls into another overlay: %s" % (ovl_names[i][0], ", ".join(parked_calls(vl))))

            def same(a, b):             # (the park, then the window)
                return a[:p0] == b[:p0] and a[p1:w0] == b[p1:w0] and a[w1:q0] == b[w1:q0] and a[q1:r0].rstrip(b"\0") == b[q1:r0].rstrip(b"\0")
            if not same(vfull, full):
                d = next((j for j in range(min(len(vfull), len(full)))
                          if not (w0 <= j < w1 or p0 <= j < p1 or q0 <= j < q1 or j >= r0) and vfull[j] != full[j]),
                         min(len(vfull), len(full)))
                sys.exit("overlay %s changes the compiler outside the overlay window (at $%04X): a parameter, a "
                         "variable, a data line or a run-time helper of its own? (%d / %d bytes)" % (ovl_names[i][0], d + 0x0801,
                                                                         len(vfull), len(full)))
            vlab = {m.group(1): int(m.group(2), 16) for m in
                    re.finditer(r"^([a-z_][a-z_0-9]*):\n(?:\s*;.*\n)*\s+[a-z]{3}\b.*; \$([0-9A-F]{4}):", vl, re.M)}
            ovls.append(vfull[w0:vend - 0x0801])
        else:
            vlab = None
            if parked_calls(lst):
                sys.exit("calls into an overlay from outside it: " + ", ".join(parked_calls(lst)))
        first = re.search(r"^sub (\w+)", ovl_names[i][1], re.M).group(1)
        if (vlab or labels_of(lst)).get(first) != CHI_LNK:
            sys.exit("overlay %s: its first sub %s is not at CHI_LNK" % (ovl_names[i][0], first))
    os.remove(vsrc)
    # the line assembler replaces the compiler's code at asm_w while a block is compiled: the code that
    # runs then must not be there
    labels = {m.group(1): int(m.group(2), 16) for m in
              re.finditer(r"^([a-z_][a-z_0-9]*):\n(?:\s*;.*\n)*\s+[a-z]{3}\b.*; \$([0-9A-F]{4}):", lst, re.M)}
    for name in ("compile", "compile_line", "error", "error_name", "get_line", "inc_line", "asm_line", "stmt_loadsid",
                 "lex", "overlay"):
        if asm_w <= labels[name] < asm_w + len(inasm):
            sys.exit("%s is where the line assembler goes ($%04X-$%04X)" % (name, asm_w, asm_w + len(inasm) - 1))
    if asm_w + len(inasm) > lo_end:
        sys.exit("the line assembler goes past the compiler's first part")
    hb += (table_bytes(rt_entries) + hi).ljust(0x0A00, b"\0") + mid.ljust(0x0500, b"\0") + p4.ljust(0x0800, b"\0")
    hb += inasm.ljust(ASM_ROOM, b"\0")           # (compiler.ub: ASM_HOFF)
    # the overlays one after the other, each in its slot (ovl_offsets: from the sizes of the last build,
    # asm/ovl_sizes.txt); one that has grown past its slot: new sizes, and the build again
    slots = ovl_slots(ovl_names)
    if any(len(o) > n or n - len(o) > 128 for o, n in zip(ovls, slots)):
        open(OVL_SIZES, "w").write("".join("%s %d\n" % (nm, len(o)) for (nm, _), o in zip(ovl_names, ovls)))
        print("the overlays changed size: building again")
        sys.stdout.flush()
        sys.exit(subprocess.run([sys.executable] + sys.argv).returncode)     # (os.execv does not wait on Windows)
    # ... at the end of UB64RT (REU bank 7, OVLREU)
    of = bytearray()
    for o, n in zip(ovls[:-1], slots):           # (gen.ub: OVL_<name>)
        of += o.ljust(n, b"\0")
    of += ovls[-1]                               # (the last one is not padded: overlay() reads past it)
    rtf = open(rtprg, "rb").read()[2:] + of
    if RTREU + len(rtf) - len(ovls[-1]) + OVL_LEN > 0xFFE0:
        sys.exit("ub64rt.prg with the overlays is too long: $%X bytes over" %
                 (RTREU + len(rtf) - len(ovls[-1]) + OVL_LEN - 0xFFE0))
    open(rtprg, "wb").write(b"\x01\x08" + rtf)
    helpprg = os.path.join(HERE, "ub64help.prg")
    open(helpprg, "wb").write(b"\x01\x08" + hb)
    if len(hb) > 0xFFF8 - HELPREU:   # REU bank 5 from HELPREU to below the build id at $FFF8
        sys.exit("ub64help.prg is too long: $%X bytes over" % (len(hb) - (0xFFF8 - HELPREU)))
    if "const HELPREU = $%04X" % HELPREU not in open(os.path.join(HERE, "defs.ub"), encoding="utf-8").read():
        sys.exit("defs.ub: HELPREU differs from build.py")
    if lo_end > 0x8300:
        sys.exit("UB64C reaches UB64HELP at $8301 in REU bank 5")

    # the sample programs (samples/*.ub) go on the disk as SEQ files "NAME.UB", the way the IDE
    # saves a source (ub --add takes a file named *.seq as SEQ)
    seqdir = tempfile.mkdtemp(prefix="ub64seq")
    samples = []
    for f in sorted(os.listdir(os.path.join(HERE, "samples"))):
        if f.endswith(".ub"):
            text = open(os.path.join(HERE, "samples", f), encoding="ascii").read().replace("\r\n", "\n")
            out = os.path.join(seqdir, f + ".seq")
            open(out, "wb").write(text.replace("\n", "\r").encode("ascii"))
            samples += ["--add", out]
    for src, out, extra in (("ide.ub", os.path.join(HERE, "ide.prg"), []),
                            # the disk: BOOT first (it says "loading" and chains IDE), then the rest
                            ("boot.ub", os.path.join(HERE, "boot.prg"),
                             ["--d64", os.path.join(HERE, "ide.d64"), "--add", os.path.join(HERE, "ide.prg"),
                              "--add", comp, "--add", helpprg, "--add", rtprg, "--add", xprg] + samples)):
        if src == "ide.ub":
            extra = ["--asm"]
        r = subprocess.run([ub, "build", src, "-o", out] + extra, capture_output=True, text=True, cwd=HERE)
        if src == "ide.ub" and r.returncode == 0:
            # the editor's code must stay below the stub ($8000), its RAM variables below the buffers ($C100)
            lst = open(out[:-4] + ".asm", encoding="utf-8", errors="replace").read()
            # (the org gap before $B000 is listed as BRKs)
            code = [int(a, 16) for a in re.findall(r"^\s+(?!brk)[a-z]{3}\b.*; \$([0-9A-F]{4}):", lst, re.M)]
            code_end = max(a for a in code if a < 0x8000)
            high = [a for a in code if a >= 0xB000]
            print("editor code ends $%04X, $B000-$%04X" % (code_end, max(high) if high else 0xB000))
            if high and max(high) >= 0xBFF0:
                sys.exit("the editor's code at $B000 reaches $C000")
            if code_end >= 0x7FF0:
                sys.exit("the editor's code reaches the stub at $8000")
            spill = [int(a, 16) for a in re.findall(r"RAM:\$([0-9A-F]{4})", r.stdout)]
            if spill and max(spill) + 2 > 0xC100:
                sys.exit("the IDE's RAM variables reach the buffers at $C100")
        tail = [l for l in r.stdout.splitlines() if "->" in l or "error" in l.lower() or l.startswith("  ")]
        print("\n".join(tail[-6:]), r.stderr[-3000:])
        if r.returncode != 0:
            print(r.stdout[-3000:])
            sys.exit("ub build %s failed" % src)
    end = 0x0801 + os.path.getsize(os.path.join(HERE, "ide.prg")) - 2
    print("ide.prg ends $%04X" % (end - 1))
    build_crt(find_vma(), comp, helpprg, rtprg, os.path.join(HERE, "ide.prg"), os.path.join(HERE, "ub64x.prg"))

def labels_of(lst):
    return {m.group(1): int(m.group(2), 16) for m in
            re.finditer(r"^([a-z_][a-z_0-9]*):\n(?:\s*;.*\n)*\s+[a-z]{3}\b.*; \$([0-9A-F]{4}):", lst, re.M)}


def build_id():
    """the id of UB64C / UB64HELP / UB64RT (from their sources): the IDE keeps them in the REU across a
    reset when bank 5 $FFFC holds it; the cartridge writes the same"""
    import zlib
    bid = 0
    for f in ("compiler.ub", "defs.ub", "help.txt", "texts.txt", "splash.txt", "logo.txt", os.path.join("asm", "rt.asm"),
              os.path.join("asm", "inasm.asm"), os.path.join("asm", "inmap.asm"), os.path.join("asm", "ovl_sizes.txt")):
        if os.path.exists(os.path.join(HERE, f)):
            bid = zlib.crc32(open(os.path.join(HERE, f), "rb").read(), bid)
    return bid


def lz_pack(d):
    """LZ for the cartridge copier (cart_copy.asm unlz): a byte below $80 = that + 1 literal bytes follow;
    $80-$FE = a match of (it and $7F) + 3 bytes, then the distance back (2 bytes, never less than the
    length: the copier moves a match through a buffer); $FF = the end"""
    out, lit, idx, i, n = bytearray(), bytearray(), {}, 0, len(d)

    def flush():
        nonlocal lit
        while lit:
            c = lit[:128]
            out.append(len(c) - 1)
            out.extend(c)
            lit = lit[128:]
    while i < n:
        best, bd = 0, 0
        for j in reversed(idx.get(d[i:i + 3], [])[-64:]):
            dist = i - j
            if dist > 0xFFFF:
                break
            ln = 0
            while i + ln < n and ln < 126 and ln < dist and d[j + ln] == d[i + ln]:
                ln += 1
            if ln > best:
                best, bd = ln, dist
        if best >= 4:
            flush()
            out += bytes([0x80 + best - 3, bd & 255, bd >> 8])
            for k in range(i, i + best):
                idx.setdefault(d[k:k + 3], []).append(k)
            i += best
        else:
            idx.setdefault(d[i:i + 3], []).append(i)
            lit.append(d[i])
            i += 1
    flush()
    out.append(0xFF)
    return bytes(out)


def build_crt(vma_exe, comp, helpprg, rtprg, ide, xprg):
    """ide.crt: a Magic Desk cartridge (8 KB banks) that puts UB64C, UB64HELP and UB64RT into the REU with
    the build id (so the IDE does not load them from the disk) and starts the IDE: no disk load at all."""
    bid = build_id()
    parts = [open(f, "rb").read()[2:] for f in (comp, helpprg, ide, rtprg, xprg)]
    # where each goes in the REU (REU bank, address); the IDE to bank 4 first, then to $0801
    dest = [(5, 0x0801), (5, HELPREU), (4, 0x0000), (7, RTREU), (7, XREU)]
    # bank 0: the start code and the copier; then the parts LZ-packed one after the other (lz_pack; the
    # copier unpacks them into the REU: cart_segs.asm, 6 bytes a part)
    rom = bytearray()
    segs = []
    for (rb, d), p in zip(dest, parts):
        at0 = 0x2000 + len(rom)
        segs.append((rb, d, at0 >> 13, 0x8000 + (at0 & 0x1FFF)))
        rom += lz_pack(p)
    seg_src = ["; generated by native/build.py (build_crt): REU bank, address, cartridge bank, address in its window"]
    for rb, d, bk, a in segs:
        seg_src.append("    .byte %d, $%02X, $%02X, %d, $%02X, $%02X" % (rb, d & 255, d >> 8, bk, a & 255, a >> 8))
    seg_src.append("    .byte 0")
    write(os.path.join(ASM, "cart_segs.asm"), "\n".join(seg_src) + "\n")
    at = [0x2000 + sum(len(p) for p in parts[:i]) for i in range(len(parts))]
    banks = [None] + [bytes(rom[i:i + 0x2000]).ljust(0x2000, b"\0") for i in range(0, len(rom), 0x2000)]
    first = [sg[2] for sg in segs]
    if 0x0801 + len(parts[2]) > 0xC000:
        sys.exit("ide.prg is too long for the cartridge copier at $C000")
    tab = ["; generated by native/build.py (build_crt)"]
    for k, n in (("C", 0), ("H", 1), ("I", 2), ("R", 3), ("X", 4)):
        tab += ["%s_LEN = $%04X" % (k, len(parts[n]))]
    tab += ["I_END = $%04X" % (0x0801 + len(parts[2])),
            "H_PAGE = $%02X" % (HELPREU >> 8), "R_PAGE = $%02X" % (RTREU >> 8), "X_PAGE = $%02X" % (XREU >> 8),
            "BUILD_ID = $%04X" % (bid & 0xFFFF), "BUILD_ID2 = $%04X" % (bid >> 16)]
    write(os.path.join(ASM, "cart_tab.asm"), "\n".join(tab) + "\n")
    _, boot = vma(vma_exe, "cart")
    _, copier = vma(vma_exe, "cart_copy")
    if len(boot) > 0x100 or len(copier) > 0x400:
        sys.exit("the cartridge start code is too long")
    banks[0] = (boot.ljust(0x100, b"\0") + copier).ljust(0x2000, b"\0")
    if len(banks) > 16:
        sys.exit("ide.crt needs %d banks: a Magic Desk cartridge holds 16" % len(banks))
    while len(banks) & (len(banks) - 1):         # a power of two banks
        banks.append(bytes(0x2000))
    hdr = bytearray(0x40)
    hdr[0:16] = b"C64 CARTRIDGE   "
    hdr[0x10:0x14] = (0x40).to_bytes(4, "big")
    hdr[0x14:0x16] = (1).to_bytes(2, "big")
    hdr[0x16:0x18] = (19).to_bytes(2, "big")   # Magic Desk
    hdr[0x18] = 0                                # EXROM active
    hdr[0x19] = 1                                # GAME inactive: 8 KB at $8000
    hdr[0x20:0x40] = b"ULTIMATE BASIC 64 IDE".ljust(32, b"\0")
    out = bytes(hdr)
    for n, b in enumerate(banks):
        out += b"CHIP" + (0x2010).to_bytes(4, "big") + (0).to_bytes(2, "big") + n.to_bytes(2, "big") \
            + (0x8000).to_bytes(2, "big") + (0x2000).to_bytes(2, "big") + b
    open(os.path.join(HERE, "ide.crt"), "wb").write(out)
    print("ide.crt: %d banks, packed %d bytes (UB64C bank %d, UB64HELP bank %d, IDE bank %d, UB64RT bank %d, UB64X bank %d)" %
          (len(banks), len(rom), *first))


if __name__ == "__main__":
    main()
