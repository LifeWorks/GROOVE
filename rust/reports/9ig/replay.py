"""Replay the completed round from a checkout with no live producer paths."""
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZipFile

import evidence
import review


def attempts(root, work):
    """Reconstruct only the inputs used in the interrupted table comparisons."""
    rows = review.table(root / "interrupted.tsv")
    failed = {r["job"]: r["test"] for r in review.table(root / "attempts/queue.tsv")}
    jobs = {r["test"]: r["job"] for r in review.table(root / "queue.tsv")}
    # PBS failed launches and system holds have an independently checked scheduler report,
    # without a job directory or any payload to reconstruct.
    unstarted = {r["job"] for r in review.table(root/"attempts/issues.tsv") if r["issue"] in ("403","407")}
    assert unstarted <= failed.keys()
    assert set(failed) - unstarted == {r["job"] for r in rows}
    raw = review.pack.index(root)
    with ZipFile(root / "interrupted.zip") as z, ZipFile(root / "raw.zip") as complete:
        assert set(z.namelist()) == {"data/" + r["sha256"] for r in rows}
        for row in rows:
            job, name, key = (row[k] for k in ("job", "file", "sha256"))
            assert Path(name).name == name
            payload = z.read("data/" + key)
            assert len(payload) == int(row["bytes"]) and review.digest(payload) == key
            path = work / (job + ".bcm11")
            path.mkdir(exist_ok=True)
            (path / name).write_bytes(payload)
            if name.endswith(".tsv"):
                case = failed[job]
                replacement = jobs[case]
                target = work / (replacement + ".bcm11")
                target.mkdir(exist_ok=True)
                if (replacement, case, name) in raw:
                    expected = complete.read("data/" + raw[replacement, case, name])
                    (target / name).write_bytes(expected)
    evidence.interrupted(work, work, root)
    for name in ("interrupted.tsv", "prefixes.tsv", "interrupted.zip"):
        assert (work / name).read_bytes() == (root / name).read_bytes(), name


def profiles(root, work):
    folder = root / "reactive"
    for name in ("steps.tsv", "timings.tsv", "collectives.tsv"):
        shutil.copyfile(folder / name, work / name)
    for row in review.table(root / "tables.tsv"):
        if row["test"] == "9if_reactions":
            assert review.digest((work / row["file"]).read_bytes()) == row["sha256"]
    shutil.copyfile(root.parent / "9if/check.py", work / "check.py")
    results = subprocess.check_output([sys.executable, "-B", str(work / "check.py")])
    assert results == (folder / "summary.tsv").read_bytes()
    print("Reactive profiles reproduced")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    review.replay()
    with tempfile.TemporaryDirectory() as tmp:
        attempts(review.here, Path(tmp))
        profiles(review.here, Path(tmp))
