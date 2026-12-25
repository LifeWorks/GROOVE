"""Follow each edited ID and replay the saved pre-edit, post-edit and late cuts."""
import csv
from io import StringIO
from itertools import product
import os
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

here = Path(__file__).resolve().parent
separate = sys.argv[1:2] == ["--separate"]
introduced = sys.argv[1:2] == ["--introduced"]
sources = introduced or sys.argv[1:2] == ["--sources"]
many = sources or sys.argv[1:2] == ["--many"]
if separate or many:
    del sys.argv[1]
    here = here.parent/("9kg" if introduced else "9kd" if sources else "9ka" if many else "9jr")
sys.path.insert(0, str(here.parents[1]/"pbs"))
if not __debug__ or len(sys.argv) > 3:
    raise SystemExit("review, --capture JOB or pass replay directory")
record = len(sys.argv) == 3 and sys.argv[1] == "--capture"
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
import domain_assembly_turnover_rates as test
from mixed_body_inputs import Mixture
if many:
    os.environ["MANY_SOURCES"] = str(int(sources))
    if sources:
        from many_sources import Sources
    import domain_many_sinks as multi
base = test.base
cuts = (("advanced", 7, 4), ("again", 7, 3), ("final_many", 9, 4))
inputs = ["model.inp", "coords", "A.mol", "B.mol", "C.mol", *(s+".inp" for s in test.edits)]
sequence = ("one", "hold", "active", "final")
early = ()
prefix_files = ()
if introduced:
    sys.path.insert(0,str(here))
    import introduced_population as added
    from domain_new_population import prefix as prefix_files
    inputs.extend(s+".inp" for s in prefix_files)
    early = added.cuts


def members(tag, step, ranks):
    return [f"{tag}/restart-{step}/{f}" for f in ["manifest", *(f"rank-{i}.bin" for i in range(ranks))]]


def capture(job, runs):
    with ZipFile(here/"cuts.zip", "x") as saved:
        for name in sorted({r["case"] for r in runs}):
            paths = inputs + [f"{tag}/events-0.tsv" for tag in sequence]
            for cut in early + cuts:
                paths.extend(members(*cut))
            for path in paths:
                saved.writestr(ZipInfo(name+"/"+path), (job/name/path).read_bytes(), compress_type=ZIP_DEFLATED)


def source_counts(mix,t,prefix):
    mean = test.rates[prefix-1][2] if prefix else 0
    return [base.births(t-1,mix.mean(k,mean),order) if mean else 0 for order,k in enumerate(mix.sources)]


def audit(runs, pieces, mode, target):
    if sources:
        mix = Sources(target,mode)
    assert len(runs) == 18 and len(pieces) == 40
    writers = {}
    for tag, grid, workers, first, last, parent, prefix, ref in test.runs:
        if introduced and parent is None:
            first = 1
        run = runs[tag]
        ranks = int(grid[0])*int(grid[2])*int(grid[4])
        assert [int(run[k]) for k in ("ranks","threads","start","end","prefix")] == [
            ranks, workers, first, last, prefix]
        assert writers.setdefault(prefix, run["writer"]) == run["writer"]
        assert run["history"] in writers.values()
        if first != last or not int(run["retained"]):
            assert run["history"] == run["writer"]
        assert run["reference"] == (ref or "-")
        if ref:
            assert all(run[k] == runs[ref][k] for k in base.outputs)
        if parent:
            before = pieces[parent,first]
            allocated, live = int(before["allocated"]), int(before["live"])
        else:
            allocated = live = 3
        for t in range(min(first+1,last), last+1):
            row = pieces[tag,t]
            assert row["writer"] == run["writer"]
            if sources:
                born = sum(source_counts(mix,t,prefix)) if t > first else 0
            else:
                born = base.births(t-1, test.rates[prefix-1][2]) if t > first and prefix and mode != "empty" else 0
            allocated += born
            live += born-int(row["removed"])
            assert [int(row[k]) for k in ("created","allocated","live")] == [born,allocated,live]
            assert live >= (0 if mode == "triple" else 1 if many else 2) and (mode in ("state","overlap") or row["active"] == "0")
            if ref or tag == "tail":
                other = pieces[ref or "final",t]
                assert all(row[k] == other[k] for k in row if k != "run")
        assert all(run[k] == row[k] for k in ("allocated","live","retained"))
    assert len(set(writers.values())) == 5
    if many:
        assert runs["hold"]["live"] == "3"
        if mode == "empty":
            assert all(r["allocated"] == "3" for r in runs.values())
            assert int(runs["paused"]["live"]) <= int(runs["advanced"]["live"])
            assert runs["final"]["live"] == runs["advanced"]["live"]
        else:
            assert int(runs["final"]["live"]) > int(runs["paused"]["live"])
    elif separate:
        for tag, row in runs.items():
            assert int(row["allocated"])-int(row["live"]) in (0,1)
        assert int(runs["final"]["live"]) > int(runs["paused"]["live"]) > 2
    else:
        assert runs["paused"]["live"] == "2" and int(runs["final"]["live"]) > 2
    assert runs["off"]["retained"] == runs["again"]["retained"] == "0"


