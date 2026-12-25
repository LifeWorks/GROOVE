"""Move pending turnover and transmission rate changes between deterministic workers."""
import csv
from itertools import product
import os
from pathlib import Path
import sys
import compartment_rates
import population_rates
from point_workers import launcher, restart


def cases(group):
    if group.startswith("catalytic_"):
        import catalytic_rates
        kind = group.removeprefix("catalytic_")
        for variant, action, seed in catalytic_rates.cases(kind):
            if seed in (17, 123):
                yield kind, variant, seed, action
    elif group.startswith("unary_"):
        import unary_rates
        for a, b, schedule, seed in unary_rates.cases(group.removeprefix("unary_")):
            if seed in (17,123):
                yield a, b, seed, schedule
    elif group=="turnover":
        yield from product(("box","sphere"),("loss","both"),(17,123),("retune","reopen","released"))
    elif group=="pair":
        yield from product(("pair1","pair2"),("bound","retune","reopen","slow"),(17,123),("pair",))
    elif group=="transfer":
        yield from product(("point","arm","rod","center","tip"),("inward","outward"),(2,832),("transfer",))
    else:
        raise ValueError(group)


def prepare(folder, group, scenario):
    shape, mode, seed, schedule = scenario
    if group.startswith("catalytic_"):
        import catalytic_rates
        assert group == "catalytic_"+shape
        catalytic_rates.prepare(folder, shape, mode, schedule)
        start, cut = 1, 3
        edits = ("pause", "resume")
        flags = ["--serial-neighbors"]
        coords = "coords"
        stage = "9hm"
        match = dict(group=shape, variant=mode, seed=seed, action=schedule)
    elif group.startswith("unary_"):
        import unary_rates
        kind = group.removeprefix("unary_")
        flags, _ = unary_rates.prepare(folder,kind,shape,mode,schedule)
        start, cut = 1, 3
        edits = ("first","second")
        coords = "coords"
        stage = "9hi"
        match = dict(group=kind,shape=shape,variant=mode,seed=seed,schedule=schedule)
    elif group=="turnover":
        width = 7 if seed==123 else 3
        ordered = int(mode=="both")
        folder.mkdir()
        population_rates.prepare(folder,width,ordered,mode,schedule,shape,"all")
        start, edits = population_rates.changes(schedule)
        cut = start
        flags = ["--serial-neighbors"]
        coords = "coords"
        stage = "9hd"
        match = dict(geometry=shape,mode=mode,seed=seed,schedule=schedule,
                     width=width,ordered=ordered,labels="all")
    else:
        cut, _, _ = compartment_rates.prepare(folder,group,shape,mode)
        start = 1
        edits = ("first","second")
        flags = []
        coords = "initial.txt"
        stage = "9hh"
        match = dict(kind=group,shape=shape,case=mode,seed=seed)
    with Path(f"rust/reports/{stage}/rates.tsv").open() as f:
        baseline, = [r for r in csv.DictReader(f,delimiter="\t")
                     if all(r[k]==str(v) for k,v in match.items())]
    if group == "turnover" and shape == "sphere":
        # The first daughter now takes the serial release displacement (#308).
        # The independent 9kw control changes only the native digest (#322).
        with Path("rust/reports/9kw/after/turnover_rates_sphere_all.tsv").open() as f:
            current, = [r for r in csv.DictReader(f, delimiter="\t")
                        if all(r[k] == str(v) for k, v in match.items())]
        changed = {k for k, value in current.items() if baseline[k] != value}
        shifted = schedule == "released" and (mode == "both" or seed == 123)
        assert changed == ({"sha256"} if shifted else set()), (scenario, changed)
        baseline = current
    return start, cut, edits, flags, ["-s",str(seed),"-c",coords], baseline


def run(work, group, scenario):
    folder = work/"-".join(map(str,scenario))
    start,cut,edits,flags,source,baseline = prepare(folder,group,scenario)
    launch,records,files = launcher(work,scenario,folder,edits,flags)
    current = launch("parent","serial",source,start,[])
    moved = launch("origin","mpi",source,start,[],"parent")
    between = group.startswith(("unary_", "catalytic_"))
    for i,engine in enumerate(("rayon","local")):
        name = "edit"+str(i)
        step = start if between and i==0 else cut
        if i==1 and between:
            current = launch("middle","serial",current,cut,edits[:1])
            moved = launch("between","hybrid",moved,cut,edits[:1],"middle")
        current = launch(name,"serial",current,step,edits[:i+1],export=i==1)
        moved = launch("stage"+str(i),engine,moved,step,edits[:i+1],name,export=i==1)
        header, meta = (folder/name/restart).read_text().splitlines()[:2]
        version = header.split()[1]
        if version=="44":
            version = meta.split()[1]
        if group.startswith("catalytic_"):
            if i == 1:
                assert files[name]["restart.dat"] == baseline["cut_sha256"]
        else:
            assert version==baseline[("first" if between else "middle","edited")[i]]
    launch("direct","serial",current,10)
    assert files["direct"][restart]==baseline["sha256"], (folder,"serial control")
    for engine in ("rayon","mpi","local","hybrid"):
        launch("full_"+engine,engine,moved,10,reference="direct")
    launch("later","serial",current,5)
    saved = launch("cut","hybrid",moved,5,reference="later")
    launch("tail","serial",saved,10)
    for engine in ("local","threaded"):
        launch("tail_"+engine,engine,saved,10,reference="tail")
    assert files["tail"][restart]==baseline["sha256"]
    serial = ["--import-cpp","stage1/restart.dat","--cpp-rng","stage1/rng_state"]
    launch("imported","serial",serial,10)
    launch("return","hybrid",serial,10,reference="imported")
    for name in ("rng_state","final_coords.xyz","trajectory.xyz","copy_numbers_time.dat","observables_time.dat"):
        assert files["direct"][name]==files["imported"][name], (folder,name)
    return records


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=2:
        raise SystemExit("rate_workers.py PBS_RESULT")
    work=Path(sys.argv[1])
    group=os.environ["POINT_SET"].removeprefix("rigid_rates_")
    with (work/"rate_workers.tsv").open("w") as f:
        writer=csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow(("shape variant seed schedule part engine ranks threads local step changes reference "
                         "files full_sha256 restart_sha256 contests population_edits").split())
        for key in cases(group):
            print(*key,flush=True)
            writer.writerows(run(work,group,key))
            f.flush()
