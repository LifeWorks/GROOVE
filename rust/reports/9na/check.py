"""Compare the corrected histories with the same original inputs."""
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parent
old = ROOT.parent/"9mz"
tests = runpy.run_path(str(old/"check.py"))
if __name__ == "__main__":
    for rate in ("slow.tsv", "stop.tsv"):
        for prior, now in zip(tests["rows"](old/rate), tests["rows"](ROOT/"series"/rate)):
            assert tests["key"](prior) == tests["key"](now)
            assert prior["centers"] == now["centers"]
            if rate == "stop.tsv" and now["length"] == "2":
                assert prior == now
    tests["check"](ROOT/"series")
