"""Check the rsmpi evidence collector independently of the MPI installation."""

from pathlib import Path
import tempfile
import unittest

from rsmpi_profiles import ADAPTERS, table


class CollectiveRecords(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)
        for exe in ADAPTERS:
            folder = self.root / exe
            folder.mkdir()
            for rank in range(4):
                path = folder / f"{rank}.stderr"
                records = ("gather 0 0", "allgather 26 42", "broadcast 0 0",
                           "alltoall 0 0", "scatter 0 0")
                path.write_text("diagnostic\n" + "".join(
                    f"collective_profile {rank} {item}\n" for item in records))
        self.last = self.root / ADAPTERS[-1] / "3.stderr"

    def test_complete_in_any_order(self):
        rows = table(self.root).splitlines()
        self.assertEqual(len(rows), 41)
        self.assertEqual(rows[-2], f"{ADAPTERS[-1]}\t3\tallgather\t26\t42")

    def test_rejects_missing_or_extra_log(self):
        self.last.rename(self.last.with_name("4.stderr"))
        with self.assertRaises(ValueError):
            table(self.root)

    def test_rejects_bad_record(self):
        original = self.last.read_text()
        row = "collective_profile 3 allgather 26 42\n"
        for bad in ("", row * 2, "collective_profile 1 " + row,
                    "collective_profile 3\nallgather 26 42\n",
                    row.replace(" 3 ", " 1 "), row.replace("26", "25"),
                    row.replace("42", "-1"), row.replace("allgather", "other")):
            with self.subTest(record=bad):
                self.last.write_text(original.replace(row, bad))
                with self.assertRaises(ValueError):
                    table(self.root)


if __name__ == "__main__":
    unittest.main()
