"""Verify parent, correction and final MPI outcomes on the changed catalyst records."""
from pathlib import Path
import csv
import hashlib

HERE = Path(__file__).resolve().parent
CASES = {"box-catalystbefore-4", "box-catalystafter-4"}
SEGMENTS = {"fresh", "stock-native", "original", "both", "back"}


def rows(name):
    with (HERE / name).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def trace(which):
    probes = {(r["case"], r["run"]): r for r in rows(which + ".tsv")}
    assert set(probes) == {(c, s) for c in CASES for s in SEGMENTS}
    steps = {(r["case"], r["run"], int(r["step"])): r for r in rows(which + "_steps.tsv")}
    assert len(steps) == 100
    for (case, run), r in probes.items():
        path = [steps[case, run, t] for t in range(1, 11)]
        for row in path:
            t = int(row["step"])
            assert float(row["Az"]) == -50.0 and float(row["Bz"]) >= -50.0
            assert int(row["P"]) == int(row["net"]) - int(row["returns"])
            assert int(row["returns"]) == int(t >= 5)
            first = 6 if which == "before" else 5 if run in ("fresh", "stock-native") else 11
            assert int(row["net"]) == 1 + int(t >= first)
        values = [int(row["P"]) for row in path]
        if run == "fresh":
            values.insert(0, 0)
        elif run != "stock-native":
            values = values[3:]
        assert len(values) == int(r["frames"])
        assert sum(x != y for x,y in zip(values, values[1:])) == int(r["switches"])
    return probes, steps


def compare():
    old, prev = trace("before")
    new, now = trace("after")
    assert all(now[k] == prev[k] for k in prev if k[2] <= 4)
    for stage, job, length in [("9sx", "374312", 152), ("9tf", "374316", 352)]:
        ref, = [r for r in rows("../9va/updates.tsv") if r["job"] == job and r["file"] == "catalyst.tsv"]
        files = ("../" + ref["source"], job + ".tsv")
        for name, column in zip(files, ("expected", "observed")):
            assert hashlib.sha256((HERE/name).read_bytes()).hexdigest() == ref[column]
        prior, current = map(rows, files)
        assert len(prior) == len(current) == length
        changed = switches = 0
        for a,b in zip(prior, current):
            if a == b:
                continue
            assert a["case"] in CASES
            run = a.get("declaration", a["mode"])
            if stage == "9sx":
                run = {"balanced": "fresh", "stock-text": "stock-native"}.get(run, run)
            else:
                assert a["mode"] in ("return", "balanced", "pause", "continue")
            delta = {k for k in a if a[k] != b[k]}
            assert delta == {"pose", "counts", "labels"} | (set() if a["mode"] == "continue" else {"switches"})
            changed += 1
            switches += int("switches" in delta)
            if a["mode"] in ("pause", "continue"):
                # The short path is compared frame by frame with the return
                # by rank_surface_rates.check in the original producer.
                continue
            for probe, row in ((old, a), (new, b)):
                recorded = probe[row["case"], run]
                assert all(row[k] == recorded[k] for k in recorded if k != "run"), (stage, run)
        assert (changed, switches) == ((8, 8) if stage == "9sx" else (24, 18))
        print(stage, len(prior), "rows with", changed, "changed segments and", switches, "switch counts")


if __name__ == "__main__":
    compare()
