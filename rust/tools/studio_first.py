"""Drive the real first project on an isolated X display or a hosted Windows session."""
import csv
from decimal import Decimal
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

TOOLS = Path(__file__).resolve().parent
COMMON = TOOLS.parent / "pbs"


def compare_counts(data):
    with data.open(encoding="utf-8", newline="") as stream:
        rows = csv.reader(stream)
        assert next(rows) == ["Time (s)", "A(c)", "A(q)", "A(c!1).A(q!1)"]
        values = [(Decimal(t), int(c), int(q), int(pair)) for t, c, q, pair in rows]
    assert values == [(i * Decimal("3e-7"), c, c, 3 - c)
                      for i, c in enumerate([3, 2, 3, 2, 3])]
    print("PASS exact times, both site counts and complexes", flush=True)


def first_project(cli, workspace):
    """Check the identical five-frame fixture on each native platform."""
    workspace.mkdir()
    summary = subprocess.check_output([cli, "model", "example", "--out", "cli"], cwd=workspace)
    expected = json.loads((TOOLS.parent / "src/workflow/example.json").read_bytes())
    for name, content in expected["files"].items():
        assert (workspace / "cli" / name).read_bytes() == content.encode("utf-8")
    subprocess.run([cli, "run", "cli/model.inp", "-c", "cli/coords.txt", "-s", "123",
                    "--out", "reference"], check=True, cwd=workspace)
    actual = workspace / "reference/copy_numbers_time.dat"
    compare_counts(actual)
    assert (workspace / "reference/restart.rsdat").is_file()
    return json.loads(summary)


def desktop(app, driver):
    """Use only the new application launched in a dedicated job display."""
    assert __debug__ and (os.getenv("GITHUB_ACTIONS") or os.getenv("PBS_JOBID"))
    windows = sys.platform == "win32"
    if windows:
        assert os.environ["RUNNER_OS"] == "Windows" and os.environ["GITHUB_ACTIONS"] == "true"
    else:
        assert os.environ.get("DISPLAY") and driver.is_file()
    (Path("existing")).mkdir()
    Path("existing/model.inp").write_bytes(b"Keep this file\n")
    Path("screens").mkdir()
    if windows:
        subprocess.run([sys.executable, "-IB", TOOLS / "windows_input.py", "calibrate"],
                       check=True, timeout=22)
    with open("window.log", "wb") as log:
        app_process = subprocess.Popen([app], stdout=log, stderr=subprocess.STDOUT,
                                       creationflags=subprocess.CREATE_NO_WINDOW if windows else 0)
        try:
            events = COMMON / "native_first.events"
            if windows:
                subprocess.run(["powershell.exe", "-NoLogo", "-NoProfile", "-NonInteractive",
                                "-STA", "-File", TOOLS / "windows_first.ps1",
                                str(app_process.pid), events, sys.executable], check=True, timeout=80)
            else:
                actions = events.read_bytes().splitlines(keepends=True)
                if not shutil.which("import"):
                    print("No ImageMagick capture tool, keeping actions and exported figures")
                    actions = [line for line in actions if not line.startswith(b"shot ")]
                subprocess.run([driver], check=True, input=b"".join(actions), timeout=50)
            assert app_process.wait(timeout=10) == 0
        finally:
            if app_process.poll() is None:
                app_process.kill()
                app_process.wait()
    assert list(Path("existing").iterdir()) == [Path("existing/model.inp")]
    assert Path("existing/model.inp").read_bytes() == b"Keep this file\n"
    for name in ("model.inp", "A.mol", "coords.txt"):
        assert (Path("cli") / name).read_bytes() == (Path("workspace") / name).read_bytes()
    actual, reference = Path("workspace/runs-001/1/DATA"), Path("reference")
    def files(base):
        return {p.relative_to(base) for p in base.rglob("*") if p.is_file()}
    assert files(actual) == files(reference) and files(actual)
    for file in files(actual):
        assert (actual / file).read_bytes() == (reference / file).read_bytes(), file
    subprocess.run([sys.executable, "-IB", COMMON / "native_first.py"], check=True)
    print("PASS first project using installed windows and", len(files(actual)), "CLI-matched files")


if __name__ == "__main__":
    if sys.argv[1] == "example":
        cli, work = map(Path, sys.argv[2:])
        print(json.dumps(first_project(cli, work)))
    else:
        desktop(*map(Path, sys.argv[1:]))
