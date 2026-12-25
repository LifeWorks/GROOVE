from pathlib import Path
from runpy import run_path

root = Path(__file__).resolve().parent
run_path(str(root.parent / "9oj/check.py"))["summarize"](root, 2, 1)
