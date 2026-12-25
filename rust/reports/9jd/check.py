"""Recompute conditional removals, switched IDs and restart equivalence from 9jd."""
from collections import Counter
import csv
from io import StringIO
from itertools import product
import math
from pathlib import Path
import re
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
data = here
if sys.argv[1:2] == ["--post-join"]:
    sys.argv.pop(1)
    data = here.parent/"9jn"
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
from domain_assembly_catalytic import layouts, outputs, schedules, setup, run, physical, digest
from domain_assembly_turnover import births, inspect, table, root
from archive_history import History


def ids(value):
    if value == "-":
        return set()
    tokens = list(map(int,value.split(",")))
    assert sorted(set(tokens)) == tokens
    return set(tokens)


def events(case, rows, schedule, site, totals):
    live = {0,1}
    active, linked = set(), set()
    issued = 2
    for t in range(11):
        row = rows[t]
        assert int(row["step"]) == t and row["case"] == case
        born, lost, joined, released, changed, now = map(
            ids, (row[k] for k in ("new","lost","joined","released","changed","active")))
        count = births(t-1) if t else 0
        assert born == set(range(issued, issued+count))
        assert lost <= active and released <= linked and not (changed & active)
        assert not (born & changed) and not (joined & now)
        issued += count
        live = live.union(born)-lost
        active = (active-lost).union(changed)
        linked = (linked-released).union(joined)
        assert now == active and now <= live and linked <= live and not (linked & now)
        assert (len(live),len(linked)) == (int(row["live"]),int(row["bonds"]))
        if schedule == "ordinary":
            assert not now and not changed
        if schedule == "catalytic":
            assert changed == released
        if t == 1 and schedule != "mixed":
            assert joined == {0 if site == "c" else 1}
        if t == 2 and schedule == "catalytic":
            assert changed == {0 if site == "c" else 1}
        totals.update(births=count, removed=len(lost), joins=len(joined), releases=len(released),
                      changed=len(changed), on_release=len(changed & released),
                      switched_free=len(changed-released), initial_bond=int(t == 1 and bool(linked)))
    totals.update(cases=1)


def check_history(case, runs, raw, decisions):
    assert len(runs) == 6 and len(raw) == 31
    records = {(r["run"],int(r["step"])): r for r in raw}
    assert len(records) == len(raw)
    writer = {}
    for row, (tag, grid, workers, start, end, _, _) in zip(runs,layouts):
        assert row["case"] == case and row["run"] == tag
        assert tuple(map(int, (row[k] for k in ("ranks","threads","start","end")))) == (
            math.prod(map(int,grid.split("x"))), workers, start, end)
        assert all(re.fullmatch("[a-f0-9]{64}",row[k]) for k in outputs)
        for t in range(min(start+1,end),end+1):
            r = records[tag,t]
            assert r["case"] == case
            assert writer.setdefault(tag=="one",r["writer"]) == r["writer"]
            assert all(r[k] == records["one",t][k] for k in (
                "allocated","live","bonds","bound","active","retained","components"))
            e = decisions[t]
            assert r["live"] == e["live"] and r["bonds"] == e["bonds"]
            assert int(r["active"]) == len(ids(e["active"]))
            assert int(r["created"]) == (len(ids(e["new"])) if t > start else 0)
            assert int(r["removed"]) == (len(ids(e["lost"])) if t > start else 0)
            assert re.fullmatch("[0-9a-f]{64}",r["components"])
        if tag == "four":
            assert all(row[k] == runs[0][k] for k in outputs if k != "domains")
    assert len(set(writer.values())) == 2
    return records


def restore(saved, case, width, site, schedule, sphere, records, runs, decisions):
    mode = "shared" if width == 7 else "state"
    index = "cq".index(site)
    folder, labels = setup(mode,sphere,width=width,case=case.rsplit("_",1)[0],
                           release=(site,*schedules[schedule]))
    cut = folder/"still/restart-1"
    cut.mkdir(parents=True)
    for name in ("manifest","rank-0.bin","rank-1.bin"):
        (cut/name).write_bytes(saved.read(case+"/"+name))
    entry = records["still",1]
    issued, n = int(entry["allocated"]), int(entry["bonds"])
    live = set(range(issued))
    writer, states, bound, counters, kept, checksum = inspect(
        folder/"still",1,2,width,labels,issued,live,n,active=index)
    assert str(writer) == entry["writer"] and checksum == entry["components"]
    assert {i for i,v in states.items() if v} == ids(decisions[1]["active"])
    checkpoints = {1: ((states,bound,issued,n,counters),kept,checksum)}
    for (tag, grid, workers, start, end, parent, hierarchy), row in zip(layouts[-2:],runs[-2:]):
        dest, ranks = run(folder,start,end,tag,grid,workers,parent,hierarchical=hierarchy)
        history = StringIO()
        merged, _ = physical(mode,labels,dest,ranks,start,end,checkpoints,
                             csv.writer(history),width=width,active=index,newborn=0)
        assert all(digest(merged[k]) == row[k] for k in outputs)
        actual = list(csv.reader(StringIO(history.getvalue())))
        assert len(actual) == end-start
        for t, current in enumerate(actual, start+1):
            expected = records[tag,t]
            assert list(expected)[-2:] == ["retained", "components"]
            assert current[:-2] == list(expected.values())[:-2]
            replay_history.compare(case, tag, t, expected, *current[-2:])


def check():
    runs, raw, actions = (table(data/("catalytic_"+part+".tsv"))
                          for part in ("population","components","decisions"))
    assert (len(runs),len(raw),len(actions)) == (216,1116,396)
    scores = {}
    cases = product((False,True),(2,4,7),"cq",schedules)
    with ZipFile(here/"cuts.zip") as saved:
        assert len(saved.namelist()) == 108 and len(set(saved.namelist())) == 108
        for i,(sphere,width,site,schedule) in enumerate(cases):
            shape = "sphere" if sphere else "box"
            case = f"{schedule}_{site}_{width}_{shape}"
            selected, trace = runs[6*i:6*i+6], actions[11*i:11*i+11]
            totals = scores.setdefault((shape,schedule),Counter())
            events(case,trace,schedule,site,totals)
            records = check_history(case,selected,raw[31*i:31*i+31],trace)
            assert saved.read(case+"/manifest").startswith(b"NRAM4 ")
            if replay:
                restore(saved,case,width,site,schedule,sphere,records,selected,trace)
    keys = "cases initial_bond births removed joins releases changed on_release switched_free".split()
    print("shape","schedule",*keys,sep="\t")
    for (shape,schedule),totals in scores.items():
        assert totals["cases"] == 6 and totals["releases"] > 0
        if schedule != "ordinary":
            assert totals["removed"] > 0 and totals["changed"] > 0
        print(shape,schedule,*(totals[k] for k in keys),sep="\t")
    if replay:
        replay_history.finish(root)
        print("Verified 36 saved cuts, 72 continuations, 324 component records and 504 merged digests")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    replay_history = History()
    check()
