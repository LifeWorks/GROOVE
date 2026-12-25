"""Recount original controls without converting missing C++ checks into successes."""
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent
modes = ("birth", "empty", "replace", "state")
expected = set(product("012", modes, ("1", "17", "123", "832")))
cuts = ("2", "6")


def read(name):
    with name.open() as f:
        rows = list(csv.DictReader(f, delimiter="\t"))
    assert len(rows) == len(expected)
    assert {(r["target"], r["mode"], r["seed"]) for r in rows} == expected
    return rows


def measure(name):
    rows = read(here/(name+".tsv"))
    for row in rows:
        control = name != "sphere" or row["mode"] == "birth"
        assert int(row["live"]) == 3 + int(row["births"]) - int(row["deaths"]) >= 2
        assert row["cpp"] == ("0" if control else "na")
        assert row["header"] == ("1" if control else "na")
        if not control:
            assert all(row[k] == "na" for k in ("counts_diff", "rng_diff", "xyz"))
        for cut in cuts:
            assert row["native"+cut] == "1"
            assert row["to_cpp"+cut] in (("0", "1") if control else ("na",))
            imported = row["from_cpp"+cut]
            if not control:
                assert imported == "na"
            elif row["mode"] == "birth":
                assert imported in ("0", "1")
            else:
                assert imported == "RX1"
    for key in (*modes, "all"):
        cases = [r for r in rows if key in (r["mode"], "all")]
        refs = [r for r in cases if r["cpp"] == "0"]
        fresh = sum(r["counts_diff"] == r["rng_diff"] == "-" and r["xyz"] == "1" for r in refs)
        imported = [r["from_cpp"+t] for r in refs for t in cuts]
        back = sum(r["to_cpp"+t] == "1" for r in refs for t in cuts)
        print(name, key, len(cases), 2*len(cases), len(refs), fresh, len(imported),
              imported.count("1"), imported.count("RX1"), back, sep="\t")
    return rows


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("volume\tmode\tstarts\tnative\tcontrols\tfresh\tcuts\timported\tneeds_rx1\treturned")
    box, diagnostic, sphere = map(measure, ("box", "diagnostic", "sphere"))
    for a, b in zip(box, diagnostic):
        assert all(a[k] == b[k] for k in "target mode seed live births deaths bonds changed".split())
