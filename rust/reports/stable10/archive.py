"""Create a private local handoff directory from an accepted PBS collection.

Keep the physical build jobs alongside any carried-forward Actions job IDs.
The only inputs are the Git checkout and the recorded job and download folders.
"""
import csv
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
from zipfile import ZipFile


BUILD = "1820bcf9a368aedaa2b65562fa4afd32ddc14c53"
RUN = 52889875456
PBS = Path("target/pbs")
CACHE = Path("target/verify10")
REPORT = Path("rust/reports/stable10")
OUT = Path(sys.argv[1])
SOURCE = PBS / sys.argv[2]
ROOT = CACHE / "release-100"
HOSTS = {
    "ubuntu-24.04-arm": "linux-arm64",
    "windows-2025": "windows-x86_64",
    "macos-26-intel": "darwin-x86_64",
    "macos-15": "darwin-arm64",
}


def digest(file):
    sha = hashlib.sha256()
    with file.open("rb") as stream:
        for data in iter(lambda: stream.read(1024*1024), b""):
            sha.update(data)
    return sha.hexdigest()


def read(file):
    return json.loads(file.read_bytes())


def rows(file):
    with file.open(newline="", encoding="utf-8") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def physical_jobs():
    assignments = {}
    latest = read(CACHE / f"{RUN}-status.json")
    assert latest["headSha"] == BUILD and latest["status"] == "completed" and latest["attempt"] == 2
    actual = {row["name"]:row for row in latest["jobs"]}
    for attempt in (1,2):
        receipt = read(CACHE / f"{RUN}-attempt-{attempt}-jobs.json")
        for meta in receipt["jobs"]:
            label = meta["name"]
            assert meta["run_id"] == RUN and meta["head_sha"] == BUILD
            assert meta["run_attempt"] == attempt and meta["status"] == "completed"
            if label == "arm-display":
                assert meta["conclusion"] == "skipped" and not meta["steps"]
                continue
            assert len(meta["labels"]) == 1 and meta["labels"][0] in HOSTS
            host = meta["labels"][0]
            assert label == f"wheel ({host})"
            if attempt == 2:
                assert actual[label]["databaseId"] == meta["id"]
                assert actual[label]["conclusion"] == meta["conclusion"]
            if meta["conclusion"] == "cancelled":
                notes = read(CACHE / f"job-{meta['id']}-annotations.json")
                assert host == "macos-15" and not meta["runner_id"] and not meta["steps"]
                assert any("not acquired by Runner" in n["message"] for n in notes)
                print("UNASSIGNED", host, attempt, meta["id"])
                continue
            assert meta["conclusion"] == "success" and meta["runner_id"]
            if host not in assignments:
                assignments[host] = meta
            else:
                previous = assignments[host]
                assert previous["id"] != meta["id"] and attempt == 2
                for key in ("runner_id", "started_at", "completed_at", "head_sha"):
                    assert previous[key] == meta[key], (host,key)
    return assignments, actual


def uploads():
    assignments, latest = physical_jobs()
    artifacts = read(CACHE / f"{RUN}-artifacts.json")
    assert len(assignments) == len(artifacts)
    mapped = {}
    with (OUT/"platform-jobs.tsv").open("x", newline="") as stream:
        table = csv.writer(stream, delimiter="\t", lineterminator="\n")
        table.writerow(["target","source_attempt","physical_job","final_job","artifact","artifact_digest",
                        "started_at","completed_at","runner_id"])
        for runner, job in sorted(assignments.items()):
            host = HOSTS[runner]
            label = f"studio-{runner}-{job['run_attempt']}"
            item, = [r for r in artifacts if r["name"] == label]
            folder = CACHE / f"platform-final-{RUN}" / label
            assert item["workflow_run"]["head_sha"] == BUILD and item["workflow_run"]["id"] == RUN
            raw = CACHE / "hosted" / f"{item['id']}.zip"
            assert raw.stat().st_size == item["size_in_bytes"]
            assert "sha256:" + digest(raw) == item["digest"]
            with ZipFile(raw) as archive:
                contents = [e for e in archive.infolist() if not e.is_dir()]
                assert {e.filename for e in contents} == {
                    p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()}
                for entry in contents:
                    assert archive.read(entry) == (folder/entry.filename).read_bytes()
            build = read(folder / "build.json")
            assert build["host"] == host and build["revision"] == BUILD
            assert int(build["run"]) == RUN and int(build["attempt"]) == job["run_attempt"]
            published = REPORT / "platforms" / host
            for name in ("native.json", "build.json", *(p.name for p in folder.glob("python-*.json"))):
                assert read(folder/name) == read(published/name)
            assert (folder/"first-counts.csv").read_bytes() == (REPORT/"delivery/first/copy_numbers_time.csv").read_bytes()
            end = latest[job["name"]]["databaseId"]
            table.writerow([host, job["run_attempt"], job["id"], end, item["id"], item["digest"],
                            job["started_at"], job["completed_at"], job["runner_id"]])
            mapped[host] = (folder, f"Actions-{RUN}-{end}")
            print("PASS hosted ZIP, original build and final job, installed counts", host, job["id"], end)
    assert set(mapped) in (set(HOSTS.values()),set(HOSTS.values()) - {"darwin-arm64"})
    return mapped


