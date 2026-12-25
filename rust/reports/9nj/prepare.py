"""Construct the fixed P11 input from the earlier serial three-step control."""
import os
from pathlib import Path
import re
import shutil
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/"pbs"))
os.environ["PLANE_EDIT"] = "stop"
from plane_series import setup


def prepare(target):
    with TemporaryDirectory() as tmp:
        folder = Path(tmp)/"model"
        setup(folder, 3, "forward", "distinct", "123")
        for name in ("pip2", "syn", "clat", "ap2"):
            shutil.copy(folder/(name+".mol"), target)
        text = (folder/"model.inp").read_text()
        for state, rate in zip("UPQ", (800, 400, 1200)):
            rule = rf"(syn\(pi\) \+ pip2\(head~{state}\) -> [^\n]+\n +onRate3Dka *= *)10000000"
            text, n = re.subn(rule, lambda m: m[1]+str(rate), text)
            assert n == 1
        (target/"model.inp").write_text(text)
        lines = (folder/"coords").read_text().splitlines()
        assert len(lines) == 4 and "syn" in lines[-1] and lines[-1].endswith("-245.891")
        lines[-1] = lines[-1][:30]+"   0.000   0.000-245.450"
        (target/"coords.txt").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("usage: prepare.py output_folder")
    prepare(Path(sys.argv[1]))
