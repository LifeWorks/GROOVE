"""Reconcile archived decisions without unpacking the stock controls."""
from collections import Counter
import csv
from pathlib import Path

HERE = Path(__file__).resolve().parent
SRC = HERE.parent/"9tu"
FIELDS = ("state", "pose", "labels", "associations", "rng", "bins")


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def index(path, cases, steps=False):
    expected = [(case, str(t)) for case in cases for t in range(1, 11)] if steps else cases
    data = rows(path)
    keys = [(r["case"], r["step"]) if steps else r["case"] for r in data]
    assert Counter(keys) == Counter(expected), path
    return dict(zip(keys, data))


def check(group):
    cases = [f"{group}-{i}" for i in (1, 2, 7, 123)]
    status = index(SRC/group/"status.tsv", cases)
    archive = rows(SRC/group/"archive.tsv")
    assert Counter(r["case"] for r in archive) == dict.fromkeys(cases, 33)
    assert len({(r["case"], r["file"]) for r in archive}) == len(archive)
    assert all(len(r["sha256"]) == 64 for r in archive)
    history = index(HERE/group/"history.tsv", cases, True)
    cuts = index(HERE/group/"cuts.tsv", cases, True)
    reports = index(HERE/group/"reports.tsv", cases)
    for name, row in reports.items():
        source = status[name]
        assert [source[k] for k in ("exit", "steps", "reports")] == ["0", "10", "5"]
        assert [v for k, v in row.items() if k not in ("case", "native_sha256")] == ["1"]*5
        assert len(row["native_sha256"]) == 64
    tail = 0
    peak = 0.0
    for key, row in history.items():
        result = cuts[key]
        assert all(row[k] == "1" for k in ("stock_bins", "rust_bins", *FIELDS))
        assert all(result[k] == "1" for k in ("native", "serial", "import_native", "import_serial"))
        assert result["reason"] == "-" and len(result["final_sha256"]) == 64
        n = 10-int(key[1])
        for k in FIELDS:
            assert result["cut_"+k] == "1" and int(result["tail_"+k]) == n
        for delta in (float(row["error"]), float(result["peak_error"])):
            assert 0 <= delta <= 1e-10
            peak = max(peak, delta)
        tail += n
    totals = [sum(int(history[case, "10"][field]) for case in cases)
              for field in ("bulk", "mixed", "plane")]
    assert all((s in group) == (n > 0) for s, n in zip("bmp", totals))
    print(group, len(archive), len(history), len(cuts), tail, 5*len(cases), *totals, peak, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("group\tmembers\tsteps\tcuts\ttail\treports\tbulk\tmixed\tplane\tpeak")
    for group in ("bm", "bp", "mp", "bmp"):
        check(group)
