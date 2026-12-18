"""Small offline mutation checks for the v14 PBS trajectory comparator."""
import contextlib
import io
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from compare_network_xyz import compare


class PrintedCoordinates(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.ref = Path(tmp.name) / "ref"
        self.got = Path(tmp.name) / "got"
        fixtures = Path(__file__).resolve().parents[1] / "tests/fixtures/serial_network"
        # Repeat a small real frame. Move just the first center's y
        # coordinate across a rounding boundary at update 8.
        raw = (fixtures / "carry-6.txt").read_bytes()
        frame = (fixtures / "carry-6.xyz.txt").read_bytes()
        for root, value in [(self.ref, b"-3.999087499"), (self.got, b"-3.999087501")]:
            (root / "RESTARTS").mkdir(parents=True)
            data = raw.replace(b"-3.99908785366548791274", value, 1)
            (root / "RESTARTS/restart8.dat").write_bytes(data)
            with (root / "trajectory.xyz").open("wb") as out:
                for step in list(range(11)) + ([10] if root == self.ref else []):
                    out.write(f"17\niteration: {step}\n".encode())
                    if step == 8 and root == self.ref:
                        out.write(frame.replace(b"-3.999088", b"-3.999087", 1))
                    else:
                        out.write(frame)

    def run_check(self, name="carry-fresh"):
        with contextlib.redirect_stdout(io.StringIO()) as log:
            compare(self.ref, self.got, "trajectory.xyz", name)
        return log.getvalue().split()

    def test_rounding_requires_matching_raw_checkpoints(self):
        self.assertEqual(self.run_check(), [
            "carry-fresh", "trajectory.xyz", "155", "2", "-3.999087499", "-3.999087501"
        ])
        with self.assertRaises(ValueError):
            self.run_check("chain-fresh")
        path = self.got / "RESTARTS/restart8.dat"
        original = path.read_bytes()
        for value in [b"-3.999087600", b"-3.999087499"]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                path.write_bytes(original.replace(b"-3.999087501", value))
                self.run_check()

    def test_frame_structure_and_unlisted_sites(self):
        path = self.ref / "trajectory.xyz"
        data = path.read_bytes()
        rows = data.splitlines(keepends=True)
        rows[156] = rows[156].replace(b"-8.804486", b"-8.804487")
        mutations = {
            "truncated frame": data[:-44],
            "header": data.replace(b"iteration: 2", b"iteration: 3"),
            "incorrect rounding": data.replace(b"-3.999087 ", b"-3.999086 ", 1),
            "unlisted row": b"".join(rows),
        }
        for label, bad in mutations.items():
            with self.subTest(label=label), self.assertRaises(ValueError):
                path.write_bytes(bad)
                self.run_check()


if __name__ == "__main__":
    unittest.main()
