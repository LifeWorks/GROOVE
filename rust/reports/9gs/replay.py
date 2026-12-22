"""Replay P7–P11 from a single archived round without starting any simulation."""
import argparse
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import gzip
import re
import subprocess
import sys
import tempfile
from zipfile import ZipFile

reports = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(reports/"9ga"))
import pack

# Each row count is for one layout. The other layouts reproduce the same draws.
protocols = {
    "domain_physics": ("9cl", ("metrics",), 4096, 7),
    "domain_competition": ("9dk", ("metrics",), 8192, 13),
    "domain_contact": ("9dt", ("metrics",), 24576, 20),
    "domain_contact_dynamic": ("9dx", ("metrics",), 24576, 32),
    "domain_rotation": ("9fb", ("metrics",), 8192, 17),
    "domain_planes": ("9fd", ("flat","combined"), 8192, 28),
    "domain_lateral": ("9ff", ("metrics",), 65536, 21),
    "domain_fiber": ("9fh", ("axial","mixed"), 32768, 28),
    "domain_sphere": ("9fk", ("sphere",), 16384, 20),
}


def sha(data):
    return sha256(data).hexdigest()


def program(file, *args):
    return [sys.executable, "-B", str(file), *args]


def hardware(folder, revision, log, live):
    machines = folder/"machines"
    proof = "".join(sha(p.read_bytes())+"  "+p.name+"\n" for p in sorted(machines.glob("*.txt")))
    assert (machines/"evidence.sha256").read_text() == proof
    build = (machines/"build.txt").read_bytes()
    assert log.startswith(build)
    tested, first, rust, mpi = build.decode().splitlines()
    assert tested == "Testing "+revision and rust.startswith("rustc ") and "Open MPI" in mpi
    nodes = {}
    for line in (machines/"hardware.txt").read_text().splitlines():
        host, model = line.split(" Model name:")
        assert host not in nodes and model.strip()
        nodes[host] = model.strip()
    assert len(nodes) == 2 and first in nodes
    allocation = [line.split() for line in (machines/"allocation.txt").read_text().splitlines()]
    assert sorted(allocation) == [["4", host] for host in sorted(nodes)]
    if live is not None:
        for name in ("allocation", "hardware"):
            assert (live/name).read_bytes() == (machines/(name+".txt")).read_bytes()
        assert (live/"job.log").read_bytes() == log
    placement = pack.read(folder/"affinity.tsv")
    for case in ("weak","strong"):
        for threads in ("1","2"):
            for repeat in ("1","2","3"):
                for ranks in ("1","2","4"):
                    hosts = sorted(r["host"] for r in placement
                                   if [r[k] for k in ("case","ranks","threads","repeat")] ==
                                   [case,ranks,threads,repeat])
                    assert hosts == (sorted(list(nodes)*2) if ranks=="4" else [first]*int(ranks))
    print("P11 placement", nodes, rust, mpi)


def original_contracts(blob):
    # Replay the independent transport, geometry and reaction checks only after
    # validating each original input against the corresponding current output.
    for stage, key in [("9ch","neighbors"), ("9ci","space"), ("9cj","domains")]:
        recorded = reports/stage/(key+".tsv")
        assert blob(key,recorded.name) == recorded.read_bytes()
        subprocess.run(program(recorded.with_name("check.py")), check=True)


def replay(folder, root=None):
    records = pack.read(folder/"queue.tsv")
    jobs = {r["test"]:r["job"] for r in records}
    assert len(jobs) == len(records)
    rev, = {x[9:] for r in records for x in r["variables"].split(",") if x.startswith("REVISION=")}
    assert re.fullmatch("[a-f0-9]{40}",rev)
    outcomes = {r["test"]:r for r in pack.read(folder/"outcomes.tsv")}
    stats = {r["test"]:r for r in pack.read(folder/"statistics.tsv")}
    assert stats.keys() == protocols.keys()
    print("Rechecking",folder.name,rev,flush=True)
    index = pack.index(folder)
    result = StringIO()
    writer = csv.writer(result,delimiter="\t",lineterminator="\n")
    writer.writerow("job test protocol protocol_sha256 checker_sha256 tables rows_per_table pass fail intervals_sha256".split())
    with ZipFile(folder/"raw.zip") as archive:
        def blob(test, file):
            key = index[jobs[test],test,file]
            data = archive.read("data/"+key)
            assert sha(data) == key
            return data

        live = root/(jobs["domain_scale"]+".bcm11") if root else None
        hardware(folder,rev,blob("domain_scale","job.log"),live)
        original_contracts(blob)
        for test, (stage, names, n, intervals) in protocols.items():
            job = jobs[test]
            manifest = {name.removeprefix("./"):value for value,name in (
                line.split("  ",1) for line in blob(test,"manifest.sha256").decode().splitlines())}
            path = reports/stage
            checker = path/("check.py" if stage=="9cl" else "compare.py")
            rule = path/"protocol.md"
            for src in (checker,rule):
                assert manifest[str(src.relative_to(reports.parents[1]))] == sha(src.read_bytes())
            with tempfile.TemporaryDirectory() as tmp:
                temp = Path(tmp)
                for name in names:
                    data = blob(test,name+"-1.tsv")
                    assert len(data.splitlines()) == n
                    for rank in (2,4):
                        assert data == blob(test,f"{name}-{rank}.tsv")
                    if stage=="9fd":
                        assert data == blob(test,name+".tsv")
                    if stage in ("9fh","9fk"):
                        (temp/(name+".tsv.gz")).write_bytes(gzip.compress(data,mtime=0))
                    else:
                        (temp/(name+".tsv")).write_bytes(data)
                arg = (temp if len(names)>1 else temp/"sphere.tsv.gz" if stage=="9fk"
                       else temp/"metrics.tsv")
                rerun = subprocess.run(program(checker,arg),capture_output=True)
            fail = int(stage=="9fd")
            assert rerun.returncode == fail == int(outcomes[test]["scheduler"]), (test,rerun.stderr)
            if fail:
                assert rerun.stderr.strip() == b"planar equivalence not established"
            assert rerun.stdout == blob(test,"intervals.tsv"), test
            row = stats[test]
            assert row["job"] == job and [int(row[k]) for k in ("rows","pass","fail","other")] == [
                intervals,intervals-fail,fail,0]
            writer.writerow([job,test,stage,sha(rule.read_bytes()),sha(checker.read_bytes()),len(names),n,
                             intervals-fail,fail,sha(rerun.stdout)])
            print(test, "reproduced", intervals-fail, "of", intervals, "passing", flush=True)
    return result.getvalue()


if __name__=="__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("stage",choices=("9gb","9gc"))
    parser.add_argument("--capture",type=Path)
    parser.add_argument("--pbs",type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("enable assertions")
    directory = reports/args.stage
    data = replay(directory,args.pbs)
    if args.capture:
        args.capture.write_text(data)
    else:
        assert (directory/"review/ensembles.tsv").read_text() == data
    print("P11 intervals reproduced from 11 input tables across three layouts. Original #208 retained.")
