"""Reconcile each preserved plane-first result and every available original."""
import csv
from itertools import product
from pathlib import Path
import sys
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
REF = ROOT / "reference"
ORIGINAL = ROOT.parent / "9ml"


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check(name, capture_only):
    file = name+".tsv"
    steps = name+"_steps.tsv"
    expected, current = rows(ORIGINAL/file), rows(REF/file)
    assert len(expected) == len(current) == 72
    assert (REF/steps).read_bytes() == (ORIGINAL/steps).read_bytes()
    imports = unavailable = 0
    with ZipFile(REF/(name+".zip")) as z:
        for before, after in zip(expected, current):
            item = "-".join(before[k] for k in ("first", "case", "label", "seed"))
            assert all(item+"/"+part in z.namelist() for part in
                       ("model.inp", "middle", "active", "coords", "pip2.mol",
                        "ap2.mol", "clat.mol", "syn.mol", "alt.mol"))
            complete = before["incoming"] == "import"
            for part in ("restart1.dat", "rng_state1"):
                assert (item+"/RESTARTS/"+part in z.namelist()) == complete
            if complete:
                imports += 1
            else:
                assert before["incoming"] == "exit--6"
                unavailable += 1
            assert after == {**before, "incoming": "ok" if complete else "unavailable"}
            assert after["return1"] == after["return4"] == "ok"
        assert len(z.namelist()) == 9*len(current) + 2*imports
    if not capture_only:
        for path in (file, steps):
            assert (ROOT/"replay"/path).read_bytes() == (REF/path).read_bytes()
    assert imports == (24 if name.startswith("alt_") else 0)
    print(name, len(current), imports, unavailable, 4*len(current), 4*len(current), 2*len(current), sep="\t")


if __name__ == "__main__":
    assert sys.argv[1:] in ([], ["--capture"])
    print("test\tstarts\timports\tunavailable\tnative\tserial\treturns")
    for order, rate in product(("alt", "both"), ("slow", "stop")):
        check(order+"_"+rate, bool(sys.argv[1:]))
