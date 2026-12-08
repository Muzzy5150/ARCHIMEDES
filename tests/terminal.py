"""POSIX PTY acceptance, using a temporary home and a real release binary."""
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import signal
import struct
import subprocess
import tempfile
import termios
import time
import unittest
import xml.etree.ElementTree as ET

BINARY = Path(__file__).resolve().parents[1] / "target/release/archimedes"


class TerminalTest(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.master, self.slave = pty.openpty()
        self.addCleanup(os.close, self.master)
        self.addCleanup(os.close, self.slave)
        self.resize(110, 30)
        self.initial = termios.tcgetattr(self.slave)
        self.buf = b""
        self.transcript = bytearray()

    def resize(self, width, height):
        fcntl.ioctl(self.slave, termios.TIOCSWINSZ, struct.pack("HHHH", height, width, 0, 0))

    def launch(self, *args, binary=BINARY, fixture=False):
        home = self.directory.name
        env = dict(os.environ, HOME=home, XDG_DATA_HOME=home, XDG_CONFIG_HOME=home, TERM="xterm-256color")
        if fixture:
            env["ARCHIMEDES_PANIC_FIXTURE"]="1"
        else:
            args=("--halfblocks","--skip-intro",*args)
        self.proc = subprocess.Popen([binary, *args],
                                     stdin=self.slave, stdout=self.slave, stderr=self.slave,
                                     cwd=home, env=env, start_new_session=True)
        self.addCleanup(self.stop)

    def stop(self):
        if self.proc.poll() is None:
            self.proc.kill()
        self.proc.wait()

    def drain_output(self, wait):
        # A real terminal consumes output while the operator is sending input.
        # Drain all currently queued PTY chunks before rebuilding a screen.
        size = 0
        while size < 512 * 1024 and select.select([self.master], [], [], wait)[0]:
            chunk = os.read(self.master, 65536)
            if not chunk:
                return
            if b"\x1b[6n" in chunk:
                os.write(self.master, b"\x1b[1;1R")
            self.buf += chunk
            self.transcript.extend(chunk)
            size += len(chunk)
            wait = 0

    def expect(self, marker):
        deadline = time.monotonic() + 5
        while marker not in self.buf:
            self.assertLess(time.monotonic(), deadline, repr(self.buf[-300:]))
            self.drain_output(0.1)
        self.buf = self.buf.split(marker, 1)[1]

    def expect_screen(self, phrase):
        # Ratatui may leave unchanged cells in place and cursor-address the rest.
        # Replay its printable runs and absolute cursor positions for text assertions.
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            lines = {}
            x = y = 0
            for match in re.finditer(r"\x1b\[([0-9;?]*)([ -/]*[@-~])|([^\x00-\x1f\x7f]+)", self.transcript.decode(errors="replace")):
                params, op, run = match.groups()
                if op in ("H", "f"):
                    coordinates = (params + ";").split(";")
                    y, x = [int(v or 1) - 1 for v in coordinates[:2]]
                elif op == "J" and params == "2":
                    lines.clear()
                elif run:
                    row = lines.setdefault(y, {})
                    for ch in run:
                        row[x] = ch
                        x += 1
            if any(phrase in "".join(row.get(i, " ") for i in range(max(row) + 1)) for row in lines.values() if row):
                return
            self.drain_output(0.1)
        self.fail(f"Visible text missing: {phrase}")

    def restored(self, code):
        self.expect(b"\x1b[?1049l")
        self.assertEqual(self.proc.wait(timeout=4), code)
        actual = termios.tcgetattr(self.slave)
        # Darwin sets the kernel-managed pending-input bit after tcsetattr.
        actual[3] &= ~getattr(termios, "PENDIN", 0)
        self.initial[3] &= ~getattr(termios, "PENDIN", 0)
        self.assertEqual(actual, self.initial)

    @unittest.skipUnless(os.environ.get("ARCHIMEDES_PANIC_BINARY"), "driven by cargo test")
    def test_panic_path(self):
        self.launch("--exact","interaction_tests::panic_cleanup","--nocapture",
                    binary=os.environ["ARCHIMEDES_PANIC_BINARY"],fixture=True)
        self.expect(b"\x1b[?1049h")
        self.restored(101)

    def test_visual_camera(self):
        self.launch("visualize", "geometry")
        self.expect(b"SCIENTIFIC VISUALIZATION")
        os.write(self.master, b"p")
        self.expect_screen("PERSPECTIVE")
        self.resize(90, 27)
        os.write(self.master, b"w")
        self.expect_screen("SHADED")
        os.write(self.master, b"q")
        self.restored(0)

    def test_drafting(self):
        self.launch("cad")
        self.expect(b"Model space")
        for command, message in [(b"line 0,0 100,100", b"saved"),
                                 (b"save test.arc", b"Drawing"),
                                 (b"export svg test.svg", b"written")]:
            os.write(self.master, b":" + command + b"\r")
            self.expect(message)
        self.resize(50, 18)
        self.proc.send_signal(signal.SIGWINCH)
        os.write(self.master, b"q")
        self.restored(0)
        root = Path(self.directory.name)
        self.assertEqual(len(json.loads((root / "test.arc").read_text())["entities"]), 1)
        line = ET.parse(root / "test.svg").find(".//{http://www.w3.org/2000/svg}line")
        self.assertEqual(line.attrib["x2"], "100")

    def test_precision_tabs_and_notebook(self):
        self.launch("cad")
        self.expect(b"Model space")
        root = Path(self.directory.name)
        commands = [
            "rectangle 0,0 @12,5", "dim 0,0 12,0 -2", "save first.arc",
            "new Bearing", "circle 2,2 3", "save second.arc", "tab 1",
            "select all", "move 4,3", "undo", "measure bounds",
            "capture Caliper | #cad", "export-note 1 measurement.json",
            "drawing-note 1", "save recovered-copy.arc",
        ]
        for cmd in commands:
            os.write(self.master, b":" + cmd.encode() + b"\r")
            time.sleep(0.055)
        self.expect_screen("Drawing saved")
        os.write(self.master, b"q")
        time.sleep(0.1)
        if self.proc.poll() is None:
            os.write(self.master, b"q")
        self.restored(0)
        first, second, copy = (json.loads((root / n).read_text()) for n in
                               ["first.arc", "second.arc", "recovered-copy.arc"])
        self.assertEqual(first["entities"], copy["entities"])
        self.assertEqual([e["id"] for e in first["entities"]], [1, 2])
        self.assertEqual(second["entities"][0]["shape"], {"Circle": [[2, 2], 3]})
        note = json.loads((root / "measurement.json").read_text())
        self.assertEqual(note["attachment"]["document"]["entities"], first["entities"])
        self.assertEqual(note["attachment"]["measurement"]["kind"], "bounds")

    def test_scientific_research_workflow(self):
        self.launch("archive")
        self.expect(b"Scientific research divisions")
        os.write(self.master, b"\r\re")
        self.expect(b"GATE REGISTER")
        os.write(self.master, b"s:capture Bell | #field\r")
        self.expect(b"Saved research")
        os.write(self.master, b":export-note 1 sample.json\r")
        self.expect_screen("Research entry exported")
        os.write(self.master, b"q")
        self.restored(0)
        data = json.loads((Path(self.directory.name) / "sample.json").read_text())
        self.assertEqual(data["article_id"], 100)
        self.assertEqual(data["attachment"]["origin"], "LOCAL SIMULATION")
        self.assertEqual(sum(data["attachment"]["counts"]), 256)

    def test_mechanical_dossier_to_notebook(self):
        self.launch("archive")
        self.expect(b"Scientific research divisions")
        os.write(self.master,b"/pitch circles\r\r")
        self.expect_screen("From pitch circles to a gear train")
        os.write(self.master,b"i")
        self.expect_screen("Chambers")
        os.write(self.master,b"ie")
        self.expect_screen("SPUR GEAR TRANSMISSION")
        def cmd(name):
            os.write(self.master,b":"+name.encode()+b"\r")
            until = time.monotonic() + .12
            while (remaining := until - time.monotonic()) > 0:
                self.drain_output(remaining)
        for c in ["set driver=24 driven=36", "step 120", "data csv run.csv", "data svg plot.svg",
                  "capture Gear run | #drives", "assembly","select 1","rotate 10 0,0",
                  "measure bounds","save shop.arc","export svg shop.svg","capture Edited assembly | #drives",
                  "export-note 2 note.json","run-note 2","compare 1","data json replay.json"]:
            cmd(c)
        self.expect_screen("json written")
        os.write(self.master,b"q")
        self.restored(0)
        base=Path(self.directory.name)
        run=json.loads((base/"replay.json").read_text())
        note=json.loads((base/"note.json").read_text())
        d=json.loads((base/"shop.arc").read_text())
        self.assertEqual(run["run"]["step"],120)
        self.assertEqual(note["attachment"]["mechanical_experiment"]["outputs"],run["outputs"])
        self.assertEqual(note["attachment"]["document"]["entities"],d["entities"])
        self.assertNotEqual(run["document"]["entities"][0],d["entities"][0])
        self.assertTrue(note["attachment"]["measurement"]["values"])
        self.assertEqual(note["article_id"],112)
        self.assertIn("time (s)",(base/"run.csv").read_text())
        self.assertIsNotNone(ET.parse(base/"plot.svg").find(".//{*}polyline"))
        self.assertIsNotNone(ET.parse(base/"shop.svg").find(".//{*}polygon"))

    def test_hardware_notebook_offline(self):
        self.launch("quantum","hardware")
        self.expect(b"PROVIDER CONFIGURATION")
        def command(text):
            os.write(self.master, (":"+text+"\r").encode())
            time.sleep(.12)
        command("shots 64")
        command("hw study ghz")
        command("hw compare")
        self.expect_screen("MEASUREMENT COMPARISON")
        command("capture GHZ comparison | Saved without a provider")
        command("hw relaxation 10 10 10")
        self.expect_screen("ANALYTICAL RECONSTRUCTION")
        command("hw reopen 1")
        self.expect_screen("MEASUREMENT COMPARISON")
        command("export-note 1 comparison.json")
        os.write(self.master,b"q")
        self.restored(0)
        record=json.loads((Path(self.directory.name)/"comparison.json").read_text())
        self.assertEqual(record["article_id"],118)
        self.assertEqual(record["attachment"]["origin"],"LOCAL SIMULATION")
        self.assertEqual(record["attachment"]["circuit"]["qubits"],3)
        self.assertIsNone(record["attachment"]["comparison"]["physical_counts"])
        home=self.directory.name
        env=dict(os.environ,HOME=home,XDG_DATA_HOME=home,XDG_CONFIG_HOME=home)
        for fmt in ["json","qasm","svg","csv","md"]:
            out=Path(home)/("study."+fmt)
            subprocess.run([BINARY,"quantum","hardware","export","note-1",fmt,out],
                           env=env,capture_output=True,check=True)
            self.assertGreater(out.stat().st_size,0)

    def test_electrical_edit_capture_and_cpu(self):
        self.launch("electrical","circuit","divider")
        self.expect(b"ELECTRICAL LABORATORY")
        def cmd(s): os.write(self.master,(":"+s+"\r").encode())
        cmd("el set R2 3k")
        cmd("capture Divider | #bench")
        self.expect_screen("Saved research entry 1")
        cmd("el set R2 5k")
        cmd("electrical-note 1")
        out=Path(self.directory.name)/"measure.json"
        cmd("el export "+str(out))
        self.expect_screen("Export written")
        self.assertAlmostEqual(json.loads(out.read_text())["dc"]["voltage"]["out"],3.75)
        cmd("el program fibonacci")
        cmd("el run")
        cpu=Path(self.directory.name)/"retired.json"
        cmd("el export "+str(cpu))
        self.expect_screen("Export written")
        deadline=time.monotonic()+5
        while not cpu.exists() and time.monotonic()<deadline:
            if select.select([self.master],[],[],.05)[0]: os.read(self.master,65536)
        self.assertEqual(json.loads(cpu.read_text())["processor"]["registers"][0],55)
        cpu_csv=Path(self.directory.name)/"retired.csv"
        cmd("el export "+str(cpu_csv))
        self.expect_screen("Export written")
        until=time.monotonic()+5
        while not cpu_csv.exists() and time.monotonic()<until:
            if select.select([self.master],[],[],.05)[0]: os.read(self.master,65536)
        self.assertTrue(cpu_csv.read_text().startswith("retired,pc"))
        self.resize(39,15)
        os.write(self.master,b"q")
        self.restored(0)

    def test_observatory_notebook_and_coverage(self):
        self.launch("astronomy","planetarium","observer=34,-118","date=2026-12-05T06:30:00Z")
        self.expect(b"ASTRONOMICAL OBSERVATORY")
        def cmd(text): os.write(self.master, (":"+text+"\r").encode())
        cmd("capture Sirius | #reference")
        self.expect_screen("Saved research entry 1")
        cmd("astro date 2025-12-01")
        self.expect_screen("outside Horizons coverage")
        cmd("observe Viewing log | Eyepiece notes #field")
        self.expect_screen("Saved research entry 2")
        photo=Path(__file__).resolve().parents[1]/"assets/astronomy/earthrise.jpg"
        cmd("attach-observation-photo 2 "+str(photo))
        self.expect_screen("Photograph attached")
        cmd("observation-photo 2")
        self.expect_screen("Operator-supplied photograph")
        cmd("compare-observations 1 2")
        self.expect_screen("OBSERVATION COMPARISON")
        cmd("model-note 1")
        self.expect_screen("PLANETARIUM")
        cmd("export-note 1 sky.json")
        self.expect_screen("Research entry exported")
        self.resize(64,21)
        os.kill(self.proc.pid,signal.SIGWINCH)
        cmd("astronomy solar")
        self.expect_screen("SOLAR SYSTEM")
        os.write(self.master,b"q")
        self.restored(0)
        a=json.loads((Path(self.directory.name)/"sky.json").read_text())["attachment"]["astronomy"]
        self.assertEqual(a["outputs"]["name"],"Sirius")
        self.assertEqual(a["observer_degrees"],[34.,-118.])

    def test_gallery_navigation(self):
        self.launch("gallery")
        self.expect(b"Portrait of a scholar")
        os.write(self.master, b"j")
        self.expect_screen("An imagined likeness")
        os.write(self.master, b"q")
        self.restored(0)

    def test_signal_cleanup(self):
        self.launch("math", "pi")
        self.expect(b"PROPOSITION")
        self.proc.send_signal(signal.SIGTERM)
        self.restored(0)

    def test_failed_open_cleanup(self):
        self.launch("cad", "open", "missing.arc")
        self.restored(1)


if __name__ == "__main__":
    unittest.main()
