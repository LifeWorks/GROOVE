"""Check the published and diagnostic durations, including all repeat maxima."""
from collections import Counter
import csv
from pathlib import Path
from statistics import median

ROOT = Path(__file__).resolve().parent


def table(folder, name):
    with (folder / (name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def key(r):
    return tuple(r[k] for k in ["stage", "model", "series", "ranks", "threads"])


def verify():
    rows = table(ROOT, "repeats")
    summary = table(ROOT, "phases")
    assert len(rows) == 288 and len(summary) == len(set(map(key,summary))) == 96
    for sample in summary:
        stage, model, series, n, threads = key(sample)
        folder = ROOT.parent / stage / model
        reference, = [r for r in table(folder, "summary")
                      if (r["series"],r["ranks"],r["threads"]) == (series,n,threads)]
        repeats = [r for r in rows if key(r) == key(sample)]
        assert sorted(int(r["repeat"]) for r in repeats) == [1,2,3]
        for field in ["all","first","later","first_wait","later_wait","outside","first_spread"]:
            assert sample[field+"_ms"] == f'{median(int(r[field+"_ns"]) for r in repeats)/1e6:.6f}'
        assert abs(float(sample["all_ms"])-float(reference["median_ms"])) < 0.000501
    waits = table(ROOT, "waits")
    assert len(waits) == 121 and all(int(r["wait_ns"]) > 20_000_000 for r in waits)
    totals = Counter((r["model"],r["step"]=="1") for r in waits)
    assert totals == {("rigid",True):38, ("rigid",False):12,
                      ("reactive",True):57, ("reactive",False):14}
    print("96 published medians, 288 repeats, 95/121 waits over 20 ms on step one")


if __name__ == "__main__":
    assert __debug__
    verify()
