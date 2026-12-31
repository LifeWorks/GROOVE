"""Build, extract and probe an installed preview on the same host as the wheel."""
from pathlib import Path
import hashlib
import json
import os
import platform
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile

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
                                timeout=130 if name == "interaction" else (85 if display else 1400))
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
            print("::warning::The native window was not verified. See the corresponding native log.")
        else:
            raise SystemExit(f"Native check failed at {name} with status {code}")


    return passed


def digest(item):
    with item.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def package(root, features):
    """Keep the trial ZIP on the runner until the model and its window both open."""
    source = root / "preview"
    staged = source / "bin"
    staged.mkdir(parents=True)
    state["programs"] = {}
    windows = sys.platform == "win32"
    for name in ("groove", "nerdss-data", "groove-studio"):
        build = TREE / "rust/studio" if name == "groove-studio" else TREE
        target = name + (".exe" if windows else "")
        tool = staged / target
        shutil.copy2(build / "target/release" / target, tool)
        state["programs"][name] = dict(sha256=digest(tool), bytes=tool.stat().st_size)
    shutil.copytree(TREE / "rust/tests/fixtures/sites/replay", source / "examples/replay")
    shutil.copyfile(TREE / "LICENSE", source / "LICENSE")
    host, rev = BUILD["host"], BUILD["revision"]
    requirements = {
        "windows-x86_64": "Windows x64 with Direct3D 12. Use --renderer glow to request OpenGL.",
        "darwin-arm64": "Apple Silicon Mac with a graphical session and OpenGL.",
        "darwin-x86_64": "Intel Mac with a graphical session and OpenGL.",
        "linux-arm64": "64-bit ARM Linux with X11, XKB, XCB and OpenGL.",
    }[host]
    target = next(line.split()[1] for line in (OUT / "rustc.log").read_text().splitlines()
                  if line.startswith("host: "))
    (source / "BUILD.txt").write_text(
        f"GROOVE Studio 1.0.0\nSource revision {rev}\n{target}\nActions {BUILD['run']}\n{requirements}\n",
        encoding="utf-8")
    (source / "README.txt").write_text(
        "GROOVE Studio 1.0.0\n\nEvaluation build. This desktop preview is unsigned.\n"
        "Extract the folder, open groove-studio in bin, then choose Create example copy.\n"
        "Open Model > Geometry to inspect template sites. See docs/studio-model-projects.md.\n"
        "Keep your input files outside the installation. Linux x86-64 install commands in the\n"
        "shared manuals apply only to the Linux x86-64 tarball.\n\n"
        f"{requirements}\nNo Python, Qt, MPI or Rust installation is required for the native UI.\n"
        "Check BUILD.txt and licenses/index.tsv. The source and locks are available at\n"
        f"https://github.com/LifeWorks/GROOVE/tree/{rev}\n", encoding="utf-8")
    state["target"] = target
    meta = root / "dependencies.json"
    with meta.open("wb") as stream:
        subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1",
                        "--filter-platform", target, *features], cwd=TREE / "rust/studio",
                       check=True, stdout=stream)
    tools = ROOT / "rust/tools"
    run("notices", [sys.executable, "-IB", tools / "studio_notices.py", meta, source / "licenses"], ROOT)
    run("manual", [sys.executable, "-IB", tools / "package_guides.py",
                   "--desktop", "--prepare", rev, source], ROOT)
    files = sorted(f for f in source.rglob("*") if f.is_file())
    manifest = source / "SHA256SUMS"
    manifest.write_bytes("".join(f"{digest(f)}  {f.relative_to(source).as_posix()}\n"
                                 for f in files).encode("utf-8"))
    archive = root / f"groove-studio-preview-1.0.0-{rev[:12]}-{host}.zip"
    with ZipFile(archive, "x", compression=ZIP_DEFLATED) as payload:
        for f in [*files, manifest]:
            payload.write(f, Path("GROOVE") / f.relative_to(source))
    install = root / "fresh installation" / "GROOVE"
    with ZipFile(archive) as payload:
        payload.extractall(install.parent)
        if not windows:
            for tool in (install / "bin").iterdir():
                tool.chmod(payload.getinfo("GROOVE/bin/" + tool.name).external_attr >> 16 & 0o777)
    assert digest(manifest) == digest(install / "SHA256SUMS")
    for line in (install / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
        expected, path = line.split("  ", 1)
        assert digest(install / path) == expected, path
    state["archive"] = dict(name=archive.name, sha256=digest(archive), bytes=archive.stat().st_size,
                            files=len(files), retained=False)
    return install, archive


record()
features = ["--features", "wgpu"] if sys.platform == "win32" else []
run("cli", ["cargo", "build", "--locked", "--release", "--bin", "groove", "--bin", "nerdss-data"], TREE)
run("studio", ["cargo", "build", "--locked", "--release", "--bin", "groove-studio", *features],
    TREE / "rust/studio")
with tempfile.TemporaryDirectory(prefix="GROOVE Studio β ") as parent:
    install, archive = package(Path(parent), features)
    ext = ".exe" if sys.platform == "win32" else ""
    for name in state["programs"]:
        run(name, [install / "bin" / (name + ext), "--version"], install, name + " 1.0.0")
    cli = install / "bin" / ("groove" + ext)
    run("model", [cli, "check", "examples/replay/model.inp"], install)
    run("handoff", [cli, "studio", "--native", "--version"], install, "groove-studio 1.0.0")
    run("preferred", [cli, "studio", "--version"], install, "groove-studio 1.0.0")
    pack = Path(parent) / "portable model β.json"
    saved = Path(parent) / "restored β"
    run("pack", [cli, "model", "pack", "examples/replay/model.inp", "--coordinates",
                 "examples/replay/coords.txt", "--out", pack], install)
    run("summary", [cli, "model", "summary", pack], install)
    run("unpack", [cli, "model", "unpack", pack, "--out", saved], install)
    info = json.loads((OUT / "native-pack.log").read_bytes())
    for command in ("summary", "unpack"):
        assert info == json.loads((OUT / f"native-{command}.log").read_bytes())
    assert info["molecules"] == [{"name": "A", "copies": 3, "sites": 2}]
    for filename in ("model.inp", "A.mol", "coords.txt"):
        assert digest(saved / filename) == digest(install / "examples/replay" / filename)
    state["model_roundtrip"] = True
    demo = Path(parent) / "first run β"
    driver = ROOT / "rust/tools/studio_first.py"
    run("example", [sys.executable, "-IB", driver, "example", cli, demo],
        install, "PASS exact times, both site counts and complexes")
    shutil.copyfile(demo / "reference/copy_numbers_time.dat", OUT / "first-counts.csv")
    env = []
    if sys.platform.startswith("linux") and shutil.which("xvfb-run"):
        env = ["xvfb-run", "-a", "-s", "-screen 0 1440x920x24 +extension GLX"]
        os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
        if os.environ.get("STUDIO_XKB"):
            libraries = [os.environ["STUDIO_XKB"], os.environ.get("LD_LIBRARY_PATH")]
            os.environ["LD_LIBRARY_PATH"] = os.pathsep.join(filter(None, libraries))
    if run("display", [*env, cli, "studio", "--native", "--check-display"],
           install, "GROOVE Studio display ready", display=True):
        if run("geometry", [*env, cli, "studio", "--geometry", saved / "model.inp", "--check-display"],
               install, "GROOVE Studio display ready", display=True):
            log = (OUT / "native-geometry.log").read_bytes()
            assert b"Geometry | Site c" in log and b"2 sites" in log
            # Apple previews are tested in the runner only. Preserve the
            # build and frame receipts independently from binary distribution.
            if sys.platform != "darwin":
                x11 = TREE / "rust/studio/target/release/examples/x11_drive"
                if sys.platform.startswith("linux"):
                    run("xtest", ["cargo", "build", "--release", "--locked", "--example", "x11_drive"],
                        TREE / "rust/studio")
                app = install / "bin" / ("groove-studio" + ext)
                interactive = run("interaction", [*env, sys.executable, "-IB", driver, app, x11],
                                  demo, "PASS first project using installed windows", display=True)
                # Preserve the evidence even on runners that lack a foreground input session.
                for relative in ("window.log", "screens", "workspace/export-001",
                                 "workspace/runs-001/1/run.json"):
                    evidence = demo / relative
                    if evidence.is_dir():
                        shutil.copytree(evidence, OUT / evidence.name)
                    elif evidence.is_file():
                        shutil.copyfile(evidence, OUT / evidence.name)
                if not interactive:
                    state["archive"]["scope"] = "Display and CLI only. No confirmed input session."
                shutil.copyfile(archive, OUT / archive.name)
                state["archive"]["retained"] = True
            else:
                state["archive"]["scope"] = "Installed in runner only"
            record()
print("Finished limited native window and model checks. See native.json.")
