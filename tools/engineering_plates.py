"""Rebuild the ten original, editable teaching drawings. All coordinates are millimetres."""

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "examples" / "cad"
TAU = math.tau


def circle_xy(r, t, x=0, y=0):
    return [x + r * math.cos(t), y + r * math.sin(t)]


class Plate:
    def __init__(self, slug, title, description, source, dossier):
        self.slug, self.title = slug, title
        self.model = dict(
            version=2,
            entities=[],
            active="Profile",
            next_id=1,
            units="mm",
            origin=[0, 0],
            precision=2,
            camera=None,
            description=description,
            source=source,
            dossier=dossier,
            layers=[
                dict(name=name, visible=True, locked=False, color=c, weight=w, dashed=d)
                for name, c, w, d in [
                    ("Profile", [231, 223, 201], 1.4, False),
                    ("Construction", [114, 149, 163], 0.65, True),
                    ("Detail", [159, 170, 144], 1.0, False),
                    ("Dimensions", [179, 154, 104], 0.8, False),
                    ("Lettering", [207, 197, 165], 1.0, False),
                ]
            ],
        )

    def put(self, typ, v, layer="Profile"):
        n = self.model["next_id"]
        self.model["entities"].append(dict(id=n, layer=layer, shape={typ: v}))
        self.model["next_id"] = n + 1

    def line(self, a, b, layer="Profile"):
        self.put("Line", [a, b], layer)

    def rect(self, a, b, layer="Profile"):
        self.put("Rectangle", [a, b], layer)

    def circle(self, p, r, layer="Profile"):
        self.put("Circle", [p, r], layer)

    def dim(self, a, b, off):
        self.put("Dimension", [a, b, off], "Dimensions")

    def text(self, p, s, h=2.6):
        self.put("Text", [p, h, 0, s], "Lettering")

    def finish(self):
        (ROOT / (self.slug + ".arc")).write_text(
            json.dumps(self.model, indent=2, ensure_ascii=False) + "\n"
        )


