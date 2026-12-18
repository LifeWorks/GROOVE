"""Negative controls for five-type archival coordinate comparisons."""
import io
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from five_type import compare_xyz


class CoordinateChecks(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.ref = Path(tmp.name) / "ref"
        self.got = Path(tmp.name) / "got"
        source = Path(__file__).resolve().parents[1] / "tests/fixtures/serial_cross"
        raw = (source / "leg1held-2.txt").read_bytes()
        rows = (source / "leg1held-2.xyz.txt").read_bytes()
        # Synthetic crossing in the allowed step-7 frame, row 21, y.
        for root, value in ((self.ref, b"-3.816190499"), (self.got, b"-3.816190501")):
            (root / "RESTARTS").mkdir(parents=True)
            text = raw.replace(b"-3.81619005980470848982", value)
            (root / "RESTARTS/restart7.dat").write_bytes(text)
            with (root / "trajectory.xyz").open("wb") as f:
                for step in list(range(11)) + ([10] if root == self.ref else []):
                    f.write(f"23\niteration: {step}\n".encode())
                    if step == 7 and root == self.got:
                        f.write(rows.replace(b"-3.816190", b"-3.816191"))
                    else:
                        f.write(rows)

    def compare(self, sample="leg1held-fresh"):
        log = io.StringIO()
        compare_xyz(self.ref, self.got, "trajectory.xyz", 0, sample, log)
        return log.getvalue().split()

    def test_raw_bound_and_rounding(self):
        self.assertEqual(self.compare(), ["leg1held-fresh", "trajectory.xyz", "199",
                                          "7", "21", "2", "-3.816190499", "-3.816190501"])
        raw = self.got / "RESTARTS/restart7.dat"
        data = raw.read_bytes()
        for value in [b"-3.816190599", b"-3.816190498"]:
            raw.write_bytes(data.replace(b"-3.816190501", value))
            with self.subTest(value=value), self.assertRaises(ValueError):
                self.compare()

    def test_import_paths_are_exact(self):
        for sample in ("leg1held-1-direct", "leg1held-1-exported", "join12-fresh"):
            with self.subTest(sample=sample), self.assertRaises(ValueError):
                self.compare(sample)

    def test_unlisted_axis_and_duplicate_terminal_frame(self):
        path = self.got / "trajectory.xyz"
        data = path.read_bytes()
        path.write_bytes(data.replace(b"-6.314583    -3.816191", b"-6.314584    -3.816191"))
        with self.assertRaises(ValueError):
            self.compare()
        path.write_bytes(data)
        ref = self.ref / "trajectory.xyz"
        ref.write_bytes(ref.read_bytes()[:-1])
        with self.assertRaises(ValueError):
            self.compare()


if __name__ == "__main__":
    unittest.main()
