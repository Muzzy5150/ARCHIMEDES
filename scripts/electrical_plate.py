"""Render the original MOS teaching plate for the offline collection (QA/build only)."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

root = Path(__file__).resolve().parents[1]
out = root / "assets/electrical"
out.mkdir(exist_ok=True)
im = Image.new("RGB", (1080, 590), "#151b18")
d = ImageDraw.Draw(im)
font = ImageFont.load_default(size=22)
small = ImageFont.load_default(size=18)
def label(x, y, text, color="#e7dfc9", face=font):
    d.text((x, y), text, font=face, fill=color)
label(44, 32, "DEVICE STUDY     /     N-CHANNEL MOSFET", "#c8b387")
d.line((44, 78, 1036, 78), fill="#596654", width=2)
label(76, 163, "SOURCE"); label(495, 113, "GATE"); label(840, 163, "DRAIN")
d.rectangle((78, 272, 1002, 450), fill="#555e4d")
d.rectangle((131, 271, 359, 330), fill="#7192a2")
d.rectangle((720, 271, 949, 330), fill="#7192a2")
d.rectangle((350, 249, 730, 271), fill="#d0c6ab")
d.rectangle((350, 208, 730, 248), fill="#a48f66")
for x in (202, 863):
    d.rectangle((x, 203, x+39, 271), fill="#a89577")
d.line((540, 151, 540, 209), fill="#d0bd96", width=4)
d.line((358, 277, 720, 277), fill="#a8d1aa", width=6)
label(196, 285, "n+", "#15221e");label(832, 285, "n+", "#15221e")
label(325, 370, "p-type body   /   semiconductor")
label(390, 295, "induced electron channel", "#d9e4d6", small)
label(76, 485, "Thin dielectric separates the gate electrode from silicon.")
label(76, 532, "Conceptual section with positive gate bias. Dimensions exaggerated.", "#acb9aa", small)
im.save(out/"mos-section.png", optimize=True)
