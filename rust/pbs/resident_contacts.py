"""Introduce two new catalysts and one resident recovery across rank changes."""
from collections import Counter
import csv
from itertools import product
import os
from pathlib import Path

from rank_regions import ROOT, digest, invoke, merged, table

plane = os.environ["PLANE"] == "1"
marked = os.environ.get("MARKED") == "1"
fixture = Path("rust/tests/fixtures/gui/state")
seeds = (1, 7, 19, 123)
keys = ("restart.rsdat", "restart.dat", "rng_state", "copy_numbers_time.dat",
        "trajectory.xyz", "observables_time.dat", "transition_matrix_time.dat")
first = ["-a", "first.inp"]
both = first + ["-a", "second.inp"]
paused = both + ["-a", "pause.inp"]
active = paused + ["-a", "resume.inp"]


def prepare(folder, reversible, recovery_first):
    folder.mkdir()
    for kind in "ABCD":
        src = "B" if kind == "B" else "A"
        text = (fixture/(src+".mol")).read_text().replace("Name = "+src, "Name = "+kind)
        if plane and kind == "B":
            text = text.replace("D = [10,10,10]", "isLipid=true\nD=[2,2,0]")
            text = text.replace("Dr = [0.1,0.1,0.1]", "Dr=[0,0,0]")
        (folder/(kind+".mol")).write_text(text)
    head = (fixture/"reverse.inp").read_text().split("start molecules")[0]
    head = head.replace("restartWrite = 100", "restartWrite = 1").replace("checkPoint = 100", "checkPoint = 1")
    head = head.replace("start parameters", "start parameters\nRNGwrite=true")
    head += "start molecules\nA:1\nB:4(s~U)\nC:1\nD:1\nend molecules\n"
    locations = [("A",-1,-15),("B",1,-15),("B",1,0),("B",1,15),("B",30,30),("C",-1,0),("D",-1,15)]
    z = -50 if plane else 0
    (folder/"coords").write_text("".join(f"ATOM  {i:5} COM    {k} {i:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n"
        for i,(k,x,y) in enumerate(locations,1)))

    def contact(k, update=None):
        reverse = reversible and k != "A"
        arrow = "<->" if reverse else "->"
        on = "0" if update == "pause" else "1e6"
        result = f"{k}(s)+B(s~U){arrow}{k}(s)+B(s~P)\nonRate3Dka={on}\n"
        if reverse:
            off = "988.19" if update == "resume" else "0"
            result += "offRatekb="+off+"\n"
        if not update:
            result += "sigma=2\nobserveLabel=by"+k+"\n"
        return result

    def block(rows):
        return "start reactions\n"+rows+"end reactions\n"

    free = "B(s~P)->B(s~U)\nrate="
    recover = free+"0\nobserveLabel=recover\n"
    c = recover+contact("C") if recovery_first else contact("C")+recover
    (folder/"model.inp").write_text(head+block(contact("A")))
    (folder/"complete.inp").write_text(head+block(contact("A")+c+contact("D")))
    (folder/"first.inp").write_text(block(c))
    (folder/"second.inp").write_text(block(contact("D")))
    for mode, rate in (("pause","1e11"),("resume","0")):
        (folder/(mode+".inp")).write_text(block(contact("C",mode)+free+rate+"\n"+contact("D",mode)))


