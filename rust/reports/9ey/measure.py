"""Repeat the single-rule comparison after preserving the planar carrier."""
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
previous = run_path(str(here.parent/"9ex/measure.py"))
revision = "a20615c4a24a6bd64d1dbec28d01cf79a078f49e"
jobs = {"small":317826,"turnover":317827,"placement":317828}


def measure(root):
    return previous["measure"](root,jobs,revision)


if __name__=="__main__":
    (Path(sys.argv[2])/"cuts.tsv").write_bytes(measure(Path(sys.argv[1])))
