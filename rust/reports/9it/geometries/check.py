"""Compare all six addition experiments before and after #278."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path

if not __debug__:
    raise SystemExit("enable assertions")
root = Path(__file__).resolve().parent


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    prior = {(r["test"], r["file"]): r for r in rows(root.parents[1]/"9ig/tables.tsv")}
    receipts = rows(root/"receipts.tsv")
    assert len(receipts) == 5 and all(r["state"] == "F" and r["exit"] == "0" for r in receipts)
    after_jobs = {r["test"]: r["job"] for r in receipts}
    after_jobs["box"] = "335550"
    before_jobs = dict(box=335542, sphere=335558, flat=335565, combined=335569,
                       axial=335573, axial_bulk=335581)
    print("geometry\toriginal\tbefore\tafter\tsegments\tchanged_segments\tchanges"
          "\thistory_difference\tnew_peer_difference\tbefore_sha256\tafter_sha256")
    changes = {}
    for label, job in before_jobs.items():
        original = "domain_coupled_resume"+("2" if label == "box" else "_"+label)
        ref = prior[original, "additions.tsv"]
        src = root/label/"before.tsv"
        dest = root/label/"after.tsv" if label != "box" else root.parent/"additions.tsv"
        a, b = rows(src), rows(dest)
        assert len(a) == len(b) == int(ref["lines"])-1
        digest = sha256(dest.read_bytes()).hexdigest()
        assert digest == ref["sha256"], (label, digest)
        fields = Counter()
        diff = Counter()
        touched = 0
        for old, new in zip(a, b):
            assert old.keys() == new.keys()
            touched += old != new
            if old["frames_sha256"] != new["frames_sha256"]:
                key = label, old["variant"], old["seed"], old["case"]
                assert key not in changes
                changes[key] = tuple(int(new[k])-int(old[k]) for k in ("bonds","breaks"))
            for key in old:
                if old[key] != new[key]:
                    fields[key] += 1
                    if key in ("history", "new_peer"):
                        diff[key] += int(new[key])-int(old[key])
        print(label, ref["job"], job, after_jobs[label], len(a), touched,
              ",".join(f"{k}={v}" for k, v in sorted(fields.items())) or "-",
              diff["history"], diff["new_peer"], sha256(src.read_bytes()).hexdigest(),
              digest, sep="\t", flush=True)
        assert bool(fields) == (label in ("box", "sphere")), label
        expected = {}
        if label == "box":
            expected = {"history": 30, "new_peer": 28}
            assert (diff["history"],diff["new_peer"]) == (32,29)
        if label == "sphere":
            expected = {"history": 22, "new_peer": 22, "bonds": 4, "breaks": 4,
                        "frames_sha256": 4, "changes_sha256": 4, "counts_sha256": 4,
                        "observations_sha256": 4}
            assert (diff["history"],diff["new_peer"]) == (-21,-19)
        assert fields == expected, fields
    assert changes == {("sphere","contact","17",name): (1,1)
                       for name in ("direct","all","staged","restart")}
    sphere = root/"sphere"
    for item in ("merged.tsv", "changes.dat.txt", "observables.dat.txt", "counts.dat.txt",
                 "restart-6/manifest", "restart-6/rank-0.bin",
                 "restart-7/manifest", "restart-7/rank-0.bin"):
        assert (sphere/"332208"/item).read_bytes() == (sphere/"335616"/item).read_bytes()
    a, b = (rows(sphere/job/"merged.tsv") for job in ("335558", "335616"))
    assert len(a) == len(b)
    assert next(r["step"] for r, s in zip(a,b) if r != s) == "6"
    old, new = ((sphere/job/"changes.dat.txt").read_text().splitlines() for job in ("335558","335616"))
    assert old[:7] == new[:7]
    for job, name in (("335558","before.tsv"), ("335616","after.tsv")):
        direct, = (r for r in rows(sphere/name) if
                   (r["variant"],r["seed"],r["case"]) == ("contact","17","direct"))
        for file, key in (("changes","changes"), ("counts","counts"), ("observables","observations")):
            payload = (sphere/job/(file+".dat.txt")).read_bytes()
            assert sha256(payload).hexdigest() == direct[key+"_sha256"]
    assert set(old)-set(new) == {"ITR:8,BOND,E,21,0,C,10,0"}
    assert set(new)-set(old) == {"ITR:7,BOND,E,21,0,B,1,0",
                                "ITR:10,BOND,C,7,0,C,10,0", "ITR:10,BREAK,E,30,0,G,18,0"}


if __name__ == "__main__":
    check()