def check(counts, labels, poses=None):
    stats = Counter()
    cc, oo = list(csv.DictReader(counts)), list(csv.DictReader(labels))
    assert cc and labels[0] in ("Time (s),byA,byC,recover", "Time (s),byA,byC,byD,recover")
    # Multiple labels start sampling at the first positive interval.
    # The population at zero is still mandatory.
    if float(next(iter(cc[0].values()))) == 0:
        assert list(map(int,list(cc.pop(0).values())[1:])) == [1,4,0,1,1]
        if poses is not None:
            assert all(int(poses[0,i]["state"]) == 0 for i in range(1,5))
    assert len(cc) == len(oo)
    for a,b in zip(cc,oo):
        t = round(float(next(iter(a.values())))*1e7)
        assert t == round(float(next(iter(b.values())))*1e7) > 0
        row = {k.strip():int(v) for k,v in list(a.items())[1:]}
        obs = {k.strip():int(v) for k,v in list(b.items())[1:]}
        p = row["B(s~P)"]
        assert row["B(s~U)"]+p == 4 and all(row[k+"(s)"] == 1 for k in "ACD")
        assert p == sum(count for k,count in obs.items() if k.startswith("by"))-(obs.get("recover",4)-4), (t,row,obs)
        if poses is not None:
            assert p == sum(int(poses[t,i]["state"]) for i in range(1,5))
        for k,v in obs.items():
            stats[k] = max(stats[k],v)
        stats["P"] = max(stats["P"],p)
    return stats


def physical_restart(path):
    # No rate changes have occurred. Both PC1 identities must match
    # this input's own native writer. Compare every other byte.
    writer = (path/keys[0]).read_bytes().splitlines()[1].split()[0]
    raw = (path/keys[1]).read_bytes()
    prefix = b" PC1 "+writer+b" "+writer+b" "
    assert raw.count(prefix) == 1
    return raw.replace(prefix,b" PC1 writer source ")


def serial(folder, seed):
    initial = ["-s",str(seed),"-c","coords"]
    def step(name, args, end):
        return invoke(folder, name, args+["--export-cpp"], end)
    source = current = step("source",initial,0)
    for tag, edits, end in (("first",first,0),("both",both,0),("active",both,4),
                            ("pause",paused,4),("recovery",paused,6),("again",active,10)):
        a = step(tag,["-r",current/keys[0],*edits],end)
        b = step("serial-"+tag,["--import-cpp",current/keys[1],"--cpp-rng",current/keys[2],*edits],end)
        for key in keys:
            assert (a/key).read_bytes() == (b/key).read_bytes(), (folder, tag, key)
        check(*[(a/k).read_text().splitlines() for k in ("copy_numbers_time.dat","observables_time.dat")])
        if tag == "active":
            direct = step("direct",["-r",source/keys[0],*both],end)
            path = folder/"model.inp"
            old = path.read_bytes()
            try:
                path.write_bytes((folder/"complete.inp").read_bytes())
                fresh = step("full",initial,end)
            finally:
                path.write_bytes(old)
            for key in keys:
                assert (a/key).read_bytes() == (direct/key).read_bytes(), (folder,key)
            assert physical_restart(a) == physical_restart(fresh)
            for key in keys[2:]:
                assert (a/key).read_bytes() == (fresh/key).read_bytes(), (folder,key)
        current = a
    return digest((current/keys[0]).read_text().splitlines())


def marked_cases(folder, seed):
    # A schedule between activations does not advance the writer index.
    (folder/"schedule.inp").write_text("start parameters\nnItr=15\nend parameters\n")
    schedule = ["-a","schedule.inp"]
    edits = first + schedule + active[len(first):]
    # Reinitialize distributed streams at every serial cut. Compare only
    # paths with the same cut and new seed.
    stream = ["-s",str(seed+1000)]
    for parent, stage, start, end in (
            ("source",0,0,4), ("first",1,0,4), ("both",2,0,4),
            ("active",2,4,6), ("pause",3,4,6), ("recovery",3,6,10),
            ("again",4,10,11)):
        upto = edits[:6] if end == 4 else edits[:8] if end == 6 else edits
        native = ["--import-native",parent+"/restart.rsdat",*stream]
        text = ["--import-cpp",parent+"/restart.dat",*stream]
        explicit = text + ["--cpp-stage",str(stage)]
        ref = parent+"-native"
        yield ref,native,upto,start,end,1,1,None
        yield parent+"-auto",text,upto,start,end,4,1,ref
        yield parent+"-explicit",explicit,upto,start,end,2,2,ref
        if parent in ("source","first"):
            old = (folder/parent/"restart.dat").read_bytes().splitlines(keepends=True)
            assert sum(b" PC1 " in line for line in old) == 1
            path = folder/(parent+"-old.dat")
            path.write_bytes(b"".join(line.split(b" PC1 ")[0]+b"\n" if b" PC1 " in line else line for line in old))
            legacy = ["--import-cpp",path.name,*stream]
            if stage:
                legacy += ["--cpp-stage",str(stage)]
            yield parent+"-legacy",legacy,upto,start,end,2,1,ref
        if parent == "first" or parent == "pause":
            invoke(folder,parent+"-wrong",text+["--cpp-stage",str(stage-1)]+upto,end,2,
                   expected_error="--cpp-stage disagrees with PC1 writer")


