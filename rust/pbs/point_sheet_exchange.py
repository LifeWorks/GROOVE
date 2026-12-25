"""Compare each completed two-lipid parent against both restart formats."""
import csv
from collections import Counter, defaultdict
from pathlib import Path
from tempfile import TemporaryDirectory

from point_surface_exchange import RUN, REPORT, COLS, MATCH, compare_case, verify, table


def main(root, f, summary):
    # Loading over these inputs also verifies that the longer cuts used
    # the same original decks, molecule files and coordinates.
    verify(REPORT, root)
    selected = defaultdict(dict)
    for kind in ("forward", "reverse", "before", "after"):
        folder = Path("rust/reports/9su") / kind
        status = table(folder, "status")
        assert len(status) == 4 and all(r["exit"] == "0" and r["steps"] == "10" for r in status)
        rows = verify(folder, root)
        assert len(rows) == 40
        for row in rows:
            assert row["face"] == "sheet" and row["kind"] == kind
            selected[row["case"]][int(row["step"])] = row
    assert len(selected) == 16
    out = csv.DictWriter(f, delimiter="\t", lineterminator="\n", fieldnames=COLS, restval="-")
    out.writeheader()
    fresh = csv.writer(summary, delimiter="\t", lineterminator="\n")
    fresh.writerow(["case", "step", "stock", *MATCH, "peak_error", "cpp_net", "rust_net",
                    *(f"{engine}_{kind}{axis}" for engine in ("cpp", "rust") for kind in "AB" for axis in "xyz")])
    failures = Counter()
    for case, cuts in selected.items():
        assert sorted(cuts) == list(range(1,11))
        try:
            result = compare_case(root, case, cuts[1], cuts, out, fresh, "0")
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
