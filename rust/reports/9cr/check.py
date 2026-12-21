"""Recheck both archived evidence and, optionally, all retained PBS tables."""
import csv
import hashlib
import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
reports = here.parent
revision = "6fcf1eae26aa579d2e187cc67bf67f0c1319fdf8"

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

def compare_non_timing(name, volatile):
    def stable(path):
        return [{k:v for k,v in row.items() if k not in volatile} for row in rows(path)]
    assert stable(here/name) == stable(reports/"9cl"/name), name

compare_non_timing("timings.tsv", {"host","communication_ns","step_ns"})
compare_non_timing("traffic.tsv", {"communication_ns","step_ns","partition_ns"})
for script, table, expected in (("scaling", here/"timings.tsv", here/"scaling.tsv"),
                                ("check", reports/"9cl/metrics.tsv", reports/"9cl/intervals.tsv")):
    calc = subprocess.check_output([sys.executable,"-B",reports/"9cl"/(script+".py"),table])
    assert calc == expected.read_bytes(), script
for stage in ("9cn","9co","9cp","9cq"):
    subprocess.run([sys.executable,"-B",reports/stage/"check.py"],check=True)
print("Repeated timing summaries and ensemble tests match the archived inputs")
if len(sys.argv)==1:
    sys.exit()

pbs = Path(sys.argv[1])
jobs = rows(here/"jobs.tsv")
assert len(jobs) == len({r["job"] for r in jobs}) == 36
root = {r["test"]: pbs/(r["job"]+".bcm11") for r in jobs}
assert len(root) == len(jobs)
for key,d in root.items():
    log = (d/"job.log").read_text().splitlines()
    assert ("Testing "+revision in log or revision in log) and log[-1]=="exit=0",key
    if key=="functional":
        assert sum(int(line.split()[3]) for line in log if line.startswith("test result: ok."))==469
    if key=="serial_offline":
        assert "Offline serial build and native continuation passed" in log
    if key in ("thread_package","package"):
        archive, = d.glob("*.tar.gz")
        assert (d/(archive.name+".sha256")).read_text().split()[0] == log[-2].split()[0]
        with archive.open("rb") as f:
            result = hashlib.sha256()
            for chunk in iter(lambda: f.read(65536), b""):
                result.update(chunk)
        assert f"{result.hexdigest()}  {archive.name}" in (here/"packages.sha256").read_text().splitlines()

pairs = [
    ("domain_scale","timings.tsv","9cr/timings.tsv"),
    ("domain_physics","intervals.tsv","9cl/intervals.tsv"),
    ("shards","traffic.tsv","9cr/traffic.tsv"),
    ("domains","domains.tsv","9cj/domains.tsv"),
    ("space","space.tsv","9ci/space.tsv"),
    ("neighbors","neighbors.tsv","9ch/neighbors.tsv"),
    ("candidates","candidates.tsv","9bo/candidates.tsv"),
    ("contests","contests.tsv","9cd/contests.tsv"),
    ("edits","edits.tsv","9by/edits.tsv"),
    ("edits","bytes.tsv","9cg/bytes.tsv"),
    ("wire_migration","events.tsv","9bu/events.tsv"),
    ("point_observables","point_observables.tsv","9cf/point_observables.tsv"),
    ("legacy_peer","peer.tsv","9co/peer.tsv"),
    ("state_population","state_population.tsv","9cn/state_population.tsv"),
    ("state_population","state_exchange.tsv","9cp/state_exchange.tsv"),
    ("state_control","state_population.tsv","9cn/corrected.tsv"),
    ("state_control","state_exchange.tsv","9cp/corrected.tsv"),
    ("macro_rates","macro_rates.tsv","9cm/macro_rates.tsv"),
    ("switch_modes","switch_modes.tsv","9cq/switch_modes.tsv"),
    ("switch_observables","switch_observables.tsv","9cq/switch_observables.tsv"),
]
pairs.extend(("domain_physics",f"metrics-{n}.tsv","9cl/metrics.tsv") for n in (1,2,4))
previous = rows(reports/"9ce/regression.tsv")
keys = ("contests edits crowded_plane dense_plane fiber_lines functional wire_migration "
        "explicit_cluster fiber_modes transfer state_competition state_binding state_release "
        "body_add sphere_add dynamic_add concurrent competition crossing").split()
assert len(keys)==len(previous)
pairs.extend((key,old["table"],old["archive"]) for key,old in zip(keys,previous) if old["archive"]!="-")
assert set(root) == {r[0] for r in pairs} | {"package","thread_package","functional","serial_offline"}
for name,table,archive in pairs:
    assert (root[name]/table).read_bytes()==(reports/archive).read_bytes(),(name,table,archive)
print(f"{len(jobs)} PBS jobs, 469 functional tests, {len(pairs)} table comparisons")
