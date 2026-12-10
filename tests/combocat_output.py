"""Synthetic regression tests for local plate document publication."""

import json
import os
from pathlib import Path
import stat
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from combocat_plate import write_result


class PlateOutput(unittest.TestCase):
    def test_private_no_clobber_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "plate.json"
            old = os.umask(0o022)
            try:
                write_result(path, {"schema": 1, "wells": []})
            finally:
                os.umask(old)
            self.assertEqual(stat.S_IMODE(path.stat().st_mode), 0o600)
            self.assertEqual(json.loads(path.read_text()), {"schema": 1, "wells": []})
            with self.assertRaises(FileExistsError):
                write_result(path, {"schema": 2})
            self.assertEqual(json.loads(path.read_text()), {"schema": 1, "wells": []})
            self.assertEqual(list(Path(tmp).iterdir()), [path])

    def test_nonfinite_output_leaves_no_document(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "plate.json"
            with self.assertRaises(ValueError):
                write_result(path, {"wells": [float("nan")]})
            self.assertEqual(list(Path(tmp).iterdir()), [])

    def test_existing_link_is_not_followed(self):
        with tempfile.TemporaryDirectory() as tmp:
            target = Path(tmp) / "original.json"
            target.write_text("original")
            path = Path(tmp) / "plate.json"
            path.symlink_to(target)
            with self.assertRaises(FileExistsError):
                write_result(path, {})
            self.assertEqual(target.read_text(), "original")
            self.assertTrue(path.is_symlink())


if __name__ == "__main__":
    unittest.main()
