"""Collect serial reference data for seven-site models and shared labels."""
from pathlib import Path
import re
import sys

from point_reference import run_trace

root = Path(__file__).resolve().parents[2] / "sample_inputs"
validation = root / "VALIDATE_SUITE/clathrin"
coats = root / "clathrin_coat"
variants = {
    "flat": (coats / "flat_clat.dir/parms_rev.inp", 7),
    "puckered": (coats / "puckered_clat.dir/parms.inp", 6),
    "pucker": (coats / "puckered_clat.dir/parms_pucker.inp", 6),
}


def collect(run, exe, label, input_file, sites, contact):
    original = input_file.read_text()
    if not re.search(r"(?im)^ *checkPoint *=", original):
        original = original.replace("start parameters", "start parameters\n    checkPoint = 1")
    for mode in ("free", "population", "same", "distinct", "cycle"):
        if not contact and mode not in ("population", "free"):
            continue
        model = original
        for key, value in dict(nItr=11, timeWrite=1, trajWrite=1, restartWrite=10, checkPoint=1).items():
            model, n = re.subn(rf"(?im)^\s*{key}\s*=.*$", f"\n    {key} = {value}", model)
            assert n == 1
        copies = 100
        if mode != "population":
            copies = 2
            model, n = re.subn(r"(?im)^\s*clat\s*:\s*100.*$", "\n    clat : 2", model)
            assert n == 1
        coords = None
        if mode in ("same", "distinct", "cycle"):
            edge = 2 if mode == "distinct" else 1
            needle = f"clat(cd1) + clat(cd{edge})"
            before, rest = model.split(needle)
            off = 1e9 if mode == "cycle" else 0
            rest = re.sub(r"(?im)^\s*onRate3Dka\s*=.*$", "\n    onRate3Dka = 1e7", rest, count=1)
            rest = re.sub(r"(?im)^\s*offRatekb\s*=.*$", f"\n    offRatekb = {off}", rest, count=1)
            model = before + needle + rest
            path = run / (label + "-free/DATA/trajectory.xyz")
            rows = [[float(x) for x in row.split()[1:]] for row in path.read_text().splitlines()[2:18]]
            shift = [rows[1][k] - rows[0][k] - rows[sites+1+edge][k] + rows[sites+1][k] for k in range(3)]
            shift[0] += 1.002
            coords = "".join(f"ATOM  {i:5} COM  clat {i:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                             for i, (x,y,z) in enumerate([[0.,0.,0.], shift],1))
        model = "\n".join(line.rstrip() for line in model.splitlines()).strip()+"\n"
        run_trace(run / (label+"-"+mode), exe, model, copies, 10, coords, templates=input_file.parent, sites=sites)

if __name__ == "__main__":
    run, exe = (Path(x).resolve() for x in sys.argv[1:3])
    if sys.argv[3:] == ["coats"]:
        for label, (path, sites) in variants.items():
            collect(run, exe, label, path, sites, True)
    else:
        assert len(sys.argv) == 3
        for label in ("1", "0.2", "100"):
            collect(run, exe, label, validation / f"parms_clath_kon{label}uM.inp", 7, label == "1")
