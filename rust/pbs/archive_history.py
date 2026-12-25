"""Compare regenerated component digests without changing the incoming archive."""
import csv
import os
from pathlib import Path


class History:
    fields = "case run step previous_count previous_components retained components".split()

    def __init__(self):
        self.mode = os.environ.get("HISTORY_REPLAY", "original")
        assert self.mode in ("original", "capture", "checked")
        self.rows = []
        self.keys = set()
        self.expected = {}
        if self.mode == "checked":
            with Path(os.environ["HISTORY_TABLE"]).open() as f:
                reader = csv.DictReader(f, delimiter="\t")
                assert reader.fieldnames == self.fields
                for r in reader:
                    key = (r["case"], r["run"], r["step"])
                    assert key not in self.expected
                    self.expected[key] = list(r.values())

    def compare(self, case, run, step, old, retained, checksum):
        key = (case, run, str(step))
        assert key not in self.keys and old["case"] == case and old["step"] == key[-1]
        self.keys.add(key)
        before = [old["retained"], old["components"]]
        after = [str(retained), checksum]
        row = [*key, *before, *after]
        if self.mode == "original":
            assert after == before, (key, before, after)
        elif self.mode == "checked":
            assert row == self.expected[key], (key, row, self.expected[key])
        self.rows.append(row)

    def finish(self, root):
        if self.mode == "original":
            return
        assert self.rows
        if self.mode == "checked":
            assert self.keys == set(self.expected)
        with (root / "replay_history.tsv").open("x") as f:
            out = csv.writer(f, delimiter="\t", lineterminator="\n")
            out.writerow(self.fields)
            out.writerows(self.rows)
        print(self.mode, len(self.rows), "archive continuations by step,",
              sum(row[3:5] != row[5:] for row in self.rows), "different from original")
