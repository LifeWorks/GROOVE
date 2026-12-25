"""Recount the tagged structures and retain both versions of the motion decisions."""
from collections import Counter
import csv
import hashlib
from pathlib import Path

here = Path(__file__).resolve().parent


def read(name):
    with (here / (name+".tsv")).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in ("control", "case", "leg", "step"))


def main():
    jobs = read("queue")
    assert len(jobs) == len(read("receipts")) == 4
    for job, receipt in zip(jobs, read("receipts")):
        assert all(job[k] == receipt[k] for k in ("job", "test", "queue"))
        assert (receipt["state"], receipt["exit"]) == ("F", "0")
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1]+"\n")
        assert log.endswith("exit=0\n")
    for test, path in (("directed","9jt/bridge"),("shared","9jm"),("single","9iz")):
        for name in ("standard","standard_cuts","diagnostic","diagnostic_cuts"):
            f = name+".tsv"
            assert (here/test/f).read_bytes() == (here.parent/path/f).read_bytes()
    before, after = read("../9ju/frames"), read("frames")
    structures = read("structures")
    tagged = {key(row) for row in structures}
    assert len(before) == len(after) == 4032 and len(structures) == len(tagged) == 2112
    totals = Counter()
    for a, b in zip(before, after):
        assert key(a) == key(b)
        mode, case, leg, step = key(a)
        if leg in ("plain","fresh"):
            assert a == b and key(b) not in tagged
        else:
            assert key(b) in tagged and b["header"] == b["reorder"] == "0"
            assert all(a[k] == b[k] for k in a if k not in ("header","reorder"))
            totals[mode, "ordered"] += int(a["reorder"])
            totals[mode, "length"] += int(a["header"])
            totals[mode, "frames"] += 1
    for row in structures:
        assert len(bytes.fromhex(row["members"])) == hashlib.sha256().digest_size
        totals[row["control"], "atoms"] += int(row["atoms"])
    prior, order = read("../9ju/order"), read("order")
    assert len(prior) == len(order) == 480
    for a, b in zip(prior, order):
        assert all(a[k] == b[k] for k in a if k not in ("header","reorder"))
        if b["leg"] in ("plain","fresh"):
            assert a == b
        else:
            assert b["header"] == b["reorder"] == "-"
        ok = b["counts"] == b["rng"] == "-" and b["xyz"] == "1"
        totals[b["control"], b["leg"]] += ok
    fields = "frames atoms length ordered fresh plain tagged second sixth".split()
    print("control",*fields,sep="\t")
    for mode in ("standard","diagnostic"):
        assert totals[mode,"frames"] == 1056
        print(mode,*(totals[mode,k] for k in fields),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
