"""Check the complete grid and compare trajectories with shared and absent labels."""
from itertools import product
from pathlib import Path
import sys
import measure as m


def check(root=None):
    path = m.here/"rates.tsv"
    assert (m.here/"tables.sha256").read_text()==m.digest(path)+"  rates.tsv\n"
    rows = m.read(path)
    todo = set(product(m.grid, (3,4,7), (0,1), ("birth","loss","both"), (17,123),
                       ("retune","reopen","release","released")))
    physical = {}
    pending = released = 0
    for row in rows:
        label = row["geometry"],row["labels"]
        case = int(row["width"]), int(row["ordered"]), row["mode"], int(row["seed"]), row["schedule"]
        todo.remove((label,*case))
        assert int(row["job"]) == m.grid[label]
        assert row["native"] == "3" and row["serial"] == "4"
        start = 2 if row["schedule"]=="released" else 1
        assert int(row["start"]) == start and len(row["bonds"]) == 11-start
        base = "24" if case[1] and case[2]!="birth" else "18"
        assert row["initial"] == row["final"] == base
        assert row["middle"] == row["edited"]
        assert row["edited"] in (base, "45")
        if row["edited"] == "45":
            assert case[-1]=="retune"
            pending += 1
        if int(row["released_at_cut"]):
            assert start==2 and int(row["released_at_cut"])>0
            released += 1
        births,losses,live = (int(row[k]) for k in ("births","losses","live"))
        assert min(births,losses,live)>=0 and live==2+births-losses
        assert (case[2]!="loss" or not births) and (case[2]!="birth" or not losses)
        key = label[0],case
        value = [row[k] for k in row if k not in ("job","labels","sha256")]
        assert physical.setdefault(key,value)==value
    assert len(rows)==576 and not todo and len(physical)==288
    assert pending and released
    if root is not None:
        assert path.read_text()==m.table(root)
    print(f"576 starts, 1728 exact native resumes, 2304 RX1 resumes, {pending} v45 starts, {released} cuts with released pairs")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]) if len(sys.argv)==2 else None)
