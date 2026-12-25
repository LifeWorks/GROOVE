"""Verify paired RX1 and untagged continuation evidence for issue 287."""
import csv
from pathlib import Path
import re
from zipfile import ZipFile

here = Path(__file__).resolve().parent


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check():
    runs, receipts = table(here/"queue.tsv"), table(here/"receipts.tsv")
    assert len(runs) == len(receipts) == 2
    for job, receipt in zip(runs, receipts):
        assert all(job[k] == receipt[k] for k in ("job","test","queue"))
        assert receipt["state"] == "F" and receipt["exit"] == "0"
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1])
        assert log.rstrip().endswith("exit=0")
    for suffix in (".tsv", "_cuts.tsv"):
        assert (here/("diagnostic"+suffix)).read_bytes() == (here/("isolated"+suffix)).read_bytes()
    print("version\tstarts\treturns\told_matches\tnew_matches\tchanged\tmarkers\tplain\tplain_matches")
    for mode in ("standard","isolated","diagnostic"):
        old = "diagnostic" if mode == "isolated" else mode
        prior = table(here.parent/"9iy"/(old+".tsv"))
        runs, cuts = table(here/(mode+".tsv")), table(here/(mode+"_cuts.tsv"))
        assert len(prior) == len(runs) == 72 and len(cuts) == 144
        changes = plain = matches = markers = before = after = 0
        for i, (source, run) in enumerate(zip(prior, runs)):
            assert all(source[k] == run[k] for k in run if not k.startswith("to_cpp"))
            name = "-".join(list(run.values())[:5])
            for cut, step in zip(cuts[2*i:2*i+2], (2,3)):
                assert (cut["case"],int(cut["cut"])) == (name,step)
                key = f"to_cpp{step}"
                assert (cut["old"], cut["new"]) == (source[key], run[key])
                assert int(cut["markers"]) == 10-step
                markers += 10-step
                before += int(cut["old"])
                after += int(cut["new"])
                if mode != "standard":
                    assert run[key] == "1" and cut["final"] == run["live"]
                    assert int(cut["issued"]) == int(run["births"])+2
                if source[key] != run[key]:
                    assert run["sites"] == "2" and run["mode"] == "both"
                    changes += 1
                if cut["plain_counts"] != "na":
                    plain += 1
                    value = all(cut["plain_"+k] == "1" for k in ("counts","xyz","rng"))
                    assert int(value) == int(cut["old"])
                    matches += int(value)
        assert plain == 16 and changes == (0 if mode == "standard" else 10)
        print(mode, len(runs), len(cuts), before, after, changes, markers, plain, matches, sep="\t")

    with ZipFile(here/"paired.zip") as files:
        lines = files.read("entry.diff").decode().splitlines()[2:]
        diff = [s for s in lines if s.startswith(("+","-"))]
        assert len(diff) == 2 and diff[0][1:].replace(">2",">=2") == diff[1][1:]
        for mode in ("standard","isolated","diagnostic"):
            def data(name):
                return files.read(mode+"/"+name)
            start = data("split/restart.dat")
            untagged, n = re.subn(rb" RX1 [^\n]+", b"", start)
            assert n == 1 and untagged == data("plain/restart.dat")
            assert b" RX1 " in data("back/RESTARTS/restart5.dat")
            assert b" RX1 " not in data("plain/RESTARTS/restart5.dat")
            if mode != "standard":
                def sample(folder):
                    return data(folder+"/copy_numbers_time.dat").splitlines()[5].split(b",")[1:]
                assert sample("native") == sample("back/DATA") != sample("plain/DATA")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    check()
