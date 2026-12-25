from pathlib import Path
from runpy import run_path

root = Path(__file__).resolve().parent
previous = root.parent/"9nq"
run_path(str(previous/"check.py"))["emit"](root/"review", previous)
