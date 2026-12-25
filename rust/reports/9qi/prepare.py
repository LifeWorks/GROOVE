"""Construct the fixed P11 input from the direct and indirect controls."""
import os
from pathlib import Path
import re
import shutil
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/"pbs"))
os.environ["PLANE_EDIT"] = "stop"
from plane_cascade import setup_cascade
from plane_routes import shortcut


def prepare(target):
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)/"model"
        setup_cascade(folder, "syn", "distinct", "123")
        shortcut(folder, "syn", "distinct", "first", False, "10000000")
        for name in ("pip2", "syn", "clat", "ap2", "alt"):
            shutil.copy(folder/(name+".mol"), target)
        text = (folder/"model.inp").read_text()
        for catalyst, state, rate in (("syn", "U", 800), ("alt", "U", 400), ("alt", "P", 1200)):
            rule = rf"({catalyst}\(pi\) \+ pip2\(head~{state}\) -> [^\n]+\n +onRate3Dka *= *)10000000"
            text, n = re.subn(rule, lambda m: m[1]+str(rate), text)
            assert n == 1
        (target/"model.inp").write_text(text)
        lines = (folder/"coords").read_text().splitlines()
        assert len(lines) == 5 and "syn" in lines[-2] and "alt" in lines[-1]
        for i, x in [(-2, -0.4), (-1, 0.4)]:
            lines[i] = lines[i][:30]+f"{x:8.3f}   0.000-245.450"
        (target/"coords.txt").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: prepare.py output_folder")
    prepare(Path(sys.argv[1]))
