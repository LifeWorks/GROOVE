"""Check the 9nd rate comparisons with the original 9nc measurement definitions."""
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent
test = runpy.run_path(str(BASE/"9nc/check.py"))
if __name__ == "__main__":
    test["header"]()
    test["check"](ROOT/"rates", "9nd")
