"""Submit a single Studio qualification job from the Kodiak worktree.

Usage from the repository root
    python3 rust/tools/native_submit.py package serial INCLUDE_MPI=0
    python3 rust/tools/native_submit.py studio_native desktop BUILD_ARCHIVE=1

Add --dry-run for a queue snapshot and proposed command without submission.
Use STUDIO_REVISION for a frozen candidate. SKIP_HOSTS is a space-separated
list of extra hosts to omit after a failed launch. REQUIRE_HOSTS can
restrict selection to hosts with a verified platform prerequisite.
"""
import argparse
import getpass
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import time

QUEUES = "zeke maggard rose craven capybara kevlishvili".split()
WORKTREES = {"feature/native-studio": "07", "feature/stable-platform": "10",
             "feature/scientific-experiments": "11"}
SCRIPTS = (
    "experiment_example", "experiments", "native_workbench", "studio_native", "package", "thread_package", "io05_python_package",
    "stable", "stable_long", "release_check", "io05_collect", "io05_accept", "study_check", "studio_candidates",
)


def call(*args):
    return subprocess.check_output(args, text=True)


def gib(value):
    unit = {"gb": 1, "mb": 1 / 1024, "kb": 1 / 1024**2, "b": 1 / 1024**3, "": 1}
    match = re.fullmatch(r"(\d+)([a-z]*)", str(value).lower())
    if not match or match[2] not in unit:
        raise ValueError(f"Unrecognized PBS quantity {value}")
    return int(match[1]) * unit[match[2]]


def exclusions(mpi):
    # Prior Studio startup failures. Allow hosts back after a later successful receipt.
    failed = {"n102", "n049", "n097"}
    for path in sorted(Path("target/pbs").glob("*.bcm11/scheduler.txt"), key=lambda p: p.stat().st_mtime):
        text = path.read_text()
        match = re.search(r"exec_host = ([^/\s]+)", text)
        if match and "Exit_status = -3" in text:
            failed.add(match[1])
        if match and "Exit_status = 0" in text:
            failed.discard(match[1])
    if mpi:
        failed.update(("n097", "n100"))  # Open MPI launcher issue 641.
    return failed | set(os.environ.get("SKIP_HOSTS", "").split())


def select(snapshot, cores, ram, mpi, cycle):
    queues = call("qstat", "-Q", *QUEUES)
    (snapshot / "queues").write_text(queues)
    nodes = json.loads(call("pbsnodes", "-av", "-F", "json"))["nodes"]
    active = {}
    for line in queues.splitlines():
        fields = line.split()
        if fields and fields[0] in QUEUES and fields[3:5] == ["yes", "yes"]:
            active[fields[0]] = list(map(int, fields[5:8]))
    jobs = call("qstat", "-xu", getpass.getuser())
    (snapshot / "recent").write_text("\n".join(line for line in jobs.splitlines() if "s" + cycle in line))
    omit = exclusions(mpi)
    allowed = set(os.environ.get("REQUIRE_HOSTS", "").split())
    (snapshot / "omitted").write_text("\n".join(sorted(omit)) + "\n")
    choices = []
    for name, node in nodes.items():
        queue = node.get("queue")
        if queue not in active or node.get("state") != "free":
            continue
        total = node["resources_available"]
        used = node.get("resources_assigned", {})
        free = total["ncpus"] - used.get("ncpus", 0)
        available = gib(total["mem"]) - gib(used.get("mem", "0b"))
        if name in omit or (allowed and name not in allowed) or free < cores or available < ram:
            continue
        choices.append((queue, name, free, round(available, 1), active[queue],
                        free / total["ncpus"], node.get("last_used_time") or 0))
    # Shorter wait, fewer held jobs, then higher idle fraction and available cores.
    choices.sort(key=lambda x: (x[4][0], x[4][2], -x[5], -x[2], x[4][1], -x[6]))
    (snapshot / "nodes.json").write_text(json.dumps(choices, indent=1))
    print("Queue, host, CPUs, GiB, [queued,running,held], idle fraction, last used", choices[:4])
    if not choices:
        raise SystemExit("No matching host currently available. No job submitted.")
    return choices[0][:2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver", choices=SCRIPTS)
    parser.add_argument("stage")
    parser.add_argument("options", nargs="*")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    cycle = WORKTREES.get(call("git", "branch", "--show-current").strip())
    if not cycle:
        raise SystemExit("Run in the matching Studio or stable qualification worktree")
    log = Path("target/verify" + cycle)
    revision = call("git", "rev-parse", "--verify",
                    os.environ.get("STUDIO_REVISION", "HEAD") + "^{commit}").strip()
    script = ("docs/examples/experiment.pbs" if args.driver == "experiment_example"
              else f"rust/pbs/{args.driver}.pbs")
    source = Path(script).read_text()
    if source != call("git", "show", f"{revision}:{script}"):
        raise SystemExit("The selected driver differs from the requested revision")
    if not re.fullmatch("[A-Za-z0-9_]+", args.stage):
        parser.error("Use a short task name")
    if any(not re.fullmatch("[A-Z_0-9]+=[^,\n]+", value) or
           value.startswith(("REVISION=", "STAGE=")) for value in args.options):
        parser.error("Use NAME=value for each additional PBS variable")
    resources = re.search(r"^#PBS -l select=1:([^\n]+)$", source, flags=re.M)[1]
    requirements = dict(item.split("=", 1) for item in resources.split(":"))
    cores = int(requirements["ncpus"])
    ram = gib(requirements["mem"])
    os.umask(0o077)
    (Path("target") / "pbs-logs").mkdir(exist_ok=True, parents=True)
    snapshot = log / f"sched-{time.time_ns()}"
    snapshot.mkdir(parents=True)
    queue, host = select(snapshot, cores, ram, "mpiprocs" in requirements, cycle)
    variables = [f"REVISION={revision}", f"STAGE={args.stage}", *args.options]
    # Preserve the script's requested mpiprocs, including for the four-rank study.
    command = ["qsub", "-q", queue, "-N", ("s" + cycle + args.stage)[:15], "-l",
               f"select=1:{resources}:host={host}", "-v", ",".join(variables), script]
    line = " ".join(map(shlex.quote, command))
    (snapshot / "command").write_text(line + "\n")
    print(line, flush=True)
    if args.dry_run:
        return
    job = call(*command).strip()
    row = "\t".join((job, revision, queue, host, args.stage, script,
                     ",".join(args.options) or "-", str(snapshot))) + "\n"
    (snapshot / "submission").write_text(row)
    with (log / "jobs.tsv").open("a") as stream:
        stream.write(row)
    print(job)


if __name__ == "__main__":
    main()
