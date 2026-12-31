"""Independent checks of the one frozen nine-stream fixture. Invoke from PBS."""
import csv
import json
from pathlib import Path
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET

from experiments_check import check, cli, log, root, selected, states

name = "copy_numbers_time.dat"
data = cli.with_name("nerdss-data")


def read(file):
    return json.loads(file.read_text())


def control(label, *args):
    command = list(map(str, args))
    (log / (label + ".argv.json")).write_text(json.dumps(command))
    r = subprocess.run(command, capture_output=True, timeout=60)
    (log / (label + ".stdout")).write_bytes(r.stdout)
    (log / (label + ".stderr")).write_bytes(r.stderr)
    assert not r.returncode, (label, r.returncode, r.stderr)
    return r.stdout


def verify():
    plan = read(root / "plan.json")
    assert plan == read(Path("plan.json"))
    status = check("history", "status", root)
    assert len(status["tasks"]) == 9 and set(states(status).values()) == {"completed"}
    result = check("combined", "compare", root)
    assert result["complete"] and result["times_s"] == ["0", "3e-07", "6e-07", "9e-07", "1.2e-06"]
    assert result["rows"] == [1, 2, 3, 4, 5] and result["column"] == "A(c)"
    assert [g["n"] for g in result["groups"]] == [3, 3, 3]
    out = Path("review")
    assert result == check("export", "export", root, "--out", out)
    assert result == read(out / "comparison.json")
    assert read(out / "plan.json") == plan and read(out / "status.json") == status
    check("protect", "export", root, "--out", out, fail="fresh")
    assert result == read(out / "comparison.json")
    for number, arg in [(5, ["--last"]), (2, ["--row", 2]), (3, ["--time", "6e-07"])]:
        one = check("sample-" + str(number), "compare", root, *arg)
        assert one["rows"] == [number] and one["times_s"] == [result["times_s"][number - 1]]
        for part, group in zip(one["groups"], result["groups"]):
            assert part["points"] == [group["points"][number - 1]]
    check("absent-time", "compare", root, "--time", "0.3", fail="printed")
    entries = list(csv.DictReader((out / "observations.csv").open()))
    summaries = list(csv.DictReader((out / "summary.csv").open()))
    slopes = list(csv.DictReader((out / "sensitivity.csv").open()))
    figure = ET.parse(out / "comparison.svg")
    dots = [d.attrib for d in figure.iter() if "data-row" in d.attrib]
    assert len(entries) == 45 and len(summaries) == len(dots) == 15 and len(slopes) == 5
    assert len([d for d in figure.iter() if "data-sem" in d.attrib]) == 15
    text = " ".join(figure.getroot().itertext())
    assert all(s in text for s in ("Time (s)", "Copies", "SEM", "n = 3", "offRatekb", "s^-1", "A(c)"))
    for i, group in enumerate(result["groups"]):
        files = []
        for j, obs in enumerate(group["observations"]):
            seed = 123 + 3*i + j
            assert obs["seed"] == seed and obs["task"] == f"c{i+1:03}-r{j+1:03}"
            task = selected(status, obs["task"])
            parts = [root / s for s in obs["sources"]]
            path = parts[-1]
            if seed == 123:
                assert len(parts) == 2 and len(task["attempts"]) == 3
                path = log / "joined.csv"
                path.write_bytes(control("join", data, "join", "counts", *parts))
                replay = root / task["attempts"][-1]["directory"] / "DATA"
                assert path.read_bytes() == (replay / name).read_bytes()
            else:
                assert len(parts) == 1
            files.append(path)
            saved = list(csv.DictReader(path.open()))
            raw = [row for row in entries if row["task"] == obs["task"]]
            assert obs["counts"] == [int(r["A(c)"]) for r in saved] == [int(r["count"]) for r in raw]
            assert [r["time_s"] for r in raw] == result["times_s"]
            assert all(int(r["seed"]) == seed for r in raw)
            if "--controls" in sys.argv:
                # Same staged sources, a direct CLI invocation without the manager.
                deck = parts[0].parent.parent
                direct = Path(f"control-{seed}")
                control(f"direct-{seed}", cli, "run", deck / "model.inp",
                        "-c", deck / "coords.txt", "-s", seed, "--out", direct)
                assert (direct / name).read_bytes() == path.read_bytes(), seed
                for item in ("restart.rsdat", "final_coords.xyz"):
                    assert (direct / item).read_bytes() == (parts[-1].parent / item).read_bytes(), (seed, item)
        oracle = json.loads(control("ensemble-" + str(i), data, "ensemble", "--json",
                                    "--column", "A(c)", *files))
        assert len(oracle) == len(group["points"]) == 5
        for k, point in enumerate(group["points"]):
            other = oracle[k]
            assert other["n"] == 3 and other["column"] == "A(c)"
            assert other["time_s"] == float(result["times_s"][k])
            assert [point[x] for x in ("mean", "sd", "sem")] == [other[x] for x in ("mean", "sample_sd", "sem")]
            b = result["groups"][1]["points"][k]["mean"]
            d = point["mean"] - b
            assert point["difference"] == d and point["percent"] == (100*d/b if b else None)
            summary = summaries[5*i+k]
            dot = dots[5*i+k]
            assert summary["condition"] == group["name"] and int(summary["n"]) == 3
            assert summary["time_s"] == dot["data-x"] == result["times_s"][k]
            assert float(dot["data-y"]) == point["mean"]
            for key in ("mean", "sd", "sem", "difference", "percent"):
                assert float(summary[key]) == point[key]
    assert result["local_slope"]["unit"] == "copies / (s^-1)"
    for i, record in enumerate(slopes):
        hi, lo = [result["groups"][j]["points"][i]["mean"] for j in (2, 0)]
        assert float(record["local_slope"]) == result["local_slope"]["values"][i] == (hi-lo)/1e9
    print("Three conditions, 9 trajectories, 45 raw observations, 15 ensemble rows and 5 local slopes verified.")
    if "--controls" in sys.argv:
        print("All nine direct count files, final coordinates and native checkpoints agree byte for byte.")
        serial = check("sequential", "run", "plan.json", "--out", "sequential", "--jobs", 1)
        assert [t["seed"] for t in serial["tasks"]] == list(range(123, 132))
        second = check("sequential-stats", "compare", "sequential")
        for doc in [second, result]:
            for group in doc["groups"]:
                for obs in group["observations"]:
                    del obs["sources"]
        assert result == second
        print("Sequential and concurrent identity-to-seed assignments and summaries agree.")
    # Omit a final receipt when copying. The prior job tree stays intact.
    def omit(directory, names):
        return ["result.json"] if Path(directory).parts[-2:] == ("c001-r002", "attempt-1") else []
    shutil.copytree(root, "interrupted", ignore=omit)
    assert states(check("interrupted", "status", "interrupted"))["c001-r002"] == "interrupted"
    check("manual-review", "retry", "interrupted", "--task", "c001-r002", fail="confirm-stopped")
    check("incomplete", "compare", "interrupted", fail="incomplete")
    partial = check("descriptive", "compare", "interrupted", "--partial")
    assert not partial["complete"] and not partial["local_slope"]["values"]
    assert partial["groups"][0]["n"] == 2 and partial["groups"][0]["excluded"] == [
        {"task": "c001-r002", "reason": "interrupted"}]
    assert all(p["difference"] is None for g in partial["groups"] for p in g["points"])
    print("Lost receipt remains interrupted. Unreviewed retry and contrasts rejected. No imputation.")


if __name__ == "__main__":
    verify()
