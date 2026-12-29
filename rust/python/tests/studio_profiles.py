"""Exercise the ordinary Studio path across independently installed local profiles."""
import csv
from importlib.metadata import distributions
from importlib.util import find_spec
import os
from pathlib import Path
import shutil
import subprocess
import sys

import groove


def independent():
    installed = {d.metadata["Name"].lower() for d in distributions()}
    assert "ionerdss" not in installed and find_spec("ionerdss") is None
    assert not any(m.split(".")[0] == "ionerdss" for m in sys.modules)
    print(mode, "runtime dependencies", len(installed - {"pip", "setuptools", "groove-nerdss"}))


mode = sys.argv[1]
independent()
root = Path("ordinary")
split = root / "segments"
if mode == "base":
    root.mkdir()
    source = Path(os.environ["GROOVE_TEST_FIXTURE"])
    program = Path(os.environ["GROOVE_TEST_EXECUTABLE"])
    for name in ("model.inp", "A.mol", "coords.txt"):
        shutil.copy2(source / name, root / name)
    project = groove.Simulation(root)
    project.parmfile = "model.inp"
    assert groove.check_model(root / project.parmfile) == 4
    project.modify_inp_file({"nItr": 6}, output="edited.inp")
    assert groove.check_model(root / "edited.inp") == 5
    assert (root / "model.inp").read_bytes() == (source / "model.inp").read_bytes()
    assert project.pull_parameter_file_information("model.inp")["WaterBox"] == [60, 60, 60]
    assert len(project.inventory("A.mol")) > 3
    common = dict(sim_indices=[1, 2], nerdss_path=program, jobs=2, parallel=True,
                  progress=False, verbose=False)
    first = project.run_new_simulations(**common, sim_dir=split, coordinate="coords.txt",
                                        seeds=[123, 124], until=2)
    assert [r["seed"] for r in first] == [123, 124]
    last = project.run_restart_simulations(**common, sim_dir=split, restart_sim_name="finish")
    assert [r["initial_seed"] for r in last] == [123, 124] and all(r["seed"] is None for r in last)
    for i, seed in enumerate([123, 124], 1):
        baseline = root / "whole" / str(i) / "DATA"
        baseline.parent.mkdir(parents=True)
        subprocess.run([program, "run", root / "model.inp", "-c", root / "coords.txt",
                        "-s", str(seed), "--out", baseline], check=True)
        start = split / str(i)
        after = start / "finish/DATA"
        assert (after / "restart.rsdat").read_bytes() == (baseline / "restart.rsdat").read_bytes()
        table = "copy_numbers_time.dat"
        data = groove.analyze(["join", "counts", str(start / "DATA" / table), str(after / table)])
        assert data == (baseline / table).read_text()
        (root / f"joined-{i}.csv").write_text(data)
    print("PASS base workspace, edits, replica seeds, two split checkpoints and combined counts")
else:
    runs = groove.Analyzer(root / "whole")
    sim = runs.get_simulation("1")
    times, pairs = sim.get_time_series({"A": 2})
    assert pairs.tolist() == [0, 1, 0, 1, 0]
    assert sim.data.copy_numbers["A(c)"].tolist() == [3, 2, 3, 2, 3]
    summary = runs.ensemble(["1", "2"], columns=["A(c)"])
    assert summary["mean"].tolist() == [3, 2.5, 3, 2.5, 3]
    summary.to_csv(root / f"{mode}.csv", index=False)
    assert len(list(csv.reader((root / f"{mode}.csv").open()))) == 6
    if mode != "analysis":
        axes = runs.plot.heatmap("1")
        assert list(axes.collections[0].get_array().shape) in [[400], [20, 20]]
        chart = root / f"{mode}.png"
        axes.figure.savefig(chart)
        assert chart.read_bytes().startswith(b"\x89PNG")
    print("PASS", mode, "same runs, summary, CSV and available plotting")
independent()
