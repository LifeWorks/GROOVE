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
        assert set(fields) <= {"history", "new_peer", "sourced", "old_rates"}, fields


if __name__ == "__main__":
    check()