def make():
    p = Plate(
        "01-screw",
        "Screw elevation",
        "Inclined screw in shaft coordinates. Twin sinusoidal traces show a projected helical flight and its opposite edge.",
        "Educational reconstruction. Ideal helix x=p*t/(2*pi), y=r*sin(t). Dimensions chosen for teaching.",
        108,
    )
    p.rect([0, -15], [132, 15], "Construction")
    p.rect([-6, -2], [138, 2])
    p.line([-12, 0], [143, 0], "Construction")
    for phase in [0, math.pi]:
        p.put(
            "Polyline",
            [
                [132 * i / 192, 13 * math.sin(6 * math.pi * i / 192 + phase)]
                for i in range(193)
            ],
        )
    for x in [0, 132]:
        p.put("Ellipse", [[x, 0], 3, 13, 0], "Detail")
    p.dim([0, -15], [132, -15], -9)
    p.dim([11, 13], [55, 13], 7)
    p.text([0, 31], "SCREW   /   AXIAL PROJECTION")
    p.finish()
    p = Plate(
        "02-pulley",
        "Compound pulley",
        "Two-block reeving study with four supporting rope segments in the ideal model.",
        "Original teaching reconstruction. Sheaves shown in side projection with offsets for readability.",
        108,
    )
    p.rect([-35, 29], [35, 32])
    p.rect([-20, -28], [20, -25])
    p.line([0, -28], [0, -35])
    p.put("Arc", [[0, -37], 3, 185, 165])
    for x, y in [(-16, 16), (16, 16), (-16, -11), (16, -11)]:
        p.circle([x, y], 10)
        p.circle([x, y], 7.8, "Detail")
        p.circle([x, y], 2)
        p.line([x, y - 12], [x, y + 12], "Construction")
    for x in [-26, -6, 6, 26]:
        p.line([x, -11], [x, 16], "Detail")
    p.line([-26, 16], [-26, 29], "Detail")
    p.line([26, 16], [33, -16], "Detail")
    p.dim([-16, 16], [16, 16], 21)
    p.text([-34, 44], "COMPOUND PULLEY")
    p.finish()
    p = Plate(
        "03-lever",
        "Classical lever",
        "Lever beam, fulcrum and station holes. Dimensioned educational reconstruction.",
        "Archimedes, On the Equilibrium of Planes. Geometry and dimensions are original illustrative choices.",
        108,
    )
    p.rect([-52, 2], [98, 12])
    p.put("Polygon", [[-13, -17], [0, 2], [13, -17]])
    p.rect([-17, -21], [17, -17])
    for x in range(-45, 96, 10):
        p.circle([x, 7], 2, "Detail")
    p.line([-60, 7], [106, 7], "Construction")
    p.dim([-52, 12], [98, 12], 10)
    p.dim([0, 2], [98, 2], -29)
    p.text([-52, 32], "LEVER   /   FULCRUM ASSEMBLY")
    p.finish()
    p = Plate(
        "04-gear",
        "Spur gear",
        "Twenty-tooth involute spur gear, module 2, pressure angle 20 degrees. Root transitions are schematic.",
        "Original ideal involute construction. Educational geometry; no cutter clearance or production tolerances.",
        109,
    )
    z = 20
    rp = 20
    rb = rp * math.cos(math.radians(20))
    ro = 22
    rr = 17.5

    def involute(r):
        t = math.sqrt(max(0, (r / rb) ** 2 - 1))
        return t - math.atan(t)

    half = math.pi / (2 * z) + involute(rp)
    points = []
    for i in range(z):
        t = TAU * i / z
        points.append(circle_xy(rr, t - half))
        for j in range(7):
            r = rb + (ro - rb) * j / 6
            points.append(circle_xy(r, t - half + involute(r)))
        for j in range(6, -1, -1):
            r = rb + (ro - rb) * j / 6
            points.append(circle_xy(r, t + half - involute(r)))
        points.append(circle_xy(rr, t + half))
    p.put("Polygon", points)
    p.circle([0, 0], rp, "Construction")
    p.circle([0, 0], 6)
    p.circle([0, 0], 11, "Detail")
    for i in range(4):
        p.circle(circle_xy(14, TAU * i / 4), 2.1)
    p.line([-26, 0], [26, 0], "Construction")
    p.line([0, -25], [0, 25], "Construction")
    p.dim([-22, 0], [22, 0], -28)
    p.text([-22, 29], "SPUR GEAR  /  20 T", 1.9)
    p.finish()
    p = Plate(
        "05-column",
        "Column elevation",
        "Idealized Doric shaft taper and capital; a central axis bisects the elevation.",
        "Educational reconstruction after classical column proportions. No surveyed monument.",
        109,
    )
    p.rect([-17, 0], [17, 4])
    p.rect([-14, 4], [14, 7])
    p.put("Polygon", [[-11, 7], [11, 7], [8.5, 72], [-8.5, 72]])
    for x in [-8, -5, -2, 2, 5, 8]:
        p.line([x, 8], [x * 0.77, 71], "Detail")
    p.put("Polygon", [[-9, 72], [9, 72], [14, 78], [-14, 78]])
    p.rect([-16, 78], [16, 81])
    p.line([0, -5], [0, 88], "Construction")
    p.dim([-17, 0], [-16, 81], 11)
    p.text([-22, 93], "DORIC ORDER", 2.4)
    p.finish()
    p = Plate(
        "06-temple",
        "Temple plan",
        "Hexastyle peripteral teaching plan with cella, pronaos, columns and stepped platform.",
        "Educational reconstruction. Plan and column spacing are schematic and describe no particular site.",
        109,
    )
    for k in [0, 2, 4]:
        p.rect([-k, -k], [100 + k, 50 + k], "Detail" if k else "Profile")
    for x in range(5, 100, 9):
        for y in [5, 45]:
            p.circle([x, y], 2)
    for x in [5, 95]:
        for y in [13, 21, 29, 37]:
            p.circle([x, y], 2)
    p.rect([18, 13], [79, 37])
    p.line([67, 13], [67, 37])
    p.line([15, 25], [94, 25], "Construction")
    p.dim([0, 0], [100, 0], -11)
    p.dim([100, 0], [100, 50], -11)
    p.text([0, 63], "TEMPLE   /   PLATFORM AND CELLA")
    p.finish()
    p = Plate(
        "07-hydraulic",
        "Hydraulic press",
        "Communicating pistons of unequal radius share ideal pressure. Section view with fluid path and plunger heads.",
        "Educational apparatus inspired by Pascal's principle. Friction and fluid compressibility omitted.",
        108,
    )
    p.put("Polyline", [[0, 42], [0, 0], [85, 0], [85, 48]])
    p.put("Polyline", [[16, 42], [16, 8], [55, 8], [55, 48]])
    p.rect([1, 26], [15, 29])
    p.rect([56, 31], [84, 35])
    p.rect([6, 29], [10, 48])
    p.rect([68, 35], [72, 51])
    p.rect([60, 51], [80, 53])
    for x in range(4, 83, 6):
        p.line([x, 2], [x + 2, 4], "Detail")
    p.dim([0, 0], [85, 0], -9)
    p.dim([55, 48], [85, 48], 11)
    p.text([0, 68], "HYDRAULIC PRESS   /   SECTION")
    p.finish()
    p = Plate(
        "08-spiral",
        "Archimedean spiral",
        "Three-turn spiral r = 2 + 2 theta sampled at 193 editable vertices.",
        "Original parametric reconstruction. Archimedes, On Spirals; modern polar equation, theta in radians.",
        2,
    )
    pts = [
        circle_xy(2 + 2 * (i * 6 * math.pi / 192), i * 6 * math.pi / 192)
        for i in range(193)
    ]
    p.put("Polyline", pts)
    for r in [10, 20, 30, 40]:
        p.circle([0, 0], r, "Construction")
    p.line([-43, 0], [43, 0], "Construction")
    p.line([0, -43], [0, 43], "Construction")
    p.dim([2, 0], [2 + 4 * math.pi, 0], -6)
    p.text([-40, 46], "ON SPIRALS   /   THREE TURNS")
    p.finish()
    p = Plate(
        "09-linkage",
        "Four-bar linkage",
        "A crank, coupler and rocker shown at one pose, with fixed ground pivots at A and D.",
        "Original planar kinematic reconstruction. Bars share pins. Dimensions define one configuration.",
        108,
    )
    points = [[0, 0], [15, 24], [65, 33], [82, 0]]
    for a, b in zip(points, points[1:]):
        dx, dy = b[0] - a[0], b[1] - a[1]
        r = 2.4 / math.hypot(dx, dy)
        n = [-dy * r, dx * r]
        p.put(
            "Polygon",
            [
                [a[0] + n[0], a[1] + n[1]],
                [b[0] + n[0], b[1] + n[1]],
                [b[0] - n[0], b[1] - n[1]],
                [a[0] - n[0], a[1] - n[1]],
            ],
        )
    for label, (x, y) in zip("ABCD", points):
        p.circle([x, y], 3.6)
        p.circle([x, y], 1.25, "Detail")
        p.text([x - 1, y + 5], label, 2.3)
    p.line(points[0], points[-1], "Construction")
    p.dim(points[0], points[-1], -11)
    p.text([0, 47], "FOUR-BAR LINKAGE")
    p.finish()
    p = Plate(
        "10-construction",
        "Construction sheet",
        "Intersecting equal circles construct an equilateral triangle. Axes, centre marks and radius are editable.",
        "Euclid, Elements I.1. Original construction diagram; baseline chosen as 40 mm.",
        2,
    )
    a, b = [0, 0], [40, 0]
    h = math.sqrt(3) * 20
    p.circle(a, 40, "Construction")
    p.circle(b, 40, "Construction")
    p.put("Polygon", [a, b, [20, h]])
    p.line([20, -42], [20, 45], "Construction")
    for q in [a, b, [20, h]]:
        p.circle(q, 1.3, "Detail")
    p.dim(a, b, -10)
    p.text([-35, 49], "ELEMENTS I.1   /   EQUILATERAL TRIANGLE")
    p.finish()


if __name__ == "__main__":
    make()
