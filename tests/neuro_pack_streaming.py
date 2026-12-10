"""Offline regression tests for streaming pack verification."""

import hashlib
from pathlib import Path
import tempfile
import unittest
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from neuro_packs import verify


class StreamingPack(unittest.TestCase):
    def test_verify_and_copy_multichunk_member(self):
        with tempfile.TemporaryDirectory() as root:
            source, target = Path(root) / "source", Path(root) / "target"
            source.mkdir()
            target.mkdir()
            data = b"a" * (2 * 1024**2) + b"last bytes"
            (source / "member").write_bytes(data)
            rows = [dict(file="member", bytes=len(data), sha256=hashlib.sha256(data).hexdigest())]
            verify(source, rows)
            verify(source, rows, target)
            self.assertEqual((target / "member").read_bytes(), data)
            with self.assertRaises(FileExistsError):
                verify(source, rows, target)
            self.assertEqual(list(target.iterdir()), [target / "member"])
            self.assertEqual((target / "member").read_bytes(), data)

    def test_mismatch_does_not_publish_partial_member(self):
        with tempfile.TemporaryDirectory() as root:
            source, target = Path(root) / "source", Path(root) / "target"
            source.mkdir()
            target.mkdir()
            (source / "member").write_bytes(b"abc")
            for size, digest in [(3, "0" * 64), (2, hashlib.sha256(b"abc").hexdigest())]:
                with self.assertRaises(ValueError):
                    verify(source, [dict(file="member", bytes=size, sha256=digest)], target)
                self.assertEqual(list(target.iterdir()), [])

    def test_empty_member_and_link_rejection(self):
        with tempfile.TemporaryDirectory() as root:
            source, target = Path(root) / "source", Path(root) / "target"
            source.mkdir()
            target.mkdir()
            member = source / "member"
            member.touch()
            rows = [dict(file="member", bytes=0, sha256=hashlib.sha256(b"").hexdigest())]
            verify(source, rows, target)
            self.assertEqual((target / "member").read_bytes(), b"")
            member.unlink()
            member.symlink_to(target / "member")
            with self.assertRaises(OSError):
                verify(source, rows)


if __name__ == "__main__":
    unittest.main()
