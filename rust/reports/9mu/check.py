"""Check all MPI conversions, rank continuations and the measured distances."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SEGMENTS = {
    "one": (0, 1), "four": (0, 1), "middle": (1, 1),
    "held": (1, 3), "held_many": (1, 3), "go": (1, 1),
    "full": (1, 10), "advanced": (1, 10), "tail": (5, 10),
}
FIELDS = "domains changes counts histogram observables transitions complexes cif".split()


def files(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def case(row):
    return row["first"], row["label"], row["gap"]


def check(folder=ROOT):
    historical = folder == ROOT
    gaps = ("1.005", "1.5" if historical else "9")
    cases = list(product(("syn", "alt"), ("distinct", "shared", "silent"), gaps))
    print("rate\tfirst\tgap\tstarts\tsegments\tframes\tmin_nm\tmax_nm\theld_second\tactive_second")
    for rate in ("slow", "stop"):
        records = files(folder/(rate+".tsv"))
        frames = files(folder/(rate+"_events.tsv"))
        placements = files(folder/(rate+"_placements.tsv"))
        assert list(map(case, placements)) == cases
        assert len(records) == 108 and len(frames) == 456
        assert [(case(r), r["part"]) for r in records] == list(product(cases, SEGMENTS))
        assert [(case(r), r["part"], int(r["step"])) for r in frames] == [
            (c, part, t) for c in cases for part, (low, high) in SEGMENTS.items() for t in range(low, high+1)]
        assert all(r["rate"] == rate and r["version"] == "44" for r in records+frames)
        results = {}
        for item in cases:
            first, label, gap = item
            tables = {}
            events = {part: {} for part in SEGMENTS}
            for r in records:
                if case(r) == item:
                    part = r["part"]
                    assert (int(r["start"]), int(r["end"])) == SEGMENTS[part]
                    assert all(len(r[k]) == 64 for k in FIELDS)
                    tables[part] = [r[k] for k in FIELDS]
            for r in frames:
                if case(r) != item:
                    continue
                t, p, q, done, a, b = (int(r[k]) for k in "step P Q second pip2P otherP".split())
                assert p+q == int(t > 0) and p >= 0 and q >= 0
                assert done == (q if first == "syn" else p) and done <= int(t > 1)
                syn, alt = (int(t > 0), done) if first == "syn" else (done, int(t > 0))
                assert a == syn+alt*(label == "shared") and b == alt*(label == "distinct")
                history = events[r["part"]]
                assert done >= history.get(t-1, 0)
                history[t] = done
            for multi, single in (("four", "one"), ("held_many", "held"), ("advanced", "full")):
                assert events[multi] == events[single] and tables[multi] == tables[single]
            assert events["tail"] == {t: events["full"][t] for t in range(5, 11)}
            if rate == "stop":
                assert not events["held"][3]
            results[item] = events["held"][3], events["full"][10]
        for first in ("syn", "alt"):
            active = {outcome[1] for c, outcome in results.items() if c[0] == first}
            assert active == ({0} if historical else {0, 1})
            for gap in gaps:
                group = [r for r in placements if r["first"] == first and r["gap"] == gap]
                distances = [float(r["actual"]) for r in group]
                if historical:
                    assert min(distances) > 7
                elif folder.name == "9mv":
                    assert all(0.32 < d-float(gap) < 0.35 for d in distances)
                else:
                    assert max(abs(d-float(gap)) for d in distances) <= 0.001
                totals = [sum(results[case(r)][i] for r in group) for i in (0, 1)]
                print(rate, first, gap, len(group), 27, 114, min(distances), max(distances), *totals, sep="\t")


if __name__ == "__main__":
    check()
