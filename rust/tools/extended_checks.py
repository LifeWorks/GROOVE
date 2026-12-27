"""Reconcile explicitly selected PBS checks against the frozen default suite."""
import argparse
from pathlib import Path
import re
import sys


def stage(folder):
    # Use the original five templates and input. The test writes a bound
    # checkpoint next to the model, so each job needs a new directory.
    text = (folder / "lipid_lookup_check.cpp").read_text()
    cases = re.findall(r'const char\* lipidStates(\w+) = R"\((.*?)\)";', text, re.S)
    files = {("parms.inp" if k == "Parm" else k[3:] + ".mol"): v for k, v in cases}
    assert len(cases) == 6 and set(files) == {
        "parms.inp", "A.mol", "B.mol", "C.mol", "IL.mol", "K.mol"
    }
    for name, content in files.items():
        (folder / "lipid" / name).write_text(content)


def results(path):
    target = None
    for line in path.read_text().splitlines():
        header = re.match(r"\s*Running (?:unittests )?(\S+\.rs) \(", line)
        if header:
            target = header[1]
        item = re.fullmatch(r"test (\S+) \.\.\. (ok|FAILED|ignored)(?:, .*)?", line)
        if item:
            assert target, line
            yield (target, item[1]), item[2]


def reconcile(reference, observed):
    expected = [key for key, state in results(reference) if state == "ignored"]
    assert len(expected) == len(set(expected)) == 63, "unexpected 0.2.0 inventory"
    found = {}
    for key, state in results(observed):
        assert key not in found, ("duplicate", key)
        found[key] = state
    errors = []
    print("target\ttest\tresult")
    for key in sorted(set(expected) | found.keys()):
        state = found.get(key, "missing")
        print(*key, state, sep="\t")
        if state != "ok" or key not in expected:
            errors.append((key, state))
    if errors:
        raise SystemExit(f"Check the extended results: {errors}")
    print(f"Matched all {len(found)} extended tests by target and name", file=sys.stderr)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", action="store_true", help="extract the upstream lipid model")
    parser.add_argument("path", type=Path, help="PBS job directory or cargo test log")
    args = parser.parse_args()
    if args.stage:
        stage(args.path)
    else:
        root = Path(__file__).resolve().parents[1]
        reconcile(root / "reports/9adx/tests.log.txt", args.path)
