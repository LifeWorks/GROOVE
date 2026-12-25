"""Plane conversions with two different soluble catalysts."""
import csv
from itertools import product

from explicit_rates import root, prepare, align, run, rows, outputs, stop


def setup(folder, case, seed, first, labels):
    prepare(folder, 19, case)
    other = "alt" if first == "syn" else "syn"
    text = (folder / "syn.mol").read_text()
    (folder / "alt.mol").write_text(text.replace("= syn", "= alt"))
    path = folder / "model.inp"
    text = path.read_text()
    assert text.count("syn : 1") == 1
    text = text.replace("syn : 1", f"{first} : 1\n    {other} : 1")
    second = text.split("### SYN - PIP2 ###")[1].split("end reactions")[0].replace("syn(", "alt(")
    if labels != "shared":
        second = second.replace("observeLabel = pip2P", "observeLabel = otherP" if labels == "distinct" else "")
    path.write_text(text.replace("end reactions", second + "\nend reactions"))
    for edit in ("middle", "active"):
        path = folder / edit
        text = path.read_text()
        tail = text.split("start reactions\n")[1].split("end reactions")[0]
        tail = tail.split("clat(td3)")[0].rsplit("ap2(b2clat)", 1)[0]
        assert tail.count("->") == 2 and tail.count("syn(") == 4
        path.write_text(text.replace("end reactions", tail.replace("syn(", "alt(") + "end reactions"))
    path = folder / "coords"
    original = path.read_text().replace("  syn ", f"  {first} ")
    path.write_text(original+f"ATOM      5 COM  {other}     5     107.000  75.000  30.000\n")
    return align(folder, 19, case, seed) if seed != "123" else 0.


def measure(case, seed, first, labels):
    name = "-".join((first, labels, case))
    folder = root / f"{name}-{seed}"
    lift = setup(folder, case, seed, first, labels)
    result = run(44, name, seed, (folder, lift))
    direct = folder / "direct"
    counts = rows(direct, outputs[0])
    # Each of the two catalysts adds two free species. The first
    # bound product follows 15 free species in the five-template model.
    assert len(counts) == 11 and all(sum(int(r[k]) for k in (1, 2, 16)) == 1 for r in counts[1:])
    converted = [int(r[2]) for r in counts[1:]]
    assert converted == sorted(converted)
    obs = rows(direct, outputs[1])
    assert len(obs) == len(counts)
    assert ("otherP" in obs[0]) == (labels == "distinct")
    for state, row in zip(converted, obs[1:]):
        tracked = dict(zip(obs[0], row))
        assert int(tracked["pip2P"]) == state * int(first == "syn" or labels == "shared")
        if labels == "distinct":
            assert int(tracked["otherP"]) == state * int(first == "alt")
    inner = []
    for tag in ("parent", "one", "two", "cut", "direct"):
        data = (folder/tag/"restart.rsdat").read_text().split()
        assert data[1] == "44" and data[4] in ("19", "49")
        inner.append(data[4])
    assert inner[0] == inner[3] == inner[4] == "19" and inner[1] == inner[2]
    return [*inner, *result[5:], converted[0], converted[-1]]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    with (root / "plane_catalysts.tsv").open("w") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow(("first labels case seed edit parent middle active cut final native serial incoming "
                    "return1 return4 counts observables xyz last rng centers floor_lift_nm initial terminal").split())
        for first, labels, case, seed in product(
                ("syn", "alt"), ("distinct", "shared", "silent"),
                ("switch", "ordinary", "survive", "side", "plane"), ("123", "17")):
            print(first, labels, case, seed, stop, flush=True)
            result = measure(case, seed, first, labels)
            w.writerow([first, labels, case, seed, stop, *result])
            f.flush()
            print(*result[:10], flush=True)
