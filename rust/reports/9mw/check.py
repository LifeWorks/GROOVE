"""Recheck the two second-contact distances and both MPI histories."""
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
if __name__ == "__main__":
    runpy.run_path(str(ROOT.parent/"9mu/check.py"))["check"](ROOT)
