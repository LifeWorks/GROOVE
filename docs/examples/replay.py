"""Run a two-replica replay in a new directory, then analyze it in process."""
from argparse import ArgumentParser
from pathlib import Path
import shutil

import groove


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path, help="path to the installed groove executable")
    parser.add_argument("work", type=Path, help="new project directory")
    args = parser.parse_args()
    executable = args.executable.resolve(strict=True)
    work = args.work.absolute()
    work.mkdir(parents=True)
    fixture = Path(__file__).resolve().parents[2] / "rust/tests/fixtures/sites/replay"
    for file, dest in (("model.inp", "parms.inp"), ("A.mol", "A.mol"),
                       ("coords.txt", "fixCoordinates.pdb")):
        shutil.copyfile(fixture / file, work / dest)

    project = groove.Simulation(work)
    assert groove.check_model(work / "parms.inp") == 4
    records = project.run_new_simulations(
        [1, 2], nerdss_path=executable, coordinate=True, seeds=[123, 124],
        parallel=True, jobs=2, progress=False,
    )
    assert [row["seed"] for row in records] == [123, 124]
    assert all(row["status"] == "completed" for row in project.status())

    results = groove.Analyzer(work / "nerdss_output")
    first = results.get_simulation("1")
    time, pairs = first.get_time_series({"A": 2})
    assert pairs.tolist() == [0, 1, 0, 1, 0]
    assert first.data.copy_numbers["A(c)"].tolist() == [3, 2, 3, 2, 3]
    summary = results.ensemble(["1", "2"], "A(c)")
    assert summary["n"].tolist() == [2] * len(time)
    summary.to_csv(work / "ensemble.csv", index=False)
    print(summary.to_string(index=False))
    print("Saved", work / "ensemble.csv")


if __name__ == "__main__":
    main()
