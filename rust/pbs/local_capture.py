"""Exercise attachment independent of a rare encounter at original density."""
from pathlib import Path
import re
import sys
from localization import root
from point_reference import run_trace

run, exe, ref = (Path(x).resolve() for x in sys.argv[1:])
folder = root / "SmallBox/FastDsol/IL"
source = ref / "implicit-mem"
for mode in ["capture", "escape"]:
    text = (source / "short.inp").read_text().replace("M : 3755", "M : 11900")
    head, tail = text.split("### A+M")
    tail = re.sub(r"(?im)^ +onrate3d(ka|macro) *=.*$", "    onRate3Dka = 1e7", tail)
    off = "0" if mode == "capture" else "1e15"
    tail = re.sub(r"(?im)^ +offrate(kb|macro) *=.*$", "    offRatekb = " + off, tail)
    run_trace(run / ("implicit-" + mode), exe, head + "### A+M" + tail, 2, 10,
              (source / "start.txt").read_text(), templates=folder, units=6)
