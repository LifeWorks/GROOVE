"""Reconcile all direct, staged and replayed rigid batch records."""
import csv
from itertools import product
from pathlib import Path

here = Path(__file__).resolve().parent


def read(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def main():
    for folder in ("","review/"):
        job, = read(folder+"queue")
        status, = read(folder+"receipts")
        assert all(job[k] == status[k] for k in ("job","queue","test"))
        assert (status["state"],status["exit"]) == ("F","0")
        log = (here/folder/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing 9fa9383ea5b7ee86e05fde0d07aff1b3d89e5cba\n")
        assert log.endswith(("168 rigid batch replays" if folder else "128 rigid batch segments")+"\nexit=0\n")
    jobs,pieces,returned = (read(name) for name in ("segments","components","review/summary"))
    assert [len(x) for x in (jobs,pieces,returned)] == [128,256,168]
    print("case\tfirst_id\tsecond_id\tafter_D\tafter_EF\tstopped\treopened\treplays\tcomponents\toutputs")
    for mode,shape in product(("birth","reverse","separate","triple"),("box","sphere")):
        case = mode+"_"+shape
        runs = {r["run"]:r for r in jobs if r["case"] == case}
        components = {(r["run"],int(r["step"])):r for r in pieces if r["case"] == case}
        assert len(runs) == 16 and len(components) == 32
        first = int(runs["fast"]["allocated"])
        second = int(runs["second"]["allocated"])
        assert first > 3 and second > first+2
        for tag,before,count in (("d","many",2),("ef","second_many",4)):
            for k in ("live","allocated"):
                assert int(runs[tag][k]) == int(runs[before][k])+count
        for tag,r in runs.items():
            start,end,length = map(int,(r["start"],r["end"],r["prefix"]))
            assert r["batches"] == ("-" if length < 3 else str(first) if length == 3 else f"{first},{second}")
            for t in range(min(start+1,end),end+1):
                row = components[tag,t]
                assert row["writer"] == r["writer"]
                if start == end:
                    assert row["created"] == row["removed"] == "0"
                if tag in ("clear","sparse"):
                    assert row["created"] == "0"
                if tag in ("final","final_many"):
                    assert row["removed"] == "0"
            assert (r["allocated"],r["live"]) == (row["allocated"],row["live"])
        for a,b in (("one","four"),("fast","many"),("second","second_many"),
                    ("off","immediate"),("clear","sparse"),("final","final_many")):
            assert all(runs[a][k] == runs[b][k] for k in runs[a] if k not in ("run","threads","ranks"))
            assert all(row["components"] == components[b,t]["components"]
                       for (tag,t),row in components.items() if tag == a)
        reruns = [r for r in returned if r["case"] == case]
        cuts = ("many","d","second_many","ef","off","on","final_many")
        assert len(reruns) == 21
        assert {(r["cut"],int(r["ranks"]),int(r["threads"])) for r in reruns} == {
            (cut,n,w) for cut in cuts for n,w in ((1,1),(2,2),(4,1))}
        checks = [sum(int(r[k]) for r in reruns) for k in ("components","outputs")]
        assert checks == [57,147]
        print(case,first,second,*(runs[tag]["live"] for tag in ("d","ef","clear","final")),
              len(reruns), *checks, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
