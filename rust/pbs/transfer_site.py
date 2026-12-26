"""Replay the two-particle transfer fixture with an explicit active state."""
import csv
from pathlib import Path
import shutil
import subprocess

root = Path.cwd().parent
inputs = Path("rust/tests/fixtures/compartment/transit")
cpp = root / "cpp"
rust = root / "cargo/debug/nerdss-rs"


def prepare(name):
    d = root / name
    shutil.copytree(inputs, d)
    model = (inputs / "model.inp").read_text()
    for kind in ("A", "B"):
        path = d / f"{kind}.mol"
        path.write_text(path.read_text() + "\nstate = x~U~P\n")
        initial = "P" if name == "matched" else "U"
        model = model.replace(f"{kind} : 1", f"{kind} : 1(x~{initial})")
        model = model.replace(f"{kind}(x)", f"{kind}(x~P)")
    (d / "model.inp").write_text(model)
    return d


def run(d, program, command):
    with (d / f"{program}.log").open("w") as log:
        return subprocess.run(command, cwd=d, stdout=log, stderr=log, timeout=45).returncode


def compare(table):
    args = ["-f", "model.inp", "-s", "123", "-c", "initial.txt"]
    for name in ("matched", "unmatched"):
        d = prepare(name)
        for program, command, output in [("cpp", [cpp, *args], "DATA"),
                                         ("rust", [rust, *args, "--out", "rs"], "rs")]:
            status = run(d, program, command)
            print(name, program, status)
            path = d / output / "copy_numbers_time.dat"
            if not path.is_file():
                table.writerow([name, program, status, "-", "-", "-"])
                continue
            with path.open() as f:
                header, *rows = csv.reader(f)
            print(header, rows[:2])
            for i, row in enumerate(rows):
                table.writerow([name, program, status, i, row[0], ",".join(row[1:])])


if __name__ == "__main__":
    with (root / "active.tsv").open("w") as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("origin solver exit row time counts".split())
        compare(table)
