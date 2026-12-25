"""Reconcile captured lower-face records. Archive checks run on PBS."""
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys
import tarfile

BASE = Path(__file__).resolve().parent


def table(root, name):
    with (root / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify(root, output=None):
    runs = {r["case"]: r for r in table(root, "status")}
    rows = table(root, "archive")
    expected = {}
    for case in runs:
        assert re.fullmatch(r"box-(?:sheet|catalyst|substrate)(?:forward|reverse|mirror|before|after)-[1-4]", case)
        for name in ("A.mol", "B.mol", "initial.txt", "parms.inp"):
            expected[f"{case}/{name}"] = None
    for row in rows:
        case, step = row["case"], int(row["step"])
        assert case.startswith("box-" + row["face"] + row["kind"] + "-")
        assert 1 <= step <= int(runs[case]["steps"])
        expected[f"{case}/restart{step}.dat"] = row["text"]
        expected[f"{case}/rng_state{step}"] = row["gsl"]
    assert len(expected) == 4*len(runs) + 2*len(rows)
    assert len(rows) == sum(int(r["steps"]) for r in runs.values())
    with tarfile.open(root / "surface.tar.gz", "r|gz") as tar:
        for item in tar:
            assert item.name in expected and item.isfile() and item.size > 0
            data = tar.extractfile(item).read()
            digest = expected.pop(item.name)
            if digest is not None:
                assert sha256(data).hexdigest() == digest
            if output:
                path = output / item.name
                path.parent.mkdir(exist_ok=True)
                if path.exists():
                    assert path.read_bytes() == data
                else:
                    path.write_bytes(data)
    assert not expected
    return rows


def main():
    data = table(BASE, "status")
    assert len(data) == len({r["case"] for r in data}) == 60
    assert len(table(BASE, "archive")) == 400
    for row in data:
        case = row["case"]
        expected = ("timeout", "0") if "-sheet" in case else ("-6" if "mirror" in case else "0", "10")
        assert expected == (row["exit"], row["steps"])
    if sys.argv[1:] == ["--archive"]:
        verify(BASE)
    else:
        assert len(sys.argv) == 1
    print("32 completed, eight nonzero after ten records, 20 ten-second limits")


if __name__ == "__main__":
    assert __debug__
    main()
