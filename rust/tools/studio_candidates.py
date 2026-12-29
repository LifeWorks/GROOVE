"""Stage verified PBS files and native wheels without any registry or publishing steps."""
from argparse import ArgumentParser
import csv
import hashlib
import json
from pathlib import Path
import re
import shutil


HOSTS = {
    "ubuntu-24.04-arm": "linux-arm64",
    "windows-2025": "windows-x86_64",
    "macos-15": "darwin-arm64",
    "macos-26-intel": "darwin-x86_64",
}


def require(value, message):
    if not value:
        raise ValueError(message)


def digest(path):
    hasher = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            hasher.update(block)
    return hasher.hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def hosted(root, run, revision):
    status = load(root / f"{run}-status.json")
    require(status["url"] == f"https://github.com/LifeWorks/GROOVE/actions/runs/{run}"
            and status["headSha"] == revision and status["status"] == "completed", "Wrong run")
    expected = {f"wheel ({name})" for name in HOSTS}
    require({j["name"] for j in status["jobs"]} == expected and
            len(status["jobs"]) == len(expected), "Incomplete runner inventory")
    downloaded = root / f"platform-final-{run}"
    for runner, host in HOSTS.items():
        job, = [j for j in status["jobs"] if j["name"] == f"wheel ({runner})"]
        job_id = str(job["databaseId"])
        if job["conclusion"] == "cancelled":
            # A missing machine can only be recorded against explicit service evidence.
            meta = load(root / f"job-{job_id}.json")
            notes = load(root / f"job-{job_id}-annotations.json")
            require(str(meta["run_id"]) == run and meta["head_sha"] == revision
                    and runner in meta["labels"] and meta["conclusion"] == "cancelled"
                    and not meta["runner_id"] and not job["steps"]
                    and any("not acquired by Runner" in n["message"] for n in notes),
                    f"Unexplained cancellation on {host}")
            print(f"UNAVAILABLE {host}, run {run}, job {job_id}, no assignment")
            continue
        require(job["conclusion"] == "success", f"Failed native check on {host}")
        folder, = downloaded.glob(f"studio-{runner}-[0-9]*")
        build = load(folder / "build.json")
        require(build["revision"] == revision and build["host"] == host and build["label"] == runner
                and str(build["run"]) == run and folder.name.endswith("-" + str(build["attempt"])),
                f"Build identity mismatch for {host}")
        native = load(folder / "native.json")
        require(native["revision"] == revision and str(native["run"]) == run
                and native["label"] == runner, f"Incorrect native identity for {runner}")
        for key in ("cli", "studio", "groove", "nerdss-data", "groove-studio", "model", "handoff"):
            require(native["checks"][key]["passed"], f"Missing {key} for {runner}")
        print("DISPLAY", runner, native["checks"]["display"])
        wheel, = folder.glob("*.whl")
        sha = digest(wheel)
        require((folder / "SHA256SUMS").read_text().strip() == f"{sha}  {wheel.name}"
                and wheel.name.startswith("groove_nerdss-0.7.0-cp310-abi3-"), wheel.name)
        tests = [load(p) for p in sorted(folder.glob("python-*.json"))]
        require(len(tests) == 2 and {r["interpreter"].rsplit(".", 1)[0] for r in tests}
                == {"3.12", "3.15"}, f"Missing interpreter on {host}")
        for result in tests:
            require(result["passed"] is True and result["host"] == host and result["sha256"] == sha
                    and result["wheel"] == wheel.name, f"Missing readback for {wheel.name}")
        if host == "windows-x86_64":
            check = (folder / "powershell.log").read_text(encoding="utf-8")
            require("PASS PowerShell" in check, "PowerShell example was not verified")
        yield wheel, f"Actions-{run}-{job_id}", host, sha


def stage(args):
    src = args.local / "packages"
    revision = args.revision
    require(re.fullmatch("[0-9a-f]{40}", revision) and args.run.isdigit(), "Expected revision and run ID")
    require((args.local / "revision.txt").read_text().strip() == revision, "Wrong PBS source")
    manifest = {name: sha for sha, name in
                (line.split() for line in (src / "SHA256SUMS").read_text().splitlines())}
    with (args.local / "artifacts.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    require(len(rows) == len(manifest) == 8 and {r["file"] for r in rows} == manifest.keys(),
            "Incomplete local set")
    items = []
    for row in rows:
        item = src / row["file"]
        require(item.name == row["file"] and row["revision"] == revision
                and int(row["bytes"]) == item.stat().st_size and digest(item) == manifest[item.name],
                f"Local artifact mismatch for {item}")
        target = "source" if item.name.startswith(("groove-python-", "groove-parallel-",
                                                   "groove-studio-source-")) else "linux-x86_64"
        items.append((item, row["job"], target, manifest[item.name]))
    items.extend(hosted(args.evidence, args.run, revision))
    packages = args.output / "packages"
    packages.mkdir()
    with (args.output / "inventory.tsv").open("x") as stream, (packages / "SHA256SUMS").open("x") as sums:
        table = csv.writer(stream, delimiter="\t", lineterminator="\n")
        table.writerow(["file", "source", "target", "bytes", "sha256", "revision"])
        for item, job, target, sha in sorted(items, key=lambda entry: entry[0].name):
            dest = packages / item.name
            require(not dest.exists(), f"Duplicate artifact {item.name}")
            shutil.copyfile(item, dest)
            require(digest(dest) == sha, f"Readback failed for {item.name}")
            table.writerow([item.name, job, target, dest.stat().st_size, sha, revision])
            print(sha, item.name, sep="  ", file=sums)
    print(f"PASS {len(items)} artifacts with per-platform readback records from {revision}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    for name in ["local", "evidence", "output"]:
        parser.add_argument(name, type=Path)
    parser.add_argument("revision")
    parser.add_argument("run")
    stage(parser.parse_args())
