"""Exercise groove-study with actual serial binaries and a private model snapshot."""

import fcntl
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


TOOL = Path(__file__).resolve().with_name("groove-study")
ROOT = TOOL.parents[2]
BIN = Path(os.environ.get("GROOVE_TEST_BIN", ROOT / "target/debug")).resolve()


class Study(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory(prefix="groove study ")
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)
        self.prefix = self.root / "my build"
        self.inputs = self.root / "original inputs"
        self.study = self.root / "study #1"
        self.inputs.mkdir()
        for name in ("short.inp", "A.mol", "R.mol", "contact.txt"):
            shutil.copyfile(ROOT / "rust/tests/fixtures/pair" / name, self.inputs / name)
        (self.prefix / "bin").mkdir(parents=True)
        for name in ("groove", "nerdss-data"):
            (self.prefix / "bin" / name).symlink_to(BIN / name)
        self.start = ["start", self.study, "--prefix", self.prefix, "--inputs", self.inputs,
                      "-f", "short.inp", "-c", "contact.txt", "--seed", "123", "--until", "3"]

    def cli(self, *args, failure=None):
        run = subprocess.run([sys.executable, TOOL, *args], cwd=self.root,
                             capture_output=True, text=True)
        if failure is None:
            self.assertEqual(run.returncode, 0, run.stderr)
        else:
            self.assertNotEqual(run.returncode, 0, run.stdout)
            self.assertIn(failure, run.stderr)
            self.assertNotIn("Traceback", run.stderr)
        return run.stdout

    def status(self):
        return json.loads(self.cli("status", self.study, "--json", "--verify"))

    def test_continue_uses_snapshot_and_matches_continuous_run(self):
        self.cli(*self.start)
        original = self.status()
        self.inputs.rename(self.root / "moved")
        self.cli("resume", self.study, "--until", "10")
        end = self.status()
        self.assertEqual(end["completed"], 2)
        self.assertEqual(end["configuration"]["seed"], 123)
        self.assertIn(original["latest"]["checkpoint"], end["latest"]["command"])
        self.assertNotIn("-s", end["latest"]["command"])
        self.assertNotIn("-c", end["latest"]["command"])
        full = self.root / "full"
        subprocess.run([BIN / "groove", "-f", "short.inp", "-c", "contact.txt", "-s", "123",
                        "--until", "10", "--out", full], cwd=self.root / "moved",
                       check=True, capture_output=True)
        self.assertEqual((self.study / end["latest"]["checkpoint"]).read_bytes(),
                         (full / "restart.rsdat").read_bytes())
        self.assertEqual(self.cli("counts", self.study), (full / "copy_numbers_time.dat").read_text())

    def test_failed_continuation_leaves_last_success_available(self):
        self.cli(*self.start)
        first = self.status()["latest"]
        self.cli("resume", self.study, "--until", "11", failure="Attempt 2 failed")
        result = self.status()
        self.assertEqual(first, result["latest"])
        self.assertEqual(result["attempt"]["state"], "failed")
        self.assertTrue((self.study / result["attempt"]["log"]).is_file())
        self.cli("resume", self.study, "--until", "10")
        result = self.status()
        self.assertEqual(result["completed"], 2)
        self.assertEqual(result["latest"]["attempt"], 3)
        self.assertEqual(len(self.cli("counts", self.study).splitlines()), 12)

    def test_rejects_changed_inputs_checkpoint_program_and_counts(self):
        self.cli(*self.start)
        first = self.status()["latest"]
        for name, message in [("inputs/A.mol", "inputs changed"),
                              (first["checkpoint"], "Missing or changed file")]:
            path = self.study / name
            data = path.read_bytes()
            path.write_bytes(data + b"\n")
            self.cli("resume", self.study, "--until", "10", failure=message)
            path.write_bytes(data)
        reader = self.prefix / "bin/nerdss-data"
        reader.rename(reader.with_name("original-reader"))
        reader.write_text("changed")
        self.cli("resume", self.study, "--until", "10", failure="Missing or changed file")
        reader.with_name("original-reader").replace(reader)
        self.assertEqual(first, self.status()["latest"])
        (self.study / first["counts"]).write_text("changed")
        self.cli("counts", self.study, failure="Missing or changed file")

    def test_profile_and_two_writers(self):
        self.cli(*self.start, "--nerdss-1.4")
        self.cli(*self.start, failure="already exists")
        self.cli("resume", self.study, "--until", "3", failure="must exceed")
        with (self.study / ".writer").open("a") as handle:
            fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.cli("resume", self.study, "--until", "10", failure="Another segment")
        self.cli("resume", self.study, "--until", "10")
        self.assertIn("--nerdss-1.4", self.status()["latest"]["command"])

    def test_invalid_setup_does_not_create_a_study(self):
        self.cli(*self.start, "--ranks", "1", failure="does not include groove-mpi")
        self.cli(*self.start, "-f", "../model.inp", failure="relative to --inputs")
        self.cli(*self.start, "-s", str(2 ** 32), failure="Seed must be")
        self.assertFalse(self.study.exists())
        self.cli("resume", self.root, "--until", "1", failure="No study history")
        self.assertFalse((self.root / ".writer").exists())

    def test_installer_checks_manifest_before_extraction(self):
        archive = self.root / "example.tar.gz"
        archive.write_bytes(b"incomplete")
        expected = hashlib.sha256(b"other content").hexdigest()
        manifest = self.root / "SHA256SUMS"
        manifest.write_text(f"{expected}  {archive.name}\n")
        self.cli("install", archive, self.prefix, failure="already exists")
        self.cli("install", archive, self.root / "new", failure="matching digest")
        self.assertFalse((self.root / "new").exists())


if __name__ == "__main__":
    unittest.main()
