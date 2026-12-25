"""Repeat the angular and restart checks with idle ranks."""
from pathlib import Path
from runpy import run_path

if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    root = Path(__file__).resolve().parent
    run_path(str(root.parent/"9os/check.py"))["verify"](root, 2, 1)
