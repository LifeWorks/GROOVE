"""Recheck mixed RX1 cut records against the independent 9jj controls."""
from pathlib import Path
import csv
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent/"9jj"))
from check import cuts, modes, read


def check(build, baseline):
    before = read(here.parent/"9jj"/(baseline+".tsv"))
    after = read(here/(build+".tsv"))
    with (here/(build+"_cuts.tsv")).open() as f:
        records = list(csv.DictReader(f, delimiter="\t"))
    assert len(records) == 2*len(before)
    for n, (old, new) in enumerate(zip(before, after)):
        assert old.keys() == new.keys()
        assert all(old[k] == new[k] for k in old if not k.startswith("to_cpp"))
        for offset, step in enumerate(cuts):
            row = records[2*n+offset]
            assert all(row[k] == old[k] for k in ("target", "mode", "seed"))
            assert row["cut"] == step and int(row["frames"]) == 10-int(step)
            for k, source in (("old", old), ("new", new)):
                assert row[k] in ("0", "1") and row[k] == source["to_cpp"+step]
            for k in ("identity_diff", "rng_diff"):
                assert row[k] == "-" or int(step) < int(row[k]) <= 10
                if row["new"] == "1":
                    assert row[k] == "-"
    for mode in (*modes, "all"):
        selected = [r for r in records if mode in ("all", r["mode"])]
        print(build, mode, len(selected), sum(int(r["frames"]) for r in selected),
              *(sum(r[k] == "1" for r in selected) for k in ("old", "new")),
              sum(r["old"] == "1" and r["new"] == "0" for r in selected),
              *(sum(r[k] == "-" for r in selected) for k in ("identity_diff", "rng_diff")),
              sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("build\tmode\tcuts\tframes\told\tnew\tlost\tids_match\trng_match")
    check("standard", "box")
    check("diagnostic", "diagnostic")
