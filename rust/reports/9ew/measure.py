"""Repeat the spherical fallback measurements after retaining carrier poses."""
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
prior = run_path(str(here.parent/"9eq/measure.py"))
revision = "71a3423d2c5209123b0be45f2ef471a3076fba45"
runs = ((317798,317800,"threshold"),(317790,317801,"rings"))


def measure(root):
    return prior["measure"](root,runs,revision)


if __name__=="__main__":
    (Path(sys.argv[2])/"geometry.tsv").write_bytes(measure(Path(sys.argv[1])))
