"""Keep each serial reference and exchange direction separate from native recovery."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent
cases = {(str(a),str(b),m,str(s)) for a,b,m,s in product(range(3),range(3),("replace","state"),(1,17,123,832))
         if a != b}
keys = ("target","sink","mode","seed")


def rows(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def ids(row):
    return tuple(row[k] for k in keys)


def review(path, results, prior=None):
    assert len(results) == len(cases) and {ids(r) for r in results} == cases
    held = path == "sphere"
    steps = ("2","6")
    total = Counter()
    if prior:
        cuts = rows(path+"_cuts")
        assert len(cuts) == 96
        indexed = {(ids(c),c["cut"]):c for c in cuts}
    for pos, row in enumerate(results):
        assert int(row["live"]) == 3 + int(row["births"]) - int(row["deaths"])
        assert int(row["births"]) > 0 and int(row["deaths"]) in (0,1)
        assert int(row["changed"]) in (0,1)
        if row["mode"] == "state":
            assert int(row["deaths"]) <= int(row["changed"])
        else:
            assert row["changed"] == "0"
        if held:
            assert all(row[k] == "na" for k in ("cpp","header","counts_diff","rng_diff","xyz"))
        else:
            assert row["cpp"] == "0" and row["header"] == "1"
            total["fresh"] += row["counts_diff"] == row["rng_diff"] == "-" and row["xyz"] == "1"
        if prior:
            assert all(row[k] == prior[pos][k] for k in row if not k.startswith("to_cpp"))
        for step in steps:
            assert row["native"+step] == "1"
            incoming, back = row["from_cpp"+step], row["to_cpp"+step]
            if held:
                assert incoming == back == "na"
                continue
            assert incoming in ("0","1","RX1","refused") and back in ("0","1")
            total["received"] += incoming == "1"
            total["missing"] += incoming == "RX1"
            total["refused"] += incoming == "refused"
            total["returned"] += back == "1"
            if prior:
                cut = indexed[ids(row),step]
                assert cut["old"] == prior[pos]["to_cpp"+step] and cut["new"] == back
                assert int(cut["frames"]) == 10-int(step)
                total["frames"] += int(cut["frames"])
                total["changed_ids"] += cut["identity_diff"] != "-"
                total["changed_rng"] += cut["rng_diff"] != "-"
                for field in ("identity_diff","rng_diff"):
                    if cut[field] != "-":
                        assert back == "0" and int(step) < int(cut[field]) <= 10
                total["gained"] += back == "1" and cut["old"] == "0"
                total["lost"] += back == "0" and cut["old"] == "1"
    if prior:
        assert total["frames"] == 576
    main = ("fresh","received","missing","refused","returned")
    extra = ("frames","changed_ids","changed_rng","gained","lost")
    print(path,48,96,*("na" if held else total[k] for k in main),
          *(total[k] if prior else "na" for k in extra),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    for folder, count in (("",3),("bridge/",1)):
        jobs, receipts = (rows(folder+n) for n in ("queue","receipts"))
        assert len(jobs) == len(receipts) == count
        for job, receipt in zip(jobs,receipts):
            assert all(job[k] == receipt[k] for k in ("job","test","queue"))
            assert receipt["state"] == "F" and receipt["exit"] == "0"
            text = (here/folder/(job["job"]+".log.txt")).read_text()
            assert text.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
            assert text.endswith("exit=0\n")
    print("control cases cuts fresh received missing_rx1 refused returned frames changed_ids changed_rng gained lost".replace(" ","\t"))
    box = rows("box")
    diag = rows("diagnostic")
    for a,b in zip(box,diag):
        assert all(a[k] == b[k] for k in (*keys,"live","births","deaths","bonds","changed"))
    review("box",box)
    review("diagnostic",diag)
    review("sphere",rows("sphere"))
    review("bridge/standard",rows("bridge/standard"),box)
    review("bridge/diagnostic",rows("bridge/diagnostic"),diag)
