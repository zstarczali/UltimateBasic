"""4x8 half-width font for the native Ultimate Basic IDE (80 columns on the hires bitmap).

Every glyph is 3 pixels wide (the 4th column is the gap) and 8 rows high: capitals and digits
use rows 1-5, lower case has descenders in rows 6-7. Writes ../asm/font.asm with two tables of
97 glyphs (ASCII 32-127, then 128: the scroll bar track): font_l (pixels in the high nibble, left half of a cell) and
font_r (low nibble, right half).
"""
import os

G = {}

def g(ch, *rows):
    rows = list(rows)
    assert len(rows) <= 8, ch
    rows = rows + ["..."] * (8 - len(rows))
    for r in rows:
        assert len(r) == 3, (ch, r)
    G[ch] = rows

E = "..."
g(' ', E, E, E, E, E, E, E, E)
g('!', E, ".#.", ".#.", ".#.", E, ".#.")
g('"', E, "#.#", "#.#")
g('#', E, "#.#", "###", "#.#", "###", "#.#")
g('$', E, ".##", "##.", ".#.", ".##", "##.")
g('%', E, "#..", "..#", ".#.", "#..", "..#")
g('&', E, ".#.", "#.#", ".#.", "#.#", ".##")
g("'", E, ".#.", ".#.")
g('(', E, "..#", ".#.", ".#.", ".#.", "..#")
g(')', E, "#..", ".#.", ".#.", ".#.", "#..")
g('*', E, E, "#.#", ".#.", "#.#")
g('+', E, E, ".#.", "###", ".#.")
g(',', E, E, E, E, ".#.", ".#.", "#..")
g('-', E, E, E, "###")
g('.', E, E, E, E, E, ".#.")
g('/', E, "..#", "..#", ".#.", "#..", "#..")
g('0', E, ".#.", "#.#", "#.#", "#.#", ".#.")
g('1', E, ".#.", "##.", ".#.", ".#.", "###")
g('2', E, "##.", "..#", ".#.", "#..", "###")
g('3', E, "##.", "..#", ".#.", "..#", "##.")
g('4', E, "#.#", "#.#", "###", "..#", "..#")
g('5', E, "###", "#..", "##.", "..#", "##.")
g('6', E, ".##", "#..", "###", "#.#", "###")
g('7', E, "###", "..#", ".#.", "#..", "#..")
g('8', E, "###", "#.#", "###", "#.#", "###")
g('9', E, "###", "#.#", "###", "..#", "##.")
g(':', E, E, ".#.", E, ".#.")
g(';', E, E, ".#.", E, ".#.", "#..")
g('<', E, "..#", ".#.", "#..", ".#.", "..#")
g('=', E, E, "###", E, "###")
g('>', E, "#..", ".#.", "..#", ".#.", "#..")
g('?', E, "##.", "..#", ".#.", E, ".#.")
g('@', E, ".#.", "#.#", "###", "#..", ".##")
g('A', E, ".#.", "#.#", "###", "#.#", "#.#")
g('B', E, "##.", "#.#", "##.", "#.#", "##.")
g('C', E, ".##", "#..", "#..", "#..", ".##")
g('D', E, "##.", "#.#", "#.#", "#.#", "##.")
g('E', E, "###", "#..", "##.", "#..", "###")
g('F', E, "###", "#..", "##.", "#..", "#..")
g('G', E, ".##", "#..", "#.#", "#.#", ".##")
g('H', E, "#.#", "#.#", "###", "#.#", "#.#")
g('I', E, "###", ".#.", ".#.", ".#.", "###")
g('J', E, "..#", "..#", "..#", "#.#", ".#.")
g('K', E, "#.#", "#.#", "##.", "#.#", "#.#")
g('L', E, "#..", "#..", "#..", "#..", "###")
g('M', E, "#.#", "###", "###", "#.#", "#.#")
g('N', E, "##.", "#.#", "#.#", "#.#", "#.#")
g('O', E, ".#.", "#.#", "#.#", "#.#", ".#.")
g('P', E, "##.", "#.#", "##.", "#..", "#..")
g('Q', E, ".#.", "#.#", "#.#", "##.", ".##")
g('R', E, "##.", "#.#", "##.", "#.#", "#.#")
g('S', E, ".##", "#..", ".#.", "..#", "##.")
g('T', E, "###", ".#.", ".#.", ".#.", ".#.")
g('U', E, "#.#", "#.#", "#.#", "#.#", ".##")
g('V', E, "#.#", "#.#", "#.#", ".#.", ".#.")
g('W', E, "#.#", "#.#", "###", "###", "#.#")
g('X', E, "#.#", "#.#", ".#.", "#.#", "#.#")
g('Y', E, "#.#", "#.#", ".#.", ".#.", ".#.")
g('Z', E, "###", "..#", ".#.", "#..", "###")
g('[', E, ".##", ".#.", ".#.", ".#.", ".##")
g('\\', E, "#..", "#..", ".#.", "..#", "..#")
g(']', E, "##.", ".#.", ".#.", ".#.", "##.")
g('^', E, ".#.", "#.#")
g('_', E, E, E, E, E, E, "###")
g('`', E, "#..", ".#.")
g('a', E, E, "##.", ".##", "#.#", "###")
g('b', E, "#..", "##.", "#.#", "#.#", "##.")
g('c', E, E, ".##", "#..", "#..", ".##")
g('d', E, "..#", ".##", "#.#", "#.#", ".##")
g('e', E, E, ".#.", "###", "#..", ".##")
g('f', E, ".##", "#..", "##.", "#..", "#..")
g('g', E, E, ".##", "#.#", "#.#", ".##", "..#", "##.")
g('h', E, "#..", "##.", "#.#", "#.#", "#.#")
g('i', E, ".#.", E, "##.", ".#.", "###")
g('j', E, "..#", E, "..#", "..#", "..#", "#.#", ".#.")
g('k', E, "#..", "#.#", "##.", "##.", "#.#")
g('l', E, "##.", ".#.", ".#.", ".#.", "###")
g('m', E, E, "#.#", "###", "###", "#.#")
g('n', E, E, "##.", "#.#", "#.#", "#.#")
g('o', E, E, ".#.", "#.#", "#.#", ".#.")
g('p', E, E, "##.", "#.#", "#.#", "##.", "#..", "#..")
g('q', E, E, ".##", "#.#", "#.#", ".##", "..#", "..#")
g('r', E, E, ".##", "#..", "#..", "#..")
g('s', E, E, ".##", "##.", ".##", "##.")
g('t', E, ".#.", "###", ".#.", ".#.", ".##")
g('u', E, E, "#.#", "#.#", "#.#", ".##")
g('v', E, E, "#.#", "#.#", ".#.", ".#.")
g('w', E, E, "#.#", "###", "###", "###")
g('x', E, E, "#.#", ".#.", ".#.", "#.#")
g('y', E, E, "#.#", "#.#", "#.#", ".##", "..#", "##.")
g('z', E, E, "###", ".##", "##.", "###")
g('{', E, ".##", ".#.", "##.", ".#.", ".##")
g('|', E, ".#.", ".#.", ".#.", ".#.", ".#.", ".#.")
g('}', E, "##.", ".#.", ".##", ".#.", "##.")
g('~', E, E, ".##", "##.")
G[chr(127)] = ["###"] * 8  # DEL: solid block (also the shape of a control character, the scroll bar's thumb)
G[chr(128)] = [".#.", "...", ".#.", "...", ".#.", "...", ".#.", "..."]  # the scroll bar's track

