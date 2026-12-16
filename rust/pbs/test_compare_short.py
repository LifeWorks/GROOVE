"""Failure probes for the serial endpoint and full-length comparisons."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from compare_short import TABLES, differences, expected


class ShortOutputs(unittest.TestCase):
    def test_endpoint_shape_and_content(self):
        for name, sample in (
            ("trajectory.xyz", b"1\niteration: 10\nA 0 0 0\n"),
            ("event_counters_time.dat", b"time (s): 10\ndimers: 1\n"),
            ("bound_pair_time.dat", b"10,1\n"),
        ):
            with self.subTest(name=name):
                header = b"header\n" if name == "bound_pair_time.dat" else b""
                data = header + sample * 12
                self.assertEqual(b"".join(expected(name, data)), header + sample * 11)
                for bad in (header + sample * 11, data + sample, data[:-2] + b"2\n"):
                    with self.assertRaises(ValueError):
                        expected(name, bad)

    def test_incomplete_output_and_multiple_rng_differences(self):
        with TemporaryDirectory() as work:
            source, out = Path(work), Path(work) / "rust"
            (source / "DATA").mkdir()
            for folder in (source, out):
                (folder / "RESTARTS").mkdir(parents=True)
                for i in range(1, 11):
                    (folder / f"RESTARTS/rng_state{i}").write_bytes(bytes([i]))
            for name in TABLES:
                data = {"trajectory.xyz": b"1\nframe\nA 0 0 0\n" * 12,
                        "event_counters_time.dat": b"time (s): 1\n" * 12,
                        "observables_time.dat": b""}.get(name, b"T\n" + b"1\n" * 12)
                (source / "DATA" / name).write_bytes(data)
                (out / name).write_bytes(b"".join(expected(name, data)))
            self.assertEqual(list(differences(source, out)), [])
            (out / "copy_numbers_time.dat").write_bytes(b"T\n1\n")
            (out / "observables_time.dat").write_bytes(b"extra\n")
            for i in (2, 10):
                (out / f"RESTARTS/rng_state{i}").write_bytes(b"mismatch")
            self.assertEqual(list(differences(source, out)), [
                ("copy_numbers_time.dat", 3), ("observables_time.dat", 1),
                ("rng", 2), ("rng", 10)])


if __name__ == "__main__":
    unittest.main()
