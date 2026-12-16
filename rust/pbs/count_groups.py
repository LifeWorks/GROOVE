"""Probe alternate starting-count formats with the original serial reader."""
import re
from pathlib import Path
import sys

from point_reference import root, run_trace


def probe(run, exe):
    folder = root / "sample_inputs/VALIDATE_SUITE/unimolecular_reverse"
    model = (folder / "uni_reverse.inp").read_text()
    for key, value in [("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                       ("restartWrite", 10), ("checkPoint", 1)]:
        model, n = re.subn(rf"(?m)^    {key} = [0-9]+", f"    {key} = {value}", model)
        assert n == 1
    # Shorten the waiting times so order is visible in the count history.
    model = model.replace("rate = 20.12 ", "rate = 3000000 ").replace("rate = 10. ", "rate = 1000000 ")
    for name, groups in [("adjacent", "3(ser~P)6(ser~U)"),
                         ("comma", "3(ser~P), 6(ser~U)"),
                         ("lower", "3(ser~p), 6(ser~u)"),
                         ("split", "3(ser~P), 4(ser~U), 2(ser~U)")]:
        text = model.replace("A:108", "A:" + groups)
        assert text != model
        run_trace(run / name, exe, text, 9, 10, templates=folder)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
