"""Check free titration and a zeroth-order source with ordinary point pairs."""
import csv
from pathlib import Path
import shutil
from transfer_site import cpp, root, run, rust

inputs = Path("rust/tests/fixtures/turnover")
molecules = Path("sample_inputs/VALIDATE_SUITE/clock_model")


def prepare(name):
    d = root / name
    d.mkdir()
    for mol in ("A", "R"):
        shutil.copy(molecules / f"{mol}.mol", d)
    shutil.copy(inputs / "bound_parent.txt", d / "initial.txt")
    raw = (inputs / "parent.inp").read_text()
    head, rules = raw.split("start reactions")
    head = head.replace("1612,1612,1612", "96,96,96").replace("10 #us", "0.1 #us")
    head = head.replace("    RNA : 0\n", "").replace(
        "end parameters", "    checkPoint = 1\n    RNGwrite = 1\nend parameters")
    pair = rules.split("    A(a) ->")[0]
    if name == "ordinary":
        reactions = pair + "    NULL -> A(a)\n    rate = 20\n"
    elif name == "bound":
        reactions = pair + "    A(a) -> NULL\n    rate = 0\n    NULL -> A(a)\n    rate = -1\n"
    else:
        reactions = """
    A(a) -> NULL
    rate = 1e9
    R(r) -> NULL
    rate = -1
    NULL -> A(a)
    rate = -1
    NULL -> R(r)
    rate = 20
"""
    (d / "model.inp").write_text(head + "start reactions" + reactions + "end reactions\n")
    return d


if __name__ == "__main__":
    args = ["-f", "model.inp", "-s", "123", "-c", "initial.txt"]
    with (root / "free.tsv").open("w", buffering=1) as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("case solver exit row time counts".split())
        for name in ("ordinary", "bound", "independent"):
            d = prepare(name)
            for program, command, folder in [("cpp", [cpp, *args], "DATA"),
                                             ("rust", [rust, *args, "--out", "rs"], "rs")]:
                status = run(d, program, command)
                print(name, program, status)
                p = d / folder / "copy_numbers_time.dat"
                if not p.is_file() or status:
                    table.writerow([name, program, status, "-", "-", "-"])
                    print((d / f"{program}.log").read_text()[-480:])
                    continue
                with p.open() as f:
                    header, *rows = csv.reader(f)
                print(header, rows[:3])
                for i, row in enumerate(rows):
                    table.writerow([name, program, status, i, row[0], ",".join(row[1:])])
