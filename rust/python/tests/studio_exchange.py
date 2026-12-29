"""Compare the two independent writer formats to the accepted 0.5.0 reference."""
import hashlib
from importlib.util import find_spec
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

import groove
from groove import _native, media
from simulariumio import InputFileData
from simulariumio.readers.simularium_binary_reader import SimulariumBinaryReader

assert find_spec("ionerdss") is None and groove.convert_simularium is media.convert_simularium
reference = Path(os.environ["STUDIO_BASELINE"])
source = reference / "case-pymedia/media/replicas/1"
root = Path("example")
shutil.copytree(source, root)
(root / "DATA/PDB/note.txt").write_text("ignore this file\n")
snapshot = {f: hashlib.sha256(f.read_bytes()).digest() for f in root.rglob("*") if f.is_file()}
trajectory = groove.Trajectory(root)
display = _native.display_radii(trajectory.model, [root / "A.mol"])
assert display == [("A", [(k, .729108 * .6) for k in ["c", "q", "COM"]])], display
print("PASS named radii and COM mean", display)
# The writer derives the document title from output_name. Keep it identical.
for fmt in ["json", "binary"]:
    path = Path(f"{fmt}.simularium").absolute()
    subprocess.run([reference / "full/bin/python", "-IBc",
                    "import groove, sys; groove.Trajectory(sys.argv[1]).simularium("
                    "sys.argv[2], format=sys.argv[3])", root.absolute(), path, fmt], check=True)
    old = path.rename(path.with_name(f"v050-{fmt}.simularium"))
    if fmt == "json":
        assert groove.convert_simularium(str(root), str(path.with_suffix("")),
                                         str(trajectory.pdb), fmt) is None
        read = lambda p: json.loads(p.read_bytes())
    else:
        assert trajectory.simularium(path, format=fmt) == path
        read = lambda p: SimulariumBinaryReader.load_binary(InputFileData(file_path=str(p)))
    left, right = read(old), read(path)
    assert left == right, (left["trajectoryInfo"], right["trajectoryInfo"])
    info = right["trajectoryInfo"]
    assert info["totalSteps"] == 5 and info["timeStepSize"] == 300
    assert info["timeUnits"]["name"] == "ns" and info["spatialUnits"]["name"] == "nm"
    frames = right["spatialData"]["bundleData"]
    assert [r["time"] for r in frames] == [0, 300, 600, 900, 1200]
    print("PASS", fmt, "complete reference document including five frame payloads",
          hashlib.sha256(path.read_bytes()).hexdigest())
assert snapshot == {f: hashlib.sha256(f.read_bytes()).digest() for f in root.rglob("*") if f.is_file()}
assert not any(name.startswith("ionerdss") for name in sys.modules)
print("PASS ignored non-frame file, source preservation and provider-free interpreter")
