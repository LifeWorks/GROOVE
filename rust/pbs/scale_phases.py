"""Reconcile the published 20-step windows with entry and remaining step timings."""
from collections import defaultdict
import csv
from itertools import product
from pathlib import Path
from statistics import median
import sys

STAGES = ("9oa","9pa","9qa","9ra")
MODELS = ("rigid","reactive")
METERS = ("step_ns","communication_ns","wait_ns","messages","bytes","associations","releases")


def read(path, name):
    with (path / (name+".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return row["series"], int(row["ranks"]), int(row["threads"])


def address(r):
    return (*key(r), int(r["repeat"]), int(r["rank"]))


def inspect(folder, stage, model, out, late):
    raw = defaultdict(list)
    for row in read(folder, "steps"):
        raw[address(row)].append(row)
    costs = defaultdict(dict)
    digests = {}
    measured = read(folder, "timings")
    assert len(measured) == len(raw) == 84
    for row in measured:
        s,n,w,rep,rank = addr = address(row)
        steps = sorted(raw.pop(addr), key=lambda r: int(r["step"]))
        assert [int(r["step"]) for r in steps] == list(range(1,21))
        assert all(r["host"] == row["host"] and r["count"] == row["count"] for r in steps)
        for column in METERS:
            assert int(row[column]) == sum(int(r[column]) for r in steps), (addr, column)
        ident = (row["sha256"], row["associations"], row["releases"], row["bytes"])
        assert digests.setdefault((s,n,w,rank), ident) == ident, addr
        for r in steps:
            if int(r["wait_ns"]) > 20_000_000:
                late.writerow([stage,model,*addr,r["host"],r["step"],r["step_ns"],r["wait_ns"]])
        costs[s,n,w,rep][rank] = [
            int(row["step_ns"]), int(steps[0]["step_ns"]),
            int(row["step_ns"])-int(steps[0]["step_ns"]),
            int(steps[0]["wait_ns"]), int(row["wait_ns"])-int(steps[0]["wait_ns"]),
            int(row["step_ns"])-int(row["communication_ns"]),
        ]
    assert not raw
    profiles = read(folder, "summary")
    assert len(profiles) == 12
    result = {}
    for sample in profiles:
        s,n,w = k = key(sample)
        for rep in (1,2,3):
            rows = costs.pop((*k,rep))
            assert rows.keys() == set(range(n))
            values = list(zip(*rows.values()))
            maxima = list(map(max,values))
            maxima.append(maxima[1]-min(values[1]))
            out.writerow([stage,model,*k,rep,*maxima])
            result.setdefault(k,[]).append(maxima)
        metrics = [median(x) for x in zip(*result[k])]
        assert abs(metrics[0]/1e6-float(sample["median_ms"])) < 0.000501, (stage,model,k,metrics)
        result[k] = metrics
    assert not costs
    return result


def main(dest):
    with (dest/"repeats.tsv").open("x") as raw, (dest/"phases.tsv").open("x") as summary, \
            (dest/"waits.tsv").open("x") as waits:
        rows, overview, late = [csv.writer(f, delimiter="\t", lineterminator="\n")
                                for f in (raw,summary,waits)]
        keys = "stage model series ranks threads".split()
        fields = "all first later first_wait later_wait outside first_spread".split()
        rows.writerow([*keys,"repeat",*[k+"_ns" for k in fields]])
        overview.writerow([*keys,*[k+"_ms" for k in fields],"all_ratio","later_ratio"])
        late.writerow([*keys,"repeat","rank","host","step","step_ns","wait_ns"])
        for stage, model in product(STAGES,MODELS):
            result = inspect(Path("rust/reports")/stage/model, stage, model, rows, late)
            for (s,n,w), metrics in sorted(result.items()):
                ratios = [result[s,1,w][i]/metrics[i] for i in [0,2]]
                overview.writerow([stage,model,s,n,w,*[f"{x/1e6:.6f}" for x in metrics],
                                   *[f"{x:.6f}" for x in ratios]])
            print(stage, model, len(result), "cells")


if __name__ == "__main__":
    assert __debug__
    main(Path(sys.argv[1]))
