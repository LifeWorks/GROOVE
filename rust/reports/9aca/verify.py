"""Check indexed acceptance evidence from a capture or the published files."""
import csv
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess
import sys

BASE = Path(__file__).resolve().parent.parent
ROUND = BASE / "9va"
REV = "7a1c86ea24b90a72f7442249af3c839e76d18c6e"
sys.path.insert(0, str(BASE / "9cu"))
import affinity
sys.path.insert(0, str(ROUND))
from inputs import secondary_windows

# These are unchanged subsets of the full raw evidence, with the original
# digests in 9va/tables.tsv. The two large profile families stay in 9va.
SELECTED = {
    "suite": "results=suite", "secondary": "results=secondary",
    "continuation": "results=continuation", "downstream": "results=downstream",
    "history_compare_join": "segments psf pivots weights", "consumers": "comparison",
    "rayon": "results=rayon", "threads": "restarts results=threads timings=thread_runs",
    "thread_chain": "chain", "hybrid": "results=hybrid", "hybrid_scale": "results=hybrid_scale",
    "hybrid_nodes": "results=hybrid_nodes", "candidates": "candidates", "edits": "edits",
    "wire_migration": "migration events", "contests": "contests", "neighbors": "neighbors idle",
    "space": "space", "domains": "domains", "shards": "traffic exchange collectives",
    "domain_scale": "timings", "domain_planes": "intervals=planes",
    "domain_lateral": "intervals=lateral", "domain_physics": "intervals=physics",
}


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def check_files(pbs, out):
    table = {(r["test"], r["file"]): r for r in rows(ROUND/"tables.tsv")}
    jobs = {r["test"]: r["job"] for r in rows(ROUND/"queue.tsv")}
    data = {}
    for test, files in SELECTED.items():
        for spec in files.split():
            src, dst = spec.split("=") if "=" in spec else (spec, spec)
            name = src + ".tsv"
            dest = out/(dst+".tsv")
            assert dst not in data
            t = table[test, name]
            assert t["job"] == jobs[test]
            if pbs:
                shutil.copyfile(pbs/(jobs[test]+".bcm11")/name, dest)
            assert sha256(dest.read_bytes()).hexdigest() == t["sha256"], test
            data[dst] = rows(dest)
    if pbs:
        shutil.copyfile(ROUND/"queue.tsv", out/"queue.tsv")
        shutil.copyfile(pbs/(jobs["domain_scale"]+".bcm11")/"hardware", out/"hardware.txt")
        shutil.copyfile(pbs/(jobs["threads"]+".bcm11")/"cpu.txt", out/"cpu.txt")
        with (out/"packages.sha256").open("w") as sums:
            for test in ("package","thread_package"):
                root = pbs/(jobs[test]+".bcm11")
                tar, = root.glob("*.tar.gz")
                assert REV[:12] in tar.name
                line = sha256(tar.read_bytes()).hexdigest()+"  "+tar.name
                assert line in (root/"job.log").read_text().splitlines()
                print(line, file=sums)
    assert (out/"queue.tsv").read_bytes() == (ROUND/"queue.tsv").read_bytes()
    print(len(data), "extracted tables match 9va")
    return data, jobs


