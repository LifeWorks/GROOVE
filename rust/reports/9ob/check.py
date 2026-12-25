from pathlib import Path
from runpy import run_path

root = Path(__file__).resolve().parent
run_path(str(root.parent / "9ny/check.py"))["summarize"](root, "EE")
