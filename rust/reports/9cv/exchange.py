"""Recompute P10 comparisons from the committed tables or retained jobs."""
from argparse import ArgumentParser
import csv
from hashlib import sha256
from pathlib import Path
import re

if not __debug__:
    raise RuntimeError("Run without -O")
parser = ArgumentParser()
parser.add_argument("pbs", nargs="?", type=Path)
parser.add_argument("--capture", action="store_true")
parser.add_argument("--candidate-traffic", action="store_true", help="add the pinned 9va #396 comparison")
parser.add_argument("--report", type=Path, help="a later regression with a pinned queue.tsv")
args = parser.parse_args()
reports = Path(__file__).resolve().parent.parent
here = args.report or reports / "9cv"
revision = "13921dc776d31ab8311ad64e7c1109415c39494c"
cases = {"full": (2, 32), "first": (2, 3), "same": (2, 29), "up": (4, 29),
         "down": (1, 29), "hybrid": (2, 29), "fixed": (4, 8), "balanced": (4, 8)}
phases = ("pack_ns", "post_ns", "wait_ns", "unpack_ns")
families = ("scatter", "gather", "alltoall", "allgather", "broadcast")


def rows(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def key(r):
    return r["case"], int(r["rank"])


def verify_steps(job, case, rank, summary, total, group):
    """Independently sum every step and read both process summaries."""
    for prefix, mode, target in [("", "blocking", total), ("profile-", "profiled", summary)]:
        name = prefix + case
        stream = rows(job / name / f"traffic-{rank}.tsv")
        assert len(stream) == int(summary["steps"])
        for k in ("communication_ns", "step_ns"):
            assert sum(int(s[k]) for s in stream) == int(target[k])
        if args.candidate_traffic:
            for k in ("rounds", "messages", "bytes", "flags"):
                assert sum(int(s[k]) for s in stream) == int(total[k])
        path = job / (name+"-logs") / "1" / f"rank.{rank}" / "stderr"
        actual = [line.split()[1:] for line in path.read_text().splitlines()
                  if line.startswith("collective_profile ")]
        assert actual == [[str(rank), f, group[f][mode+"_calls"], group[f][mode+"_ns"]]
                          for f in families]
        if not prefix:
            plain = stream
    records = rows(job / ("profile-" + case) / f"exchange-{rank}.tsv")
    assert len(records) == len(stream)
    for k in ("alltoall_calls", "allgather_calls", "idle_routes", *phases):
        assert sum(int(r[k]) for r in records) == int(summary[k])
    for r, t, p in zip(records, stream, plain):
        assert all(p[k] == t[k] for k in p if not k.endswith("_ns"))
        assert r["step"] == t["step"]
        assert int(r["alltoall_calls"]) == 2 * int(t["rounds"])
        assert int(r["allgather_calls"]) == 2 * int(t["flags"])
        assert sum(int(r[k]) for k in phases) <= int(t["communication_ns"]) <= int(t["step_ns"])


idle = rows(here / "idle.tsv")
assert [(int(r["ranks"]), int(r["rank"])) for r in idle] == [
    (n, rank) for n in (1, 2, 4) for rank in range(n)]
assert [int(r["idle_routes"]) for r in idle] == [6, 3, 3, 3, 3, 2, 2]
assert all((r["alltoall_calls"], r["allgather_calls"]) == ("12", "1")
           and all(int(r[k]) > 0 for k in phases) for r in idle)

traffic, exchange, calls = [rows(here / (t + ".tsv")) for t in ("traffic", "exchange", "collectives")]
order = [(name, rank) for name, (n, _) in cases.items() for rank in range(n)]
assert list(map(key, traffic)) == list(map(key, exchange)) == order
assert [(key(r), r["family"]) for r in calls] == [(k, f) for k in order for f in families]
prior = rows(reports / "9cu" / "traffic.tsv")
assert len(prior) == len(traffic)
assert [sum(int(r[k]) for r in exchange) for k in ("steps", "alltoall_calls", "allgather_calls", "idle_routes")] == [
    395, 4228, 662, 1430]

ids = {"shards": "317018", "neighbors": "317017"}
if args.report:
    entries = [r for r in rows(here / "queue.tsv") if r["test"] in ids]
    assert len(entries) == len(ids) and set(ids) == {r["test"] for r in entries}
    ids = {r["test"]: r["job"] for r in entries}
    revision, = {dict(v.split("=", 1) for v in r["variables"].split(","))["REVISION"]
                 for r in entries}
    assert re.fullmatch("[0-9a-f]{40}", revision)
if args.candidate_traffic:
    import sys
    sys.path.insert(0, str(reports / "9aca"))
    from traffic_history import reconcile
    assert args.report
    prior = reconcile(reports, rows, prior, traffic, revision, ids["shards"])
if args.pbs:
    job = args.pbs / (ids["shards"] + ".bcm11")
    neighbors = args.pbs / (ids["neighbors"] + ".bcm11")
    for path, files in ((job, ("traffic", "exchange", "collectives")), (neighbors, ("idle",))):
        lines = (path / "job.log").read_text().splitlines()
        assert "Testing " + revision in lines and lines[-1] == "exit=0"
        for name in files:
            assert (here / (name+".tsv")).read_bytes() == (path / (name+".tsv")).read_bytes()
    assert (neighbors / "neighbors.tsv").read_bytes() == (reports / "9ch/neighbors.tsv").read_bytes()

for t, r, baseline in zip(traffic, exchange, prior):
    case, rank = key(t)
    assert all(t[k] == baseline[k] for k in t if not k.endswith("_ns"))
    assert r["steps"] == t["steps"] == str(cases[case][1])
    assert int(r["alltoall_calls"]) == 2 * int(t["rounds"])
    assert int(r["allgather_calls"]) == 2 * int(t["flags"])
    assert 0 <= int(r["idle_routes"]) <= int(t["rounds"])
    assert all(int(r[k]) > 0 for k in phases)
    assert sum(int(r[k]) for k in phases) <= int(r["communication_ns"]) <= int(r["step_ns"])
    group = {c["family"]: c for c in calls if key(c) == (case, rank)}
    for f, c in group.items():
        assert c["blocking_calls"] == c["profiled_calls"]
        if f in ("gather", "broadcast"):
            assert c["blocking_calls"] == c["blocking_ns"] == c["profiled_ns"] == "0"
        if f in ("alltoall", "allgather"):
            assert int(c["profiled_calls"]) >= int(r[f+"_calls"])
    assert int(r["post_ns"]) + int(r["wait_ns"]) <= sum(
        int(group[f]["profiled_ns"]) for f in ("alltoall", "allgather"))
    if args.pbs:
        verify_steps(job, case, rank, r, t, group)

# Store the digest once, only after matching both variants byte for byte.
paired = here / "paired.tsv"
if args.capture:
    assert args.pbs
    with paired.open("x") as f:
        output = csv.writer(f, delimiter="\t", lineterminator="\n")
        output.writerow(["case", "file", "sha256"])
        for case in cases:
            sources = [p for p in sorted((job/case).rglob("*"))
                       if p.is_file() and not p.name.startswith("traffic-")]
            for source in [job / (case+".tsv"), *sources]:
                rel = source.relative_to(job)
                match = job / ("profile-"+str(rel))
                assert source.read_bytes() == match.read_bytes()
                output.writerow([case, str(rel), sha256(source.read_bytes()).hexdigest()])

files = rows(paired)
assert len(files) == len({r["file"] for r in files}) == 79
digests = {r["file"]: r["sha256"] for r in files}
for case, (n, steps) in cases.items():
    end = 32 if case in ("same", "up", "down", "hybrid") else steps
    expected = {case+".tsv", f"{case}/restart-{end}/manifest"}
    expected.update(f"{case}/restart-{end}/rank-{i}.bin" for i in range(n))
    expected.update(f"{case}/{kind}-{i}.tsv" for kind in ("particles", "events") for i in range(n))
    assert expected == {r["file"] for r in files if r["case"] == case}
    for path in expected:
        assert re.fullmatch(r"[0-9a-f]{64}", digests[path])
        if args.pbs:
            for prefix in ("", "profile-"):
                assert sha256((job / (prefix+path)).read_bytes()).hexdigest() == digests[path]
assert digests["fixed.tsv"] == digests["balanced.tsv"]
assert len({digests[c+".tsv"] for c in ("same", "up", "down", "hybrid")}) == 1
for shard in ("rank-0.bin", "rank-1.bin", "manifest"):
    assert digests["same/restart-32/"+shard] == digests["full/restart-32/"+shard]
print("P10 verified 42 neighbor rounds, 395 rank steps, 105 collective summaries and 79 file pairs")
