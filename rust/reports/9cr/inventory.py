"""Compare the working-tree job manifests to the exact pinned source blobs."""
import csv
import hashlib
import subprocess
from candidate import select

run = select(inventory=True)
here = run.here
root = here.parents[2]
revision = run.revision
pbs = run.pbs
tables = here.parent / "9cr"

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

for stage,files,total in (("suite",166,23),("secondary",366,68)):
    job = run.jobs[stage]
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
        assert (d/"results.tsv").read_bytes()==(tables/f"{stage}.tsv").read_bytes()
    if run.sources:
        continue
    with (tables/f"{stage}.tsv").open() as f:
        results=list(csv.DictReader(f,delimiter="\t"))
    assert len(results)==len({r["input"] for r in results})==total
    assert all(r["exit"]=="0" for r in results)
    if stage=="secondary":
        assert sum(r["result"].startswith("passed") for r in results)==66
        assert sum(r["result"].startswith("blocked") for r in results)==2

if not run.sources:
    with (tables/"rayon.tsv").open() as f:
        threaded = list(csv.DictReader(f, delimiter="\t"))
    assert len(threaded)==75
    with (tables/"suite.tsv").open() as f:
        primary = [r["input"] for r in csv.DictReader(f,delimiter="\t")]
    assert [r["input"] for r in threaded[::3]]==primary+["rigid","growth"]
    for i in range(0,len(threaded),3):
        group=threaded[i:i+3]
        assert [r["threads"] for r in group]==["1","2","4"]
        assert len({(r["input"],r["step"],r["sha256"]) for r in group})==1
    if pbs:
        d=pbs/f"{run.jobs['rayon']}.bcm11"
        log=(d/"job.log").read_text().splitlines()
        assert "Testing "+revision in log and log[-1]=="exit=0"
        assert (d/"results.tsv").read_bytes()==(tables/"rayon.tsv").read_bytes()
    print("23 primary models, 66 secondary runs and 2 expected diagnoses, 75 Rayon comparisons")
