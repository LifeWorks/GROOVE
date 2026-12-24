"""Collect both timed runs from PBS with profiles from each MPI rank."""
import csv
from pathlib import Path
import shutil
import subprocess
import sys

here = Path(__file__).resolve().parent
pbs, job = map(Path, sys.argv[1:])
if not __debug__:
    raise SystemExit("enable assertions")


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def write(file, names, data):
    with file.open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(names.split())
        out.writerows(data)


for item in rows(here/"receipts.tsv"):
    assert item["state"] == "F" and item["exit"] == "0"
    source = pbs/(item["job"]+".bcm11")
    mode = item["test"]
    assert mode in ("free", "reactions")
    dest = job/mode
    dest.mkdir()
    shutil.copy(source/"job.log", dest/"job.log.txt")
    shutil.copy(source/"timings.tsv", dest)
    for orig in [source/"hardware", source/"allocation",
                 *source.glob("binding-*-*"), *source.glob("placement-*-*")]:
        shutil.copy(orig, dest/(orig.name+".txt"))
    timings = rows(dest/"timings.tsv")
    assert len(timings) == 84
    series = "series" if mode == "reactions" else "case"
    calls, steps = [], []
    for entry in timings:
        case, n, nt, rep, rank = [entry[k] for k in (series, "ranks", "threads", "repeat", "rank")]
        base = f"{case}-{rep}-{n}-{nt}"
        stderr = source/(base+"-logs")/"1"/("rank."+rank)/"stderr"
        for line in stderr.read_text().splitlines():
            if line.startswith("collective_profile "):
                _, who, family, count, elapsed = line.split()
                assert who == rank
                calls.append([case, n, nt, rep, rank, family, count, elapsed])
        if mode == "free":
            for row in rows(source/base/f"traffic-{rank}.tsv"):
                steps.append([case, n, nt, rep, rank, *row.values()])
    assert len(calls) == 420
    write(dest/"collectives.tsv", "series ranks threads repeat rank family calls elapsed_ns", calls)
    if mode == "free":
        assert len(steps) == 1680
        write(dest/"steps.tsv", "series ranks threads repeat rank step rounds messages bytes flags "
              "communication_ns step_ns before after partition_ns", steps)
        script = here/"check.py"
    else:
        shutil.copy(source/"steps.tsv", dest)
        script = here.parent/"9if/check.py"
    shutil.copy(script, dest/"check.py")
    results = subprocess.check_output([sys.executable, "-B", str(dest/"check.py")])
    (dest/"summary.tsv").write_bytes(results)
    print(mode, len(timings), len(calls), "verified")
