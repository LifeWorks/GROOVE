"""Use independently labelled C++ archives to restore a shared label."""
from collections import Counter
import csv
import itertools
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from point_mixed_exchange import COLS, REPORTS, RUN, frame, incoming, load, origin, run


def table(name):
    with (REPORTS/name).open() as f:
        return {(r["case"], int(r["step"])): r for r in csv.DictReader(f, delimiter="\t")}


def compare(independent, shared, initial):
    assert independent[:2] == shared[:2] and independent[3:] == shared[3:]
    labels = independent[2]
    free = initial + labels.get("up", 0) + labels.get("down", 1) - 1
    total = labels["net"] + labels.get("bonds", 0) + free
    assert shared[2] == {"net": total}
    return total, free


def recorded(folder):
    raw = (folder/"restart.dat").read_text()
    matches = re.findall(r" PS1 1 (-?\d+)(?:\s|$)", raw)
    assert len(matches) == 1
    return int(matches[0])


def main(root, results, evidence):
    old = table("9ry/exchange.tsv")
    refused = table("9rs/refused.tsv")
    assert len(old) == 640 and len(refused) == 17
    rows = load(root, "9rw")
    single = root/"independent"
    single.mkdir()
    load(single, "9rq")
    failures, totals = Counter(), Counter()
    recoveries = set()
    out = csv.DictWriter(results, delimiter="\t", lineterminator="\n", fieldnames=COLS, restval="-")
    out.writeheader()
    proof = csv.writer(evidence, delimiter="\t", lineterminator="\n")
    proof.writerow("case step total free final_total final_free default".split())
    for case, records in itertools.groupby(rows, key=lambda r: r["case"]):
        src, other = root/case, single/case
        kind = case.split("-")[1]
        initial = int(kind in ("before", "lead"))
        ambiguous = kind in ("middle", "last", "double")
        full = run(src, src/"full", 10, ["-s", case[-1], "-c", "initial.txt"])
        refs = {int(r["step"]): frame(src, r["step"]) for r in records}
        for t, left in refs.items():
            key = case, t
            total, free = compare(frame(other, t), left, initial)
            counts = src/"free.tsv"
            counts.write_text(f"step\tlabel\ttotal\tfree\n{t}\tnet\t{total}\t{free}\n")
            saved = []
            if ambiguous:
                try:
                    run(src, src/f"default{t}", t, incoming(src, t))
                except ValueError as exc:
                    assert str(exc) == old[key]["reason"] and "require PS1" in str(exc)
                else:
                    raise AssertionError(("accepted unmarked", key))
                totals["ambiguous"] += 1

            # #448 preserves the A-B encounter if B can return from P to U.
            # See 9abv for the independent pre/post check on these C++ cuts.
            recovery = kind == "oneway" and t == 1 and left[0][0][1][4] == "P"

            def audit(instant, resumed):
                if recovery:
                    fields = (instant/"restart.dat").read_text().split(" PC1 ")[1].splitlines()[0].split()
                    prior = {"0": [], "1": [1]}[old[key]["live"]]
                    n = int(fields[2])
                    assert list(map(int, fields[3:3+n])) == [0] + prior, key
                    assert fields[3+n] == "PS1", key
                assert recorded(instant) == free
                control = run(other, other/f"end{t}", 10, incoming(other, t))
                last = compare(frame(control), frame(resumed), initial)
                assert recorded(resumed) == last[1]
                saved.extend(last)

            row = origin(root, src, case, t, full, refs, options=["--cpp-free-counts", counts], audit=audit)
            out.writerow(row)
            proof.writerow([case, t, total, free, *(saved or ["-", "-"]), old[key]["reason"]])
            if not ambiguous:
                current = {field: str(row.get(field, "-")) for field in COLS}
                if recovery:
                    assert current["live"] == str(int(old[key]["live"]) + 1), key
                    assert {k for k in COLS if current[k] != old[key][k]} == {"live"}, key
                    assert origin(root, src, case, t, full, refs) == row, key
                    recoveries.add(case)
                else:
                    assert current == old[key], key
            if key in refused:
                assert row["own"] == 1 and row["read"] == 0
                assert row["reason"] == "nerdss-rs: overlapping free pair" and not saved
                totals["overlap"] += 1
            elif all(row[k] for k in ("own", "read", "cut", "native", "recut")) and len(saved) == 2:
                totals["new" if ambiguous else "old"] += 1
            else:
                failures[row["reason"]] += 1
        results.flush()
        evidence.flush()
    print(dict(totals), dict(failures))
    assert recoveries == {"box-oneway-1", "box-oneway-2", "box-oneway-4",
                          "sphere-oneway-1", "sphere-oneway-2"}
    assert not failures and totals == dict(old=392, new=231, overlap=17, ambiguous=240)


if __name__ == "__main__":
    with TemporaryDirectory(dir="/tmp") as tmp, (RUN/"exchange.tsv").open("x") as f, (RUN/"free.tsv").open("x") as g:
        main(Path(tmp), f, g)
