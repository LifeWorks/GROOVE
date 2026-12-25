"""Compare new planar contact paths with the original paired text/RNG cuts."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
import sys
from tempfile import TemporaryDirectory

from point_mixed_exchange import RUN, MATCH, COLS, compare, frame, origin, run
sys.path.insert(0, "rust/reports/9st")
from check import verify, table

REPORT = Path("rust/reports/9st")
PLANES = {"sheet": "AB", "catalyst": "A", "substrate": "B"}


def compare_case(root, case, info, cuts, out, fresh, stock):
    src = root/case
    independent = run(src, src/"fresh", 10, ["-s", case[-1], "-c", "initial.txt"])
    refs = {step: frame(src, step) for step in cuts}
    failures = Counter()
    for t, left in refs.items():
        right = frame(independent/"RESTARTS", t)
        assert not right[0][1]
        for i, kind in enumerate("AB"):
            z = right[1][3*i+2]
            assert z == -50. if kind in PLANES[info["face"]] else z >= -50.
        same, error = compare(left, right)
        fresh.writerow([case, t, stock, *same, error, left[2]["net"], right[2]["net"],
                        *left[1], *right[1]])
        row = origin(root, src, case, t, independent, refs)
        out.writerow(row)
        if not all(row[key] for key in ("own", "read", "cut", "native", "recut")):
            failures[row["reason"]] += 1
    return failures


def main(root, f, summary):
    rows = verify(REPORT, root)
    jobs = {r["case"]: r for r in table(REPORT, "status")}
    assert len(rows) == 400
    selected = defaultdict(dict)
    for row in rows:
        selected[row["case"]][int(row["step"])] = row
    assert len(selected)==40
    out = csv.DictWriter(f, delimiter="\t", lineterminator="\n", fieldnames=COLS, restval="-")
    out.writeheader()
    fresh = csv.writer(summary, delimiter="\t", lineterminator="\n")
    fresh.writerow(["case","step","stock",*MATCH,"peak_error","cpp_net","rust_net",
                    *(f"{engine}_{kind}{axis}" for engine in ("cpp","rust") for kind in "AB" for axis in "xyz")])
    failures = Counter()
    for case, cuts in selected.items():
        assert sorted(cuts) == list(range(1,11))
        try:
            result = compare_case(root, case, cuts[1], cuts, out, fresh, jobs[case]["exit"])
        except ValueError as exc:
            result = Counter({str(exc): 10})
        f.flush()
        summary.flush()
        print(case, dict(result))
        failures.update(result)
    assert not failures, failures


if __name__ == "__main__":
    with TemporaryDirectory(dir="/tmp") as tmp, (RUN/"exchange.tsv").open("x") as f, (RUN/"fresh.tsv").open("x") as g:
        main(Path(tmp), f, g)
