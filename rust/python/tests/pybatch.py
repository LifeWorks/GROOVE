"""Exercise the installed launch API against an isolated published solver."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

import pytest
import groove
from groove.nerdss_simulation.executable import resolve_nerdss_executable as resolve

assert "ionerdss" not in sys.modules and "numpy" not in sys.modules
tools = Path("source/rust/tools").absolute()
fixtures = Path("source/rust/tests/fixtures").absolute()
sim = groove.Simulation("project with spaces")
project = Path(sim.work_dir)
for file, name in (("model.inp", "parms.inp"), ("A.mol", "A.mol"), ("coords.txt", "fixCoordinates.pdb")):
    shutil.copyfile(fixtures / "sites/replay" / file, project / name)
install = Path("isolated").absolute()
archive = Path(os.environ["GROOVE_TEST_SERIAL"])
exe = sim.install_nerdss(install, archive=archive, installer=tools / "groove-study")
version = subprocess.check_output([exe, "--version"], text=True).strip()
print("installed", version, exe)
assert exe == resolve(exe) == resolve(exe.parent) == resolve(install / "GROOVE")
os.environ["PATH"] = str(exe.parent) + os.pathsep + os.environ["PATH"]
assert exe == resolve() == resolve("groove") == sim.install_nerdss(install)
with pytest.raises(FileNotFoundError):
    resolve("not-installed-here")
with pytest.raises(PermissionError):
    resolve(project / "A.mol")
with pytest.raises(TypeError):
    sim.install_nerdss(install, nerdss_path=install)
legacy = install / "NERDSS"
legacy.mkdir()
(legacy / "nerdss").symlink_to(exe)
assert sim.install_nerdss(install, legacy=True) == exe
print("PASS package manifest, isolated install, file, prefix, PATH and legacy resolution")


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def direct(seed):
    target = Path(f"seed{seed}").absolute()
    subprocess.run([exe, "-f", "parms.inp", "-s", str(seed), "-c", "fixCoordinates.pdb",
                    "--out", target], cwd=project, check=True)
    return target


def checkpoint(record):
    return Path(record["directory"]) / "DATA" / "restart.rsdat"


refs = {i: direct(i) for i in (1, 2)}
results = sim.run_new_simulations(sim_indices=[1, 2], coordinate=True, parallel=True, jobs=2,
                                  env={"OPENBLAS_NUM_THREADS": 1})
assert [r["index"] for r in results] == [1, 2]
assert sim.status() == results
for r in results:
    i = r["index"]
    assert r["job_id"] == os.environ["PBS_JOBID"] and r["status"] == "completed"
    assert r["seed"] == r["effective_seed"] == i and r["limit"] == 2
    assert r["environment_keys"] == ["OPENBLAS_NUM_THREADS"]
    assert r["command"][r["command"].index("-s")+1] == str(i)
    assert sim.calculate_progress_percentage(r["directory"]) == 100
    for file in ("restart.rsdat", "copy_numbers_time.dat",
                 "transition_matrix_time.dat", "histogram_complexes_time.dat"):
        actual = checkpoint(r).parent / file
        assert actual.read_bytes() == (refs[i] / file).read_bytes()
        print(i, file, sha(actual))
assert sha(checkpoint(results[0])) != sha(checkpoint(results[1]))
replay = sim.run_new_simulations([55, 56], "replay", seeds=[2, 1],
                                 coordinate=True, progress=False, verbose=False)
assert [sha(checkpoint(r)) for r in replay] == [sha(checkpoint(r)) for r in results[::-1]]
for indices, seeds in [([2, 2], [1, 2]), ([3, 4], [0, 4357]), ([0, 1], [7, 7]), ([3], [4, 7])]:
    with pytest.raises(ValueError):
        sim.run_new_simulations(indices, "invalid", seeds=seeds, verbose=False)
    assert not Path("invalid").exists()
with pytest.raises(ValueError, match="already exists"):
    sim.run_new_simulations([1], coordinate=True, verbose=False)
assert sim.status() == results
print("PASS #654 distinct default streams, direct checkpoints, explicit replay and preflight")

with pytest.warns(DeprecationWarning):
    first, = sim.run_new_simulations(sim_dir="split", nerdss_dir=exe.parent, coordinate=True,
                                     until=2, verbose=False)
assert first["seed"] == 1
(project / "parms.inp").rename(project / "original")
segment, = sim.run_restart_simulations(sim_dir="split", restart_sim_name="mid", until=3)
final, = sim.run_restart_simulations(sim_dir="split", restart_from="mid", restart_sim_name="end")
for r in (segment, final):
    assert r["seed"] is None and r["initial_seed"] == 1 and r["stream"] == "native_checkpoint"
    assert "-s" not in r["command"]
assert sha(checkpoint(final)) == sha(checkpoint(results[0]))
paths = [str(checkpoint(r).parent / "copy_numbers_time.dat") for r in (first, segment, final)]
assert groove.analyze(["join", "counts", *paths]) == (refs[1] / "copy_numbers_time.dat").read_text()
(project / "original").rename(project / "parms.inp")
print("PASS two continuations without original input", sha(checkpoint(final)))

old = Path("history/1/DATA")
old.mkdir(parents=True)
for ext, dest in [("txt", "restart.dat"), ("bin", "rng_state")]:
    shutil.copyfile(fixtures / f"flat_free/states-5.{ext}", old / dest)
subprocess.run([exe, "-r", old / "restart.dat", "--out", "direct-old"], check=True)
past, = sim.run_restart_simulations(sim_dir="history", legacy=True, progress=False)
assert past["stream"] == "historical_rng_state"
assert sha(checkpoint(past)) == sha(Path("direct-old/restart.rsdat"))
print("PASS #658 paired historical state", sha(checkpoint(past)))

with pytest.raises(RuntimeError, match="Simulation 8 exited"):
    sim.run_new_simulations([8, 9], "failed", parallel=True, jobs=2, until=100, progress=False)
failures = sim.status("failed")
assert len(failures) == 2 and all(r["exit"] and r["status"] == "failed" for r in failures)
for r in failures:
    assert (Path(r["directory"]) / "output.log").stat().st_size > 0
print("PASS failure propagation for two replicas and retained records")
Path("summary.json").write_text(json.dumps(results + replay + [first, segment, final, past] + failures,
                                          indent=2) + "\n")
