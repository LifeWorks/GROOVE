"""Recount the six serial source cases and compare old and tracked histories."""
import csv
from collections import Counter
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent
modes = ("birth","reverse","separate","state","overlap","triple")
seeds = (1,17,123,832)


def table(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def validate(control, baseline):
    totals = Counter()
    rows = table(control)
    assert [(int(r["target"]),r["mode"],int(r["seed"])) for r in rows] == list(product(range(3),modes,seeds))
    sphere = control == "sphere"
    for row,ref in zip(rows,table(baseline)):
        assert all(row[k] == ref[k] for k in row if not k.startswith("to_cpp"))
        births,losses,live,changed = (int(row[k]) for k in ("births","deaths","live","changed"))
        assert 3+births-losses == live and births > 0 and min(live,losses) >= 0
        mode = row["mode"]
        if mode in ("birth","reverse"):
            assert losses == 0
        if mode == "separate":
            assert losses <= 1
        assert changed in ((0,1) if mode in ("state","overlap") else (0,))
        reference = not sphere or mode in ("birth","reverse")
        assert row["cpp"] == ("0" if reference else "na")
        if reference:
            totals["fresh"] += 1
            totals["same"] += row["header"] == row["xyz"] == "1" and row["rng_diff"] == row["counts_diff"] == "-"
        for cut in ("2","6"):
            assert row["native"+cut] == "1"
            received,returned = row["from_cpp"+cut],row["to_cpp"+cut]
            if not reference:
                assert received == returned == "na"
                continue
            assert received in ("1","0","RX1","refused") and returned in ("0","1")
            totals[received] += 1
            totals["returned"] += int(returned)
            totals["gains"] += returned > ref["to_cpp"+cut]
            totals["losses"] += returned < ref["to_cpp"+cut]
    assert sum(totals[k] for k in ("1","0","refused","RX1")) == 2*totals["fresh"]
    print(control,len(rows),len(rows)*2,*(totals[k] for k in
          ("fresh","same","1","RX1","refused","0","returned","gains","losses")),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("control\tstarts\tnative\tcompared\tfresh_match\timported\tmissing_rx1\trefused\tdifferent\treturned\tgained\tlost")
    for prefix,count in (("",5),("check/",2)):
        jobs,receipts = table(prefix+"queue"),table(prefix+"receipts")
        assert len(jobs) == len(receipts) == count
        for job,receipt in zip(jobs,receipts):
            assert all(job[k] == receipt[k] for k in ("job","test","queue"))
            assert receipt["state"] == "F" and receipt["exit"] == "0"
            log = (here/prefix/(job["job"]+".log.txt")).read_text()
            assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1]+"\n")
            assert log.endswith("exit=0\n")
            name = job["test"]
            if prefix:
                assert (here/prefix/(name+".tsv")).read_bytes() == (here.parent/"9jz"/(name+".tsv")).read_bytes()
            else:
                validate(name,{"tracked":"box","tracked_diagnostic":"diagnostic"}.get(name,name))
