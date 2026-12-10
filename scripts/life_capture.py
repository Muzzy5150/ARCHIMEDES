"""Rasterize actual ARCHIMEDES TestBackend cells locally. No display server needed."""

import argparse
from functools import lru_cache
import hashlib
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont


def convert(root, font_file):
    font = ImageFont.truetype(str(font_file), 15)
    cell_w, cell_h = 10, 20
    default_fg, default_bg = "#E7DFC9", "#101210"

    @lru_cache(maxsize=2048)
    def tile(symbol, fg, bg):
        image = Image.new(
            "RGB", (cell_w, cell_h), bg if bg.startswith("#") else default_bg
        )
        color = fg if fg.startswith("#") else default_fg
        draw = ImageDraw.Draw(image)
        if symbol == "▀":
            draw.rectangle((0, 0, cell_w - 1, cell_h // 2 - 1), fill=color)
        elif symbol == "▄":
            draw.rectangle((0, cell_h // 2, cell_w - 1, cell_h - 1), fill=color)
        elif symbol and len(symbol) == 1 and 0x2800 <= ord(symbol) <= 0x28FF:
            bits = ord(symbol) - 0x2800
            for i, (x, y) in enumerate(
                [(2, 3), (2, 7), (2, 11), (7, 3), (7, 7), (7, 11), (2, 15), (7, 15)]
            ):
                if bits & (1 << i):
                    draw.ellipse((x - 1, y - 1, x + 1, y + 1), fill=color)
        else:
            draw.text((0, 0), symbol, font=font, fill=color)
        return image

    index = []
    for file in sorted(root.glob("*.cells.json")):
        info = json.loads(file.read_bytes())
        w, h = info["width"], info["height"]
        if (
            type(w) is not int
            or type(h) is not int
            or not 1 <= w <= 240
            or not 1 <= h <= 80
            or len(info["cells"]) != w * h
        ):
            raise ValueError("Invalid capture grid")
        image = Image.new("RGB", (w * cell_w, h * cell_h), default_bg)
        for i, cell in enumerate(info["cells"]):
            image.paste(tile(*cell), ((i % w) * cell_w, (i // w) * cell_h))
        # getcolors returns None as soon as the requested color limit is exceeded.
        if image.getcolors(3) is not None:
            raise ValueError("Capture must contain at least four colors")
        out = file.with_suffix("").with_suffix(".png")
        image.save(out)
        index.append(
            dict(
                file=out.name,
                dimensions=image.size,
                command=info["command"],
                origin="Headless Ratatui TestBackend cells",
                sha256=hashlib.sha256(out.read_bytes()).hexdigest(),
            )
        )
    for file in sorted(root.glob("*-viewport.png")):
        index.append(
            dict(
                file=file.name,
                origin="Headless ARCHIMEDES CPU viewport; v export",
                sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
            )
        )
    (root / "manifest.json").write_text(json.dumps(index, indent=2) + "\n")
    return index


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument(
        "--font", type=Path, default=Path("/System/Library/Fonts/Menlo.ttc")
    )
    args = parser.parse_args()
    print(len(convert(args.directory, args.font)), "headless renderer outputs")
