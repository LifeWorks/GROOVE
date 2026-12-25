"""Inspect the failed counter row and reproduce the accepted release totals."""
import csv
from pathlib import Path

root = Path(__file__).resolve().parent
fixed = root/"fixed"


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    for new, old in (("classes", "9tx"), ("control", "9tz")):
        assert (fixed/(new+".tsv")).read_bytes() == (root.parent/old/"segments.tsv").read_bytes()
    for name in ("particles-0.tsv", "particles-1.tsv", "events-0.tsv"):
        assert (root/"seed19"/name).read_bytes() == (fixed/"seed19"/name).read_bytes()
    before, after = (table(d/"seed19/events-1.tsv") for d in (root, fixed))
    assert [int(row["step"]) for row in before] == list(range(4, 21))
    for row in before:
        if 15 <= int(row["step"]) <= 17:
            assert (row["dimers"], row["releases"], row["broken_2d"]) == ("1", "0", "1")
            row["broken_2d"] = "0"
    assert before == after
    assert after[14]["step"] == "18" and after[14]["releases"] == after[14]["broken_2d"] == "1"
    rows = table(fixed/"fast.tsv")
    assert table(root/"partial.tsv") == rows[:80]
    assert len(rows) == 96 and len({(r["seed"], r["segment"]) for r in rows}) == len(rows)
    print("segments", "frames", "particles", "bulk", "mixed", "plane",
          "break_bulk", "break_mixed", "break_plane", sep="\t")
    spans = [int(row["end"])-int(row["first"])+1 for row in rows]
    path = [r for r in rows if r["segment"] in ("one", "extra", "tail")]
    assert len(path) == 24
    keys = [a+"_"+b for a in ("formed", "broken") for b in ("3d", "mixed", "2d")]
    totals = [sum(int(row[k]) for row in path) for k in keys]
    assert min(totals) > 0
    print(len(rows), sum(spans), sum(n*int(r["particles"]) for n, r in zip(spans, rows)),
          *totals, sep="\t")
