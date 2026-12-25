"""Compare source, removal and replacement on a stateless two-site body."""
import csv
from itertools import product

from coupled_turnover import compare, live, root, sphere
from wide_states import base, source, template


def run(order, mode, seed, loss_rate):
    d = root/f"{order}-{mode}-{seed}-{loss_rate}"
    d.mkdir()
    (d/"A.mol").write_text(template)
    (d/"coords").write_text(source.with_suffix(".txt").read_text())
    model = base
    if sphere:
        model = model.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 160")
    shared = seed in (17, 832)

    def label(name):
        return "\n    observeLabel = "+("net" if shared else name)

    model = model.replace("loopCoopFactor = 1", "loopCoopFactor = 1"+label("bound"))
    pattern = "A("+",".join(order)+")"
    edits = []
    if mode != "loss":
        edits.append(f"0 -> {pattern}\n    rate = 0.2"+label("added"))
    if mode != "birth":
        edits.append(f"{pattern} -> 0\n    rate = {loss_rate}"+label("lost"))
    (d/"model.inp").write_text(model.replace("end reactions", "\n    ".join(edits)+"\nend reactions"))

    def check(folder, rows):
        issued, ids = live(folder)
        for free_c, free_q, bonds in rows:
            assert free_c == free_q and min(free_c, bonds) >= 0
        assert sum(rows[0][1:]) == 2
        assert free_c+bonds == len(ids)
        births, losses = issued-2, issued-len(ids)
        assert mode != "loss" or births == 0
        assert mode != "birth" or ids == list(range(issued))
        expected = {"bound": bonds}
        if mode != "loss":
            expected["added"] = 2+births
        if mode != "birth":
            expected["lost"] = 2-losses
        if shared:
            expected = {"net": bonds+births-losses}
        with (folder/"observables_time.dat").open() as f:
            header, *samples = csv.reader(f)
        assert header[1:] == sorted(expected)
        actual = dict(zip(header[1:], map(int, samples[-1][1:])))
        assert actual == expected, (actual, expected)
        return len(ids), births, losses, sum(row[-1] for row in rows)

    return compare(d, seed, mode, check)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"stateless_turnover.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("order mode seed loss_rate live births losses bonds header counts_diff "
                      "rng_diff xyz native2 from_cpp2 to_cpp2 native3 from_cpp3 to_cpp3").split())
        for order, mode, seed in product(("cq", "qc"), ("birth", "loss", "both"), (1, 17, 123, 832)):
            for loss_rate in (("0",) if mode == "birth" else ("2e5", "1e6")):
                print(order, mode, seed, loss_rate)
                out.writerow([order, mode, seed, loss_rate, *run(order, mode, seed, loss_rate)])
                f.flush()
