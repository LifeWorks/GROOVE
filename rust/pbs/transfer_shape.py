"""Check passage into a different destination type on the transit fixture."""
import csv
import shutil

from transfer_site import cpp, inputs, root, run, rust


def prepare(d):
    shutil.copytree(inputs, d)
    model = d / "model.inp"
    model.write_text(model.read_text().replace("B(x)", "B(y)"))
    b = d / "B.mol"
    b.write_text(b.read_text().replace("13,13,13", "5,5,5").replace(
        "x 0 0 0", "z 0.25 0 0\ny 0 0 0"))


if __name__ == "__main__":
    d = root / "asymmetric"
    prepare(d)
    args = ["-f", "model.inp", "-s", "123", "-c", "initial.txt"]
    with (root / "shape.tsv").open("w") as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("solver exit row time counts".split())
        for program, command, output in [("cpp", [cpp, *args], "DATA"),
                                         ("rust", [rust, *args, "--out", "rs"], "rs")]:
            status = run(d, program, command)
            print(program, status)
            path = d / output / "copy_numbers_time.dat"
            if not path.is_file():
                table.writerow([program, status, "-", "-", "-"])
                print((d / f"{program}.log").read_text()[-500:])
                continue
            with path.open() as f:
                header, *rows = csv.reader(f)
            print(header, rows[:2])
            for i, row in enumerate(rows):
                table.writerow([program, status, i, row[0], ",".join(row[1:])])
