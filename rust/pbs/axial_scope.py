"""Reproduce three axial declarations using the existing first-contact control."""
import csv
from pathlib import Path
from transfer_site import root, run, cpp, rust


def prepare(case):
    src = Path("rust/tests/fixtures/fiber")
    d = root / case
    d.mkdir()
    model = (src/"988.19.inp").read_text().replace("nItr = 21", "nItr = 6")
    a = (src/"A.mol").read_text()
    start = (src/"contact.txt").read_text()
    if case == "forward":
        model = model.replace("<->", "->").replace("    offRatekb = 0.0\n", "")
    elif case == "state":
        a += "\nstate = a~U~P\n"
        model = model.replace("A : 1", "A : 1(a~P)").replace("A(a", "A(a~P")
    elif case == "arm":
        a = a.replace("a       0.0000", "a       0.2500")
        assert "0.2500" in a
        start = start.replace("-1.000", "-1.250")
    (d/"R.mol").write_bytes((src/"R.mol").read_bytes())
    (d/"A.mol").write_text(a)
    (d/"initial.txt").write_text(start)
    (d/"model.inp").write_text(model)
    return d


if __name__ == "__main__":
    args = ["-f", "model.inp", "-s", "17", "-c", "initial.txt"]
    with (root/"scope.tsv").open("w", buffering=1) as f:
        table = csv.writer(f, delimiter="\t", lineterminator="\n")
        table.writerow("case solver exit row time counts".split())
        for case in ("forward", "state", "arm"):
            d = prepare(case)
            for solver, cmd, out in [("cpp", [cpp, *args], "DATA"),
                                     ("rust", [rust, *args, "--out", "rs"], "rs")]:
                status = run(d, solver, cmd)
                result = d/out/"copy_numbers_time.dat"
                print(case,solver,status)
                if status or not result.exists():
                    table.writerow([case,solver,status,"-","-","-"])
                    print((d/f"{solver}.log").read_text()[-390:])
                    continue
                with result.open() as src:
                    header,*rows=csv.reader(src)
                print(header,rows[:2],rows[-1])
                for i,r in enumerate(rows):
                    table.writerow([case,solver,status,i,r[0],",".join(r[1:])])
