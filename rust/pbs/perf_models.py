"""Four existing workload families. Generate each input once per allocation."""
from pathlib import Path
import csv
import hashlib
import os
import re
import shutil

ROOT = Path.cwd()
SRC = ROOT / "source"
CPP = Path(os.environ["CPP_ROOT"]).resolve()
SUITE = SRC / "sample_inputs/VALIDATE_SUITE"
PAIR = SRC / "rust/tests/fixtures/pair"
CASES = {
    "A": SUITE / "unimolecular_reverse/uni_reverse.inp",
    "B": SUITE / "bimolecular_reversible/rev_3D/parms3d.inp",
    "C": CPP / "377057.bcm11/cases/catalyst_cpp_0/model.inp",
    "D": PAIR / "distributed.inp",
}
CXX = {"B": CPP / "375889.bcm11/bin/nerdss", "C": CPP / "376070.bcm11/peer/bin/nerdss"}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def records(path):
    with path.open() as src:
        yield from csv.DictReader(src, delimiter="\t")


def change(text, key, value):
    text, n = re.subn(r"(?im)^([ \t]*" + key + r"[ \t]*=[ \t]*)[^\n]+$",
                      lambda match: match[1] + str(value), text)
    assert n == 1, key
    return text


def prepare(case, count, steps):
    path = CASES[case]
    folder = ROOT / "models" / f"{case}-{count}-{steps}"
    model = folder / "model.inp"
    if model.exists():
        return model
    folder.mkdir()
    for mol in path.parent.glob("*.mol"):
        shutil.copyfile(mol, folder / mol.name)
    text = path.read_text()
    if case == "A":
        assert count == 65536 and "A:108" in text
        text = text.replace("A:108", "A:65536").replace("144.22", "1800.0")
    elif case == "B":
        assert count == 2000 and text.count("939.993") == 3
        text = text.replace("939.993", "160.0")
    elif case == "C":
        assert count == 300 and steps == 12000
        data = list(records(SRC / "rust/reports/9agj/377057.input-hashes.tsv"))
        for row in data:
            if row["group"] == "catalyst":
                assert sha(path.parent / row["file"]) == row["sha256"]
    else:
        assert case == "D" and count % 16 == 0
        text = text.replace("A : 1", f"A : {count//2}").replace("R : 2", f"R : {count//2}")
        text = text.replace("40,40,40", f"{count//16},128,128")
        text = change(text, "trajWrite", 10)
    if case != "C":
        text = change(text, "nItr", steps + 1)
    model.write_text(text)
    return model


def verify_cpp(case):
    if case == "B":
        target = (SRC / "rust/reports/9ach/binaries.sha256").read_text().split()[0]
    else:
        rows = records(SRC / "rust/reports/9agj/377057.input-hashes.tsv")
        target = next(r["sha256"] for r in rows if r["group"] == "engine" and r["file"] == "cpp")
    assert sha(CXX[case]) == target
    return CXX[case]


def verify_counts(case, dest, steps):
    with (dest / "copy_numbers_time.dat").open() as src:
        header, *rows = csv.reader(src)
    assert rows and abs(float(rows[-1][0]) - steps * 1e-7) < 1e-12, (case, rows[-1])
    for row in rows:
        values = [int(v) for v in row[1:]]
        assert min(values) >= 0
        if case == "A":
            assert sum(values) == 65536
        elif case == "B":
            a, r, ar = values
            assert a + ar == r + ar == 1000
        elif case == "C":
            k, kd, x, y, kk = values
            assert k == 100 and kd + 2*kk == 100 and x + y == 200
    return ",".join(rows[-1][1:])
