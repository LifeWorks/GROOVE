"""Compare a candidate serial installation with the last supported major upgrade source.

Use completely separate work directories, the pinned model, and the actual programs.
The subprocess calls belong in a compute allocation on Kodiak.
"""
import csv
from decimal import Decimal
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "rust/reports/studio09/delivery/python.json"
EXPECTED = json.loads(SOURCE.read_bytes())
RECORD = {
    "index", "status", "directory", "command", "stream", "seed", "effective_seed",
    "initial_seed", "checkpoint", "profile", "job_id", "limit", "environment_keys",
    "started_unix", "elapsed_s", "exit", "error", "log", "groove_version",
}
MODEL = {"input", "coordinates", "optimized", "files", "molecules", "reactions", "last_iteration", "step_us"}
DOCTOR = {"version", "platform", "executable", "serial", "studio_route", "programs", "python",
          "mpi_launcher_version", "display_variable", "advice"}


def exercise(command, directory, version, old):
    directory.mkdir()
    command = command.resolve(strict=True)
    empty = directory / "empty"
    empty.mkdir()
    env = dict(os.environ, PATH=str(empty), GROOVE_PYTHON=str(empty / "absent"))
    for key in ("DISPLAY", "WAYLAND_DISPLAY"):
        env.pop(key, None)

    def run(*args, code=0):
        out = subprocess.run([command, *args], env=env, cwd=directory, timeout=40, capture_output=True)
        if out.returncode != code:
            raise AssertionError((args, out.returncode, out.stderr.decode(errors="replace")))
        if code:
            assert out.stderr.strip()
        return out.stdout

    def read(*args):
        return json.loads(run(*args))

    assert run("--version").strip().decode() == "groove " + version
    before = list(directory.iterdir())
    report = read("doctor", "--json")
    assert before == list(directory.iterdir())
    assert DOCTOR <= report.keys() and report["serial"] and report["version"] == version
    assert report["python"]["version"] is None
    if not old:
        assert "package_revision" in report
        assert report["package_revision"] == (sys.argv[4] if len(sys.argv) == 5 else None)
    (directory / "doctor.json").write_text(json.dumps(report, indent=2) + "\n")
    summary = read("model", "unpack", SOURCE, "--out", "new project β")
    assert MODEL <= summary.keys() and summary["last_iteration"] == 4
    assert summary["files"] == sorted(EXPECTED["files"])
    if not old:
        assert read("model", "example", "--out", "copy") == summary
        run("model", "example", "--out", "copy", code=1)
        for name, contents in EXPECTED["files"].items():
            assert (directory / "copy" / name).read_bytes() == contents.encode()
    model = "new project β/model.inp"
    coords = "new project β/coords.txt"
    inventory = read("inspect", "--json", model)
    assert inventory == read("model", "show", "--json", model)
    assert inventory["kind"] == "inp" and {"fields", "reactions"} <= inventory.keys()
    run("check", model)
    run("check", "missing.inp", code=1)
    run("model", "unpack", SOURCE, "--out", "new project β", code=1)
    assert read("model", "pack", model, "-c", coords, "--out", "copy.json") == summary
    assert (directory / "copy.json").read_bytes() == SOURCE.read_bytes()
    invalid = dict(EXPECTED, format="groove-model/future")
    (directory / "future.json").write_text(json.dumps(invalid))
    run("model", "unpack", "future.json", "--out", "not-created", code=1)
    assert not (directory / "not-created").exists()
    run("batch", "start", model, "-c", coords, "--indices", "1,2", "--seeds", "0,4357",
        "--out", "duplicates", code=1)
    records = read("batch", "start", model, "-c", coords, "--seed", "123", "--out", "study")
    assert records == read("batch", "status", "study") and len(records) == 1
    item = records[0]
    assert RECORD <= item.keys() and item["status"] == "completed" and item["exit"] == 0
    assert item["effective_seed"] == 123 and item["groove_version"] == version
    assert item["stream"] == "seed" and item["checkpoint"] is None
    assert item == json.loads((directory / "study/1/run.json").read_bytes())
    data = Path("study/1/DATA")
    raw = data / "copy_numbers_time.dat"
    table = run("analyze", "counts", raw)
    assert table == run("export", "counts", raw)
    header, *rows = csv.reader(table.decode().splitlines())
    assert header == ["Time (s)", "A(c)", "A(q)", "A(c!1).A(q!1)"]
    assert [Decimal(r[0]) for r in rows] == [i*Decimal("3e-7") for i in range(5)]
    assert [int(r[1]) for r in rows] == [3, 2, 3, 2, 3]
    assert all(int(a)+int(b)==int(q)+int(b)==3 for _, a, q, b in rows)
    (directory / "counts.csv").write_bytes(table)
    parsed = {"summary":summary, "inventory":inventory, "batch_fields":sorted(item), "header":header}
    (directory / "interfaces.json").write_text(json.dumps(parsed, indent=2) + "\n")
    return parsed, table, directory / data


def main():
    assert os.getenv("PBS_JOBID") and __debug__
    old, new, output = (Path(p).resolve() for p in sys.argv[1:4])
    left, counts, original = exercise(old, output / "previous", "1.1.0", True)
    right, current, candidate = exercise(new, output / "candidate", "1.2.0", False)
    assert left == right and counts == current
    names = {p.relative_to(original) for p in original.rglob("*") if p.is_file()}
    assert names == {p.relative_to(candidate) for p in candidate.rglob("*") if p.is_file()}
    for name in sorted(names):
        assert (original / name).read_bytes() == (candidate / name).read_bytes(), name
    print("PASS 1.0 to 1.1 CLI and JSON, error exits, rejected duplicate streams, exact CSV and",len(names),"run files")


if __name__ == "__main__":
    main()
