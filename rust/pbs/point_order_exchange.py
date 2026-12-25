"""Compare free, bound and product-side encounters in the #436 controls."""
import csv
from math import dist
from pathlib import Path
from tempfile import TemporaryDirectory

from point_order_reference import cases, inputs, reports
from point_contact_exchange import RUN, digest, incoming, run
from point_classes_exchange import read, sample, delta, fields, stages, unpack_archive

archive = Path("rust/reports/9uq")


def controls():
    prior = {(r["case"],r["file"]): r["sha256"] for r in read(archive.parent/"9ud/back/archive.tsv")}
    checked = 0
    for r in read(archive/"archive.tsv"):
        species, order, scene, rate, seed = r["case"].split("-")
        if species == "ABC" and scene == "both" and rate == "same" and seed in ("1","123"):
            assert r["sha256"] == prior[f"back-{order}-both-{seed}",r["file"]]
            checked += 1
    assert checked == 124


def observe(value, species, rate):
    ((states, links), xyz, labels, total, _), bins = value
    a, b, c = map(species.index, "ABC")
    assert not links or set(links) == {a,b}
    assert sum(bins) == total and bins[1:] == (0,0)
    state = states[b][4]
    assert state in ("U","P")
    d = dist(xyz[b*3:b*3+3], xyz[c*3:c*3+3])
    active = not links and (state == "P" or rate != "off")
    return [state, int(bool(links)), labels["hits"], labels["edits"], total, d, int(active and d < 2-1e-10)]


def trial(case, species, order, scene, rate, seed, writer):
    folder = RUN/case
    full = run(folder,folder/"full",10,["-s",str(seed),"-c","initial.txt"])
    target = digest(full/"restart.rsdat")
    differing = refused = failed = 0
    for t in stages:
        old = sample(folder/"RESTARTS",t)
        new = sample(full/"RESTARTS",t)
        left = observe(old,species,rate)
        right = observe(new,species,rate)
        matches, error = delta(old,new)
        differing += not all(matches)
        with TemporaryDirectory(dir=RUN) as tmp:
            dest = Path(tmp)
            own = run(folder,dest/"own",10,incoming(full/"RESTARTS",t))
            same = int(digest(own/"restart.rsdat") == target)
            accepted, instant, reason = 0, "-", "-"
            try:
                cut = run(folder,dest/"cut",t,incoming(folder/"RESTARTS",t))
            except ValueError as exc:
                refused += 1
                reason = str(exc)
            else:
                accepted = 1
                instant = int(all(delta(old,sample(cut))[0]))
            failed += int(not same or instant == 0)
        writer.writerow([case,t,*left,*right,*matches,error,same,accepted,instant,reason])
    print(case,"different",differing,"refused",refused,"failed",failed)
    return failed


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    controls()
    unpack_archive(archive,[case[0] for case in cases()],inputs,reports)
    columns = ("B","bound","hits","edits","associations","distance","inside")
    failed = 0
    with (RUN/"frames.tsv").open("w") as f:
        writer = csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow(["case","step",*(k+"_"+v for k in ("cpp","rust") for v in columns),
                         *fields,"error","own","read","instant","reason"])
        for case in cases():
            failed += trial(*case,writer)
            f.flush()
    raise SystemExit(int(bool(failed)))
