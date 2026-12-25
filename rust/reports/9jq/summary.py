"""Reconcile the published return snapshots with the original producer and the terminal replay."""
from collections import Counter
import csv
import gzip
from hashlib import sha256
from pathlib import Path
import sys

here = Path(__file__).resolve().parent


def rows(file):
    with (here/file).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def index(file, key="case"):
    data = rows(file)
    result = {r[key]:r for r in data}
    assert len(data) == len(result)
    return result


def summary():
    assert (here/"parents.tsv").read_bytes() == (here.parent/"9jo/summary.tsv").read_bytes()
    assert index("finished.tsv") == index("results.tsv")
    assert len(rows("receipts.tsv")) == 1
    receipt = rows("receipts.tsv")[0]
    assert (receipt["job"],receipt["state"],receipt["exit"]) == ("336508","F","0")
    original = gzip.decompress((here/"336508.log.txt.gz").read_bytes()).decode()
    initial = (here/"rows.tsv").read_bytes()
    assert sha256(initial).hexdigest()+"  " in original and original.endswith("exit=0\n")
    base = Counter(line.split()[0] for line in initial.decode().splitlines())
    assert base == {"247.0475":352, "250000":4, "2500000":352}
    for stage, job in (("terminal",344940), ("terminal/review",344986)):
        log = (here/stage/f"{job}.log.txt").read_text()
        assert log.endswith("exit=0\n")
        for name in ("returns.tsv", "history.tsv", "integrals.tsv", "completed.zip", "rows.zip"):
            data = (here/"terminal"/name).read_bytes()
            assert any(line.startswith(sha256(data).hexdigest()+"  ") and line.endswith("/"+name)
                       for line in log.splitlines()[-6:])
    cases = index("terminal/returns.tsv")
    raw = index("results.tsv")
    history = index("terminal/history.tsv")
    assert cases.keys() == raw.keys() == history.keys() == {
        f"original-{kind}-{seed}-{order}-first" for kind in ("history", "release")
        for seed in (1, 2, 7, 123) for order in ("rate", "add")}
    for key, result in cases.items():
        assert result["job"] == history[key]["job"] == "336508"
        assert all(result[k] == x for k,x in raw[key].items())
        assert result["calls"] == history[key]["calls"]
        assert int(result["calls"]) == int(result["k250000"]) + int(result["k2500000"])
        assert all(result[k] == "1" for k in ["counts", "final_xyz", *(f"mt{i}" for i in range(4,11))])
        alternate = cases[key.replace("-add-first","-rate-first")]
        assert result["xyz"] == alternate["xyz"]
        assert result["trajectory"] == alternate["trajectory"]
    final = index("terminal/integrals.tsv","index")
    assert all(row["pass"] == "1" for row in final.values())
    out = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    out.writerow("archive rows new_rows completed calls k250000 k2500000 max_rust_error max_refined_error".split())
    last, prior = {}, {}
    for name, n, runs in [("first",54,0), ("second",111,0), ("third",172,0), ("fourth",217,0),
                          ("fifth/review",241,0), ("early",259,3), ("middle",279,10), ("terminal",286,16)]:
        current = index(name+"/integrals.tsv","index")
        done = index(name+"/returns.tsv") if runs else {}
        assert len(current) == n and len(done) == runs
        assert last.keys() < current.keys() <= final.keys()
        assert all(final[k] == v for k,v in current.items())
        assert prior.keys() <= done.keys() <= cases.keys()
        assert all(cases[k] == v for k,v in done.items())
        out.writerow([name, n, n-len(last), runs,
                      *(sum(int(r[k]) for r in done.values()) for k in ("calls","k250000","k2500000")),
                      *(max(float(r[k]) for r in current.values()) for k in ("rust_error","refined_error"))])
        last, prior = current, done


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    summary()
