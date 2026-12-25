"""Count all insertion prefixes, serial cuts, states and legacy controls."""
import csv
from itertools import product
from pathlib import Path

ROOT = Path(__file__).resolve().parent
KEY = "first label gap batch".split()


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in KEY)


def verify(rate):
    runs = rows(ROOT/(rate+".tsv"))
    events = rows(ROOT/(rate+"_events.tsv"))
    expected = list(product(("syn", "alt"), ("distinct", "shared", "silent"),
                            ("1.005", "1.5"), ("together", "split")))
    assert list(map(key, runs)) == expected
    assert [(key(r), int(r["step"])) for r in events] == list(product(expected, range(1, 11)))
    assert all(r["rate"] == rate for r in runs+events)
    for row in runs:
        cuts = 5+int(row["batch"] == "split")
        versions = row["prefixes"].split(",")
        assert len(versions) == cuts-1 and versions[0] == versions[-1] == "44-19"
        assert int(row["native"]) == int(row["serial"]) == cuts
        assert row["incoming"] == row["return1"] == row["return4"] == "ok"
        assert row["second"] == "1" and row["R"] == row["S"] == "0"
        assert all(len(row[k]) == 64 for k in "counts observables xyz last rng centers".split())
    for row in events:
        first, label, _, _ = key(row)
        second = int(int(row["step"]) > 1)
        syn, alt = (1, second) if first == "syn" else (second, 1)
        assert [int(row[k]) for k in "UPQRS"] == [0, 1-alt if first == "syn" else syn,
                                                    1-syn if first == "alt" else alt, 0, 0]
        assert int(row["second"]) == second
        assert int(row["pip2P"]) == syn + alt*(label == "shared")
        assert int(row["otherP"]) == alt*(label == "distinct")
        assert row["thirdP"] == row["lastP"] == "0"
    control = ROOT/"control"/(rate+".tsv")
    assert control.read_bytes() == (ROOT.parent/"9ly"/control.name).read_bytes()
    cuts = sum(int(r["native"]) for r in runs)
    print(rate, len(runs), len(events), cuts, cuts, len(runs), len(runs)*2, len(rows(control)), sep="\t")


if __name__ == "__main__":
    print("rate\tstarts\tsteps\tnative\tserial\timports\treturns\tcontrols")
    for rate in ("slow", "stop"):
        verify(rate)
