"""Compare isolated rigid append ordering to the three pre-trial serial controls."""
import csv
from pathlib import Path

here = Path(__file__).resolve().parent


def read(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def compare(control, mode):
    path = control+"/"+mode
    original = read("../9jv/"+path)
    trial = read(path)
    cuts = read(path+"_cuts")
    assert len(trial) == len(original) == (72 if control == "single" else 48)
    assert len(cuts) == 2*len(original)
    before = after = gained = lost = markers = 0
    for n,(a,b) in enumerate(zip(original,trial)):
        assert a.keys() == b.keys()
        assert all(a[k] == b[k] for k in a if not k.startswith("to_cpp"))
        for index,t in enumerate((2,3) if control == "single" else (2,6)):
            key = "to_cpp"+str(t)
            cut = cuts[n*2+index]
            assert int(cut["cut"]) == t and cut["new"] == b[key]
            if control == "single":
                assert cut["case"] == "-".join(b[k] for k in ("sites","endpoint","mode","schedule","seed"))
                size = int(cut["markers"])
            else:
                assert all(cut[k] == b[k] for k in ("target","mode","seed"))
                if control == "directed":
                    assert cut["sink"] == b["sink"]
                if b[key] == "1":
                    assert cut["identity_diff"] == cut["rng_diff"] == "-"
                size = int(cut["frames"])
            assert size == 10-t
            markers += size
            assert a[key] in ("0","1") and b[key] in ("0","1")
            before += int(a[key])
            after += int(b[key])
            gained += a[key] < b[key]
            lost += a[key] > b[key]
    assert after-before == gained-lost
    print(control,mode,len(cuts),markers,before,after,gained,lost,sep="\t")
    return lost


def frames():
    prior, trial = read("../9jv/frames"),read("frames")
    assert len(trial) == len(prior) == 4032
    structures = read("structures")
    def key(r):
        return tuple(r[k] for k in ("control","case","leg","step"))
    verified = {key(r):int(r["atoms"]) for r in structures}
    assert len(structures) == len(verified) == 2112
    for a, b in zip(prior, trial):
        assert key(a) == key(b)
        if a["leg"] in ("plain","fresh"):
            assert a == b
        else:
            assert verified.pop(key(a)) > 0
            assert b["header"] == b["reorder"] == "0"
            if b["control"] == "diagnostic":
                assert all(b[k] == "0" for k in ("motion","counts","rng","ids"))
    assert not verified
    prior, trial = read("../9jv/order"),read("order")
    assert len(prior) == len(trial) == 480
    def ok(r):
        return r["counts"] == r["rng"] == "-" and r["xyz"] == "1"
    for a,b in zip(prior,trial):
        assert all(a[k] == b[k] for k in ("control","case","leg","cut","retired","same_step_births"))
        if a["leg"] in ("plain","fresh") or 0 < int(a["retired"]) <= int(a["cut"]):
            assert a == b
        if a["leg"] == "tagged" and a["control"] == "diagnostic" and not ok(a):
            assert int(a["retired"]) > 0 and int(a["same_step_births"]) > 0
        assert not ok(a) or ok(b)
    for mode in ("standard","diagnostic"):
        rows = [(ok(a),ok(b)) for a,b in zip(prior,trial) if b["control"] == mode and b["leg"] == "tagged"]
        assert len(rows) == 48
        print("step_zero",mode,48,480,sum(a for a,b in rows),sum(b for a,b in rows),
              rows.count((False,True)),rows.count((True,False)),sep="\t")


def review():
    for prefix, n in (("",4),("check/",1)):
        jobs, receipts = read(prefix+"queue"),read(prefix+"receipts")
        assert len(jobs) == len(receipts) == n
        for job, receipt in zip(jobs,receipts):
            assert all(job[k] == receipt[k] for k in ("job","test","queue"))
            assert (receipt["state"],receipt["exit"]) == ("F","0")
            log = (here/prefix/(job["job"]+".log.txt")).read_text()
            assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1]+"\n")
            assert log.endswith("exit=0\n")
    assert read("check/stateless_turnover") == read("../9jh/order/bridge")
    print("group\tcontrol\tcuts\tmarkers\tprior\ttrial\tgained\tlost")
    lost = 0
    for control in ("directed","shared","single"):
        diff = (here/control/"append.diff").read_text()
        assert diff == (here/"directed/append.diff").read_text()
        assert [s for s in diff.splitlines() if s[0:1] in ("+","-") and not s.startswith(("+++","---"))] == [
            "+        if (!independent) Molecule::emptyMolList.clear();"]
        for mode in ("standard","diagnostic"):
            lost += compare(control,mode)
    frames()
    assert not lost


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    review()
