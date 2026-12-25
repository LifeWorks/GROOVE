"""Check planned Cargo filters against a passing serial CI log at the pinned revision."""
import argparse
import csv
import json
from pathlib import Path
import re
import sys

RUST = Path(__file__).resolve().parents[1]
LIB = "src/lib.rs"


def read_log(path, revision):
    lines = path.read_text().splitlines()
    if [s for s in lines if s.startswith("Testing ")] != ["Testing "+revision] or lines[-1:] != ["exit=0"]:
        raise ValueError(f"{path} must be a successful run at {revision}")
    found, target, pending = {}, None, None
    for line in lines:
        start = re.fullmatch(r"\s*Running (?:unittests )?(\S+\.rs) \(.*\)", line)
        if start or line.strip().startswith("Doc-tests "):
            if target is not None:
                raise ValueError(f"incomplete suite for {target}")
            target = start[1] if start else "doc"
            entries = {}
            continue
        if target is None:
            continue
        # A single-threaded integration test may inherit the output of a
        # child. Its harness then prints the final status on a line of its own.
        test = re.fullmatch(r"test (.+) \.\.\. (.*)", line)
        if test:
            if test[1] in entries or pending is not None:
                raise ValueError(f"incomplete or duplicate test in {target}")
            pending, line = test[1], test[2]
        if pending is not None and (line == "ok" or line.startswith("ignored")):
            entries[pending] = line == "ok"
            pending = None
        summary = re.match(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", line)
        if summary:
            recorded = int(summary[1]), int(summary[1])+int(summary[2])
            if pending is not None or (sum(entries.values()), len(entries)) != recorded:
                raise ValueError(f"missing test names in {target}")
            if target in found:
                raise ValueError(f"multiple invocations for {target}")
            found[target] = entries
            target = None
    if target is not None or not found:
        raise ValueError(f"incomplete log in {path}")
    return found


def passed(log, target, pattern=""):
    return [(target, name) for name, ok in log[target].items() if ok and pattern in name]


def all_passed(log):
    return [pair for target in log for pair in passed(log, target)]


REGIONS = {
    "SURFACE_BATCHES": [("tests/surface_add.rs", "")],
    "REGION_TRANSFERS": [("tests/space.rs", "rigid_compartment"), ("tests/data.rs", "rigid_compartment"),
                         (LIB, "rigid_compartment")],
    "COMPARTMENT_TESTS": [("tests/coupled.rs", "transit::"), (LIB, "compartment")],
    "PLANE_RATES": [("tests/coupled.rs", "plane_rates::")],
    "ADD_POPULATION": [("tests/rigid_rates.rs", "")],
    "BODY_TESTS": [("tests/coupled.rs", "bulk_population::")],
    "default": [("tests/space.rs", "rigid"), (LIB, "distributed::space::assemblies")],
}


def select(row, serial, rayon=None):
    script = Path(row["script"]).stem
    variables = dict(x.split("=", 1) for x in row["variables"].split(","))
    if script == "serial_ci":
        return all_passed(serial)
    if script == "functional":
        # The release job includes ignored integrations and runs a separate library filter.
        command = (RUST/"pbs/functional.pbs").read_text()
        filters = re.findall(r"^cargo test .* --lib -- (.+)$", command, re.M)
        if len(filters) != 1:
            raise ValueError("unknown release library filter")
        names = [(target, name) for target in serial if target.startswith("tests/") for name in serial[target]]
        return names + passed(serial, "doc") + [
            (t, name) for t, name in passed(serial, LIB) if any(f in name for f in filters[0].split())]
    if script == "rayon":
        return None if rayon is None else all_passed(rayon)
    if script in ("space", "neighbors"):
        return passed(serial, "tests/"+script+".rs")
    if script == "legacy_domains":
        return passed(serial, "tests/data.rs", "mpi_wire")
    if script == "candidates":
        result = passed(serial, LIB, "distributed::local::decisions")
        if variables.get("POPULATION_EDITS") == "1":
            result += passed(serial, LIB, "distributed::local::population::tests")
        return result
    if script == "rigid_regions":
        tags = [key for key in REGIONS if variables.get(key) == "1"]
        if len(tags) > 1:
            raise ValueError("conflicting region selections")
        filters = REGIONS[tags[0] if tags else "default"]
        return [pair for target, pattern in filters for pair in passed(serial, target, pattern)]
    if script == "physics_controls":
        text = (RUST/"pbs/physics_controls.pbs").read_text()
        names = text.split("\ncases=(\n", 1)[1].split("\n)", 1)[0].split()
        result = []
        for leaf in names:
            match, = [name for name in serial[LIB] if name.endswith("::"+leaf)]
            result.append((LIB, match))
        if variables.get("PLANE_SAMPLES") == "1":
            result += passed(serial, LIB, "plane::tests::")
        return result
    raise ValueError("unknown nonempty Cargo selection for "+row["test"])


def review(folder, serial_path, rayon_path=None):
    revision = json.loads((folder/"config.json").read_text())["revision"]
    serial = read_log(serial_path, revision)
    rayon = read_log(rayon_path, revision) if rayon_path else None
    with (folder/"plan.tsv").open() as f:
        plan = list(csv.DictReader(f, delimiter="\t"))
    for row in plan:
        if row["tests"] == "-":
            continue
        count = int(row["tests"])
        if not count:
            continue
        selected = select(row, serial, rayon)
        if selected is not None:
            yield row["test"], count, sorted(selected)


def check(rows):
    changed = [f"{name} expected {number}, selected {len(tests)}"
               for name, number, tests in rows if number != len(tests)]
    if changed:
        raise ValueError("Cargo selections changed. " + " / ".join(changed))


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("stage")
    cli.add_argument("serial", type=Path)
    cli.add_argument("--rayon", type=Path, help="also check the separate Rayon package log")
    cli.add_argument("--names", action="store_true")
    args = cli.parse_args()
    folder = RUST/"reports"/args.stage
    rows = list(review(folder, args.serial, args.rayon))
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    if args.names:
        writer.writerow(["test", "target", "name"])
        for test, _, names in rows:
            writer.writerows((test, *key) for key in names)
    else:
        writer.writerow(["test", "planned", "selected"])
        writer.writerows((test, planned, len(names)) for test, planned, names in rows)
    try:
        check(rows)
    except ValueError as error:
        sys.exit(str(error))


if __name__ == "__main__":
    main()
