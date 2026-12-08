"""Draw original scientific figures for the hardware archive (Pillow, offline)."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import math

ROOT = Path(__file__).resolve().parents[1] / "assets/research"
INK = "#222622"
PAPER = "#e7dfc9"
BLUE = "#486573"
BRASS = "#80602f"


def font(size):
    for path in (
        "/System/Library/Fonts/Menlo.ttc",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    ):
        if Path(path).exists():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default(size=size)


def plate(title, subtitle):
    im = Image.new("RGB", (1040, 690), PAPER)
    d = ImageDraw.Draw(im)
    d.text((42, 28), title, font=font(33), fill=INK)
    d.text((44, 84), subtitle, font=font(18), fill=BLUE)
    d.line((42, 126, 998, 126), fill=BRASS, width=2)
    return im, d


def label(d, xy, t, size=21, fill=INK):
    d.text(xy, t, font=font(size), fill=fill)


im, d = plate("Microwave readout", "Dispersive coupling  /  conceptual section")
for y, w, name in [
    (175, 530, "Room-temperature electronics"),
    (264, 448, "Thermal anchor and attenuation"),
    (352, 378, "Filter and shielding"),
    (447, 290, "Mixing chamber and chip"),
]:
    d.line((340 - w / 2, y, 340 + w / 2, y), fill=BRASS, width=6)
    label(d, (660, y - 15), name, 17)
for x in (258, 422):
    d.line((x, 150, x, 445), fill=BLUE, width=3)
d.rectangle((260, 480, 420, 550), outline=INK, width=3)
d.line([(340, 445), (340, 480)], fill=BLUE, width=3)
label(d, (280, 503), "RESONATOR", 17)
d.line((422, 514, 500, 514), fill=BLUE, width=3)
d.ellipse((501, 489, 552, 540), outline=INK, width=3)
label(d, (565, 500), "transmon", 20)
label(
    d,
    (44, 610),
    "The outgoing microwave field carries information about the qubit state.",
    19,
)
im.save(ROOT / "quantum-readout.png", optimize=True)
im, d = plate(
    "Loss of transverse coherence", "Normalized components  /  initial |+>  /  T2 = T1"
)
d.line((105, 171, 105, 543, 943, 543), fill=INK, width=3)
for i in range(6):
    x = 105 + int(838 * i / 5)
    d.line((x, 543, x, 550), fill=INK, width=2)
    label(d, (x - 4, 560), str(i), 17)
for i in range(5):
    y = 543 - int(354 * i / 4)
    d.line((99, y, 105, y), fill=INK, width=2)
    label(d, (37, y - 12), f"{i / 4:.2f}", 16)
for col, fn in [(BLUE, lambda t: math.exp(-t)), (BRASS, lambda t: 1 - math.exp(-t))]:
    d.line(
        [(105 + i, 543 - round(354 * fn(5 * i / 838))) for i in range(839)],
        fill=col,
        width=5,
    )
label(d, (700, 215), "Z population imbalance", 18, BRASS)
label(d, (570, 485), "X coherence", 18, BLUE)
label(d, (380, 615), "time in units of T1", 20)
im.save(ROOT / "quantum-coherence.png", optimize=True)
im, d = plate(
    "Reading parity without reading the message",
    "Three-bit repetition code  /  computational-basis error syndrome",
)
for i, t in enumerate(("d0", "d1", "d2", "s0", "s1")):
    y = 186 + 66 * i
    label(d, (55, y - 12), t, 19)
    d.line((115, y, 907, y), fill=BLUE, width=2)
for j, (src, dst) in enumerate([(0, 3), (1, 3), (1, 4), (2, 4)]):
    x = 240 + 150 * j
    y = 186 + 66 * src
    z = 186 + 66 * dst
    d.line((x, y, x, z), fill=INK, width=3)
    d.ellipse((x - 6, y - 6, x + 6, y + 6), fill=INK)
    d.ellipse((x - 13, z - 13, x + 13, z + 13), outline=INK, width=3)
    d.line((x - 10, z, x + 10, z), fill=INK, width=2)
label(d, (60, 541), "s0 = d0 XOR d1           s1 = d1 XOR d2")
label(d, (60, 600), "A flip on the middle wire changes both parity bits.", 19, BRASS)
im.save(ROOT / "quantum-syndrome.png", optimize=True)
