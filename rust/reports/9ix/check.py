"""Replay the same four rate files from either side of the step-seven edits."""
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
import domain_assembly_turnover_rates as test
from archive_history import History
base = test.base


def rows(file):
    return base.table(here/(file+".tsv"))


def jobs():
    requests, receipts = rows("queue"), rows("receipts")
    assert len(requests) == len(receipts) == 3
    for job, receipt in zip(requests, receipts):
        assert all(job[k] == receipt[k] for k in ("job", "test", "queue"))
        assert receipt["state"] == "F" and receipt["exit"] == "0"
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.rstrip().endswith("exit=0")


def compare(name, mode, sphere, outputs, cuts):
    writers = {}
    assert len(outputs) == 18 and len(cuts) == 40
    for tag, grid, workers, first, last, parent, prefix, ref in test.runs:
        run = outputs[tag]
        ranks = int(grid[0])*int(grid[2])*int(grid[4])
        assert [int(run[k]) for k in ("ranks", "threads", "start", "end", "prefix")] == [
            ranks, workers, first, last, prefix]
        assert writers.setdefault(prefix, run["writer"]) == run["writer"]
        assert run["history"] in writers.values()
        if last > first or not int(run["retained"]):
            assert run["history"] == run["writer"]
        if mode == "shared" and tag in ("now", "immediate"):
            assert run["history"] == writers[0] and int(run["retained"]) == 2
        if ref:
            assert all(run[k] == outputs[ref][k] for k in base.outputs)
        if parent:
            initial = cuts[parent, first]
            allocated, live = int(initial["allocated"]), int(initial["live"])
        else:
            allocated = live = 2
        for t in range(min(first+1, last), last+1):
            cut = cuts[tag, t]
            assert cut["writer"] == run["writer"]
            born = base.births(t-1, test.rates[prefix-1][2]) if t > first and prefix else 0
            assert int(cut["created"]) == born
            allocated += born
            live += born-int(cut["removed"])
            assert (int(cut["allocated"]), int(cut["live"])) == (allocated, live)
            if ref or tag == "tail":
                want = cuts[ref or "final", t]
                assert all(cut[k] == want[k] for k in cut if k != "run")
        assert all(run[k] == cut[k] for k in ("allocated", "live", "retained"))
    assert len(set(writers.values())) == 5
    assert outputs["paused"]["live"] == "0" and int(outputs["final"]["live"]) > 0
    assert int(outputs["advanced"]["retained"]) > 0 and outputs["again"]["retained"] == "0"
    print(name, outputs["hold"]["live"], outputs["advanced"]["live"],
          outputs["paused"]["live"], outputs["final"]["live"],
          outputs["advanced"]["retained"], outputs["again"]["retained"], sep="\t")

    labels = {"added":"added", "lost":"lost", "bound":"bound"}
    if mode in base.stateful:
        labels["changed"] = "changed"
    if mode == "shared":
        labels = dict.fromkeys(labels, "net")
    poses = [p for r in range(3) for p in base.table(here/name/"again"/f"particles-{r}.tsv")]
    live_ids = {int(p["id"]) for p in poses}
    assert all(p["step"] == "7" for p in poses)
    assert len(poses) == len(live_ids) == int(outputs["again"]["live"])
    if replay:
        folder, declared = test.setup(mode, sphere)
        assert declared == labels
        for row in (here/name/"inputs.sha256").read_text().splitlines():
            key, file = row.split()
            assert sha256((folder/file).read_bytes()).hexdigest() == key

    common = None
    for parent, n in (("advanced", 4), ("again", 3)):
        row = cuts[parent, 7]
        allocated, edges = int(row["allocated"]), int(row["bonds"])
        writer, states, bound, totals, kept, checksum = base.inspect(
            here/name/parent, 7, n, base.modes[mode], labels, allocated, live_ids, edges)
        assert (str(writer), str(kept), checksum) == (row["writer"], row["retained"], row["components"])
        assert all(int(p["sites"].split("|")[-1].split(",")[3]) == states[int(p["id"])] for p in poses)
        state = (states, bound, allocated, edges, totals)
        if common is None:
            common = state
        assert state == common
        if not replay:
            continue
        shutil.copytree(here/name/parent/"restart-7", folder/parent/"restart-7")
        for suffix, shape, workers in (("one","1x1x1",1), ("hybrid","2x1x1",2), ("many","2x2x1",1)):
            dest, count = base.run(folder, 7, 10, parent+"_"+suffix, shape, workers, parent,
                                   test.edits, hierarchical=True)
            trace = {7:(state, kept, checksum)}
            actual, _ = base.physical(mode, labels, dest, count, 7, 10, trace, csv.writer(StringIO()),
                                      rates=test.rates[-1][2:4], period=1)
            assert all(base.digest(actual[k]) == outputs["final"][k] for k in base.outputs)
            for t in range(8, 11):
                replay_history.compare(name, dest.name, t, cuts["final", t], *trace[t][-2:])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    replay_history = History()
    jobs()
    intervals, checkpoints = rows("combined"), rows("combined_components")
    assert len(intervals) == 108 and len(checkpoints) == 240
    print("case\theld\tactive\tstopped\treopened\tbefore_edits\tafter_edits")
    for sphere in (False, True):
        for mode in test.modes:
            name = mode+("_sphere" if sphere else "_box")
            compare(name, mode, sphere, {r["run"]:r for r in intervals if r["case"] == name},
                    {(r["run"], int(r["step"])):r for r in checkpoints if r["case"] == name})
    if replay:
        replay_history.finish(base.root)
        print("Verified 36 continuations and 108 component digests")
