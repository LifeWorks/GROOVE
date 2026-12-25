"""Compare release-order, voluntary RX1 and original controls without merging their denominators."""
import csv
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify_jobs(folder, count, tests):
    jobs = rows(folder/"queue.tsv")
    receipts = rows(folder/"receipts.tsv")
    assert len(jobs) == len(receipts) == count
    for j, r in zip(jobs, receipts):
        assert all(j[k] == r[k] for k in ("job", "test", "queue"))
        assert r["state"] == "F" and r["exit"] == {"before":"101", "reuse":"1"}.get(j["test"], "0")
        log = (folder/(j["job"]+".log.txt")).read_text()
        assert log.rstrip().endswith("exit="+r["exit"])
        assert log.startswith("Testing "+j["variables"].split(",")[0].split("=")[1])
        if j["test"] in tests:
            assert sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log))) == tests[j["test"]]
        if j["test"] == "before":
            assert "2 failed;" in log


def check(folder, name, ordered):
    items = rows(folder/(name+".tsv"))
    cases = [(order, mode, str(seed), rate)
             for order, mode, seed in product(("cq", "qc"), ("birth", "loss", "both"), (1, 17, 123, 832))
             for rate in (("0",) if mode == "birth" else ("2e5", "1e6"))]
    assert len(items) == len(cases) == 40
    for i, (case, row) in enumerate(zip(cases, items)):
        assert tuple(row.values())[:4] == case
        if i >= 20:
            assert list(row.values())[1:] == list(items[i-20].values())[1:]
        assert int(row["live"]) == 2+int(row["births"])-int(row["losses"])
        assert row["native2"] == row["native3"] == "1"
        if name == "sphere" and row["mode"] != "birth":
            assert all(row[k] == "na" for k in ("header", "counts_diff", "rng_diff", "xyz",
                                                 "from_cpp2", "to_cpp2", "from_cpp3", "to_cpp3"))
            continue
        assert row["header"] == "1"
        if ordered:
            assert row["counts_diff"] == row["rng_diff"] == "-"
            assert row["mode"] == "both" or row["xyz"] == "1"
            for step in "23":
                assert row["from_cpp"+step] in ("1", "RX1")
                if name == "bridge":
                    assert row["to_cpp"+step] == "1"
    compared = [r for r in items if r["header"] != "na"]
    fresh = sum(r["counts_diff"] == r["rng_diff"] == "-" and r["xyz"] == "1" for r in compared)
    imported = [r["from_cpp"+s] for r in compared for s in "23"]
    returned = [r["to_cpp"+s] for r in compared for s in "23"]
    print("ordered" if ordered else "initial", name, len(items),
          sum(int(r["births"]) for r in items), sum(int(r["losses"]) for r in items),
          len(compared), fresh, len(imported), imported.count("1"), imported.count("RX1"),
          returned.count("1"), sep="\t")
    return items


def review():
    verify_jobs(here, 10, dict(fixed=10, serial_ci=778, functional=669))
    verify_jobs(here/"order", 11, dict(fixed=12, serial_ci=780, functional=671))
    verify_jobs(here/"review", 3, {})
    reuse = rows(here/"review/reuse.tsv")
    assert len(reuse) == 160
    assert sum(r["fresh"] == "different" for r in reuse) == 72
    assert sum(r["fresh"] == "equal" for r in reuse) == 70
    assert sum(r["tagged_xyz"] == "equal" for r in reuse) == 124
    for field in ("cpp_rows", "tagged_rows"):
        assert sum(r[field] != r["rows"] for r in reuse) == 76
    for field in ("shutdown_order", "tagged_shutdown_order"):
        assert sum(r[field] not in ("-", "equal") for r in reuse) == 6
    for i, (order, seed, rate) in enumerate(product(("cq","qc"), (1,17,123,832), ("2e5","1e6"))):
        permuted = False
        for t, row in enumerate(reuse[10*i:10*i+10], 1):
            assert list(row.values())[:4] == [order, str(seed), rate, str(t)]
            assert row["tagged_rng"] == "1" and row["tagged_xyz"] != "different"
            ids = [] if row["ids"] == "-" else list(map(int, row["ids"].split(",")))
            assert ids == sorted(set(ids)) and all(0 <= j < int(row["issued"]) for j in ids)
            assert len(ids)*3 == int(row["rows"])
            if row["fresh"] == "different":
                assert permuted
            elif row["fresh"] != "equal":
                permuted = True
            for k in ("fresh", "tagged_xyz", "shutdown_order", "tagged_shutdown_order"):
                if row[k] not in ("-", "equal", "different"):
                    assert sorted(map(int,row[k].split(","))) == list(range(len(ids)))
    print("stage reference runs births losses compared fresh cuts imported rx1_required returned".replace(" ", "\t"))
    for ordered in (False, True):
        folder = here/"order" if ordered else here
        box = check(folder, "box", ordered)
        assert box == check(folder, "diagnostic", ordered)
        check(folder, "sphere", ordered)
        if ordered:
            bridge = check(folder, "bridge", True)
            for a, b in zip(box, bridge):
                assert all(a[k] == b[k] for k in a if not k.startswith("to_cpp"))
    for name in ("turnover.tsv", "turnover_components.tsv"):
        assert (here/name).read_bytes() == (here/"order"/name).read_bytes()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    review()