def history(saved, name, mix, pieces):
    snapshots = {}
    live, issued, edges, last = {0,1,2}, 3, 0, 0
    if introduced:
        last = 1
        edges = int("_bound_" in name)
    for tag in sequence:
        lines = saved.read(name+"/"+tag+"/events-0.tsv").decode()
        for offset, row in enumerate(csv.DictReader(StringIO(lines), delimiter="\t")):
            t = int(row["step"])
            if sources:
                assert (row["sources"],row["sinks"]) == mix.schema()
                prefix = {"one":0,"hold":1,"active":2,"final":4}[tag] if offset else 0
                counts = source_counts(mix,t,prefix)
                assert list(map(int,row["birth_counts"].split(","))) == counts
                for kind,n in zip(mix.sources,counts):
                    mix.issued.extend([kind]*n)
            elif many:
                assert tuple(row[k] for k in ("source_kind","source_sites","sinks")) == mix.schema()
            elif separate:
                fields = ("source_kind", "source_sites", "sink_kind", "sink_sites")
                assert tuple(int(row[k]) for k in fields) == (*mix.member(mix.kind), *mix.member(mix.sink))
            else:
                assert (int(row["edit_kind"]), int(row["sites"])) == (mix.kind, mix.width)
            assert t == last + int(offset > 0)
            last = t
            created, removed = (base.edits([row], key) for key in ("created_ids", "removed_ids"))
            assert created == set(range(issued, issued+len(created)))
            assert removed <= live and all(mix.retirable(i) for i in removed)
            if offset:
                item = pieces[tag,t]
                assert [int(item[k]) for k in ("created", "removed")] == [len(created), len(removed)]
            else:
                assert not created and not removed
            live = (live-removed) | created
            issued += len(created)
            if sources:
                assert issued == len(mix.issued)
            edges += int(row["associations"])-int(row["releases"])
            assert all(i in live for i in range(issued) if not mix.retirable(i))
            assert [int(row[k]) for k in ("particles","allocated","bonds")] == [len(live), issued, edges]
            assert snapshots.setdefault(t, live) == live
    assert last == 10
    return snapshots


def verify(saved, name, target, mode, sphere, runs, pieces, tmp):
    if sources:
        mix = Sources(target,mode)
        labels = {"bound":"bound"}
        labels.update({label:label for label in mix.creation.values()})
        labels.update(dict(zip(("lost","other","last"),mix.removal.values())))
    elif many:
        from many_sinks import Sinks
        mix = Sinks(target,mode)
        labels = {"lost":"lost","bound":"bound","other":"lost" if mix.shared else "other"}
        if mix.source is not None:
            labels["added"] = "added"
    else:
        mix = Mixture(*target) if separate else Mixture(target)
        labels = {"added":"added", "lost":"lost", "bound":"bound"}
    if mode in ("state","overlap"):
        labels["changed"] = "changed"
    if replay:
        if many:
            folder = base.root/name
            rebuilt,other = multi.setup(folder,target,mode,sphere)
            if introduced:
                added.split(folder, "_bound_" in name)
        else:
            folder, other, rebuilt = test.mixed_setup(mode, sphere, target)
        assert other == labels and vars(rebuilt) == vars(mix)
        for path in inputs:
            assert (folder/path).read_bytes() == saved.read(name+"/"+path)
    else:
        folder = tmp/name
    if introduced:
        added.verify(saved,folder,name,mix,labels,runs,pieces,replay,members)
    snapshots = history(saved, name, mix, pieces)
    if sources:
        issued = mix.issued.copy()
    seven = None
    for parent, step, ranks in cuts:
        row = pieces[parent,step]
        (folder/parent/f"restart-{step}").mkdir(parents=True)
        for path in members(parent,step,ranks):
            (folder/path).write_bytes(saved.read(name+"/"+path))
        allocated, bonds = int(row["allocated"]), int(row["bonds"])
        writer, states, bound, totals, kept, checksum = base.inspect(
            folder/parent, step, ranks, mix.width, labels, allocated, snapshots[step], bonds, mixture=mix)
        assert [str(writer), str(kept), checksum] == [row[k] for k in ("writer","retained","components")]
        state = (states, bound, allocated, bonds, totals)
        if many:
            multi.verify_state(mix,state)
        elif separate:
            assert mix.kind in states and states[mix.kind] == 0
            assert all(states[i] == int(mode == "state") for i in range(3, allocated))
            assert totals["added"] == allocated-2 and totals["lost"] == int(mix.sink in states)
            if mode == "state":
                assert totals["changed"] in (0, 1)
        if step == 7:
            if seven is None:
                seven = state
            assert state == seven
        if replay:
            ref = "final" if step == 7 else "tail"
            for tag, layout, workers in (("single","1x1x1",1), ("hybrid","1x2x1",2), ("many","2x1x2",1)):
                dest, n = base.run(folder, step, 10, parent+"_"+tag, layout, workers, parent,
                                   prefix_files+test.edits, hierarchical=True)
                if sources:
                    mix.issued = issued[:allocated]
                trace = {step:(state,kept,checksum)}
                merged, _ = base.physical(mix.mode if many else mode,labels,dest,n,step,10,trace,csv.writer(StringIO()),
                                          rates=test.rates[-1][2:4], period=2 if many else 1,
                                          width=mix.width, mixture=mix)
                if sources:
                    assert mix.issued == issued
                assert all(base.digest(merged[k]) == runs[ref][k] for k in base.outputs)
                for t in range(step+1,11):
                    assert trace[t][-1] == pieces["final",t]["components"]
    print(name, mix.width, *(runs[tag]["live"] for tag in ("hold","advanced","paused","final")),
          runs["advanced"]["retained"], runs["again"]["retained"], sep="\t")


