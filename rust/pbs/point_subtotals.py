"""One type can change freely at most once per step in each slot."""
import csv
import re
from pathlib import Path
from tempfile import TemporaryDirectory

from point_mixed_exchange import RUN, digest, frame, load, run


def main():
    with TemporaryDirectory(dir=RUN) as d, (RUN/"subtotal.tsv").open("x") as f:
        root = Path(d)
        load(root, "9rw")
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("case total free accepted reason".split())
        results = []
        for src in sorted(root.iterdir()):
            case = src.name
            if case.split("-")[1] not in ("middle", "last", "double"):
                continue
            one = run(src, src/"one", 1, ["-s", case[-1], "-c", "initial.txt"])
            total = frame(one)[2]["net"]
            original = (one/"restart.dat").read_text()
            free = int(re.search(r" PS1 1 (\d+)\n", original)[1])
            assert free in (0, 1)
            def resume(file, dest):
                return run(src, dest, 1, ["--import-cpp", file, "--cpp-rng", one/"rng_state"])
            check = resume(one/"restart.dat", src/"check")
            assert digest(one/"restart.rsdat") == digest(check/"restart.rsdat")
            twice = src/"twice.dat"
            twice.write_text(original.replace(f" PS1 1 {free}\n", " PS1 1 2\n"))
            accepted, reason = 1, "-"
            try:
                resume(twice, src/"repeat")
            except ValueError as exc:
                accepted, reason = 0, str(exc)
            out.writerow([case, total, free, accepted, reason])
            results.append(accepted)
    print("original cuts", len(results), "accepted impossible free subtotals", sum(results))
    assert len(results) == 24 and not any(results)


if __name__ == "__main__":
    main()