def check_job(name, expected_stage):
    record, = [row for row in rows(REPORT/"jobs/index.tsv") if row["job"] == name]
    assert record["stage"] == expected_stage and record["exit"] == "0" and record["revision"] == BUILD
    source = PBS / name
    log = (source/"job.log").read_text(errors="replace")
    assert log.rstrip().endswith("exit=0") and BUILD in log
    assert re.search(r"^\s*Exit_status = 0$", (source/"scheduler.txt").read_text(), re.M)
    return record


def stage(mapping):
    check_job(SOURCE.name, "handoff")
    old = {r["file"]:r for r in rows(REPORT/"delivery/linux-artifacts.tsv")}
    assert len(old) == 8
    assert not ROOT.exists(), ROOT
    destination = OUT/"candidate"
    destination.mkdir()
    for group, inventory, sums in [("packages", "inventory.tsv","SHA256SUMS"),
                                   ("previews", "previews.tsv","preview-SHA256SUMS")]:
        records = rows(SOURCE/inventory)
        src = SOURCE/group
        paths = {r["file"] for r in records}
        assert len(paths) == len(records)
        assert paths | {"SHA256SUMS"} == {p.name for p in src.iterdir()}
        if group == "packages":
            assert len(paths) == 8 + len(mapping) and set(old) <= paths
            assert len([name for name in paths if name.endswith(".whl")]) == 1 + len(mapping)
        else:
            assert len(paths) == 2 and {r["target"] for r in records} == {"linux-arm64","windows-x86_64"}
            assert all(name.startswith("groove-studio-preview-1.0.0-") for name in paths)
        dest = destination/group
        dest.mkdir()
        shutil.copyfile(SOURCE/inventory, destination/inventory)
        shutil.copyfile(src/"SHA256SUMS", dest/sums)
        found = {}
        for row in records:
            target, name = row["target"], row["file"]
            assert Path(name).name == name and row["revision"] == BUILD
            if name in old:
                assert old[name]["job"] == row["source"] and row["bytes"] == old[name]["bytes"]
                assert row["source"] in {"381764.bcm11","381768.bcm11","381770.bcm11","381771.bcm11",
                                         "381772.bcm11","381773.bcm11"}
                original = PBS/"381812.bcm11/packages"/name
            else:
                folder, job = mapping[target]
                assert row["source"] == job
                original = folder/name
                if group == "packages":
                    assert name.endswith(".whl")
                elif target == "windows-x86_64":
                    final = read(REPORT/"windows/52892693038/result.json")
                    assert final["interaction"] and final["same_file"] and final["sha256"] == row["sha256"]
                else:
                    assert read(folder/"native.json")["checks"]["interaction"]["passed"]
            assert digest(original) == row["sha256"] and original.stat().st_size == int(row["bytes"])
            shutil.copyfile(src/name,dest/name)
            assert (dest/name).stat().st_size == int(row["bytes"])
            found[name] = row["sha256"]
        assert (dest/sums).read_text().splitlines() == [
            f"{checksum}  {name}" for name,checksum in sorted(found.items())]
        subprocess.run(["sha256sum","--strict","--check",sums], cwd=dest, check=True)
        print("PASS private", group, len(paths), "files,", sum(int(r["bytes"]) for r in records),
              "bytes, manifest", digest(dest/sums))
    shutil.copyfile(OUT/"platform-jobs.tsv", destination/"platform-jobs.tsv")
    (destination/"BUILD.txt").write_text(f"GROOVE 1.0.0 candidate\nProduct {BUILD}\n"
                                       f"PBS collection 381812.bcm11\nPBS handoff {SOURCE.name}\n"
                                       f"Actions {RUN}\nIndependent archive check {OUT.name}\n"
                                       "Primary files in packages. Unsigned Windows and ARM Linux previews in previews.\n"
                                       "Keep the two checksum files separate. See rust/STABLE_RELEASE_ACCEPTANCE.md.\n")
    assert not ROOT.exists()
    destination.rename(ROOT)
    print("PASS verified local handoff", ROOT)


if __name__ == "__main__":
    assert __debug__ and re.fullmatch(r"\d+\.bcm11", SOURCE.name)
    stage(uploads())