# The Commodore 128's 80-column look: the glyphs of the C128 character ROM (its own set, the second
# 4 KB; the lower/upper case half), 8 pixels wide on the VDC's 640 pixels, here halved to 3 pixels
# + a gap: pixel pairs (1,2), (3,4), (5,6) of the ROM's 2-pixel strokes (both set; one set when the
# row would be empty). The ROM comes from VICE (UB64_CHARGEN or the VICE folder); without it the
# drawn glyphs above stay. ASCII characters PETSCII has no glyph for ({ | } ~ ` \ _) stay drawn.
ROMS = [os.environ.get("UB64_CHARGEN", ""),
        r"D:\Development\VICE\C128\chargen-390059-01.bin",
        r"C:\Users\rlung\Desktop\GTK3VICE-3.10-win64\C128\chargen-390059-01.bin"]

def screen_code(ch):
    o = ord(ch)
    if ch == '@':
        return 0
    if 'a' <= ch <= 'z':
        return o - 96
    if 'A' <= ch <= 'Z':
        return o
    if ch in '[]':
        return 27 if ch == '[' else 29
    if ch == '^':
        return 30
    if 32 <= o <= 63:
        return o
    return None

def group(c):
    """the target column (0-2) of ROM column c: 0-2 -> 0, 3-4 -> 1, 5-7 -> 2"""
    return 0 if c <= 2 else (1 if c <= 4 else 2)

def halve(b):
    """one ROM row (8 pixels) -> 3 pixels: every run of set pixels keeps its place. A run of 1-2
    pixels marks the column of its centre; a longer one every column it touches, except the end
    columns it only touches with one pixel when it is of even length (A's top, $3C, is one pixel)."""
    bits = [(b >> (7 - i)) & 1 for i in range(8)] + [0]
    out = [0, 0, 0]
    c = 0
    while c < 8:
        if not bits[c]:
            c += 1
            continue
        e = c
        while bits[e + 1]:
            e += 1
        n = e - c + 1
        if n <= 2:
            out[group((c + e + 1) // 2 if n == 2 else c)] = 1
        else:
            cover = [sum(1 for x in range(c, e + 1) if group(x) == g) for g in range(3)]
            for g in range(3):
                if cover[g] >= 2 or (cover[g] == 1 and n % 2 == 1):
                    out[g] = 1
            if n % 2 == 0 and not any(out):
                out[group((c + e) // 2)] = 1
        c = e + 1
    return "".join("#" if v else "." for v in out)

def from_rom():
    path = next((p for p in ROMS if p and os.path.isfile(p)), None)
    rom = open(path, "rb").read() if path else None
    if rom is None or len(rom) < 8192:
        print("font: no C128 character ROM, the drawn glyphs")
        return
    base = 4096 + 2048
    for o in range(32, 127):
        sc = screen_code(chr(o))
        if sc is None:
            continue
        rows = []
        for r in range(8):
            b = rom[base + sc * 8 + r]
            rows.append(halve(b))
        G[chr(o)] = rows
    print("font: the C128 character ROM", path)

from_rom()

def nib(row):
    v = 0
    for i, c in enumerate(row):
        if c == '#':
            v |= 8 >> i
    return v

def main():
    left, right = [], []
    for code in range(32, 129):
        rows = G[chr(code)]
        for r in rows:
            n = nib(r)
            left.append(n << 4)
            right.append(n)
    out = ["; generated by native/tools/mkfont.py - do not edit", "font_l:"]
    for i in range(0, len(left), 16):
        out.append("    .byte " + ", ".join("$%02X" % b for b in left[i:i + 16]))
    out.append("font_r:")
    for i in range(0, len(right), 16):
        out.append("    .byte " + ", ".join("$%02X" % b for b in right[i:i + 16]))
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "asm", "font.asm")
    with open(path, "w", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print("font.asm:", len(left) + len(right), "bytes")

main()
