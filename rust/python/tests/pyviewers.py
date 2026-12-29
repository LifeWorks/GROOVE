"""Use independent Qt installations, not two Qt versions in one kernel."""
import csv
import os
from pathlib import Path
import sys

for key in ("GROOVE_WHEEL_SITE", "GROOVE_DEPS_SITE"):
    if key in os.environ:
        sys.path.append(os.environ[key])

from PIL import Image
from groove import Trajectory

trajectory = Trajectory("replicas/1")
backend, = sys.argv[1:]
if backend == "ovito":
    path = trajectory.ovito("ovito.gif", fps=5)
    with Image.open(path) as img:
        assert img.n_frames == 5 and img.size == (800, 600)
        img.seek(1)
        assert img.convert("RGB").getcolors(20) is None
        print("PASS OVITO", img.n_frames, img.size)
elif backend == "pymol":
    from pymol import cmd
    cmd.set("max_threads", 2)
    from ionerdss.analysis.visualization.pymol_movie import format_timestamp
    assert format_timestamp(0, 0.3) == format_timestamp(4, 0.3) == "t = 0.00 s"
    out = trajectory.pymol("pymol", viewport=(400, 300), timestamp_font_size=12)
    with (out / "times.csv").open() as f:
        rows = list(csv.DictReader(f))
    assert [row["time_us"] for row in rows] == ["0", "0.3", "0.6", "0.9", "1.2"]
    assert [row["iteration"] for row in rows] == list("01234")
    for record in rows:
        with Image.open(out / record["file"]) as frame:
            assert frame.size == (400, 300)
            assert frame.convert("RGB").getcolors(50) is None
    print("PASS #666 PyMOL five images and exact microsecond overlay records", rows)
else:
    raise ValueError(backend)
