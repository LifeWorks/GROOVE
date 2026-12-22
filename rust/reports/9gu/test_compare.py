"""Checks on the six timing comparisons and their remaining physical data."""
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase, main

import compare


class Comparisons(TestCase):
    def test_historical_producers(self):
        compare.check()
        compare.check_producers()

    def test_history_preserves_every_non_timing_column(self):
        for key, (name, skip) in compare.normalized.items():
            with self.subTest(file=name), TemporaryDirectory() as work:
                work = Path(work)
                def signature(root):
                    return compare.comparable(root, key, compare.digest((root/name).read_bytes()))
                expected = signature(compare.reports/"9gb")
                self.assertEqual(expected, signature(compare.reports/"9ga"))
                lines = (compare.reports/"9gb"/name).read_text().splitlines()
                fields = lines[0].split("\t")
                original = lines[1].split("\t")
                for i, field in enumerate(fields):
                    row = original.copy()
                    row[i] += "1"
                    lines[1] = "\t".join(row)
                    (work/name).write_text("\n".join(lines)+"\n")
                    self.assertEqual(signature(work)==expected, field in skip.split(), field)

    def test_exact_tables_preserve_all_bytes(self):
        for key in (("domain_planes","intervals.tsv"), ("physics_controls","plane-grid.tsv")):
            self.assertEqual(compare.comparable(None, key, "a"*64), "a"*64)
            self.assertNotEqual(compare.comparable(None, key, "b"*64), "a"*64)

    def test_repaired_and_original_differences(self):
        jobs = compare.keyed(compare.here,"jobs.tsv",["test"])
        self.assertEqual({name for (name,),r in jobs.items() if r["exit"]=="1"},
                         set(compare.open_comparisons))
        for name in ("compartment_rates_pair", "compartment_rates_transfer"):
            self.assertEqual(jobs[name,]["exit"], "0")
        self.assertEqual(jobs["domain_planes",]["issues"],"208")


if __name__ == "__main__":
    main()
