"""Resident point products at a soluble pair and two membrane contacts."""
import csv

from domain_dimer_add import model, observe, seeds, files, fast, stop, keys
from rank_regions import ROOT, digest, invoke, table


def setup(seed):
    folder = model(seed)
    base = folder/"model.inp"
    source = base.read_text().replace("end molecules","    C : 4 (s~U)\n    D : 4\nend molecules")
    first,second = [folder/(name+".inp") for name in ("c","d")]
    change,mix = first.read_text().split("start reactions\n")[1].split("A(s)+C")
    plane = second.read_text().split("start reactions\n")[1]
    first.write_text("start reactions\nA(s)+C"+mix)
    second.write_text("start reactions\n"+plane)
    source = source.replace("end reactions",change+"end reactions")
    base.write_text(source)
    extra = "A(s)+C"+mix.split("end reactions")[0]+plane
    (folder/"full.inp").write_text(source.replace("end reactions",extra.rstrip()))
    coords = folder/"coords"
    # All points already exist. A and B touch in the solvent. The
    # first C is near A and every C has its own D on the plane.
    positions = [(-1,1.75),(-5,-5),(5,-5),(5,6)]
    more = "".join(f"ATOM  {i+3:5} COM    {k} {i+3:5}    {x:8.3f}{y+delta:8.3f}{-12.:8.3f}\n"
                   for i,(k,delta,(x,y)) in enumerate((k,d,p) for k,d in (("C",0),("D",2)) for p in positions))
    coords.write_text(coords.read_text()+more)
    return folder


first = ["-a","c.inp"]
both = first+["-a","d.inp"]
off = both+["-a","off.inp"]
all_edits = off+["-a","slow.inp"]+(["-a","fast.inp"] if fast else [])


def serial(folder,seed):
    def stage(tag,args,end):
        return invoke(folder,tag,[*args,"--export-cpp"],end)
    start = ["-s",str(seed),"-c","coords"]
    source = stage("parent",start,0)
    current = source
    for name,edits,end in (("mixed",first,0),("plane",both,0),("active",both,4),
                           ("pause",off,4),("late",all_edits,stop)):
        orig = ["--import-cpp",current/files[1],"--cpp-rng",current/files[2]]
        a = stage(name,["-r",current/files[0],*edits],end)
        b = stage("cpp-"+name,orig+edits,end)
        for part in files:
            assert (a/part).read_bytes() == (b/part).read_bytes(), (folder,name,part)
        if name == "active":
            direct = stage("together",["-r",source/files[0],*both],end)
            model_path = folder/"model.inp"
            old = model_path.read_bytes()
            try:
                model_path.write_bytes((folder/"full.inp").read_bytes())
                full = stage("complete",start,end)
            finally:
                model_path.write_bytes(old)
            for part in ("copy_numbers_time.dat","trajectory.xyz","final_coords.xyz","observables_time.dat","rng_state"):
                expected = (a/part).read_bytes()
                assert expected == (direct/part).read_bytes() == (full/part).read_bytes(), (folder,part)
        current = a
    return digest((current/files[0]).read_text().splitlines())


def trial(seed,out):
    folder = setup(seed)
    serial_id = serial(folder,seed)
    native = ["--import-native", "parent/restart.rsdat","-s",str(seed)]
    cpp = ["--import-cpp","parent/restart.dat","-s",str(seed)]

    def resume(name,at):
        return ["-r",f"{name}/restart-{at}/manifest"]

    reference = {}
    for name,origin,edits,start,end,n,workers,balance,control in (
        ("first", native,first,0,0,2,2,False,None),
        ("both",resume("first",0),both,0,0,4,1,True,None),
        ("one",native,both,0,4,1,1,False,None),
        ("four",cpp,both,0,4,4,1,True,"one"),
        ("two",resume("both",0),both,0,4,2,2,True,"one"),
        ("immediate",resume("one",4),off,4,4,2,2,False,None),
        ("direct",resume("two",4),all_edits,4,stop,1,1,False,None),
        ("many",resume("four",4),all_edits,4,stop,4,1,True,"direct"),
        ("tail",resume("immediate",4),all_edits,4,stop,2,2,True,"direct"),
        ("last",resume("tail",stop),all_edits,stop,stop,1,1,False,None)):
        dest = invoke(folder,name,origin+edits,end,n,workers,balance)
        data,totals,hashes = observe(dest,n,start,end,10,activation=1)
        if control:
            assert data == reference[control], (folder,name)
        if name in ("both","one","immediate","direct","last"):
            prior = {"both":"first","one":"both","immediate":"one","direct":"immediate","last":"direct"}[name]
            assert data[start][0] == reference[prior][start][0], (folder,name,start)
        reference[name] = data
        out.writerow([seed,name,start,end,n,workers,*(totals[k] for k in keys),*hashes,serial_id])
        print(seed,name,sum(totals.values()),flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"segments.tsv").open("w") as stream:
        out = csv.writer(stream,delimiter="\t",lineterminator="\n")
        out.writerow(["seed","segment","start","end","ranks","threads",*keys,
                      "poses","events","counts","labels","changes","serial"])
        for seed in seeds:
            trial(seed,out)
            stream.flush()
    rows = table(ROOT/"segments.tsv")
    assert len(rows) == 10*len(seeds)
    for k in (keys if fast else keys[:3]):
        assert sum(int(row[k]) for row in rows) > 0, k
