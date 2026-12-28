"""Verify deterministic single-rule motion and rank output, including changed rank counts."""
import csv
from hashlib import sha256
import os
from pathlib import Path
import socket
import subprocess
import sys

from mpi_output import compare, coordinates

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
    original = (fixtures/(shape+".inp")).read_text()
    (folder/"original.inp").write_text(original)
    if os.getenv("SURFACE_FRAMES")=="1":
        original = original.replace("start parameters","start parameters\n    pdbWrite = 1")
    (folder/"model.inp").write_text(original)


def compare_frames(serial,merged,all_steps):
    xyz = iter((serial/"trajectory.xyz").read_text().splitlines())
    expected = {}
    for n in xyz:
        step = int(next(xyz).split()[1])
        assert int(n)==48 and step not in expected
        expected[step] = [next(xyz).split() for _ in range(int(n))]
    assert sorted(expected)==list(range(11))
    files = {int(p.stem.split("_")[1]):p for p in merged.glob("0_*.cif")}
    assert sorted(files)==(list(range(11)) if all_steps else [0])
    for step,path in files.items():
        size,ids,records = coordinates(path)
        assert ids==set(range(16)) and len(records)==48
        seen = set()
        for pid,site,kind,*coords in records:
            assert (pid,site) not in seen
            seen.add((pid,site))
            index = 3*pid+("COM","a","m").index(site)
            label,*target = expected[step][index]
            assert label==kind=="A"
            for x,ref,width in zip(coords,target,size):
                assert abs(x-float(ref)-width/2)<=.000501,(step,pid,site,x,ref,width)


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
                              "--bind-to","core","--mca","pml","ob1","--mca","btl","self," + os.environ.get("GROOVE_OMPI_SHM", "vader"),
                              "-np",str(ranks),"-x","RAYON_NUM_THREADS"]
                binary = bin_dir/("nerdss-rs"+("-"+engine if engine!="serial" else ""))
                path = d/label
                model_file = "original.inp" if label.startswith(("legacy","cpp")) else "model.inp"
                args = ["-f",model_file,*source,"--until",str(until),"--export-cpp","--out",label]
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
                    compare_frames(d/reference,d/"merged",os.getenv("SURFACE_FRAMES")=="1")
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
