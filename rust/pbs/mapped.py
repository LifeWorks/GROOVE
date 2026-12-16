"""Use isolated conventional filenames as the serial control for --template."""
from pathlib import Path
import re
import shutil
import sys

from point_reference import root, run_trace


def probe(run, exe):
    for tag, path, inp, missing, supplied in [
        ("radius", "RefinedGagSphere/R50", "parm_R50.inp", "A", "A_R50.mol"),
        ("plane", "clathrin_pioneer", "parms.inp", "pip2", "macro/pip2.mol"),
    ]:
        src = root / "sample_inputs" / path
        folder = run / f"{tag}_files"
        folder.mkdir()
        if (src / f"{missing}.mol").exists():
            raise ValueError("recheck default lookup")
        shutil.copy(src / supplied, folder / f"{missing}.mol")
        if tag == "plane":
            for name in ("ap2", "clat"):
                shutil.copy(src / f"{name}.mol", folder)
        text = (src / inp).read_text()
        for key, value in (("nItr", 11), ("timeWrite", 1), ("trajWrite", 1),
                           ("restartWrite", 10), ("checkPoint", 1)):
            text, n = re.subn(rf"(?m)^    {key} = [0-9]+ *$", f"    {key} = {value}", text)
            assert n == 1
        if tag == "plane":
            text = text.replace("ap2 : 59", "ap2 : 1").replace("clat : 192", "clat : 1")
            points = [("ap2", (0., 0., -497.)), ("clat", (100., 0., 0.))]
            units = 13
        else:
            text = text.replace("A:2000", "A:2")
            points = [("A", (0., 0., 0.)), ("A", (200., 0., 0.))]
            units = 16
        coords = "".join(f"ATOM  {i:5d} COM  {kind:<4}{i:5d}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
                         for i, (kind, (x, y, z)) in enumerate(points, 1))
        for case, initial in (("random", None), ("wall", coords)):
            run_trace(run / f"{tag}_{case}", exe, text, 2, 10, initial, templates=folder, units=units)


if __name__ == "__main__":
    probe(*map(Path, sys.argv[1:]))
