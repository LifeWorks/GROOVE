"""Build one platform wheel, then reuse that wheel for a second native interpreter."""
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "platform-evidence"
TREE = ROOT / "platform-source"


def run(name, argv, cwd=ROOT):
    print("Running", *argv, flush=True)
    with (OUT / f"{name}.log").open("wb") as stream:
        result = subprocess.run(argv, cwd=cwd, stdout=stream, stderr=subprocess.STDOUT)
    # Redirected isolated Windows interpreters can have a CP1252 text stream.
    # Preserve the exact tool output and propagate the original exit code.
    with (OUT / f"{name}.log").open("rb") as stream:
        shutil.copyfileobj(stream, sys.stdout.buffer)
    sys.stdout.buffer.flush()
    result.check_returncode()


def build(host):
    """Export only the revision's tracked inputs and materialize the two source links."""
    rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    assert rev == os.environ["GITHUB_SHA"]
    archive = subprocess.check_output(["git", "archive", "--format=zip", rev, "Cargo.toml",
        "Cargo.lock", "LICENSE", "gui.py", "rust/Cargo.toml", "rust/src", "rust/python", "rust/studio",
        "rust/tests/fixtures/io05", "rust/tests/fixtures/sites/replay", "docs/examples/analysis.ipynb",
        "docs/migration-examples", "docs/python-installation.md"],
        cwd=ROOT)
    TREE.mkdir()
    with ZipFile(io.BytesIO(archive)) as package:
        package.extractall(TREE)
    for original, target in [("LICENSE", "rust/python/LICENSE"),
                             ("gui.py", "rust/python/python/groove/_tk.py")]:
        shutil.copyfile(TREE / original, TREE / target)
    OUT.mkdir()
    versions = dict(revision=rev, host=host, python=platform.python_version(),
                    os=platform.platform(), machine=platform.machine(),
                    run=os.environ["GITHUB_RUN_ID"], attempt=os.environ["GITHUB_RUN_ATTEMPT"],
                    image=os.environ.get("ImageVersion"), label=os.environ["STUDIO_RUNNER"])
    (OUT / "build.json").write_text(json.dumps(versions, indent=2) + "\n", encoding="utf-8")
    print(versions, flush=True)
    run("rustc", ["rustc", "-vV"])
    run("frontend", [sys.executable, "-Im", "pip", "install", "--only-binary=:all:",
                     "--disable-pip-version-check", "maturin==1.17.3"])
    run("build-tools", [sys.executable, "-Im", "pip", "freeze", "--all"])
    run("maturin", ["maturin", "build", "--locked", "--release", "--interpreter",
                    sys.executable, "--out", OUT], TREE / "rust/python")
    wheel, = OUT.glob("*.whl")
    digest = hashlib.sha256(wheel.read_bytes()).hexdigest()
    (OUT / "SHA256SUMS").write_bytes(f"{digest}  {wheel.name}\n".encode("ascii"))


def windows_guide():
    """Run the documented PowerShell installation with the qualified Windows wheel."""
    packages = ROOT / "packages"
    packages.mkdir()
    wheel, = OUT.glob("*.whl")
    shutil.copyfile(wheel, packages / wheel.name)
    page = (TREE / "docs/python-installation.md").read_text(encoding="utf-8")
    commands, = re.findall(r"^```powershell\n(.+?)^```$", page, flags=re.M | re.S)
    lines = ["$ErrorActionPreference = 'Stop'"]
    for command in commands.splitlines():
        lines.append(command)
        if command.startswith(("python ", "& ")):
            lines.append("if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }")
    lines.append("Write-Output 'PASS PowerShell guide'")
    run("powershell", ["pwsh", "-NoLogo", "-NoProfile", "-NonInteractive",
                       "-Command", "\n".join(lines)], TREE)
    output = (OUT / "powershell.log").read_text(encoding="utf-8").splitlines()
    assert "0.8.0" in output and output[-1] == "PASS PowerShell guide"
    report = json.loads(output[-2])
    assert not report["written"] and report["changed"] == 3 and len(report["files"]) == 3


def check(host):
    wheel, = OUT.glob("*.whl")
    digest = hashlib.sha256(wheel.read_bytes()).hexdigest()
    assert (OUT / "SHA256SUMS").read_text().strip() == f"{digest}  {wheel.name}"
    label = "python-" + platform.python_version()
    run(label, [sys.executable, "-IB", TREE / "rust/python/tests/wheel_smoke.py", wheel, host])
    result = json.loads((OUT / f"{label}.log").read_text(encoding="utf-8").splitlines()[-1])
    assert result["passed"] and result["sha256"] == digest and result["host"] == host
    (OUT / f"{label}.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    action, runner = sys.argv[1:]
    machine = {"macos-15": "darwin-arm64", "macos-26-intel": "darwin-x86_64",
               "windows-2025": "windows-x86_64", "ubuntu-24.04-arm": "linux-arm64"}[runner]
    if action == "build":
        build(machine)
    elif action != "check":
        raise SystemExit("expected build or check")
    check(machine)
    if action == "build" and machine == "windows-x86_64":
        windows_guide()
