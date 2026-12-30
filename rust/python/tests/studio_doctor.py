"""Inspect isolated prefixes, interpreter selection and a machine without extras."""
from pathlib import Path
import json
import os
import subprocess
import sys

cli = Path(os.environ["GROOVE_TEST_EXECUTABLE"])
case = sys.argv[1]
where = Path.cwd()
env = dict(os.environ)
env.pop("DISPLAY", None)
env.pop("WAYLAND_DISPLAY", None)
if case == "absent":
    env["PATH"] = str(where / "empty path")
    env["GROOVE_PYTHON"] = str(where / 'no "interpreter" here')
    env["HOME"] = str(where)
before = sorted(where.rglob("*"))
report = json.loads(subprocess.check_output([cli, "doctor", "--json"], env=env, text=True))
text = subprocess.check_output([cli, "doctor"], env=env, text=True)
assert sorted(where.rglob("*")) == before
assert report["serial"] and report["platform"] == "x86_64-linux"
assert Path(report["executable"]).resolve() == cli.resolve()
assert report["display_variable"] is None and report["version"] == "0.8.0"
assert "Built in: serial" in text
py = report["python"]
assert py["requested"] == env["GROOVE_PYTHON"]
if case == "absent":
    assert py["version"] is None and py["groove-nerdss"] is None
    assert report["mpi_launcher_version"] is None and report["programs"]["mpiexec"] is None
    assert "GROOVE_PYTHON" in text
else:
    assert Path(py["interpreter"]).resolve() == Path(sys.executable).resolve()
    assert py["version"] == ".".join(map(str, sys.version_info[:3]))
    assert py["groove-nerdss"] == "0.8.0"
    if case == "base":
        assert py["ionerdss"] is None and py["numpy"] is None and "analysis profile" in text
    if case == "desktop":
        assert py["PyQt6"] and py["pyqtgraph"] and py["PyOpenGL"] and py["ionerdss"] is None
    if case == "full":
        assert py["ionerdss"] == "2.2.5" and py["nbclient"] and py["ipykernel"]
    if case == "pbs":
        assert report["programs"]["mpiexec"].endswith("/openpbs/current/bin/mpiexec")
        assert report["mpi_launcher_version"] is None
        assert "MPI launcher: unavailable" in text and "pbs_version" not in text
        assert "load the runtime" in text
    if case in {"4", "5"}:
        assert report["programs"]["mpiexec"]
        assert {"4": "4.1.8", "5": "5.0.8"}[case] in report["mpi_launcher_version"]
Path("doctor-" + case + ".json").write_text(json.dumps(report, indent=2) + "\n")
print("PASS read-only doctor", case, py["version"], py["groove-nerdss"], report["mpi_launcher_version"])
