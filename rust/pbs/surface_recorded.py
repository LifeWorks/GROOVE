"""Frozen step-three additions with current and legacy placement policies."""
import csv
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

from site_switch import root, rust
from surface_batches import SHAPE, run
from surface_insertion import read, first

REPORTS = Path("rust/reports")
TABLE = REPORTS/f"9md/review/{SHAPE}.tsv"
KEYS = "case copies seed batch mode reader".split()
PREPARATIONS = list(product((("held", "1"), ("single", "1"), ("free", "8")),
                            ("123", "17", "1", "832")))


def names(rows):
    for (case, copies), seed in PREPARATIONS:
        path = f"{SHAPE}-{case}-{copies}-{seed}/"
        for file in ("model.inp", "add-B.inp", "add-BCD.inp", "RESTARTS/restart3.dat",
                     "RESTARTS/rng_state3", *(x+".mol" for x in "MABCD")):
            yield path+file
        for batch, reader in product(("B", "BCD"), ("old", "current")):
            row = rows[(case, copies, seed, batch, "reuse", reader)]
            if row["exit"] == "0":
                files = ["DATA/trajectory.xyz", "DATA/copy_numbers_time.dat"]
                files.extend(f"RESTARTS/rng_state{t}" for t in range(4, 11))
                for file in files:
                    yield f"{path}{batch}-{reader}/{file}"


def capture(rows):
    archive = REPORTS/f"9me/reference/{SHAPE}.zip"
    files = set(names(rows))
    if "BATCH_SOURCE" in os.environ:
        source = Path(os.environ["PBS_O_WORKDIR"])/"target/pbs"/os.environ["BATCH_SOURCE"]
        assert (source/"surface_insertion.tsv").read_bytes() == TABLE.read_bytes()
        archive = root/"reference.zip"
        with ZipFile(archive, "w") as z:
            for name in sorted(files):
                z.writestr(ZipInfo(name), (source/name).read_bytes(), ZIP_DEFLATED)
    with ZipFile(archive) as z:
        assert set(z.namelist()) == files and len(z.namelist()) == len(files)
        for name in sorted(files):
            dest = root/name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(name))
    print("Reference", sha256(archive.read_bytes()).hexdigest(), len(files))


def measure(work, group, policy, flags):
    name = "rust-"+group+"-"+policy
    command = [rust, "-f", "model.inp", "-a", "add-"+group+".inp", "--serial-neighbors", *flags]
    initial = ["--import-cpp", "RESTARTS/restart3.dat", "--cpp-rng", "RESTARTS/rng_state3"]
    run(work, name, command+initial+["--out", name])
    if policy != "advance":
        run(work, name+"-cut", command+initial+["--until", "6", "--out", name+"-cut"])
        run(work, name+"-tail", command+["-r", name+"-cut/restart.rsdat", "--out", name+"-tail"])
        assert (work/name/"restart.rsdat").read_bytes() == (work/(name+"-tail")/"restart.rsdat").read_bytes()
    header, values, errors = read(work/name, False)
    assert errors == "-" and all(set(range(4, 11)) <= set(x) for x in values)
    return header, values


def compare(want, actual):
    header, values = want
    columns, emitted, errors = actual
    return [str(int(header == columns)), *(str(first(a, b)) for a, b in zip(emitted, values)), errors]


def main():
    if not __debug__:
        raise SystemExit("assertions required")
    with TABLE.open() as f:
        entries = list(csv.DictReader(f, delimiter="\t"))
    rows = {tuple(r[k] for k in KEYS): r for r in entries}
    assert len(rows) == len(entries) == 96 and all(r["shape"] == SHAPE for r in entries)
    capture(rows)
    failed = []
    with (root/"surface_recorded.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        result = "header counts xyz rng xyz_header".split()
        out.writerow(["shape", "case", "copies", "seed", "batch", "reader", "exit", *result, "cut"])
        for (case, copies), seed in PREPARATIONS:
            work = root/f"{SHAPE}-{case}-{copies}-{seed}"
            for batch in ("B", "BCD"):
                key = case, copies, seed, batch
                policies = {"advance": [], "reuse": ["--serial-add"], "current": ["--serial-add-current"]}
                states = {mode: measure(work, batch, mode, args) for mode, args in policies.items()}
                for reader in ("old", "current"):
                    record = rows[(*key, "reuse", reader)]
                    for name, field in (("restart3.dat", "parent"), ("rng_state3", "stream")):
                        assert sha256((work/"RESTARTS"/name).read_bytes()).hexdigest() == record[field]
                    if record["exit"] != "0":
                        values = ["missing"]*5
                    else:
                        original = read(work/(batch+"-"+reader), True)
                        for mode in ("advance", "reuse"):
                            saved = rows[(*key, mode, reader)]
                            assert compare(states[mode], original) == [saved[k] for k in result]
                        values = compare(states["current" if reader == "current" else "reuse"], original)
                        if values[:4] != ["1", "-", "-", "-"]:
                            failed.append((key, reader, values))
                    out.writerow([SHAPE, *key, reader, record["exit"], *values, 1])
                    f.flush()
    assert not failed, failed
    print("48 native continuations and all available historical and current controls checked")


if __name__ == "__main__":
    main()
