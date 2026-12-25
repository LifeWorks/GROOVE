"""Check the 9ne rate comparisons with the original 9nc measurement definitions."""
from pathlib import Path
import runpy

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent
test = runpy.run_path(str(BASE/"9nc/check.py"))
if __name__ == "__main__":
    test["header"]()
    test["check"](ROOT/"rates", "9ne")
    for name in ("slow", "stop", "slow_events", "stop_events"):
        filename = name+".tsv"
        assert (ROOT/"series"/filename).read_bytes() == (BASE/"9na/series"/filename).read_bytes()
    assert (ROOT/"rates/10.tsv").read_bytes() == (BASE/"9nd/rates/10.tsv").read_bytes()
