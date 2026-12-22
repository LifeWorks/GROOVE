"""Print one reproducible PBS command from the final plan. Never submit it."""
import argparse
from pathlib import Path
import re
import shlex
import sys

rust = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(rust/"reports/9ga"))
import candidate

queues = ("maggard", "craven", "capybara", "kevlishvili", "zeke")


def plan():
    main = candidate.load()
    extra = candidate.table(candidate.controls/"final_supplement.tsv")
    assert len(extra) == 7
    tests = {}
    for row in main + extra:
        name = row["test"]
        assert name not in tests
        assert re.fullmatch(r"rust/pbs/\w+\.pbs", row["script"])
        assert re.fullmatch(r"\d\d:\d\d:\d\d", row["limit"])
        parents = [p for p in re.findall(r"@(\w+)", row["variables"]) if p!="candidate"]
        assert all(p in tests for p in parents), name
        tests[name] = row
    return tests


def command(row, queue, rev, inputs):
    if queue not in queues or not re.fullmatch(r"[0-9a-f]{40}", rev):
        raise ValueError("select one Kodiak queue and use the full solver commit")
    replacements = dict(inputs)
    values = []
    for param in row["variables"].split(","):
        key, value = param.split("=", 1)
        if value == "@candidate":
            value = rev
        elif value.startswith("@"):
            if key not in replacements:
                raise ValueError(f"provide --input {key}=JOB.bcm11 from the successful {value[1:]} run")
            value = replacements.pop(key)
        elif key in replacements and re.fullmatch(r"\d+\.bcm11", value):
            value = replacements.pop(key)
        values.append(key+"="+value)
    # The contact driver also uses two earlier build directories by default.
    if row["script"] == "rust/pbs/contact_states.pbs":
        for key in ("SPHERE_BUILD", "SPHERE_MAIN"):
            if key in replacements:
                values.append(key+"="+replacements.pop(key))
    if replacements:
        raise ValueError(f"unexpected inputs for {row['test']}: {', '.join(replacements)}")
    if not all(re.fullmatch(r"[0-9]+\.bcm11", v) for v in inputs.values()):
        raise ValueError("use a numeric PBS ID followed by .bcm11")
    return ["qsub", "-q", queue, "-l", "walltime="+row["limit"], "-v", ",".join(values), row["script"]]


def check_recorded(folder):
    tests = plan()
    runs, receipts = {}, {}
    for subdir in ("", "threads", "chains", "hybrid"):
        queue = candidate.table(folder/subdir/"queue.tsv")
        accounts = candidate.table(folder/subdir/"receipts.tsv")
        assert len(queue) == len(accounts)
        for run, receipt in zip(queue, accounts):
            name = run["test"]
            assert name not in runs and all(run[k]==receipt[k] for k in ("job","test","queue"))
            assert receipt["state"]=="F" and receipt["ended"]!="-"
            runs[name], receipts[name] = run, receipt
    assert runs.keys() == tests.keys() and len({r["job"] for r in runs.values()})==len(runs)
    rev, = {v.split("=",1)[1] for r in runs.values()
            for v in r["variables"].split(",") if v.startswith("REVISION=")}
    for name, row in tests.items():
        actual = runs[name]
        inputs = {}
        for key, parent in re.findall(r"(\w+)=@(\w+)", row["variables"]):
            if parent!="candidate":
                assert receipts[parent]["exit"]=="0", (name, parent)
                inputs[key] = runs[parent]["job"]+".bcm11"
        result = command(row, actual["queue"], rev, inputs)
        assert result[4] == "walltime="+receipts[name]["limit"], name
        assert result[6:] == [actual["variables"], actual["script"]], name
    print(f"All {len(runs)} solver commands, limits and successful dependencies reproduced on {rev}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("test", nargs="?")
    parser.add_argument("--queue", choices=queues)
    parser.add_argument("--candidate", help="full Git commit of the solver and test drivers")
    parser.add_argument("--input", action="append", default=[], metavar="KEY=JOB.bcm11")
    parser.add_argument("--check-recorded", action="store_true", help="verify all 9gc commands from Git")
    args = parser.parse_args()
    if args.check_recorded:
        if args.test or args.queue or args.candidate or args.input:
            parser.error("use --check-recorded alone")
        check_recorded(rust/"reports/9gc")
        return
    tests = plan()
    if args.test not in tests or not args.queue or not args.candidate:
        parser.error("select a test from final_plan.tsv or final_supplement.tsv, --queue and --candidate")
    try:
        inputs = dict(field.split("=", 1) for field in args.input)
        if len(inputs) != len(args.input):
            raise ValueError("duplicate input")
        print(shlex.join(command(tests[args.test], args.queue, args.candidate, inputs)))
    except ValueError as failure:
        parser.error(str(failure))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("use python3 -B with assertions enabled")
    main()
