"""Keep all measured performance data and verify its placement and numerical work."""
import csv
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

reports = Path(__file__).resolve().parents[1]/"reports"
rigid_clocks = "host communication_ns step_ns partition_ns pack_ns post_ns wait_ns unpack_ns"
profiles = {
    "rigid": {
        "steps.tsv": rigid_clocks,
        "timings.tsv": rigid_clocks,
        "collectives.tsv": "elapsed_ns",
        "summary.tsv": "median_ms min_ms max_ms speedup efficiency communication_pct wait_pct",
    },
    "balance": {
        "calls.tsv": "elapsed_ns",
        "digests.tsv": "",
        "traffic.tsv": "step_ns communication_ns wait_ns partition_ns",
    },
}


def exclusions(config):
    """Only timing or placement values can vary in these two registered measurements."""
    names = config.get("profiles", {})
    assert len(names) == len(set(names.values()))
    return {(test, file): skip for kind, test in names.items() for file, skip in profiles[kind].items()}


def table(file):
    with file.open() as data:
        return list(csv.DictReader(data, delimiter="\t"))


def placement(folder):
    def lines(name):
        return (folder/(name+".txt")).read_text().splitlines()

    slots = [line.split() for line in lines("allocation")]
    assert len(slots) == 2 and all(n == "4" for n, _ in slots)
    nodes = {host for _, host in slots}
    assert len(nodes) == 2 and nodes == {row.split()[0] for row in lines("hardware")}
    placements = {}
    for n in (1, 2, 4):
        for threads in (1, 2):
            suffix = f"-{n}-{threads}"
            hosts = lines("placement"+suffix)
            assert len(hosts) == n and set(hosts) <= nodes
            assert len(set(hosts)) == (2 if n == 4 else 1)
            if n == 4:
                assert all(hosts.count(host) == 2 for host in nodes)
            bindings = "\n".join(lines("binding"+suffix))
            ranks = re.findall(r"MCW rank (\d+) bound to ", bindings)
            assert sorted(map(int, ranks)) == list(range(n))
            placements[str(n), str(threads)] = hosts
    for row in table(folder/"timings.tsv"):
        assert row["host"] == placements[row["ranks"], row["threads"]][int(row["rank"])]


def verify(folder, review, pbs=None):
    config = json.loads((folder/"config.json").read_text())
    corrections = folder/"driver_corrections.tsv"
    changed = {r["test"] for r in table(corrections) if r["issue"] == "401"} if corrections.exists() else set()
    for kind, test in config.get("profiles", {}).items():
        flags = ["--agreement"] if test in changed or config.get("rigid_agreement") else []
        finished = [r for r in table(folder/"receipts.tsv") if r["test"] == test and r["state"] == "F"]
        if not finished:
            assert pbs is not None
            continue
        record, = finished
        assert record["exit"] == "0"
        job = record["job"]
        target = folder/kind
        indices = {r["file"]: r["sha256"] for r in table(folder/"tables.tsv")
                   if r["test"] == test and r["job"] == job}
        assert set(indices) == set(profiles[kind])
        if pbs is not None:
            source = pbs/(job+".bcm11")
            target.mkdir()
            for name in indices:
                shutil.copyfile(source/name, target/name)
            if kind == "rigid":
                for path in [source/"hardware", source/"allocation",
                             *source.glob("placement-*-*"), *source.glob("binding-*-*")]:
                    shutil.copyfile(path, target/(path.name+".txt"))
        for name, digest in indices.items():
            assert review.digest((target/name).read_bytes()) == digest, (job, name)
        if kind == "rigid":
            placement(target)
            summary = subprocess.check_output([sys.executable, "-B", reports/"9is/check.py", target, *flags])
        else:
            with tempfile.TemporaryDirectory() as tmp:
                script = Path(tmp)/"check.py"
                shutil.copyfile(reports/"9iu/check.py", script)
                for name in indices:
                    shutil.copyfile(target/name, Path(tmp)/name)
                summary = subprocess.check_output([sys.executable, "-B", script, *flags])
            if pbs is not None:
                (target/"summary.tsv").write_bytes(summary)
        assert summary == (target/"summary.tsv").read_bytes()
        print(job, kind, "profile verified,", len(indices), "raw tables,", len(summary.splitlines())-1, "series")
