"""Repeat the independent pose and event reconstruction with planar carriers."""
from pathlib import Path
from runpy import run_path
import sys

here = Path(__file__).resolve().parent
helpers = run_path(str(here.parent/"9er/measure.py"))
revision = "a505c6117c941bd6aeb2f141d32ba2dd2ddc7819"


def collect(root):
    return helpers["collect"](root,317691,revision)


if __name__=="__main__":
    (Path(sys.argv[2])/"cycles.tsv").write_bytes(collect(Path(sys.argv[1])))
