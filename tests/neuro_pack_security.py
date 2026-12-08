"""Offline regression tests for immutable neuroscience pack input."""

import hashlib
import io
import json
import os
from pathlib import Path
import struct
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "adapters/neuroscience"))
from pack_io import pinned

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))


class PackInputs(unittest.TestCase):
    def test_pinned_regular_member(self):
        with tempfile.TemporaryDirectory() as name:
            path = Path(name) / "sample"
            data = b"reference"
            path.write_bytes(data)
            digest = hashlib.sha256(data).hexdigest()
            self.assertEqual(pinned(path, len(data), digest), data)
            with self.assertRaises(ValueError):
                pinned(path, len(data) - 1, digest)
            with self.assertRaises(ValueError):
                pinned(path, len(data), "0" * 64)

    def test_link_and_nonregular_member_rejected(self):
        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            member = directory / "member"
            member.write_bytes(b"")
            digest = hashlib.sha256(b"").hexdigest()
            linked = directory / "linked"
            linked.symlink_to(member)
            with self.assertRaises(OSError):
                pinned(linked, 4, digest)
            fifo = directory / "fifo"
            os.mkfifo(fifo)
            with self.assertRaises(ValueError):
                pinned(fifo, 4, digest)

    def test_existing_pack_preflight_reads_only_regular_matching_members(self):
        from neuro_data import existing_member

        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            ref = directory / "reference"
            dest = directory / "member"
            ref.write_bytes(b"abc")
            self.assertFalse(existing_member(ref, dest))
            dest.write_bytes(b"abc")
            self.assertTrue(existing_member(ref, dest))
            dest.write_bytes(b"xyz")
            with self.assertRaises(ValueError):
                existing_member(ref, dest)
            dest.unlink()
            dest.symlink_to(ref)
            with self.assertRaises(OSError):
                existing_member(ref, dest)
            dest.unlink()
            os.mkfifo(dest)
            with self.assertRaises(ValueError):
                existing_member(ref, dest)

    def test_source_conversion_uses_verified_database_snapshot(self):
        import sqlite3

        import synphys_pack

        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            original = directory / "original.sqlite"
            db = sqlite3.connect(original)
            db.execute("create table edition(label text)")
            db.execute("insert into edition values ('verified')")
            db.commit()
            db.close()
            raw = original.read_bytes()

            def inspect(snapshot, _):
                original.unlink()
                self.assertEqual(snapshot.execute("select label from edition").fetchone()[0], "verified")

            with (
                patch.object(synphys_pack, "SIZE", len(raw)),
                patch.object(synphys_pack, "SHA", hashlib.sha256(raw).hexdigest()),
                patch.object(synphys_pack, "extract", inspect),
            ):
                synphys_pack.build(original, directory)
            self.assertEqual(list(directory.iterdir()), [])

    def test_atlas_uses_verified_archive_snapshot(self):
        import fly_atlas

        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            catalog = json.dumps({"cells": []}).encode()
            (directory / "atlas.json").write_bytes(catalog)
            buffer = io.BytesIO()
            header = b"ply\nelement vertex 3\nelement face 1\nend_header\n"
            points = struct.pack("<9f", 0, 0, 0, 1000, 0, 0, 0, 1000, 0)
            triangle = struct.pack("<4i", 3, 0, 1, 2)
            with zipfile.ZipFile(buffer, "w") as archive:
                archive.writestr("test.ply", header + points + triangle)
            mesh = directory / "neuropils.zip"
            mesh.write_bytes(buffer.getvalue())
            with (
                patch.object(fly_atlas, "CATALOG_SHA", hashlib.sha256(catalog).hexdigest()),
                patch.object(fly_atlas, "MESH_SHA", hashlib.sha256(buffer.getvalue()).hexdigest()),
            ):
                atlas = fly_atlas.Atlas(directory)
            mesh.unlink()
            vertices, faces = atlas.surface("test")[0]
            self.assertEqual(vertices[1].tolist(), [1, 0, 0])
            self.assertEqual(faces.tolist(), [[0, 1, 2]])


if __name__ == "__main__":
    unittest.main()