def original_cases(seed):
    native = ["--import-native","source/restart.rsdat","-s",str(seed)]
    cpp = ["--import-cpp","source/restart.dat","-s",str(seed)]
    one = ["--import-cpp","first/restart.dat","--cpp-stage","1","-s",str(seed)]
    return (
            ("cut", native,first,0,0,4,1,None),
            ("solo",native,both,0,4,1,1,None),
            ("double","cut",both,0,4,2,2,"solo"),
            ("four",cpp,both,0,4,4,1,"solo"),
            ("middle",one,both,0,4,2,1,"solo"),
            ("off","four",paused,4,6,1,1,None),
            ("many","double",paused,4,6,4,1,"off"),
            ("hybrid","solo",paused,4,6,2,2,"off"),
            ("tail","hybrid",active,6,10,1,1,None),
            ("last","off",active,6,10,2,2,"tail"),
            ("parallel","many",active,6,10,4,1,"tail"))


def trial(seed, rev, order, writer):
    folder = ROOT/f"{seed}-{rev}-{order}"
    prepare(folder, rev, order)
    trace = serial(folder,seed)
    previous = {}
    cases = marked_cases(folder,seed) if marked else original_cases(seed)
    for tag, source, edits, start, end, n, threads, control in cases:
        if isinstance(source,str):
            source = ["-r",f"mpi-{source}/restart-{start}/manifest"]
        dest = invoke(folder,"mpi-"+tag,source+edits,end,n,threads,tag.endswith("-auto") or tag in ("four","hybrid","parallel"))
        poses = merged("domains","--ranks",n,dest)
        points = {(int(r["step"]),int(r["id"])):r for r in csv.DictReader(poses,delimiter="\t")}
        assert len(poses)-1 == len(points) == 7*(end-start+1)
        for (t,i),r in points.items():
            assert r["partner"] == "-"
            if plane and i in range(1,5):
                assert float(r["z"]) == -50.
        counts = merged("counts", *(dest/f"DATA/copy_numbers_time_{k}.dat" for k in range(n)))
        files = [dest/f"DATA/observables_time_{k}.dat" for k in range(n)]
        if end == 0:
            labels = ["Time (s),byA,byC,recover"]
            assert all(path.read_text().splitlines() == labels for path in files)
        else:
            labels = merged("observables", *files)
        assert len(counts) == len(labels)+int(start == 0) == end-start+2
        stats = check(counts, labels, points)
        current = [digest(x) for x in (poses,counts,labels)]
        if control:
            assert current == previous[control], (folder,tag,control)
        previous[tag] = current
        events = [r for k in range(n) for r in table(dest/f"events-{k}.tsv")]
        cross = sum(int(r["cross"]) for r in events)
        writer.writerow([seed,rev,order,tag,n,threads,start,end,cross,*(stats[k] for k in ("P","byA","byC","byD","recover")),
                         *current,trace])
    print(seed,rev,order,"ok",flush=True)


if __name__ == "__main__":
    with (ROOT/"segments.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("seed reversible free_first stage ranks threads start end cross max_p by_a by_c by_d recovered positions counts labels serial".split())
        for key in product(seeds,(0,1),(0,1)):
            trial(*key,w)
            out.flush()
    rows = table(ROOT/"segments.tsv")
    assert all(any(int(r[k]) > 0 for r in rows) for k in ("by_c","by_d"))
    assert any(int(r["recovered"]) > 4 for r in rows)
