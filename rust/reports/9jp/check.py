"""Follow each edited ID and replay the saved pre-edit, post-edit and late cuts."""
import csv
from io import StringIO
from itertools import product
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
if not __debug__ or len(sys.argv) > 3:
    raise SystemExit("review, --capture JOB or pass replay directory")
record = len(sys.argv) == 3 and sys.argv[1] == "--capture"
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
import domain_assembly_turnover_rates as test
from mixed_body_inputs import Mixture
base = test.base
cuts = (("advanced", 7, 4), ("again", 7, 3), ("final_many", 9, 4))
inputs = ["model.inp", "coords", "A.mol", "B.mol", "C.mol", *(s+".inp" for s in test.edits)]
sequence = ("one", "hold", "active", "final")


def members(tag, step, ranks):
    return [f"{tag}/restart-{step}/{f}" for f in ["manifest", *(f"rank-{i}.bin" for i in range(ranks))]]


def capture(job, runs):
    with ZipFile(here/"cuts.zip", "x") as saved:
        for name in sorted({r["case"] for r in runs}):
            paths = inputs + [f"{tag}/events-0.tsv" for tag in sequence]
            for cut in cuts:
                paths.extend(members(*cut))
            for path in paths:
                saved.writestr(ZipInfo(name+"/"+path), (job/name/path).read_bytes(), compress_type=ZIP_DEFLATED)


def audit(runs, pieces, mode):
    assert len(runs) == 18 and len(pieces) == 40
    writers = {}
    for tag, grid, workers, first, last, parent, prefix, ref in test.runs:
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
            born = base.births(t-1, test.rates[prefix-1][2]) if t > first and prefix else 0
            allocated += born
            live += born-int(row["removed"])
            assert [int(row[k]) for k in ("created","allocated","live")] == [born,allocated,live]
            assert live >= 2 and (mode == "state" or row["active"] == "0")
            if ref or tag == "tail":
                other = pieces[ref or "final",t]
                assert all(row[k] == other[k] for k in row if k != "run")
        assert all(run[k] == row[k] for k in ("allocated","live","retained"))
    assert len(set(writers.values())) == 5
    assert runs["paused"]["live"] == "2" and int(runs["final"]["live"]) > 2
    assert runs["off"]["retained"] == runs["again"]["retained"] == "0"


def history(saved, name, mix, pieces):
    snapshots = {}
    live, issued, edges, last = {0,1,2}, 3, 0, 0
    for tag in sequence:
        lines = saved.read(name+"/"+tag+"/events-0.tsv").decode()
        for offset, row in enumerate(csv.DictReader(StringIO(lines), delimiter="\t")):
            t = int(row["step"])
            assert (int(row["edit_kind"]), int(row["sites"])) == (mix.kind, mix.width)
            assert t == last + int(offset > 0)
            last = t
            created, removed = (base.edits([row], key) for key in ("created_ids", "removed_ids"))
            assert created == set(range(issued, issued+len(created)))
            assert removed <= live and all(mix.editable(i) for i in removed)
            if offset:
                item = pieces[tag,t]
                assert [int(item[k]) for k in ("created", "removed")] == [len(created), len(removed)]
            else:
                assert not created and not removed
            live = (live-removed) | created
            issued += len(created)
            edges += int(row["associations"])-int(row["releases"])
            assert all(i in live for i in range(3) if i != mix.kind)
            assert [int(row[k]) for k in ("particles","allocated","bonds")] == [len(live), issued, edges]
            assert snapshots.setdefault(t, live) == live
    assert last == 10
    return snapshots


def verify(saved, name, target, mode, sphere, runs, pieces, tmp):
    mix = Mixture(target)
    labels = {"added":"added", "lost":"lost", "bound":"bound"}
    if mode == "state":
        labels["changed"] = "changed"
    snapshots = history(saved, name, mix, pieces)
    if replay:
        folder, rebuilt, other = test.mixed_setup(mode, sphere, target)
        assert other == labels and rebuilt.kind == target and rebuilt.width == mix.width
        for path in inputs:
            assert (folder/path).read_bytes() == saved.read(name+"/"+path)
    else:
        folder = tmp/name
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
        if step == 7:
            if seven is None:
                seven = state
            assert state == seven
        if replay:
            ref = "final" if step == 7 else "tail"
            for tag, layout, workers in (("single","1x1x1",1), ("hybrid","1x2x1",2), ("many","2x1x2",1)):
                dest, n = base.run(folder, step, 10, parent+"_"+tag, layout, workers, parent,
                                   test.edits, hierarchical=True)
                trace = {step:(state,kept,checksum)}
                merged, _ = base.physical(mode,labels,dest,n,step,10,trace,csv.writer(StringIO()),
                                          rates=test.rates[-1][2:4], period=1, width=mix.width, mixture=mix)
                assert all(base.digest(merged[k]) == runs[ref][k] for k in base.outputs)
                for t in range(step+1,11):
                    assert trace[t][-1] == pieces["final",t]["components"]
    print(name, mix.width, *(runs[tag]["live"] for tag in ("hold","advanced","paused","final")),
          runs["advanced"]["retained"], runs["again"]["retained"], sep="\t")


if __name__ == "__main__":
    intervals, data = (base.table(here/(k+".tsv")) for k in ("combined","combined_components"))
    assert len(intervals) == 216 and len(data) == 480
    if record:
        capture(Path(sys.argv[2]), intervals)
    for control, prior in (("control","combined"),("control_components","combined_components")):
        assert (here/(control+".tsv")).read_bytes() == (here.parent/"9ix"/(prior+".tsv")).read_bytes()
    jobs, receipts = (base.table(here/(k+".tsv")) for k in ("queue","receipts"))
    assert len(jobs) == len(receipts) == 2
    for job, receipt in zip(jobs,receipts):
        assert all(job[k] == receipt[k] for k in ("job","test","queue"))
        assert receipt["state"] == "F" and receipt["exit"] == "0"
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.endswith("exit=0\n")
    print("case\twidth\theld\tactive\tstopped\treopened\tbefore_edits\tafter_edits")
    with ZipFile(here/"cuts.zip") as saved, TemporaryDirectory() as tmp:
        assert len(saved.namelist()) == 12*27
        for sphere, target, mode in product((False, True),range(3),("replace","state")):
            name = "ABC"[target]+"_"+mode+("_sphere" if sphere else "_box")
            runs = {r["run"]:r for r in intervals if r["case"] == name}
            pieces = {(r["run"],int(r["step"])):r for r in data if r["case"] == name}
            audit(runs,pieces,mode)
            verify(saved,name,target,mode,sphere,runs,pieces,Path(tmp))
    if replay:
        print("108 continuations, 252 component digests, 756 output digests verified")
