"""The opening screen's logo for the native IDE: 160 x 40 pixels (20 x 5 cells of the hires bitmap),
"U64 IDE" in Impact with speed lines, every 5th pixel row empty. Writes ../logo.txt (40 rows of
160 characters, '#' = set); build.py turns it into bitmap bytes. Needs Pillow and the Windows font,
so the result (logo.txt) is kept in the repository and this is only run to change the logo."""
import os
from PIL import Image, ImageDraw, ImageFont

W, H = 160, 40
TEXT = "U64 IDE"
img = Image.new("1", (W, H), 0)
d = ImageDraw.Draw(img)
size = 60
while True:
    f = ImageFont.truetype(r"C:\Windows\Fonts\impact.ttf", size)
    bb = d.textbbox((0, 0), TEXT, font=f)
    tw, th = bb[2] - bb[0], bb[3] - bb[1]
    if tw <= W - 28 and th <= H:
        break
    size -= 1
d.text(((W - tw) // 2 - bb[0], (H - th) // 2 - bb[1]), TEXT, font=f, fill=1)
# short speed lines on both sides
for i, y in enumerate((10, 15, 20)):
    n = 9 - i * 3
    lx1 = (W - tw) // 2 - 4
    d.rectangle((lx1 - n, y, lx1, y + 3), fill=1)
    rx0 = (W + tw) // 2 + 3
    d.rectangle((rx0, y, rx0 + n, y + 3), fill=1)
px = img.load()
rows = []
for y in range(H):
    rows.append("".join("#" if px[x, y] and y % 5 != 4 else "." for x in range(W)))
open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "logo.txt"), "w", newline="\n").write("\n".join(rows) + "\n")
