"""Make a clustered free-point input and check output and message profiles."""
import csv
import shutil
import sys
from pathlib import Path

root=Path(sys.argv[1])
if sys.argv[2]=="prepare":
    source=Path("rust/tests/fixtures/pair")
    shutil.copy(source/"A.mol", root/"A.mol")
    model=(source/"distributed.inp").read_text().split("start reactions")[0]
    model=model.replace("A : 1","A : 512").replace("    R : 2\n","").replace("40,40,40","800,800,800").replace("nItr = 33","nItr = 9")
    (root/"cluster.inp").write_text(model+"start reactions\nend reactions\n")
    with (root/"cluster.txt").open("w") as f:
        for i in range(512):
            x=-360+16*(i%8)
            y=-80+16*(i//8%8)
            z=-80+16*(i//64)
            f.write(f"ATOM  {i+1:5} COM    A  {i+1:4}    {x:8.3f}{y:8.3f}{z:8.3f}\n")
    sys.exit()

def table(name):
    with name.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

cases = (("full",2,32),("first",2,3),("same",2,29),("up",4,29),("down",1,29),("hybrid",2,29),("fixed",4,8),("balanced",4,8))

with (root/"traffic.tsv").open("w") as f:
    out=csv.writer(f,delimiter="\t",lineterminator="\n")
    out.writerow("case rank steps rounds messages bytes flags communication_ns step_ns load_before load_after partition_ns".split())
    for label,n,steps in cases:
        loaded=[]
        for rank in range(n):
            data=table(root/label/f"traffic-{rank}.tsv")
            assert len(data)==steps
            loaded.append(data)
            def total(key):
                return sum(int(r[key]) for r in data)
            assert all(int(r["communication_ns"])<=int(r["step_ns"]) for r in data)
            free=label in ("fixed","balanced")
            assert all(int(r["rounds"])== (2 if free else 4+2*int(r["flags"])) for r in data)
            assert free or all(int(r["flags"])>=1 for r in data)
            assert total("messages") <= total("rounds")*(n-1)
            keys="rounds messages bytes flags communication_ns step_ns".split()
            sample=data[3] if free else data[-1]
            out.writerow([label,rank,steps,*map(total,keys),sample["before"],sample["after"],total("partition_ns")])
        if label=="balanced":
            before=[int(d[3]["before"]) for d in loaded]
            after=[int(d[3]["after"]) for d in loaded]
            print("repartition",before,after)
            assert sum(before)==sum(after)==512 and max(after)<max(before)*0.5
        if label=="first":
            assert sum(int(table(root/label/f"events-{r}.tsv")[-1]["migrated_dimers"]) for r in range(n))==1
        if label in ("same","up","down","hybrid"):
            assert table(root/f"{label}.tsv")==table(root/"full.tsv")[9:]
print("four continuations, migration boundary, balanced and fixed outputs agree")

# The two launches share the process-level profiler. Only the second
# launch replaces the ordinary blocking exchanges with request plus wait.
families = ("scatter", "gather", "alltoall", "allgather", "broadcast")
phases = ("pack_ns", "post_ns", "wait_ns", "unpack_ns")
counters = ("alltoall_calls", "allgather_calls", "idle_routes", *phases)


def collectives(label, rank):
    path = root / f"{label}-logs" / "1" / f"rank.{rank}" / "stderr"
    counts = {}
    for line in path.read_text().splitlines():
        if line.startswith("collective_profile "):
            _, source, family, calls, nanos = line.split()
            assert int(source) == rank and family not in counts
            counts[family] = (int(calls), int(nanos))
    assert set(counts) == set(families)
    assert counts["gather"] == counts["broadcast"] == (0, 0)
    return counts


def check_pair(case, n, steps, timings, calls):
    measured = "profile-" + case
    base, other = root / case, root / measured
    assert (root / f"{case}.tsv").read_bytes() == (root / f"{measured}.tsv").read_bytes()
    paths = lambda d: {p.relative_to(d) for p in d.rglob("*") if p.is_file()}
    profiles = {Path(f"exchange-{r}.tsv") for r in range(n)}
    assert paths(other) - paths(base) == profiles
    assert not list(base.glob("exchange-*.tsv"))
    for path in paths(base):
        if not path.name.startswith("traffic-"):
            assert (base / path).read_bytes() == (other / path).read_bytes(), (case, path)
    for rank in range(n):
        traffic = f"traffic-{rank}.tsv"
        normal = table(base / traffic)
        timed = table(other / traffic)
        records = table(other / f"exchange-{rank}.tsv")
        assert len(normal) == len(timed) == len(records) == steps
        for a, b, r in zip(normal, timed, records):
            assert a.keys() == b.keys()
            assert all(a[k] == b[k] for k in a if not k.endswith("_ns"))
            assert r["step"] == b["step"]
            assert int(r["alltoall_calls"]) == 2 * int(b["rounds"])
            assert int(r["allgather_calls"]) == 2 * int(b["flags"])
            assert 0 <= int(r["idle_routes"]) <= int(b["rounds"])
            if n == 1:
                assert r["idle_routes"] == b["rounds"]
            assert sum(int(r[k]) for k in phases) <= int(b["communication_ns"]) <= int(b["step_ns"])
        total = {key: sum(int(r[key]) for r in records) for key in counters}
        assert all(total[key] > 0 for key in phases)
        timings.writerow([case, rank, steps, *[total[k] for k in counters],
                          *[sum(int(r[k]) for r in timed) for k in ("communication_ns", "step_ns")]])
        off = collectives(case, rank)
        on = collectives(measured, rank)
        for family in families:
            assert off[family][0] == on[family][0], (case, rank, family)
            calls.writerow([case, rank, family, *off[family], *on[family]])
        for family in ("alltoall", "allgather"):
            assert total[family + "_calls"] <= on[family][0]
        assert total["post_ns"] + total["wait_ns"] <= on["alltoall"][1] + on["allgather"][1]


with (root / "exchange.tsv").open("w") as a, (root / "collectives.tsv").open("w") as b:
    timing_rows, call_rows = [csv.writer(f, delimiter="\t", lineterminator="\n") for f in (a, b)]
    timing_rows.writerow(["case", "rank", "steps", *counters, "communication_ns", "step_ns"])
    call_rows.writerow("case rank family blocking_calls blocking_ns profiled_calls profiled_ns".split())
    for case in cases:
        check_pair(*case, timing_rows, call_rows)
print("exchange profiles match blocking calls, rank files, merged outputs and restart shards")
