"""Verify deterministic single-rule motion and rank output, including changed rank counts."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import socket
import subprocess
import sys

from mpi_output import compare

cases = [("box",17),("box",24),("box",56),("box",60),("sphere",7),("sphere",6),("sphere",30)]
layouts = [("rayon",0,4,False),("mpi",1,1,True),("mpi",2,1,False),("mpi",4,1,True),("hybrid",2,2,True)]


def fingerprint(folder):
    return {str(p.relative_to(folder)):sha256(p.read_bytes()).hexdigest()
            for p in sorted(folder.rglob("*")) if p.is_file()}


def model(folder,shape,fixtures):
    folder.mkdir()
    base = Path("sample_inputs/testAdd")/("box" if shape=="box" else "sphere/1")
    for k,a,b in [("A","[50.0,50.0,50.0]","[0.25,0.25,0.25]"),("M","[0.5,0.5,0]","[0.025,0.025,0]")]:
        source = (base/(k+".mol")).read_text()
        assert source.count(a)==1
        (folder/(k+".mol")).write_text(source.replace(a,b))
    (folder/"model.inp").write_bytes((fixtures/(shape+".inp")).read_bytes())


def run(work):
    fixtures = Path("rust/tests/fixtures/surface_add/single").resolve()
    bin_dir = work/"cargo/debug"
    with (work/"workers.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("case label engine ranks threads local reference layout files native rng".split())
        for shape,seed in cases:
            case = f"{shape}-{seed}"
            d = work/case
            model(d,shape,fixtures)

            def launch(label,source,reference=None,engine="serial",ranks=0,threads=1,local=False,until=10,shards=False):
                assert ranks*threads<=4 and threads<=4
                prefix = []
                if ranks:
                    prefix = ["mpiexec","--host",f"{socket.gethostname()}:4","--map-by",f"slot:PE={threads}",
                              "--bind-to","core","--mca","pml","ob1","--mca","btl","self,vader",
                              "-np",str(ranks),"-x","RAYON_NUM_THREADS"]
                binary = bin_dir/("nerdss-rs"+("-"+engine if engine!="serial" else ""))
                path = d/label
                args = ["-f","model.inp",*source,"--until",str(until),"--export-cpp","--out",label]
                if local:
                    args.append("--local-motion")
                if shards:
                    args.append("--rank-output")
                with (d/(label+".log")).open("w") as log:
                    subprocess.run([*prefix,binary,*args],cwd=d,stdout=log,stderr=log,timeout=90,check=True,
                                   env={**os.environ,"RAYON_NUM_THREADS":str(threads)})
                files = fingerprint(path)
                if shards:
                    compare(path,d/reference,ranks,bin_dir/"nerdss-data")
                elif reference:
                    base = fingerprint(d/reference)
                    assert files==base,(case,label,[k for k in files.keys()|base.keys() if files.get(k)!=base.get(k)])
                version = (path/"restart.rsdat").read_text().split()[1]
                if until==10:
                    assert (path/"final_coords.xyz").read_bytes()==(fixtures/(case+".txt")).read_bytes()
                    assert (path/"rng_state").read_bytes()[:4996]==(fixtures/(case+".bin")).read_bytes()[:4996]
                print(case,label,version,len(files),flush=True)
                w.writerow([case,label,engine,ranks,threads,int(local),reference or "-",version,len(files),
                            files["restart.rsdat"],files["rng_state"]])
                out.flush()
                return path

            initial = ["-s",str(seed),"-c",fixtures/(shape+".txt")]
            direct = launch("direct",initial)
            for engine,ranks,threads,local in layouts:
                launch(engine+str(ranks),initial,"direct",engine,ranks,threads,local,shards=ranks==4)
            launch("prefix",initial,until=2)
            saved = launch("cut",initial,"prefix","mpi",2,1,True,until=2)
            native = ["-r",saved/"restart.rsdat"]
            tail = launch("tail",native)
            assert (tail/"restart.rsdat").read_bytes()==(direct/"restart.rsdat").read_bytes()
            launch("migrated",native,"tail","mpi",4,1,True)
            launch("threaded",native,"tail","hybrid",1,4,True)
            serial = ["--import-cpp",saved/"restart.dat","--cpp-rng",saved/"rng_state"]
            launch("marked",serial)
            launch("returned",serial,"marked","hybrid",2,2,True)
            if case=="box-17":
                for name,source in [("legacy",["-r",fixtures/"box-17-v8.rsdat"]),
                                    ("cpp",["--import-cpp",fixtures/"box-17-cpp2.bin","--cpp-rng",fixtures/"box-17-mt2.bin"])]:
                    launch(name,source)
                    launch(name+"4",source,name,"mpi",4,1,True)


if __name__=="__main__":
    run(Path(sys.argv[1]))
