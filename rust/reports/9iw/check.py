"""Read committed NRAM4 cuts and optionally resume them without the source job."""
import csv
from hashlib import sha256
from io import StringIO
from pathlib import Path
import re
import shutil
import sys

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
revised = here.parent/"9jn"
two_sites = sys.argv[1:2] == ["--two-sites"]
if two_sites:
    sys.argv.pop(1)
    here = here.parent/"9jh/order"
post_join = sys.argv[1:2] == ["--post-join"]
if post_join:
    sys.argv.pop(1)
data = (revised/"two" if two_sites else revised) if post_join else here
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
import domain_assembly_turnover as case
from archive_history import History
if two_sites:
    case.modes = dict.fromkeys(("empty", "birth", "replace"), 2)


def verify_jobs():
    jobs = case.table(here/"queue.tsv")
    receipts = case.table(here/"receipts.tsv")
    assert len(jobs) == len(receipts) == 8
    for job, receipt in zip(jobs, receipts):
        assert all(job[k] == receipt[k] for k in ("job", "test", "queue"))
        assert receipt["state"] == "F" and receipt["exit"] == ("101" if job["job"] == "335824" else "0")
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.rstrip().endswith("exit="+receipt["exit"])
        if job["job"] in {"335826", "335828", "335829", "335830"}:
            n = sum(map(int, re.findall(r"test result: ok\. (\d+) passed", log)))
            assert n == {"335826":12, "335828":773, "335829":664, "335830":50}[job["job"]]
    assert len(case.table(here/"space.tsv")) == 93


def archive(name):
    return (data if post_join and name == "birth_box" else here)/name


def verify_cut(name, mode, labels, cuts):
    ledger = case.table(archive(name)/"events.tsv")
    assert [int(r["step"]) for r in ledger] == list(range(11))
    live, allocated = {0, 1}, 2
    peak = created = removed = formed = released = 0
    for t, row in enumerate(ledger[1:], 1):
        born = case.edits([row], "created_ids")
        lost = case.edits([row], "removed_ids")
        count = 0 if mode == "empty" else case.births(t-1)
        assert born == set(range(allocated, allocated+count)) and lost <= live
        allocated += count
        live = (live-lost) | born
        formed += int(row["associations"])
        released += int(row["releases"])
        created += count
        removed += len(lost)
        assert int(row["particles"]) == len(live) and int(row["allocated"]) == allocated
        assert int(row["bonds"]) == formed-released
        peak = max(peak, len(live))
        item = cuts["one", t]
        assert [int(item[k]) for k in ("allocated", "live", "created", "removed", "bonds")] == [
            allocated, len(live), count, len(lost), formed-released]
        if t == 7:
            writer, states, bound, counters, kept, digest = case.inspect(
                archive(name), t, 3, case.modes[mode], labels, allocated, live, formed-released)
            sample = cuts["thirds", t]
            assert [str(v) for v in (writer, len(bound), sum(states.values()), kept, digest)] == [
                sample[k] for k in ("writer", "bound", "active", "retained", "components")]
            record = ((states, bound, allocated, formed-released, counters), kept, digest)
    assert len(live) == 2+created-removed
    if mode == "empty":
        assert peak == created == 0
    if mode in case.stateful:
        assert 0 < removed < created and formed > 0 and released > 0
    print(name, created, removed, peak, len(live), formed, released, record[1], sep="\t")
    return record


def review():
    history = History()
    if not two_sites:
        verify_jobs()
    segments = case.table(data/"turnover.tsv")
    components = case.table(data/"turnover_components.tsv")
    cases = 2*len(case.modes)
    assert len(segments) == 6*cases and len(components) == 31*cases
    print("case\tcreated\tremoved\tpeak\tfinal\tformed\treleased\tretained_at_7")
    for sphere in (False, True):
        for mode in case.modes:
            name = mode+("_sphere" if sphere else "_box")
            outputs = {x["run"]: x for x in segments if x["case"] == name}
            cuts = {(x["run"], int(x["step"])): x for x in components if x["case"] == name}
            assert len(outputs) == 6 and len(cuts) == 31
            for tag, shape, workers, first, last, _, _ in case.layouts:
                row = outputs[tag]
                n = int(shape[0])*int(shape[2])*int(shape[4])
                assert [int(row[k]) for k in ("ranks", "threads", "start", "end")] == [n, workers, first, last]
                for t in range(min(first+1, last), last+1):
                    got, expected = cuts[tag, t], cuts["one", t]
                    for k in ("allocated", "live", "bonds", "bound", "active", "retained", "components"):
                        assert got[k] == expected[k]
                    assert got["writer"] == cuts["one" if tag == "one" else "four", 1]["writer"]
                    for k in ("created", "removed"):
                        assert got[k] == (expected[k] if first < last else "0")
            assert all(outputs["one"][k] == outputs["four"][k] for k in case.outputs if k != "domains")
            fields = {"bound", "added", "lost", "changed"}
            if mode not in case.stateful:
                fields.remove("changed")
            if mode in {"birth", "empty"}:
                fields.remove("lost" if mode == "birth" else "added")
            labels = {x:"net" if mode == "shared" else x for x in fields}
            record = verify_cut(name, mode, labels, cuts)
            if not replay:
                continue
            folder, observed = case.setup(mode, sphere)
            assert observed == labels
            for row in (here/name/"inputs.sha256").read_text().splitlines():
                key, path = row.split()
                assert sha256((folder/path).read_bytes()).hexdigest() == key
            shutil.copytree(archive(name)/"restart-7", folder/"thirds/restart-7")
            for tag, grid, workers in (("single","1x1x1",1), ("hybrid","1x2x1",2), ("many","2x2x1",1)):
                dest, n = case.run(folder, 7, 10, tag, grid, workers, "thirds", hierarchical=True)
                actual = {7:record}
                merged, _ = case.physical(mode, labels, dest, n, 7, 10, actual, csv.writer(StringIO()))
                assert all(case.digest(merged[k]) == outputs["rest"][k] for k in case.outputs)
                for t in range(8, 11):
                    history.compare(name, tag, t, cuts["one", t], *actual[t][-2:])
    if replay:
        history.finish(case.root)
        print(f"Verified {3*cases} continuations and {9*cases} saved component digests")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    review()
