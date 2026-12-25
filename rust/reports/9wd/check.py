"""Compare 9wc and 9wd with both original owner schedules."""
from pathlib import Path
import runpy

root = Path(__file__).resolve().parent.parent
marked = runpy.run_path(str(root/"9vz/check.py"))
for name in ("bulk","plane"):
    for parser, before, after in ((marked["verify"],"9vz","9wc"),
            (marked["old"]["segments"],"9vv","9wd")):
        old,new = parser(before,name), parser(after,name)
        assert old.keys() == new.keys()
        assert all(old[k]["serial"]==new[k]["serial"] for k in old)
        different = [k for k in old if old[k]!=new[k]]
        stages = sorted(set(k[-1] for k in different))
        print(after,name,len(different),"changed owner segments",stages)
