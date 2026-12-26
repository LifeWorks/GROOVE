"""Map every tracked legacy model entry to its frozen candidate disposition."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FILES = HERE.parent / "9aca" / "selected"
SUITE = "sample_inputs/VALIDATE_SUITE/"

SHORT = "sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms.inp"
BLOCKED = {
    "conflicting-rates": ("sample_inputs/clathrin_pioneer/parmsMacroRate.inp", "#529 #530"),
    "rates": ("sample_inputs/gagLatticeRemodeling/4-runRemodelingSim/newRates.inp", "#459"),
}


def secondary_windows(entries):
    """Return absolute start, split, end and advances of each secondary test."""
    windows = {}
    assert Counter(e["mode"] for e in entries) == {
        "fresh": 55, "add": 5, "legacy-clat-8": 2, "A_R50": 1, "A_R65": 1,
        "macro-pip2": 1, "test-directory": 1, "conflicting-rates": 1, "rates": 1,
    }
    for row in entries:
        name, mode, result = row["input"], row["mode"], row["result"]
        assert name not in windows and row["exit"] == "0", name
        if mode in BLOCKED:
            assert name == BLOCKED[mode][0] and result.startswith("blocked "), name
            windows[name] = ("-", "-", "-", 0)
            continue
        hit = re.fullmatch(r"passed steps=(\d+) initial=\d+ final=\d+ links=\d+", result)
        assert hit, name
        steps = int(hit[1])
        # The source with nItr=2 stops at serial iteration one. Five additions
        # first run the unmodified model for one step before the segment.
        assert steps == (1 if name == SHORT else 2), name
        start = int(mode == "add")
        end = start + steps
        windows[name] = (start, end - 1, end, steps)
    assert Counter(windows.values()) == {
        (0, 0, 1, 1): 1, (0, 1, 2, 2): 60, (1, 2, 3, 2): 5, ("-", "-", "-", 0): 2,
    }
    return windows


def loading_options(name, mode):
    parent = Path(name).parent
    if mode in ("A_R50", "A_R65"):
        return f"--template A={parent}/{mode}.mol"
    if mode in ("macro-pip2", "conflicting-rates"):
        return f"--template pip2={parent}/macro/pip2.mol"
    if mode == "test-directory":
        return f"--template-dir {parent}/test"
    if mode == "legacy-clat-8":
        return "--legacy-copies clat=8"
    if mode == "add":
        return str(parent / "parms.inp")
    return "-"


def rows(name):
    with (FILES / (name + ".tsv")).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def main():
    jobs = {r["test"]: r["job"] for r in rows("queue")}
    cases = {}
    windows = {}
    for entry in rows("suite"):
        assert entry["exit"] == "0"
        cases[SUITE + entry["input"]] = ("primary", entry["worker_mode"], jobs["suite"], "passed", "-")
        windows[SUITE + entry["input"]] = (0, 3, 10, 10)
    assert len(cases) == 23
    secondary = rows("secondary")
    windows.update(secondary_windows(secondary))
    for entry in secondary:
        state = entry["result"].split()[0]
        assert entry["exit"] == "0" and state in ("passed", "blocked")
        issue = BLOCKED[entry["mode"]][1] if entry["mode"] in BLOCKED else "-"
        assert (state == "blocked") == (issue != "-")
        name = entry["input"]
        assert name not in cases
        cases[name] = ("secondary", entry["mode"], jobs["secondary"], state, issue)
    assert len(cases) == 91 and sum(s == "passed" for _, _, _, s, _ in cases.values()) == 89
    # Read the frozen input trees. Additional user models in a working tree
    # should not be silently mistaken for original entries.
    rev = "7a1c86ea24b90a72f7442249af3c839e76d18c6e"
    paths = subprocess.check_output(["git", "ls-tree", "-r", "--name-only", rev,
                                     "sample_inputs", "run_code_tests"], cwd=ROOT, text=True)
    names = sorted(p for p in paths.splitlines() if p.endswith(".inp"))
    assert len(names) == 96 and set(cases) <= set(names)
    original = {}
    for name in names:
        original[name] = subprocess.check_output(["git", "show", rev + ":" + name], cwd=ROOT)
    active = [line.split(b"#")[0].strip() for line in original[SHORT].splitlines()]
    assert [line for line in active if line.lower().startswith(b"nitr")] == [b"nItr = 2"]
    backups = set(names) - cases.keys()
    assert len(backups) == 5
    for name in sorted(backups):
        assert name.startswith(SUITE) and "/.ipynb_checkpoints/" in name
        parent = name.replace("/.ipynb_checkpoints/", "/").replace("-checkpoint.inp", ".inp")
        assert cases[parent][0] == "primary"
        if original[name] == original[parent]:
            reason = "identical"
        else:
            assert original[parent].replace(b"trajWrite = 100\n", b"trajWrite = 1000000\n") == original[name]
            reason = "trajWrite=1000000"
        cases[name] = ("notebook", reason, "-", "backup", parent)
        windows[name] = ("-", "-", "-", "-")
    assert sum(cases[n][1] == "identical" for n in backups) == 4
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow("input sha256 group mode pbs status issue_or_original start split end advances base_or_option".split())
    for name in names:
        writer.writerow([name, sha256(original[name]).hexdigest(), *cases[name],
                         *windows[name], loading_options(name, cases[name][1])])


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    main()
