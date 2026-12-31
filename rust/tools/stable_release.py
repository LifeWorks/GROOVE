"""Prepare one reproducible candidate stage at a time. Only --submit calls qsub.

Run from the feature/stable-platform checkout on Kodiak. The wrapper has no
merge, registry or publication operations. It reuses the native queue selector.
"""
from argparse import ArgumentParser
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys


HERE = Path(__file__).resolve().parent
PBS = Path("target/pbs").resolve()
LOG = Path("target/verify10")
STAGES = {
    "serial": ("package", ["INCLUDE_MPI=0"]),
    "ompi4": ("package", ["INCLUDE_MPI=1", "GROOVE_OPENMPI=4"]),
    "ompi5": ("package", ["INCLUDE_MPI=1", "GROOVE_OPENMPI=5"]),
    "parallel": ("thread_package", ["GROOVE_OPENMPI=5"]),
    "wheel": ("io05_python_package", []),
    "desktop": ("studio_native", ["BUILD_ARCHIVE=1"]),
    "regression": ("release_check", []),
    "issue_review": ("native_workbench", []),
    "collect": ("io05_collect", []),
    "accept": ("io05_accept", []),
    "study": ("study_check", []),
    "installed": ("stable", []),
    "continuity": ("stable_long", []),
    "handoff": ("studio_candidates", []),
}


def require(test, reason):
    if not test:
        raise SystemExit(reason)


def completed(job, revision):
    require(re.fullmatch(r"\d+\.bcm11", job), "Expected a full Kodiak job ID")
    log = PBS / job / "job.log"
    require(log.is_file(), f"Await {job} before proceeding")
    text = log.read_text(errors="replace")
    require(revision in text and text.rstrip().endswith("exit=0"),
            f"Missing successful completion of {job} at {revision}")
    receipt = log.with_name("scheduler.txt")
    if receipt.exists():
        require(re.search(r"^\s*Exit_status = 0$", receipt.read_text(), re.M),
                f"Check the scheduler receipt for {job}")
    return job


def options(stage, build, jobs, control, actions):
    def job(key):
        require(key in jobs, f"Missing {key} at this build")
        return completed(jobs[key], build)

    if stage == "desktop":
        large = Path(os.environ.get("LARGE_JOB", "../studio08/target/pbs/379243.bcm11")).resolve()
        require(large.is_dir(), "Set LARGE_JOB to the existing Studio trajectory job directory")
        return [f"LARGE_JOB={large}"]
    if stage == "collect":
        return [f"{name}_JOB={job(key)}" for name, key in (
            ("SERIAL", "serial"), ("OMPI4", "ompi4"), ("OMPI5", "ompi5"),
            ("PARALLEL", "parallel"), ("WHEEL", "wheel"), ("NATIVE", "desktop"))]
    if stage == "accept":
        return ["COLLECTION_JOB=" + job("collect")]
    if stage == "study":
        area = PBS / job("collect")
        return [f"BUILD_REVISION={build}", f"ARCHIVES={area}/packages", f"RAYON_PREFIX={area}/rayon"]
    if stage == "installed":
        return [f"NEW_PREFIX={PBS / job('accept')}/serial"]
    if stage == "continuity":
        require(control and re.fullmatch(r"\d+\.bcm11", control), "Supply the published control job")
        return [f"OLD_JOB={control}", f"SERIAL_PACKAGES={PBS / job('collect')}/packages"]
    if stage == "handoff":
        for name in ("issue_review", "continuity", "installed"):
            job(name)
        require(actions and actions.isdecimal(), "Supply a completed hosted run ID")
        data = json.loads((LOG / f"{actions}-status.json").read_bytes())
        require(data["headSha"] == build and data["status"] == "completed", "Wrong platform run")
        return [f"ACTIONS_RUN={actions}", "COLLECTION_JOB=" + job("collect"),
                "INTEGRATION_JOB=" + job("accept"), "CHECK_JOB=" + job("regression"),
                "STUDY_JOB=" + job("study")]
    return []


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=STAGES)
    parser.add_argument("--revision", required=True, help="full frozen commit on the pushed branch")
    parser.add_argument("--control", help="PBS job for the previous release's 20 million step control")
    parser.add_argument("--actions", help="hosted platform validation run for this build")
    parser.add_argument("--submit", action="store_true", help="send the selected stage to PBS")
    parser.add_argument("--retry", help="explicit replacement of this failed PBS job, e.g. 123.bcm11")
    args = parser.parse_args()
    build = args.revision
    require(re.fullmatch("[0-9a-f]{40}", build), "Use the complete 40-character commit ID")
    subprocess.run(["git", "merge-base", "--is-ancestor", build,
                    "refs/remotes/origin/feature/stable-platform"], check=True)
    jobs = {}
    if (LOG / "jobs.tsv").exists():
        with (LOG / "jobs.tsv").open() as stream:
            for job, rev, _, _, stage, *_ in csv.reader(stream, delimiter="\t"):
                if rev == build:
                    jobs[stage] = job
    prior = jobs.get(args.stage)
    if prior or args.retry:
        require(prior and prior == args.retry, f"Check the previous submission for {args.stage}: {prior}")
        status = (PBS / prior / "scheduler.txt").read_text()
        require(re.search(r"^\s*job_state = F$", status, re.M) and
                re.search(r"^\s*Exit_status = -?[1-9]\d*$", status, re.M),
                "Only a finished, failed job may be replaced")
    driver, args0 = STAGES[args.stage]
    extra = options(args.stage, build, jobs, args.control, args.actions)
    argv = [sys.executable, "-IB", str(HERE / "native_submit.py"), driver, args.stage, *args0, *extra]
    if not args.submit:
        argv.append("--dry-run")
    subprocess.run(argv, env=dict(os.environ, STUDIO_REVISION=build), check=True)


if __name__ == "__main__":
    main()
