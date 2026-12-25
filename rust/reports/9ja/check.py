"""Check state traces, all six declaration arrangements and the five counter comparisons."""
import csv
from collections import Counter
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def rows(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    runs, receipts = rows("queue"), rows("receipts")
    assert len(runs) == len(receipts) == 3
    for run, receipt in zip(runs, receipts):
        assert all(run[k] == receipt[k] for k in ("job","test","queue"))
        log = (here/(run["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+run["variables"].split(",")[0].split("=")[1])
        assert receipt["state"] == "F" and receipt["exit"] == "0" and log.rstrip().endswith("exit=0")
        n = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
        assert n == {"serial_ci":776, "functional":667, "conditions":0}[run["test"]]
    traces = rows("conditional_release")
    assert len(traces) == 144
    shapes = ("box","sphere","wall")
    keys = product(shapes, "012", "01", "UP", ("select","race"), ("123","17"))
    counts, seen = Counter(), {}
    for r, key in zip(traces, keys):
        assert tuple(list(r.values())[:6]) == key
        shape, _, _, gate, schedule, seed = key
        assert r["cpp"] == "0" and r["cut"] == ("1" if seed == "123" else "3")
        assert r["counters"] == "11111"
        assert all(r[k] == "1" for k in ("labels","counts","xyz","rng","native","from_cpp","to_cpp"))
        sequence = r["trace"]
        assert len(sequence) == 11 and sequence[0] == "." and set(sequence) <= set(".BCP")
        assert seen.setdefault((shape, gate, schedule, seed), sequence) == sequence
        if schedule == "select":
            assert ("C" if gate == "U" else "B") not in sequence
        previous = "-"
        if "P" in sequence:
            i = sequence.index("P")
            previous = sequence[i-1]
            assert previous in "BC" and set(sequence[i:]) == {"P"}
        counts[shape, previous] += 1
    assert len(seen) == 24
    print("shape\truns\tfrom_B\tfrom_C\tunchanged")
    for shape in shapes:
        print(shape, 48, *(counts[shape, old] for old in "BC-"), sep="\t")
    assert all(sum(counts[s, k] for s in shapes) > 0 for k in "BC-")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
