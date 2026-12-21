"""Recheck both archived evidence and, optionally, all retained PBS tables."""
import csv
import hashlib
import subprocess
import sys

from candidate import select

run = select()
here = run.here
reports = here.parent
revision = run.revision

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
pbs = run.pbs
jobs = rows(here/"jobs.tsv")
assert len(jobs) == len({r["job"] for r in jobs}) == 36
assert not {r["job"] for r in jobs}.intersection(map(str,run.jobs.values()))
if "physics_controls" in run.jobs:
    physics = reports/"9cs"
    controls = (physics/"passed.txt").read_text().splitlines()
    assert len(controls) == len(set(controls)) == 69
    dense = "assembly::cluster::tests::natural_turnover_during_rollback_and_double_cycle_release"
    assert dense in controls
    placement = rows(physics/"placement.tsv")
    assert [(r["order"],int(r["seed"])) for r in placement] == [
        (order,n) for order in ("small-A","small-R") for n in range(1,25)]
    assert all(r["same"] == "1" and r["rust_contacts"] == r["cpp_contacts"] == "0"
               and r["rust_moved"] == r["cpp_moved"] for r in placement)
    assert sum(int(r["raw_contacts"]) > 0 for r in placement) == 16
    assert sum(int(r["raw_contacts"]) for r in placement) == 19
    assert sum(int(r["rust_moved"]) for r in placement) == 20
    if pbs:
        for key, table in (("physics_controls","passed.txt"), ("mixed_placement","placement.tsv")):
            d = pbs/(run.jobs[key]+".bcm11")
            log = (d/"job.log").read_text().splitlines()
            assert "Testing "+revision in log and log[-1]=="exit=0", key
            assert (d/table).read_bytes() == (physics/table).read_bytes(), key
    print("69 named physics controls and 48 initial placements")
if "consumers" in run.jobs:
    consumers = reports/"9ct"
    gui = rows(consumers/"gui.tsv")
    assert [(r["case"],r["molecules"],r["step"],r["pdb_atoms"],r["split"]) for r in gui] == [
        ("box","12","10","24","same"), ("sphere","12","10","24","same"),
        ("first","12","-","-","export-only")]
    comparisons = rows(consumers/"comparison.tsv")
    assert [r["file"] for r in comparisons] == [
        "transition_matrix_time.dat", "copy_numbers_time.dat", "trajectory.xyz"]
    for r, size, repeat in zip(comparisons, [159, 12, 286], [53, 1, 26]):
        assert r["case"] == "box" and r["identical_before_repeat"] == "1"
        assert int(r["rust_lines"]) == size and int(r["cpp_lines"]) == size + repeat
        assert int(r["duplicate_rows"]) == repeat
    rotation, = rows(consumers/"rotation.tsv")
    assert rotation["vectors"] == "375" and 0 <= float(rotation["max_absolute_error"]) < 1e-12
    if pbs:
        d = pbs/(run.jobs["consumers"]+".bcm11")
        log = (d/"job.log").read_text().splitlines()
        assert "Testing "+revision in log and log[-1]=="exit=0"
        driver = "4d65041f3c78afa4a18e577e90f8c16650237e17" if run.stage == "9ct" else revision
        assert "Driver "+driver in log
        for table in ("gui.tsv","comparison.tsv","rotation.tsv"):
            assert (d/table).read_bytes() == (consumers/table).read_bytes()
        for r in comparisons:
            name = r["file"]
            data = (d/"box/full"/name).read_bytes()
            last = data.splitlines(keepends=True)[-int(r["duplicate_rows"]):]
            assert (d/"box/DATA"/name).read_bytes() == data + b"".join(last)
        for case in ("box","sphere"):
            for name in ("restart.rsdat","final_coords.xyz"):
                assert (d/case/"full"/name).read_bytes() == (d/case/"suffix"/name).read_bytes()
    print("Two GUI continuations, template ordering, three box reference files and 375 vectors")
if "downstream" in run.jobs:
    cmd = [sys.executable, "-B", reports/"9cu"/"outputs.py", "--stage", run.stage]
    if pbs:
        cmd.append(pbs)
    subprocess.run(cmd, check=True)
if run.stage == "9cv":
    all_jobs = jobs + rows(here/"supplement.tsv")
    ids = {r["test"]: r["job"]+".bcm11" for r in all_jobs}
    assert len(ids) == 44
    for record in all_jobs:
        test = record["test"]
        assert record["queue"] in ("maggard", "craven", "capybara")
        assert record["script"].startswith("rust/pbs/") and record["script"].endswith(".pbs")
        options = dict(item.split("=", 1) for item in record["variables"].split(","))
        if test == "continuation":
            assert options == {"SERIAL_PACKAGE": ids["package"]}
        elif test == "downstream":
            assert options == {"LONG_JOB": ids["continuation"], "BEFORE_JOB": "316853.bcm11"}
        else:
            assert options["REVISION"] == revision
        if test == "consumers":
            assert options["DRIVER"] == revision and options["PACKAGE_JOB"] == ids["package"]
        if "REFERENCE_JOB" in options:
            assert options["REFERENCE_JOB"] == "316507.bcm11"
        assert ("STATE_REFERENCE" in options) == (test == "state_control")
    cmd = [sys.executable, "-B", here/"exchange.py"]
    if pbs:
        cmd.append(pbs)
    subprocess.run(cmd, check=True)
if not pbs:
    sys.exit()
root = {r["test"]: pbs/(r["job"]+".bcm11") for r in jobs}
assert len(root) == len(jobs)
for key,d in root.items():
    log = (d/"job.log").read_text().splitlines()
    assert ("Testing "+revision in log or revision in log) and log[-1]=="exit=0",key
    if key=="functional":
        assert sum(int(line.split()[3]) for line in log if line.startswith("test result: ok."))==run.functional
        if "physics_controls" in run.jobs:
            assert f"test {dense} ... ok" in log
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
    ("domain_scale","timings.tsv",f"{here.name}/timings.tsv"),
    ("domain_physics","intervals.tsv","9cl/intervals.tsv"),
    ("shards","traffic.tsv",f"{here.name}/traffic.tsv"),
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
print(f"{len(jobs)} PBS jobs, {run.functional} functional tests, {len(pairs)} table comparisons")
