"""Capture compartment sources, monomer loss and titration on the two-type input."""
import csv
import shutil
from transfer_site import root, inputs, run, rust, cpp

cases = {
    "rates": [("NULL -> A(x)", 20), ("NULL -> B(x)", 290), ("B(x) -> NULL", 2e6)],
    "target": [("NULL -> A(x)", -1), ("B(x) -> NULL", -1)],
}


def model(d, reactions):
    shutil.copytree(inputs, d)
    rows = "".join(f"    {rule}\n    rate = {rate}\n" for rule, rate in reactions)
    p = d / "model.inp"
    p.write_text(p.read_text().replace("end reactions", rows + "end reactions"))


def capture(table):
    args = ["-f", "model.inp", "-s", "123", "-c", "initial.txt"]
    for name, reactions in cases.items():
        d = root / name
        model(d, reactions)
        for engine, cmd, folder in [("cpp", [cpp, *args], "DATA"),
                                    ("rust", [rust, *args, "--out", "rs"], "rs")]:
            status = run(d, engine, cmd)
            print(name, engine, status)
            if status:
                print((d / f"{engine}.log").read_text(errors="replace")[-300:])
            path = d / folder / "copy_numbers_time.dat"
            if not path.is_file():
                table.writerow([name, engine, status, "-", "-", "-", "-"])
                continue
            with path.open() as f:
                header, *rows = csv.reader(f)
            print(header, rows[:3], rows[-1:])
            for i, (t, a, b) in enumerate(rows):
                table.writerow([name, engine, status, i, t, a, b])


if __name__ == "__main__":
    with (root / "turnover.tsv").open("w", buffering=1) as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("case solver exit row time A B".split())
        capture(table)
