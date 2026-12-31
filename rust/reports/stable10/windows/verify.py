"""Read the original Windows artifacts and verify the two controller-only readbacks."""
import csv
import hashlib
import json
from pathlib import Path, PureWindowsPath
import struct
import sys
from zipfile import ZipFile

ROOT = Path("target/verify10")
OUT = Path(sys.argv[1])
PRODUCT = "1820bcf9a368aedaa2b65562fa4afd32ddc14c53"
PARSER = "dc46ffda38f60c5806d2a58e5bc4143d1ef90264"
FOCUS = "8e4c1893f99ecaf6f5e2131959a9d19f952d62cc"
IDENTITY = "2173e21f1513d7917d79b632239cea43be4f5a6d"
ORIGINAL = 52889875456


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def verify_archive(run, commit, name, folder):
    record, = [item for item in load(ROOT / f"{run}-artifacts.json") if item["name"] == name]
    assert record["workflow_run"]["head_sha"] == commit and record["workflow_run"]["id"] == run
    raw = ROOT / "hosted" / f"{record['id']}.zip"
    assert raw.stat().st_size == record["size_in_bytes"]
    assert "sha256:" + sha(raw) == record["digest"]
    with ZipFile(raw) as artifact:
        entries = [entry for entry in artifact.infolist() if not entry.is_dir()]
        assert {p.relative_to(folder).as_posix() for p in folder.rglob("*") if p.is_file()} == {
            entry.filename for entry in entries}
        for entry in entries:
            assert artifact.read(entry) == (folder / entry.filename).read_bytes()
    print("PASS verified original upload", name, record["id"], len(entries), "files")
    return record["id"], record["digest"]


def readback(run, job, control, success):
    root = ROOT / f"verify-win-{run}-1"
    status = load(root / "status.json")
    assert status["databaseId"] == run and status["headSha"] == control and status["status"] == "completed"
    actual, = [step for step in status["jobs"] if step["conclusion"] != "skipped"]
    assert actual["name"] == "windows-first" and actual["databaseId"] == job
    assert status["conclusion"] == actual["conclusion"] == ("success" if success else "failure")
    folder = root / "files"
    upload, digest = verify_archive(run, control, "windows-first-1", folder)
    note = load(folder/"result.json")
    assert int(note["original_run"]) == ORIGINAL and note["product"] == PRODUCT
    assert int(note["run"]) == run and note["controller"] == control
    assert note["calibration"] and note["interaction"] is success and note["exit"] == (0 if success else 1)
    assert note["sha256"] == preview and note["cli_counts"] == sha(origin/"first-counts.csv")
    assert (folder/"first-counts.csv").read_bytes() == (origin/"first-counts.csv").read_bytes()
    log = (folder/"interaction.log").read_text(errors="replace")
    assert "PASS independent control received Ctrl+I" in log
    for title in ("Welcome", "Create example", "Check destination or input", "Checked", "Ready to start",
                  "Analysis | Ready"):
        assert "expect " + title in log
    assert {p.stem for p in (folder/"screens").glob("*.png")} == {
        "welcome", "new-project", "existing", "checked", "preview", "analysis", "export"}
    info = load(folder/"run.json")
    assert info["groove_version"] == "1.0.0" and info["effective_seed"] == 123
    assert info["status"] == "completed" and info["exit"] == 0
    export = folder/"export-001"
    meta = load(export/"provenance.json")
    assert meta["rows"] == 5 and meta["data_axis"] == "Time (s)" and meta["horizontal"] == "Time (µs)"
    assert meta["horizontal_scale"] == 1e6 and meta["csv_columns"] == ["A(c)"]
    assert PureWindowsPath(meta["inputs"][0]) == PureWindowsPath(info["directory"]) / "DATA/copy_numbers_time.dat"
    linux = Path("rust/reports/stable10/delivery/first")
    assert (folder/"first-counts.csv").read_bytes() == (linux/"copy_numbers_time.csv").read_bytes()
    assert (export/"counts.csv").read_bytes() == (linux/"counts.csv").read_bytes()
    assert "Time (µs)" in (export/"counts.svg").read_text(encoding="utf8")
    assert struct.unpack(">II", (export/"counts.png").read_bytes()[16:24]) == (1800,1129)
    if success:
        assert note["same_file"] and "distinct same-name CLI copy, resolved spelling equal False" in log
        assert "PASS first project using installed windows and 20 CLI-matched files" in log
        assert "PASS five exact A(c) values and times" in log
    else:
        assert "AssertionError" in log and 'Path(info["inputs"][0]).resolve() ==' in log
    return [run, job, control, upload, digest, status["conclusion"], preview]


if __name__ == "__main__":
    assert __debug__
    dispatch = load(ROOT / "52892026926.json")
    assert dispatch["head_sha"] == PARSER and dispatch["conclusion"] == "failure"
    assert load(ROOT / "52892026926-jobs.json")["total_count"] == 0
    print("PASS #731 original parsing failure with no jobs")
    origin = ROOT / "platform-final-52889875456/studio-windows-2025-1"
    upload, digest = verify_archive(ORIGINAL, PRODUCT, origin.name, origin)
    native = load(origin / "native.json")
    assert not native["checks"]["interaction"]["passed"] and native["checks"]["geometry"]["passed"]
    assert "Timeout on expect Create example" in (origin/"native-interaction.log").read_text()
    preview = sha(origin / native["archive"]["name"])
    assert preview == native["archive"]["sha256"]
    rows = [[ORIGINAL, 163739025422, PRODUCT, upload, digest, "success, interaction timeout", preview]]
    rows.append(readback(52892243349, 163746820113, FOCUS, False))
    print("PASS #730 independent Windows input, original timeout preserved")
    rows.append(readback(52892693038, 163748299455, IDENTITY, True))
    print("PASS #733 original spelling failure and successful file identity check on the same Windows preview")
    with (OUT/"windows.tsv").open("x", newline="") as table:
        writer = csv.writer(table, delimiter="\t", lineterminator="\n")
        writer.writerow(["run", "job", "controller", "artifact", "upload_digest", "result", "preview_sha256"])
        writer.writerows(rows)
    print("PASS 20 CLI file identities on Windows, Linux and Windows output tables match, export units and size")
