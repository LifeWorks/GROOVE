"""Preserve incomplete attempts and all 84 timing profiles on the PBS node."""
import csv
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from zipfile import ZipFile

from review import digest, here, pack, reports, table, tsv


def interrupted(pbs, out, here=here):
    attempts = here / "attempts"
    statuses = {r["job"]: r for r in table(here / "receipts.tsv")}
    current = {r["test"]: r["job"] for r in table(here / "queue.tsv")}
    runs = table(attempts / "queue.tsv")
    unstarted = {r["job"] for r in table(attempts/"issues.tsv") if r["issue"] in ("403","407")}
    files, comparisons = [], []
    with ZipFile(out / "interrupted.zip", "x") as z:
        saved = set()
        for row in runs:
            job = row["job"]
            retry = current.get(row["test"])
            complete = retry and statuses[retry]["state"] == "F"
            path = pbs / (job + ".bcm11")
            if job in unstarted:
                assert not path.exists(), (job, "unexpected output on failed launch")
            if not path.is_dir():
                assert not (attempts / (job + ".log.txt")).exists()
                continue
            for item in sorted(path.iterdir()):
                if (item.name not in ("job.log", "allocation", "hardware") and
                        item.suffix not in (".tsv", ".sha256")):
                    continue
                data = item.read_bytes()
                key = digest(data)
                files.append((job, item.name, len(data), key))
                if item.name == "job.log":
                    assert data == (attempts / (job + ".log.txt")).read_bytes()
                if key not in saved:
                    pack.put(z, "data/" + key, data)
                    saved.add(key)
                if item.suffix == ".tsv":
                    verdict = "pending"
                    if complete:
                        result = pbs / (retry + ".bcm11") / item.name
                        if not result.is_file():
                            verdict = "absent"
                        else:
                            replacement = result.read_bytes()
                            verdict = ("same" if data == replacement else "prefix" if
                                       replacement.startswith(data) else "changed")
                    comparisons.append((job, row["test"], retry or "-", item.name,
                                        data.count(b"\n"), verdict))
    (out / "interrupted.tsv").write_bytes(tsv("job file bytes sha256", files))
    (out / "prefixes.tsv").write_bytes(tsv("job test replacement file lines comparison", comparisons))
    with ZipFile(out / "interrupted.zip") as z:
        assert set(z.namelist()) == {"data/" + key for key in saved}
        assert all(digest(z.read("data/" + key)) == key for key in saved)
    print(len(runs), "interrupted launches,", len(files), "artifacts,", len(comparisons), "partial tables")


def reactive(pbs, out, here=here):
    rows = [r for r in table(here / "receipts.tsv") if r["test"] == "9if_reactions" and r["state"] == "F"]
    if not rows:
        return
    record, = rows
    assert record["exit"] == "0"
    source = pbs / (record["job"] + ".bcm11")
    target = out / "reactive"
    target.mkdir()
    for name in ("steps.tsv", "timings.tsv"):
        shutil.copyfile(source / name, target / name)
    for file in [source / "hardware", source / "allocation",
                 *source.glob("placement-*-*"), *source.glob("binding-*-*")]:
        shutil.copyfile(file, target / (file.name + ".txt"))
    calls = []
    for entry in table(target / "timings.tsv"):
        series, n, nt, rep, rank = [entry[k] for k in ("series", "ranks", "threads", "repeat", "rank")]
        folder = source / f"{series}-{rep}-{n}-{nt}-logs" / "1" / ("rank." + rank)
        for line in (folder / "stderr").read_text().splitlines():
            if line.startswith("collective_profile "):
                _, who, family, count, elapsed = line.split()
                assert who == rank
                calls.append([series, n, nt, rep, rank, family, count, elapsed])
    assert len(calls) == 420
    (target / "collectives.tsv").write_bytes(tsv("series ranks threads repeat rank family calls elapsed_ns", calls))
    with tempfile.TemporaryDirectory() as work:
        script = Path(work) / "check.py"
        shutil.copyfile(reports / "9if/check.py", script)
        for name in ("steps.tsv", "timings.tsv", "collectives.tsv"):
            shutil.copyfile(target / name, Path(work) / name)
        result = subprocess.check_output([sys.executable, "-B", str(script)])
    (target / "summary.tsv").write_bytes(result)
    print(record["job"], "reactive scaling,", len(calls), "profile rows")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 3:
        raise SystemExit("use evidence.py PBS_ROOT OUTPUT")
    root, output = map(Path, sys.argv[1:])
    interrupted(root, output)
    reactive(root, output)
