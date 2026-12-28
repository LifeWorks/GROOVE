"""Verify the original three axial declarations and repartition already-bound pairs."""
import csv
import os
import socket
import subprocess
from zipfile import ZipFile
from rank_regions import ROOT, BIN, digest, invoke, merged, table


def compare(case, report):
    d=ROOT/case
    args=["-s","17","-c","initial.txt"]
    invoke(d,"serial",args,5)
    invoke(d,"bound",args,1)
    cmd=["mpiexec","--host",socket.gethostname()+":4","--bind-to","none",
         "--mca","pml","ob1","--mca","btl","self," + os.environ.get("GROOVE_OMPI_SHM", "vader"),"-np","4",
         "-x","NERDSS_MPI_CONTACTS",str(BIN/"nerdss-rs-mpi"),"-f","model.inp",
         *args,"--local-contacts","--out","writer","--until","5"]
    with (d/"writer.log").open("w") as out:
        code=subprocess.run(cmd,cwd=d,env=dict(os.environ,NERDSS_MPI_CONTACTS="4"),
                            stdout=out,stderr=out,timeout=75).returncode
    if code:
        print((d/"writer.log").read_text()[-800:])
    assert code==0
    files=("restart.rsdat","trajectory.xyz","copy_numbers_time.dat","final_coords.xyz")
    for name in files:
        assert (d/"serial"/name).read_bytes()==(d/"writer"/name).read_bytes(),(case,name)
    print(case,"identical",*files)
    control={}
    for mode,ranks,workers,first,end in [
        ("one",1,1,1,5),("split",4,1,1,3),("rest",2,2,3,5)
    ]:
        args=(["--import-native","bound/restart.rsdat","-s","17"] if first==1
              else ["-r","split/restart-3/manifest"])
        dest=invoke(d,mode,args,end,ranks,workers)
        poses=merged("domains","--ranks",ranks,dest)
        counts=merged("counts",*(dest/f"DATA/copy_numbers_time_{i}.dat" for i in range(ranks)))
        records=[row for rank in range(ranks) for row in table(dest/f"particles-{rank}.tsv")]
        assert len(poses)==len(records)+1==2*(end-first+1)+1
        assert len(counts)==end-first+2
        for j,step in enumerate(range(first,end+1)):
            pair=sorted((r for r in records if int(r["step"])==step),key=lambda r:r["id"])
            a,b=pair
            assert (a["id"],a["partner"],b["id"],b["partner"])==("0","1","1","0")
            dx=float(b["x"])-float(a["x"])
            assert abs(dx-(2.25 if case=="arm" else 2.))<1e-12
            entry=(poses[1+2*j:3+2*j],counts[j+1])
            assert control.setdefault(step,entry)==entry
        print(case,mode,len(records),dx)
        report.writerow([case,mode,ranks,workers,first,end,len(records),dx,digest(poses),digest(counts)])


with ZipFile("rust/reports/9zj/reference.zip") as archive:
    archive.extractall(ROOT)
with (ROOT/"owners.tsv").open("w",buffering=1) as f:
    out=csv.writer(f,delimiter="\t",lineterminator="\n")
    out.writerow("case mode ranks workers first last records final_dx pose_sha counts_sha".split())
    for case in ("forward","state","arm"):
        compare(case,out)
