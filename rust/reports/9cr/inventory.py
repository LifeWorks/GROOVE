"""Compare the working-tree job manifests to the exact pinned source blobs."""
import csv
import hashlib
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
root = here.parents[2]
revision = "6fcf1eae26aa579d2e187cc67bf67f0c1319fdf8"
pbs = Path(sys.argv[1]) if len(sys.argv)>1 and sys.argv[1] != "--sources" else None

def git(*args, data=None):
    return subprocess.check_output(["git", *args], cwd=root, input=data)

def manifest(stage):
    entries={}
    for line in (here/f"{stage}.sha256").read_text().splitlines():
        digest, path = line.split("  ./",1)
        assert path not in entries
        entries[path] = digest
    return entries

def check_tree(entries):
    paths = list(entries)
    source = git("cat-file", "--batch", data="".join(f"{revision}:{p}\n" for p in paths).encode())
    cursor = 0
    for path in paths:
        line = source.index(b"\n",cursor)
        header = source[cursor:line].split()
        assert header[1]==b"blob", path
        cursor=line+1
        end=cursor+int(header[2])
        assert hashlib.sha256(source[cursor:end]).hexdigest()==entries[path], path
        cursor=end+1
    assert cursor==len(source)

for stage,job,files,total in (("suite",316754,166,23),("secondary",316756,366,68)):
    entries=manifest(stage)
    assert len(entries)==files
    expected=set(git("ls-tree","-r","--name-only",revision,"rust/src").decode().splitlines())
    assert expected.issubset(entries)
    check_tree(entries)
    print(stage, len(entries), "files match", revision[:7])
    if pbs:
        d=pbs/f"{job}.bcm11"
        assert (d/"manifest.sha256").read_bytes()==(here/f"{stage}.sha256").read_bytes()
        assert (d/"job.log").read_text().splitlines()[-1]=="exit=0"
        assert (d/"results.tsv").read_bytes()==(here/f"{stage}.tsv").read_bytes()
    if "--sources" in sys.argv:
        continue
    with (here/f"{stage}.tsv").open() as f:
        results=list(csv.DictReader(f,delimiter="\t"))
    assert len(results)==len({r["input"] for r in results})==total
    assert all(r["exit"]=="0" for r in results)
    if stage=="secondary":
        assert sum(r["result"].startswith("passed") for r in results)==66
        assert sum(r["result"].startswith("blocked") for r in results)==2

if "--sources" not in sys.argv:
    with (here/"rayon.tsv").open() as f:
        threaded = list(csv.DictReader(f, delimiter="\t"))
    assert len(threaded)==75
    with (here/"suite.tsv").open() as f:
        primary = [r["input"] for r in csv.DictReader(f,delimiter="\t")]
    assert [r["input"] for r in threaded[::3]]==primary+["rigid","growth"]
    for i in range(0,len(threaded),3):
        group=threaded[i:i+3]
        assert [r["threads"] for r in group]==["1","2","4"]
        assert len({(r["input"],r["step"],r["sha256"]) for r in group})==1
    if pbs:
        d=pbs/"316761.bcm11"
        log=(d/"job.log").read_text().splitlines()
        assert "Testing "+revision in log and log[-1]=="exit=0"
        assert (d/"results.tsv").read_bytes()==(here/"rayon.tsv").read_bytes()
    print("23 primary models, 66 secondary runs and 2 expected diagnoses, 75 Rayon comparisons")
