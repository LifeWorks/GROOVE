"""Check free point creation and release across writers and spatial owners."""
import csv
import os
import socket
import subprocess
from zipfile import ZipFile
from rank_regions import ROOT, BIN, digest, invoke, merged, table


def deterministic(d, mode):
    args = ["-s","123","-c","initial.txt"]
    invoke(d,"serial",args,10)
    invoke(d,"start",args,0)
    cmd = ["mpiexec","--host",socket.gethostname()+":4","--bind-to","none",
           "--mca","pml","ob1","--mca","btl","self," + os.environ.get("GROOVE_OMPI_SHM", "vader"),"-np","4",
           "-x","NERDSS_MPI_CONTACTS",str(BIN/"nerdss-rs-mpi"),"-f","model.inp",
           *args,mode,"--out","writer","--until","10"]
    with (d/"writer.log").open("w") as out:
        code = subprocess.run(cmd, cwd=d, env=dict(os.environ,NERDSS_MPI_CONTACTS="4"),
                              stdout=out,stderr=out,timeout=75).returncode
    if code:
        print((d/"writer.log").read_text()[:940])
    assert code==0
    files = ("restart.rsdat","trajectory.xyz","copy_numbers_time.dat","final_coords.xyz")
    for path in files:
        assert (d/"serial"/path).read_bytes() == (d/"writer"/path).read_bytes(), path
    print(d.name, mode, "identical", *files)


def check(d, out):
    ref = {}
    for label, ranks, threads, start, end in [
        ("one",1,1,0,10),("split",4,1,0,4),("rest",2,2,4,10),
    ]:
        args = (["--import-native","start/restart.rsdat","-s","123"] if start == 0
                else ["-r","split/restart-4/manifest"])
        dest = invoke(d,label,args,end,ranks,threads,ranks>1)
        poses = merged("domains","--ranks",ranks,dest)
        counts = merged("counts",*(dest/f"DATA/copy_numbers_time_{i}.dat" for i in range(ranks)))
        events = [table(dest/f"events-{i}.tsv") for i in range(ranks)]
        assert len(counts)==end-start+2 and all(len(r)==end-start+1 for r in events)
        by_step={t:[] for t in range(start,end+1)}
        for row in csv.DictReader(poses,delimiter="\t"):
            by_step[int(row["step"])].append(row)
        born = lost = releases = 0
        for i,batch in enumerate(zip(*events)):
            step = start+i
            rows = by_step[step]
            assert len(rows)==sum(int(e["particles"]) for e in batch)
            changes = [sorted(int(x) for e in batch for x in e[key].split(",") if x!="-")
                       for key in ("created_ids","removed_ids")]
            created,removed = changes
            release = sum(int(e["releases"]) for e in batch)
            if not i:
                assert not created and not removed
            born += len(created)
            lost += len(removed)
            releases += release
            record = (rows,counts[i+1],changes,release)
            if label=="one":
                ref[step]=record
            else:
                assert ref[step][:2] == record[:2], (label,step)
                if i:
                    assert ref[step] == record, (label,step)
            if d.name=="release" and step in (1,2):
                print(d.name,label,step,len(rows),len(created),release)
                assert len(rows)==2 and not created and release==int(step==2)
        print(d.name,label,len(poses)-1,born,lost,releases)
        out.writerow([d.name,label,ranks,threads,start,end,len(poses)-1,born,lost,
                      releases,digest(poses),digest(counts)])
        if label=="one":
            if d.name=="bound":
                assert born==1 and not lost
            if d.name=="independent":
                assert born>=10 and lost>=10
            if d.name=="ordinary":
                assert born>0


with ZipFile("rust/reports/9yw/reference.zip") as data, (ROOT/"domains.tsv").open("w",buffering=1) as f:
    out=csv.writer(f,delimiter="\t",lineterminator="\n")
    out.writerow("case segment ranks workers first last records created removed releases pose_sha counts_sha".split())
    for case in ("ordinary","bound","independent","release"):
        path=ROOT/case
        path.mkdir()
        for name in ("model.inp","A.mol","R.mol","initial.txt"):
            source="bound" if case=="release" else case
            (path/name).write_bytes(data.read(f"{source}/{name}"))
        if case=="release":
            p=path/"model.inp"
            p.write_text(p.read_text().replace("offRatekb = 0","offRatekb = 1e9"))
        deterministic(path,"--resident-motion" if case=="independent" else "--local-contacts")
        check(path,out)
