"""Reconcile the #448 fix with every initial decision from 9vr."""
from pathlib import Path
import runpy

old = runpy.run_path(str(Path(__file__).resolve().parent.parent/"9vs/check.py"))
old["original"]()
for name in ("bulk","plane"):
    origin = old["segments"]("9vq/stage",name)
    latest = old["segments"]("9vv",name)
    modified = set()
    for key, original in origin.items():
        new = latest[key]
        assert all(new[k] == v for k,v in original.items() if k!="serial")
        if new["serial"] != original["serial"]:
            modified.add(key[:3])
    assert len(modified) == (6 if name == "bulk" else 4)
    before, failures = old["returns"]("9vr",name)
    after, current = old["returns"]("9vu",name)
    assert after == {case:t for case,t in before.items() if not case.endswith("-paused")}
    assert current == {k:v for k,v in failures.items() if k!="paused"}
    print(name,len(modified),"new serial digests,",failures["paused"],"recovered frames")
