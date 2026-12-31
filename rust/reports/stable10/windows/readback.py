"""Issue 730. Check the existing preview with the original CLI and scientific assertions."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

BUILD = "1820bcf9a368aedaa2b65562fa4afd32ddc14c53"
ARCHIVE = "baa7d10df9e43c404c987414714603c62da10fbff2e4010194236dc0d34462bc"
ORIGIN = "52889875456"
ROOT = Path(__file__).resolve().parents[4]
TOOLS = ROOT / "rust/tools"
OUT = ROOT / "windows-evidence"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(source):
    data = json.loads((source / "native.json").read_bytes())
    assert data["revision"] == BUILD and str(data["run"]) == ORIGIN
    assert data["label"] == "windows-2025" and not data["checks"]["interaction"]["passed"]
    item = source / f"groove-studio-preview-1.0.0-{BUILD[:12]}-windows-x86_64.zip"
    assert digest(item) == ARCHIVE == data["archive"]["sha256"]
    receipt = dict(product=BUILD, original_run=ORIGIN, preview=item.name, sha256=ARCHIVE,
                   controller=os.environ["GITHUB_SHA"], run=os.environ["GITHUB_RUN_ID"],
                   image=os.environ.get("ImageVersion"), calibration=False, interaction=False)

    def save():
        (OUT / "result.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")

    save()
    with TemporaryDirectory(prefix="Studio readback β ") as parent:
        prefix = Path(parent) / "GROOVE"
        work = prefix.parent / "first run β"
        with ZipFile(item) as archive:
            archive.extractall(parent)
        for line in (prefix / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
            expected, name = line.split("  ", 1)
            assert digest(prefix / name) == expected
        for name, manifest in data["programs"].items():
            assert digest(prefix / "bin" / (name + ".exe")) == manifest["sha256"]
        driver = TOOLS / "studio_first.py"
        with (OUT / "example.log").open("wb") as log:
            subprocess.run([sys.executable, "-IB", driver, "example", prefix / "bin/groove.exe", work],
                           cwd=prefix, stdout=log, stderr=subprocess.STDOUT, check=True)
        reference = work / "reference/copy_numbers_time.dat"
        assert digest(reference) == digest(source / "first-counts.csv")
        shutil.copy2(reference, OUT / "first-counts.csv")
        receipt["cli_counts"] = digest(reference)
        save()
        print("PASS original archive, program digests and original Windows CLI data", flush=True)
        try:
            with (OUT / "interaction.log").open("wb") as log:
                result = subprocess.run([sys.executable, "-IB", driver,
                                         prefix / "bin/groove-studio.exe", "unused"],
                                        cwd=work, stdout=log, stderr=subprocess.STDOUT, timeout=128)
            text = (OUT / "interaction.log").read_text(encoding="utf-8", errors="replace")
            print(text, flush=True)
            receipt["calibration"] = "PASS independent control received Ctrl+I" in text
            receipt["exit"] = result.returncode
            save()
            result.check_returncode()
            assert receipt["calibration"] and "PASS first project using installed windows and 20 CLI-matched files" in text
            assert "PASS source file identity and distinct same-name CLI copy" in text
            assert "PASS five exact A(c) values and times" in text
            receipt["same_file"] = True
            receipt["interaction"] = True
            save()
        finally:
            for path in ("window.log", "screens", "workspace/export-001", "workspace/runs-001/1/run.json"):
                found = work / path
                if found.is_dir():
                    shutil.copytree(found, OUT / found.name)
                elif found.is_file():
                    shutil.copy2(found, OUT / found.name)


if __name__ == "__main__":
    assert __debug__ and os.environ["GITHUB_ACTIONS"] == "true"
    assert os.environ["RUNNER_OS"] == "Windows" and os.environ["GITHUB_REPOSITORY"] == "LifeWorks/GROOVE"
    OUT.mkdir()
    subprocess.run([sys.executable, "-m", "pip", "freeze"], stdout=(OUT / "requirements.txt").open("wb"),
                   check=True)
    check(ROOT / "original")
