"""Limited installed startup evidence on the same non-Kodiak host as the wheel."""
from pathlib import Path
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
TREE = ROOT / "platform-source"
OUT = ROOT / "platform-evidence"
BUILD = json.loads((OUT / "build.json").read_bytes())
assert BUILD["revision"] == os.environ["GITHUB_SHA"] and BUILD["label"] == os.environ["STUDIO_RUNNER"]
state = dict(revision=BUILD["revision"], run=BUILD["run"], label=BUILD["label"],
             platform=platform.platform(), machine=platform.machine(), checks={})


def record():
    (OUT / "native.json").write_text(json.dumps(state, indent=2) + "\n", encoding="utf-8")


def run(name, command, folder, expect=None, display=False):
    """A missing graphics backend is a separate result from a usable wheel and CLI."""
    print(*command, flush=True)
    try:
        result = subprocess.run(command, cwd=folder, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                timeout=40 if display else 900)
        data = result.stdout
        code = result.returncode
    except subprocess.TimeoutExpired as error:
        data = (error.stdout or b"") + b"\nTimed out\n"
        code = 124
    log = OUT / ("native-" + name + ".log")
    log.write_bytes(data)
    print(data.decode("utf-8", errors="replace")[-2500:], flush=True)
    passed = code == 0 and (expect is None or expect.encode() in data)
    state["checks"][name] = dict(exit=code, passed=passed, log=log.name)
    record()
    if not passed:
        if display:
            print("::warning::The native window was not verified. See native-display.log.")
        else:
            raise SystemExit(f"Native check failed at {name} with status {code}")


record()
run("cli", ["cargo", "build", "--locked", "--release", "--bin", "groove", "--bin", "nerdss-data"], TREE)
run("studio", ["cargo", "build", "--locked", "--release", "--bin", "groove-studio"], TREE / "rust/studio")
with tempfile.TemporaryDirectory(prefix="GROOVE Studio β ") as parent:
    install = Path(parent)
    staged = install / "bin"
    staged.mkdir()
    state["programs"] = {}
    for name in ("groove", "nerdss-data", "groove-studio"):
        root = TREE / "rust/studio" if name == "groove-studio" else TREE
        target = name + (".exe" if sys.platform == "win32" else "")
        tool = staged / target
        shutil.copy2(root / "target/release" / target, tool)
        state["programs"][name] = dict(sha256=hashlib.sha256(tool.read_bytes()).hexdigest(),
                                       bytes=tool.stat().st_size)
        run(name, [tool, "--version"], install, name + " 0.8.0")
    cli = staged / ("groove.exe" if sys.platform == "win32" else "groove")
    shutil.copytree(TREE / "rust/tests/fixtures/sites/replay", install / "examples/replay")
    run("model", [cli, "check", "examples/replay/model.inp"], install)
    run("handoff", [cli, "studio", "--native", "--version"], install, "groove-studio 0.8.0")
    env = []
    if sys.platform.startswith("linux") and shutil.which("xvfb-run"):
        env = ["xvfb-run", "-a", "-s", "-screen 0 1440x920x24 +extension GLX"]
        os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
        if os.environ.get("STUDIO_XKB"):
            libraries = [os.environ["STUDIO_XKB"], os.environ.get("LD_LIBRARY_PATH")]
            os.environ["LD_LIBRARY_PATH"] = os.pathsep.join(filter(None, libraries))
    run("display", [*env, cli, "studio", "--native", "--check-display"],
        install, "GROOVE Studio display ready", display=True)
print("Finished limited native startup checks. The display result is in native.json.")
