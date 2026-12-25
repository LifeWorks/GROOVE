"""Link each first changed owner record to the measured pre-join site distance."""
from collections import defaultdict
from pathlib import Path
import csv
import math

here = Path(__file__).resolve().parent


def read(p):
    with p.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def compare(group, old, new, table, contacts):
    prior = read(here.parent/old/table)
    revised = read(new/table)
    assert len(prior) == len(revised)
    changes = defaultdict(list)
    for x, y in zip(prior,revised):
        assert all(x[key] == y[key] for key in ("case","run","step","writer"))
        if x != y and x["run"] == "one":
            changes[x["case"]].append((int(x["step"]),x["bonds"],y["bonds"]))
    seen = defaultdict(set)
    for r in read(new/contacts):
        xyz = [tuple(float(r[p+k]) for k in "xyz") for p in "pq"]
        dist = math.dist(*xyz)
        assert abs(dist-float(r["distance"])) < 1e-12 and dist < float(r["limit"])
        assert float(r["minimum"]) <= float(r["centers"]) < float(r["radii"])
        assert int(r["other"]) not in {int(r["a"]),int(r["b"])}
        assert float(r["limit"]) == (1 if r["side"] == "0" else 0.729108)
        assert int(r["step"]) == changes[r["case"]][0][0]
        seen[r["case"]].add(tuple(r.values()))
    assert seen.keys() == changes.keys()
    assert len(seen) == (4 if group == "catalytic" else 1)
    for case, rows in sorted(seen.items()):
        assert len(rows) == 1
        row, = rows
        step, before, after = changes[case][0]
        assert (step,before,after) == ((8,"1","1") if group=="catalytic" else (4,"1","0"))
        print(group,case,step,len(changes[case]),before,after,*row[11:16],sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    print("group\tcase\tstep\tsteps_changed\told_bonds\tnew_bonds\tcenters\tminimum\tradii\tdistance\tlimit")
    compare("single", "9iw", here, "turnover_components.tsv", "single_contacts.tsv")
    compare("two", "9jh/order", here/"two", "turnover_components.tsv", "contacts.tsv")
    compare("catalytic", "9jd", here, "catalytic_components.tsv", "catalytic_contacts.tsv")
