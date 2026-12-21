"""Verify common reverse rates and individual serial rows for conditional products."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
before = "15abdbc8181eea48d7fb58c65285703c0ef663fa"
solver = "b877be8861a5b078fd149900c3cd45e8969afa04"
cooperative = "895fc278ac5d603b05717b6968ae264d096763c3"
surface = "594013f2484185b89ada6b444f5db05030d4f72a"
reference = "cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
cases = "first second blocked reorder reverse switch zero held near limit outside".split()
old = "694a6d76dc684b669ebd045d7416f1b1edcc175690140aa7ce39e4c671c3a6cd"
new = "6f1f2f9c4d7fe5b80e3a97954bbf9f20b4a02ee5bef0f6f4346df6cc2d2a8f5a"


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def read(name, expected):
    f = here/name
    assert digest(f) == expected
    with f.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    keyed = {(r["sites"], r["case"], r["seed"]):r for r in rows}
    assert len(rows) == len(keyed) and set(keyed)==set(product("47",cases,["1","17","123","832"]))
    return keyed


def check():
    original = read("before.tsv",old)
    rows = read("wide_rates.tsv",new)
    traces = []
    for key, r in rows.items():
        sites, case, seed = key
        if case in ("near","limit"):
            assert original[key]["result"] == "rust-failed"
        else:
            assert original[key] == r
        if case == "outside":
            assert r["result"]=="reject"
            continue
        assert r["result"]=="same" and r["labels"]=="1"
        assert r["counts"]==r["xyz"]==r["rng"]=="-"
        assert r["native"]==r["from_cpp"]==r["to_cpp"]=="1"
        trace = r["rust_bonds"]
        assert trace==r["cpp_bonds"] and re.fullmatch("[01]{11}",trace)
        if case in ("blocked","zero"):
            assert trace=="0"*11
        if case in ("first","reorder","reverse"):
            assert trace==rows[sites,"second",seed]["rust_bonds"]
        if case=="held":
            assert "10" not in trace
        if case=="switch":
            assert r["x_active"]=="0"+"2"*10
        if case=="near":
            assert trace==rows[sites,"limit",seed]["rust_bonds"]
        traces.append(trace)
    assert sum(t.count("01") for t in traces)==190
    assert sum(t.count("10") for t in traces)==172
    print("80 runs and 240 continuations, 190 joins, 172 releases, 8 early rejections")
    return rows


def job(root,n,revision,status=0,count=0):
    d = root/f"{n}.bcm11"
    log = (d/"job.log").read_text()
    assert log.startswith("Testing "+revision+"\n") and log.endswith(f"exit={status}\n"),n
    if count:
        assert sum(map(int,re.findall(r"^test result: ok\. (\d+) passed",log,re.M)))==count,n
    return d


def verify(root, rows):
    previous = job(root,317474,before,1)
    current = job(root,317475,solver)
    assert digest(previous/"wide_rates.tsv")==old and digest(current/"wide_rates.tsv")==new
    assert digest(current/"cpp")==digest(previous/"cpp")==reference
    assert digest(job(root,317478,solver)/"wide_states.tsv")=="6cf2561339615a826f7b5c7f280d106326bc2548ec1b7f4597c3d407269db820"
    job(root,317485,surface,count=639)
    job(root,317486,surface,count=550)
    for n,rev in [(317476,solver),(317477,solver),(317483,cooperative),(317484,cooperative)]:
        job(root,n,rev,101)
    for key,row in rows.items():
        name = "-".join(key)
        d = current/name
        case = key[1]
        if case=="outside":
            assert "inconsistent release rates" in (d/"rust.log").read_text()
            assert ("one off rate value" in (d/"cpp.log").read_text()) == (key[2]!="1")
            continue
        if case in ("near","limit"):
            assert "inconsistent release rates" in (previous/name/"rust.log").read_text()
            expected = [2000000,1990000 if case=="near" else 2020000]
            for f in ("RESTARTS/restart1.dat","split/restart.dat"):
                block = (d/f).read_text().split("#All Molecules")[0].splitlines()
                rates = [float(x) for x in block if re.fullmatch(r"\d+\.\d+(?:e[+-]?\d+)?",x)]
                assert [x for x in rates if x in expected]==expected,(name,f)
        assert digest(d/"rs/restart.rsdat")==digest(d/"native/restart.rsdat")
        for path in ("DATA","import","back/DATA"):
            assert digest(d/path/"final_coords.xyz")==digest(d/"rs/final_coords.xyz")
        for t in range(1,11):
            f = f"RESTARTS/rng_state{t}"
            value = (d/"rs"/f).read_bytes()[:4996]
            assert len(value)==4996
            for path in (["."] if t==1 else [".","import","back","native"]):
                assert (d/path/f).read_bytes()[:4996]==value
    print("Both reverse values in 32 records, all native states, final poses and MT streams verified")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    rows = check()
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),rows)
