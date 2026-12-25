"""Check the four serial controls and separate the two import directions."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent


def read(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def check(tag, original=None):
    rows = read(tag)
    cases = list(product(range(3),("empty","replace","state","overlap"),(1,17,123,832)))
    assert [(int(a["target"]),a["mode"],int(a["seed"])) for a in rows] == cases
    before = read(original) if original else rows
    reference = read("box")
    sphere = tag == "sphere"
    totals = Counter()
    for r,prior,first in zip(rows,before,reference):
        assert r["native2"] == r["native6"] == "1"
        assert all(r[k] == prior[k] for k in r if not k.startswith("to_cpp"))
        if not sphere:
            assert all(r[k] == first[k] for k in ("target","mode","seed","births","deaths","live","bonds","changed"))
        assert int(r["live"]) == 3+int(r["births"])-int(r["deaths"])
        if r["mode"] == "empty":
            assert r["births"] == "0" and r["deaths"] == "2"
        if r["mode"] != "overlap":
            assert int(r["deaths"]) <= 2
        assert int(r["changed"]) in ((0,1) if r["mode"] in ("state","overlap") else (0,))
        assert r["cpp"] == ("na" if sphere else "0")
        totals["fresh"] += r["header"] == r["xyz"] == "1" and r["counts_diff"] == r["rng_diff"] == "-"
        for t in ("2","6"):
            received = r["from_cpp"+t]
            sent = r["to_cpp"+t]
            if sphere:
                assert received == sent == "na"
                continue
            assert received in ("RX1","refused","0","1") and sent in ("0","1")
            totals[received] += 1
            totals["sent"] += int(sent)
            totals["gain"] += sent > prior["to_cpp"+t]
            totals["lost"] += sent < prior["to_cpp"+t]
    if not sphere:
        assert sum(totals[k] for k in ("1","RX1","refused","0")) == 96
    print(tag,len(rows),2*len(rows),*("na" if sphere else totals[k] for k in
          ("fresh","1","RX1","refused","0","sent","gain","lost")),sep="\t")


if __name__=="__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    jobs, receipts = read("queue"), read("receipts")
    assert len(jobs) == len(receipts) == 5
    print("control cases native fresh imported missing_rx1 refused different returned gained lost".replace(" ","\t"))
    for job, receipt in zip(jobs,receipts):
        assert all(job[k] == receipt[k] for k in ("job","test","queue"))
        assert (receipt["state"],receipt["exit"]) == ("F","0")
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1]+"\n")
        assert log.endswith("exit=0\n")
        tag = job["test"]
        check(tag,{"tracked":"box","tracked_diagnostic":"diagnostic"}.get(tag))