if __name__ == "__main__":
    intervals, data = (base.table(here/(k+".tsv")) for k in ("combined","combined_components"))
    targets = [(i,j) for i in range(3) for j in range(3) if i != j] if separate else list(range(3))
    scenarios = multi.scenarios if many else ("replace","state")
    if introduced:
        targets = [1]
        scenarios = [mode+"_"+kind for kind in ("free","bound") for mode in scenarios]
    cases = len(targets)*len(scenarios)*2
    assert len(intervals) == cases*18 and len(data) == cases*40
    if record:
        capture(Path(sys.argv[2]), intervals)
    controls = () if many else (("control","combined"),("control_components","combined_components"))
    for control, prior in controls:
        ref = here.parent/("9jp" if separate else "9ix")
        assert (here/(control+".tsv")).read_bytes() == (ref/(prior+".tsv")).read_bytes()
    if separate:
        assert (here/"prior.tsv").read_bytes() == (here.parent/"9jp/summary.tsv").read_bytes()
    jobs, receipts = (base.table(here/(k+".tsv")) for k in ("queue","receipts"))
    assert len(jobs) == len(receipts) == (1 if many else 7 if separate else 2)
    for job, receipt in zip(jobs,receipts):
        assert all(job[k] == receipt[k] for k in ("job","test","queue"))
        assert receipt["state"] == "F" and receipt["exit"] == "0"
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.endswith("exit=0\n")
        if separate:
            count = {"serial":790,"functional":681,"bodies":20,"regions":12}.get(job["test"])
            if count:
                assert sum(map(int,re.findall(r"test result: ok\. (\d+) passed", log))) == count
    print("case\twidth\theld\tactive\tstopped\treopened\tbefore_edits\tafter_edits")
    with ZipFile(here/"cuts.zip") as saved, TemporaryDirectory() as tmp:
        expected = 27+len(prefix_files)+sum(1+n for _,_,n in early)
        assert len(saved.namelist()) == len(set(saved.namelist())) == cases*expected
        for sphere, target, mode in product((False, True),targets,scenarios):
            tag = "_to_".join("ABC"[i] for i in target) if separate else "ABC"[target]
            name = tag+"_"+mode+("_sphere" if sphere else "_box")
            runs = {r["run"]:r for r in intervals if r["case"] == name}
            pieces = {(r["run"],int(r["step"])):r for r in data if r["case"] == name}
            if introduced:
                mode = mode.rsplit("_",1)[0]
            audit(runs,pieces,mode,target)
            verify(saved,name,target,mode,sphere,runs,pieces,Path(tmp))
    if replay:
        tests = len(early)*3
        print(cases*(9+2*tests), "continuations,", cases*(21+5*tests), "component digests,",
              cases*(63+14*tests), "output digests verified")
