"""Stage only archived result tables and synthetic replay outputs."""
import collections
import csv
import hashlib
import io
from pathlib import Path
import sys
import tarfile

work = Path(sys.argv[1]).resolve()
old = work.parents[2] / "target/pbs"
jobs = work / "target/pbs"
names = ["copy_numbers_time.dat", "histogram_complexes_time.dat", "transition_matrix_time.dat"]
rows = (jobs/"378402.bcm11/list.tsv").read_text().splitlines()
samples = sorted({Path(line.split("\t")[1]).parent for line in rows if "/374447.bcm11/" in line})
print(len(samples), "existing run segments")
print(samples[0],samples[-1])
assert len(samples) == 1944
summary = collections.Counter()
staged = collections.Counter()
with tarfile.open("observations.tar.gz", "w:gz") as tar, Path("manifest.tsv").open("w") as log:
    print("source","member","bytes","sha256",file=log,sep="\t")
    def add(source, target, family):
        data=source.read_bytes()
        digest=hashlib.sha256(data).hexdigest()
        info=tarfile.TarInfo(target)
        info.size=len(data)
        info.mode=0o600
        tar.addfile(info,io.BytesIO(data))
        rel=source.relative_to(old if source.is_relative_to(old) else jobs)
        print(rel,target,len(data),digest,sep="\t",file=log)
        staged[family]+=len(data)
        return data
    for i,source in enumerate(samples):
        files = [n for n in names if (source/n).is_file()]
        summary["files",len(files)]+=1
        for file in files:
            data=add(source/file,f"collection/r{i:04d}/DATA/{file}","collection")
            if file==names[0]: summary["tables",len(data.splitlines())]+=1
            if file==names[1]: summary["frames",data.count(b"Time (s):")]+=1
            if file==names[2]: summary["intervals",data.count(b"time:")]+=1
    for prefix in ["box_bind_protein","box_change_protein"]:
        path=old/"376183.bcm11/cases"/prefix/"DATA"
        for file in names:
            data=add(path/file, f"series/{prefix}/DATA/{file}","series")
            print(prefix,file,len(data),data.count(b"\n"),data[:54])
    data=add(old/"377049.bcm11/cases/imports/secretion_kd10_model_forward/DATA"/names[2],
             "history/"+names[2],"transition")
    print("history",len(data),data.count(b"time:"),len(data.splitlines()[3].split()))
    replay = jobs/"378391.bcm11/media/replicas/1"
    for n in range(5):
        add(replay/f"DATA/PDB/{n}.pdb",f"replay/PDB/{n}.pdb","converter")
    for n in ("model.inp","A.mol"):
        add(replay/n,"replay/"+("parms.inp" if n.endswith("inp") else n),"converter")
print("shape",summary)
print("staged",staged)
print("archive",Path("observations.tar.gz").stat().st_size)
