"""Archive each distinct result once, retaining its job, test and file names."""
import argparse
import csv
from hashlib import sha256
from pathlib import Path
import re
import sys
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

reports = Path(__file__).resolve().parent.parent
names = ("queue.tsv","receipts.tsv","tables.tsv","outcomes.tsv")


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def index(folder):
    jobs = read(folder/"queue.tsv")
    entries = read(folder/"outcomes.tsv")
    assert len(jobs) == len(entries) and jobs
    result = {}

    def add(record, name, digest):
        key = record["job"],record["test"],name
        assert key not in result and re.fullmatch("[0-9a-f]{64}",digest)
        result[key] = digest

    for job,row in zip(jobs,entries):
        assert row["job"]==job["job"] and row["test"]==job["test"]
        add(row,"job.log",row["log_sha256"])
        if row["manifest_sha256"]!="-":
            add(row,"manifest.sha256",row["manifest_sha256"])
    for row in read(folder/"tables.tsv"):
        assert (row["job"],row["test"],"job.log") in result
        assert Path(row["file"]).name==row["file"] and row["file"].endswith(".tsv")
        add(row,row["file"],row["sha256"])
    return result


def put(archive,name,data):
    entry = ZipInfo(name)
    entry.compress_type = ZIP_DEFLATED
    entry.create_system = 3
    archive.writestr(entry,data)


def build(folder,root,path):
    entries = index(folder)
    stored = set()
    with ZipFile(path,"x") as archive:
        for name in names:
            put(archive,name,(folder/name).read_bytes())
        for (job,test,filename),key in entries.items():
            data = (root/(job+".bcm11")/filename).read_bytes()
            assert sha256(data).hexdigest()==key, (job,test,filename)
            if key not in stored:
                put(archive,"data/"+key,data)
                stored.add(key)


def check(folder,path):
    entries = index(folder)
    with ZipFile(path) as archive:
        keys = set(entries.values())
        assert set(archive.namelist())==set(names)|{"data/"+key for key in keys}
        assert len(archive.namelist())==len(names)+len(keys)
        for name in names:
            assert archive.read(name)==(folder/name).read_bytes()
        for key in keys:
            assert sha256(archive.read("data/"+key)).hexdigest()==key
    tables = read(folder/"tables.tsv")
    print(folder.name,len(entries),"files,",len(keys),"unique,",len(tables),"tables,",
          sum(int(r["bytes"]) for r in tables),"table bytes,",path.stat().st_size,"archive bytes")


def show(folder,path,test,name):
    keys = [key for (job,label,f),key in index(folder).items() if test in (label,job) and name==f]
    if len(keys)!=1:
        raise SystemExit("Select one test or job from outcomes.tsv and a file from tables.tsv, job.log or manifest.sha256")
    with ZipFile(path) as archive:
        data = archive.read("data/"+keys[0])
    assert sha256(data).hexdigest()==keys[0]
    sys.stdout.buffer.write(data)


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("Enable Python assertions")
    parser = argparse.ArgumentParser()
    parser.add_argument("stage",choices=("9ga","9gb","9gc"))
    parser.add_argument("--archive",type=Path)
    command = parser.add_mutually_exclusive_group()
    command.add_argument("--build",type=Path,metavar="PBS_ROOT")
    command.add_argument("--show",nargs=2,metavar=("TEST_OR_JOB","FILE"))
    args = parser.parse_args()
    folder = reports/args.stage
    path = args.archive or folder/"raw.zip"
    if args.show:
        show(folder,path,*args.show)
    else:
        if args.build:
            build(folder,args.build,path)
        check(folder,path)
