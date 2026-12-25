"""Check original one-rank origins and separate the failure and continuation totals."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
from zipfile import ZipFile

BASE = Path(__file__).resolve().parent
OLD = BASE.parent/"9ou"


def table(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def main():
    modes = ("stock", "fast")
    origins = table(OLD/"direct.tsv")
    assert [(r["mode"], int(r["step"])) for r in origins] == list(product(modes, range(13)))
    with ZipFile(OLD/"rank_inputs.zip") as archive:
        assert len(archive.namelist()) == 54
        for row in origins:
            t = int(row["step"])
            assert int(row["U"])+int(row["P"]) == 108
            assert abs(float(row["time"])-t*1e-7) < 1e-15
            if t:
                for name, key in ((f"frame_{t}.dat", "record"), (f"state_{t}.gsl", "generator")):
                    assert sha256(archive.read(row["mode"]+"/"+name)).hexdigest() == row[key]
    unavailable = table(OLD/"clock.tsv")
    assert [(r["mode"], int(r["step"]), r["engine"]) for r in unavailable] == list(
        product(modes, (2, 5, 9), ("stock", "trace", "adjusted", "rust")))
    assert all(r["exit"] != "0" and r["rows"] == "0" for r in unavailable)
    assert "--serial-neighbors" in (OLD/"rust-option.log.txt").read_text()
    records = table(BASE/"origins.tsv")
    assert [(r["mode"], int(r["step"])) for r in records] == list(product(modes, range(1, 12)))
    print("mode\tcuts\tnative\tserial\trows\tmpi_exact_rows\tpositive_cuts\tmpi_final_rng")
    for name in modes:
        total = equal = progressed = match = 0
        for r in records:
            if r["mode"] != name:
                continue
            assert r["exit"] == "0" and r["diagnostic"] == "-"
            assert all(r[k] == "1" for k in "initial rng times conserved native serial".split())
            size = 12-int(r["step"])
            assert int(r["rows"]) == size and 1 <= int(r["identical"]) <= size
            total += size
            equal += int(r["identical"])
            if size > 1:
                progressed += 1
                match += int(r["final"])
            else:
                assert r["final"] == "1"
        print(name, 11, 11, 11, total, equal, progressed, match, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
