"""Map every tracked legacy model entry to its frozen candidate disposition."""
import csv
from hashlib import sha256
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FILES = HERE.parent / "9aca" / "selected"
SUITE = "sample_inputs/VALIDATE_SUITE/"


def rows(name):
    with (FILES / (name + ".tsv")).open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def main():
    jobs = {r["test"]: r["job"] for r in rows("queue")}
    cases = {}
    for entry in rows("suite"):
        assert entry["exit"] == "0"
        cases[SUITE + entry["input"]] = ("primary", entry["worker_mode"], jobs["suite"], "passed", "-")
    assert len(cases) == 23
    for entry in rows("secondary"):
        state = entry["result"].split()[0]
        assert entry["exit"] == "0" and state in ("passed", "blocked")
        issue = {"conflicting-rates": "#529 #530", "rates": "#459"}.get(entry["mode"], "-")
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
    assert sum(cases[n][1] == "identical" for n in backups) == 4
    writer = csv.writer(sys.stdout, delimiter="\t", lineterminator="\n")
    writer.writerow("input sha256 group mode pbs status issue_or_original".split())
    for name in names:
        writer.writerow([name, sha256(original[name]).hexdigest(), *cases[name]])


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    main()
