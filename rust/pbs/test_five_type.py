"""Regression controls for five-type, multi-anchor and thin-box archive comparisons."""
import io
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from five_type import (TABLES, anchor_state, check_tables, compare_xyz,
                       explicit_state, growth_frames, growth_state)
from check_cluster_retry import decode


class ExplicitChecks(unittest.TestCase):
    def test_real_slot_and_partner(self):
        root = Path(__file__).resolve().parents[1] / "tests/fixtures/serial_explicit"
        path = root / "small_chain_held.txt"
        data = path.read_bytes()
        endpoints = explicit_state(path)
        self.assertEqual(len(endpoints), 2)
        self.assertEqual(endpoints[0], (0, 0, 9, (1, 0, 0)))
        with TemporaryDirectory() as tmp:
            edited = Path(tmp) / "restart.dat"
            edited.write_bytes(data.replace(b"\n1 0 0\n1 1\n", b"\n2 0 0\n1 1\n", 1))
            self.assertNotEqual(explicit_state(edited), endpoints)
            for old, new in [(b"numLipids = 1", b"numLipids = 0"),
                             (b"0.00010000000000000000 1 0", b"0.00010000000000000000 0 0")]:
                edited.write_bytes(data.replace(old, new, 1))
                with self.assertRaises(ValueError):
                    explicit_state(edited)

    def test_retry_uses_last_sweep_and_allows_cursor_wrap(self):
        with TemporaryDirectory() as tmp:
            log = Path(tmp) / "cpp"
            start = "sweep 2 400 1:1-2:1\nsweep 3 620 1:4-0:0,1:0-2:0\n"
            log.write_text(start + "retry 3 0 1 620 44\n")
            self.assertEqual(decode(log)[1], [(3, 0, "1:0-2:0", 620, 44, 1)])
            for bad in ("3 0 2", "2 0 0", "3 1 0", "3 0 -1"):
                log.write_text(start + f"retry {bad} 620 44\n")
                with self.assertRaises(ValueError):
                    decode(log)


class AnchorChecks(unittest.TestCase):
    def test_triple_attachment_order_and_carrier(self):
        source = Path(__file__).resolve().parents[1] / "tests/fixtures/serial_anchor"
        path = source / "legacy_held10-5.txt"
        data = path.read_bytes()
        original = anchor_state(path)
        self.assertEqual(original[1], b"3 3 5 4".split())
        with TemporaryDirectory() as tmp:
            altered = Path(tmp) / "restart.dat"
            altered.write_bytes(data.replace(b"\n3 3 5 4\n", b"\n3 3 4 5\n"))
            self.assertNotEqual(anchor_state(altered), original)
            for before, after in [(b"\n3 0 0 0\n7\n", b"\n3 0 1 0\n7\n"),
                                  (b"\n0\n#Reactions", b"\n1 1\n#Reactions")]:
                with self.subTest(before=before):
                    self.assertIn(before, data)
                    altered.write_bytes(data.replace(before, after))
                    with self.assertRaises(ValueError):
                        anchor_state(altered)


class GrowthChecks(unittest.TestCase):
    def test_slot_counts_and_free_pool(self):
        src = Path(__file__).resolve().parents[1] / "tests/fixtures/serial_cluster"
        path = src / "cluster_growth-2.txt"
        self.assertEqual(growth_state(path)[:2], (3, [3, 1, 2, 3]))
        with TemporaryDirectory() as tmp:
            altered = Path(tmp) / "restart.dat"
            for key, changed in [(b"numTotalUnits = 24", b"numTotalUnits = 40"),
                                 (b"\n3 1 2 3\n#Reactions", b"\n3 1 3 2\n#Reactions"),
                                 (b"\n2 0 2 1 ", b"\n2 1 2 1 ")]:
                with self.subTest(key=key):
                    self.assertIn(key, path.read_bytes())
                    altered.write_bytes(path.read_bytes().replace(key, changed))
                    with self.assertRaises(ValueError):
                        growth_state(altered)

    def test_variable_width_and_truncation(self):
        frames = [[str(n).encode(), f"iteration: {i}".encode()] + [b"clat 1 2 3"] * n
                  for i, n in enumerate([8, 16, 24, 40])]
        rows = sum(frames, [])
        self.assertEqual(growth_frames(rows), frames)
        for bad in [rows[:-1], [b"0", *rows[1:]], [b"9", *rows[1:]]]:
            with self.assertRaises(ValueError):
                growth_frames(bad)


class SlabTableChecks(unittest.TestCase):
    def test_empty_observables_do_not_hide_other_differences(self):
        with TemporaryDirectory() as temp:
            src, got = (Path(temp) / folder for folder in ("original", "rust"))
            src.mkdir()
            got.mkdir()
            for filename in TABLES:
                if filename == "observables_time.dat":
                    data = resumed = b""
                elif filename == "transition_matrix_time.dat":
                    data = b"time: 0\n0\ntime: 10\n1\n"
                    resumed = b"time: 5\n0\ntime: 10\n1\n"
                elif filename == "event_counters_time.dat":
                    data = b"".join(f"time (s): {i}\n".encode() for i in range(11))
                    resumed = data[data.index(b"time (s): 5"):]
                else:
                    data = b"time,count\n" + b"1,2\n" * 11
                    resumed = b"time,count\n" + b"1,2\n" * 6
                (src / filename).write_bytes(data)
                (got / filename).write_bytes(resumed)
            check_tables(src, got, 5)
            for filename in TABLES:
                with self.subTest(filename=filename):
                    path = got / filename
                    original = path.read_bytes()
                    path.write_bytes(original + b"unexpected\n")
                    with self.assertRaises(ValueError):
                        check_tables(src, got, 5)
                    path.write_bytes(original)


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