def acceptance(d):
    inputs = {r["input"] for r in d["suite"] if r["exit"] == "0"}
    assert len(inputs) == len(d["suite"]) == 23
    secondary = d["secondary"]
    blocked = {r["mode"] for r in secondary if r["result"].startswith("blocked")}
    assert len(secondary) == 68 and blocked == {"conflicting-rates", "rates"}
    assert sum(r["result"].startswith("passed") for r in secondary) == 66
    secondary_windows(secondary)
    keys = {(name, seed) for name in inputs for seed in ("1","17","123","4096")}
    assert {(r["input"],r["seed"]) for r in d["continuation"] if r["exit"] == "0"} == keys
    assert {(r["input"],r["seed"]) for r in d["downstream"]} == keys
    assert sum(int(r["atoms"]) for r in d["downstream"]) == 253028
    assert len(d["segments"]) == len(d["psf"]) == 368 and len(d["pivots"]) == 10
    assert sum(int(r["files_equal"]) for r in d["segments"]) == 3456
    # #172 restored other-site encounters on the same particle. Check
    # historical direct, before/after and both resumed runs separately.
    changed = [r for r in d["segments"] if r["baseline"] != r["candidate"]]
    assert len(changed) == 18 and all(int(r["weights"]) for r in changed)
    assert sum(int(r["weights"]) for r in changed) == len(d["weights"]) == 45
    for r in d["pivots"]:
        assert r["baseline"] == r["parent"] and r["changed"] == r["candidate"]
        assert r["direct400"] == r["old400"] == r["new400"]
    assert all(r["identical_before_repeat"] == "1" for r in d["comparison"])
    print("P0 passed 23 primary inputs, 65 two-step and 1 one-step secondary runs, 92 returns and 368 downstream segments")
    for name, key, n in [("rayon","input",25), ("hybrid","case",7)]:
        groups = {}
        for r in d[name]:
            assert groups.setdefault(r[key], r["sha256"]) == r["sha256"]
        assert len(groups) == n and len(d[name]) == 3*n
    assert len(d["chain"]) == 48 and len(d["restarts"]) == 14
    assert {int(r["threads"]) for r in d["restarts"]} == {1,2,4,8,16,32,64}
    assert len(d["thread_runs"]) == 40 and len(d["threads"]) == 8
    assert len(d["hybrid_nodes"]) == 3 and len(d["hybrid_scale"]) == 9
    assert len({r["sha256"] for r in d["hybrid_scale"]}) == 1
    assert [len(d[n]) for n in ("candidates","contests","edits","migration")] == [36,448,162,107]
    print("P1-P6 packages, complete worker schedules, ownership and hybrid records checked")
    assert len(d["neighbors"]) == 42
    assert {int(r["ranks"]) for r in d["neighbors"]} == {1,2,4}
    regions = d["space"]
    assert len(regions) == 93 and len({(r["ranks"], r["step"]) for r in regions}) == 15
    assert sum(int(r["contacts"]) for r in regions) == 65 and sum(r["particles"] == "0" for r in regions) == 29
    cycles = [r for r in d["domains"] if int(r["ranks"]) > 1]
    assert len(d["domains"]) == 16 and len(cycles) == 12
    for r in cycles:
        assert all(int(r[f]) >= 1 for f in ("cross","releases","migrations","cycle"))
    assert [int(r["load_after"]) for r in d["traffic"] if r["case"] == "balanced"] == [128,128,127,129]
    for r in d["collectives"]:
        assert r["blocking_calls"] == r["profiled_calls"]
        if r["family"] in ("gather","broadcast"):
            assert r["blocking_calls"] == "0"
    print("P7-P10 sparse routing, 65 unique contacts, 12 complete cross-owner cycles and balanced loads checked")
    for k, stage, n in [("planes","9fd",28), ("lateral","9ff",21), ("physics","9cl",7)]:
        assert len(d[k]) == n and d[k] == rows(BASE/stage/"intervals.tsv")
    stats = rows(ROUND/"statistics.tsv")
    assert len(stats) == 15 and sum(int(r["rows"]) for r in stats) == 276
    assert sum(int(r["pass"]) for r in stats) == 275
    assert [r["job"] for r in stats if int(r["fail"])] == ["373590"]
    print("P11 original 27/28, independent 21/21 and physics 7/7 unchanged")


def main(pbs, out):
    d, jobs = check_files(pbs, out)
    acceptance(d)
    args = [sys.executable, "-B", str(BASE/"9cv/exchange.py"), "--report", str(out), "--candidate-traffic"]
    if pbs:
        subprocess.run([*args, "--capture", str(pbs)], check=True)
    subprocess.run(args, check=True)
    affinity.check(pbs/(jobs["domain_scale"]+".bcm11") if pbs else None, bool(pbs), out)
    values = subprocess.check_output([sys.executable, "-B", str(BASE/"9cl/scaling.py"), out/"timings.tsv"])
    if pbs:
        (out/"scaling.tsv").write_bytes(values)
    assert (out/"scaling.tsv").read_bytes() == values
    print("Free-motion strong and weak timing retained across 36 launches")


if __name__ == "__main__":
    assert __debug__ and len(sys.argv) in (1,3)
    if len(sys.argv) == 3:
        main(Path(sys.argv[1]), Path(sys.argv[2]))
    else:
        main(None, BASE/"9aca"/"selected")
