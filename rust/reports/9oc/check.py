from pathlib import Path
from runpy import run_path

root = Path(__file__).resolve().parent
run_path(str(root.parent / "9nz/check.py"))["summarize"](root, "F"*24+"E"*128)
