"""Recheck mixed-type summary and optionally resume all 24 cuts from Git."""
from io import StringIO
import csv
from itertools import product
from pathlib import Path
import re
import sys
from zipfile import ZipFile

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parents[1]/"pbs"))
replay = len(sys.argv) == 2
if not replay:
    sys.argv.append(".")
import domain_assembly_turnover as check
from domain_mixed_turnover import setup
from mixed_body_inputs import Mixture


def history(saved, name, mix, mode, records):
    events = list(csv.DictReader(StringIO(saved.read(name+"/one/events-0.tsv").decode()), delimiter="\t"))
    assert len(events) == 11
    live, issued = {0,1,2}, 3
    births = removals = formed = released = 0
    for t, row in enumerate(events):
        assert (int(row["step"]), int(row["edit_kind"]), int(row["sites"])) == (t,mix.kind,mix.width)
        created, lost = (check.edits([row], k) for k in ("created_ids", "removed_ids"))
        count = 0 if not t or mode == "empty" else check.births(t-1)
        assert created == set(range(issued, issued+count))
        assert lost <= live and all(mix.editable(i) for i in lost)
        live = (live-lost) | created
        assert all(i in live for i in range(3) if i != mix.kind)
        issued += count
        births += count
        removals += len(lost)
        formed += int(row["associations"])
        released += int(row["releases"])
        assert (int(row["particles"]), int(row["allocated"]), int(row["bonds"])) == (
            len(live), issued, formed-released)
        if t:
            record = records["one",t]
            assert [int(record[k]) for k in ("allocated","live","created","removed","bonds")] == [
                issued, len(live), count, len(lost), formed-released]
        if t == 7:
            cut = live.copy()
    if mode == "empty":
        assert births == 0 and removals == 1 and len(live) == 2
    elif mode == "birth":
        assert births > 0 and removals == 0
    else:
        assert births > 0 and removals > 0
    print(name, mix.kind, mix.width, births, removals, len(live), formed, released,
          records["one",7]["active"], records["one",7]["retained"], sep="\t")
    return cut


def resume(saved, name, case, records, live, output):
    target, mode, sphere = case
    folder, mix, labels, rates = setup(*case)
    for path in ("model.inp","A.mol","B.mol","C.mol","coords"):
        assert (folder/path).read_bytes() == saved.read(name+"/"+path)
    directory = folder/"thirds/restart-7"
    directory.mkdir(parents=True)
    for path in ("manifest", "rank-0.bin", "rank-1.bin", "rank-2.bin"):
        (directory/path).write_bytes(saved.read(name+"/thirds/restart-7/"+path))
    item = records["thirds",7]
    allocated, bonds = map(int,(item["allocated"], item["bonds"]))
    writer, states, bound, counters, kept, checksum = check.inspect(
        folder/"thirds",7,3,mix.width,labels,allocated,live,bonds,mixture=mix)
    assert str(writer) == item["writer"] and item["components"] == checksum
    record = ((states,bound,allocated,bonds,counters), kept, checksum)
    for tag, grid in (("single","1x1x1"),("many","2x2x1")):
        dest, n = check.run(folder, 7, 10, tag, grid, 1, "thirds", hierarchical=True)
        actual = {7:record}
        merged, _ = check.physical(mode, labels, dest, n, 7, 10, actual, csv.writer(StringIO()),
                                   rates, width=mix.width, mixture=mix)
        assert all(check.digest(merged[k]) == output[k] for k in check.outputs)
        assert all(actual[t][-1] == records["one",t]["components"] for t in range(8,11))


def review():
    jobs, receipts = (check.table(here/(k+".tsv")) for k in ("queue","receipts"))
    assert len(jobs) == len(receipts) == 17
    for job, r in zip(jobs, receipts):
        i = r["job"]
        assert all(job[k] == r[k] for k in ("job","test","queue")) and r["state"] == "F"
        expected = 101 if i in ("336185","336203","336204","336207") else int(i in ("336240","336252"))
        log = (here/(i+".log.txt")).read_text()
        assert int(r["exit"]) == expected and log.rstrip().endswith("exit="+str(expected))
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        tests = {"336219":15,"336220":12,"336223":783,"336225":674,"336280":784}
        if i in tests:
            assert sum(map(int,re.findall(r"test result: ok\. (\d+) passed", log))) == tests[i]
    runs, pieces = (check.table(here/(k+".tsv")) for k in ("mixture","mixed_components"))
    assert len(runs) == 144 and len(pieces) == 744
    print("case kind width births removals live formed released active7 retained7".replace(" ","\t"))
    with ZipFile(here/"cuts.zip") as saved:
        assert len(saved.namelist()) == 240
        for idx, case in enumerate(product(range(3), ("birth","empty","replace","state"), (False,True))):
            target, mode, sphere = case
            name = "ABC"[target]+"_"+mode+("_sphere" if sphere else "_box")
            items = runs[idx*6:idx*6+6]
            entries = {(r["run"],int(r["step"])):r for r in pieces if r["case"] == name}
            assert len(entries) == 31
            for row, (tag, grid, workers, start, end, _, _) in zip(items, check.layouts):
                assert (row["case"], row["run"]) == (name, tag)
                assert [int(row[k]) for k in ("ranks","threads","start","end")] == [
                    int(grid[0])*int(grid[2])*int(grid[4]),workers,start,end]
                assert all(re.fullmatch("[0-9a-f]{64}",row[k]) for k in check.outputs)
                for t in range(min(start+1,end),end+1):
                    got, ref = entries[tag,t], entries["one",t]
                    assert all(got[k] == ref[k] for k in (
                        "allocated","live","bonds","bound","active","retained","components"))
                    assert all(got[k] == (ref[k] if start < end else "0") for k in ("created","removed"))
            live = history(saved, name, Mixture(target), mode, entries)
            if replay:
                resume(saved, name, case, entries, live, items[-1])
    if replay:
        print("48 continuations, 144 component digests, 336 output digests verified")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    review()
