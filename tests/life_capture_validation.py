"""Headless regression checks for capture grid and color validation."""

import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch
from PIL import Image, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from life_capture import convert


class CaptureValidation(unittest.TestCase):
    def run_capture(self, root, width, height, cells):
        (root / "demo.cells.json").write_text(json.dumps(dict(
            width=width, height=height, cells=cells, command="synthetic test"
        )))
        font = ImageFont.load_default()
        with patch.object(ImageFont, "truetype", return_value=font):
            return convert(root, "unused-font")

    def test_four_colors_preserve_pixels(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cells = [["▀", "#FF0000", "#000000"], ["▄", "#00FF00", "#0000FF"]]
            result = self.run_capture(root, 2, 1, cells)
            self.assertEqual(result[0]["dimensions"], (20, 20))
            with Image.open(root / "demo.png") as image:
                self.assertEqual([image.getpixel(p) for p in [(0, 0), (0, 19), (19, 0), (19, 19)]],
                                 [(255, 0, 0), (0, 0, 0), (0, 0, 255), (0, 255, 0)])

    def test_three_colors_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            cells = [["▀", "#FF0000", "#000000"], ["▄", "#00FF00", "#000000"]]
            with self.assertRaisesRegex(ValueError, "four colors"):
                self.run_capture(root, 2, 1, cells)
            self.assertFalse((root / "demo.png").exists())

    def test_invalid_grids_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for w, h, cells in [(0, 1, []), (241, 1, []), (1, -1, []), (True, 1, []), (2, 1, [])]:
                with self.subTest(w=w, h=h), self.assertRaisesRegex(ValueError, "Invalid capture grid"):
                    self.run_capture(root, w, h, cells)


if __name__ == "__main__":
    unittest.main()
