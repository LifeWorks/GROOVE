"""Isolate state-pattern ordering, release and independent transitions."""
from pathlib import Path
import re
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/VALIDATE_SUITE/unimolecular_reverse"
    fixture = root / "rust/tests/fixtures/coupled"
    raw = (fixture / "convert.inp").read_text()
    coords = (fixture / "convert.txt").read_text().replace(" S ", " A ").replace(" E ", " A ")
    sample = root / "sample_inputs/auto_phos"
    model = (sample / "autophos_D10.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    run_trace(run / "population", exe, model, 117, 10, templates=sample)
    for case in ("left", "right", "cycle", "partial", "free", "chance"):
        groups = "1(ser~P),1(ser~U)" if case == "left" else "1(ser~U),1(ser~P)"
        text = raw.replace("S : 1 (ser~U)\n    E : 1", "A : " + groups)
        text = text.replace("E(kin", "A(ser~P").replace("S(ser", "A(ser")
        if case in ("cycle", "partial"):
            text = text.replace("kcat = 1000000000.0", "kcat = 0").replace("offRatekb = 0", "offRatekb = 1000000000")
        if case == "partial":
            text = text.replace("100000000.0", "250.0")
        if case in ("free", "chance"):
            text = text.replace("rate = 0.0", "rate = " + ("1000000000" if case == "free" else "150000"))
        placement = coords if case != "chance" else coords.replace("0.501", "4.501")
        run_trace(run / case, exe, text, 2, 10, placement, templates=folder)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
