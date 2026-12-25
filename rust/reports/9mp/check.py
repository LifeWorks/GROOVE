"""Compare fixed input cuts with all printed scalars and each saved RNG."""
import csv
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
KEYS = "first label seed gap edit".split()


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(row):
    return tuple(row[k] for k in KEYS)


def verify(folder, rate, compare=True):
    base = ROOT/"reference"
    prior = rows(base/(rate+".tsv"))
    jobs = rows(folder/(rate+".tsv"))
    audit = rows(folder/(rate+"_audit.tsv"))
    assert (base/(rate+".tsv")).read_bytes() == (ROOT.parent/"9mo"/(rate+".tsv")).read_bytes()
    with ZipFile(base/(rate+".zip")) as z:
        assert len(z.namelist()) == 36*13
    assert len(jobs) == len(prior) == len(set(map(key, prior))) == 36 and len(audit) == 72
    assert [(key(row), int(row["cut"])) for row in audit] == [
        (key(run), cut) for run in prior for cut in (1, 2)]
    for old, new in zip(prior, jobs):
        assert all(old[k] == new[k] for k in old if k not in ("incoming", "incoming2", "xyz", "last"))
        assert new["return1"] == new["return4"] == "ok"
        assert new["serial"] == new["native"] == "4"
        if compare:
            assert new["incoming"] == new["incoming2"] == "ok"
    for row in audit:
        assert all(row[k] == "1" for k in ("counts", "observables", "rng", "last"))
        assert int(row["exact_mt"]) == int(row["mt"]) == 10-int(row["cut"])
        assert (int(row["different"]) == 0) == (row["xyz"] == "1")
        assert float(row["max_nm"]) <= 1.000001e-6
        if compare:
            assert row["xyz"] == "1"
    for cut in ("1", "2"):
        group = [row for row in audit if row["cut"] == cut]
        totals = [sum(int(r[k]) for r in group) for k in ("xyz", "different", "exact_mt")]
        errors = [max(float(r[k]) for r in group) for k in ("max_nm", "cut_center_nm", "final_center_nm")]
        print(rate, cut, len(group), *totals, *errors, sep="\t")


def header():
    print("rate\tcut\tstarts\texact_xyz\tdifferent\texact_mt\tmax_nm\tcut_center_nm\tfinal_center_nm")


if __name__ == "__main__":
    header()
    for edit in ("slow", "stop"):
        verify(ROOT/"reference", edit, False)
