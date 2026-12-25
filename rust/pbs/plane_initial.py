"""Check per-particle plane origins in a two-channel conversion network."""
import csv
from itertools import product
from math import ceil

from explicit_rates import invoke, root, rows, run, rust, stop
from plane_cascade import setup_cascade

orders = ("U", "P", "Q", "UPQ", "PQU", "QUP", "PUU", "PPU")
population = "UPQ"


def labels(folder, n):
    data = (folder/"restart.rsdat").read_text().splitlines()
    assert data[0].split()[1] == "44"
    points = [r.split() for r in data[3:3+n]]
    assert all(r[:2] == [str(i), "0"] for i, r in enumerate(points))
    return "".join(population[int(r[-1])] for r in points)


def setup(folder, order, label, seed):
    setup_cascade(folder, "syn", label, "123")
    path = folder/"model.inp"
    text = path.read_text()
    assert text.count("pip2 : 1") == 1
    counts = ",".join(f"1(head~{state})" for state in order)
    path.write_text(text.replace("pip2 : 1", "pip2 : "+counts))
    n = len(order)
    kinds = ["pip2"]*n+["ap2", "clat", "syn", "alt"]
    points = [[0., 80.*i, -247.] for i in range(n)]
    points += [[-60., 0., 0.], [70., 0., 0.], [-90., 85., 0.], [110., 70., 0.]]

    def write():
        with (folder/"coords").open("w") as file:
            for i, (k, pos) in enumerate(zip(kinds, points), 1):
                file.write(f"ATOM  {i:5d} COM  {k:4} {i:4d}    "+"".join(f"{v:8.3f}" for v in pos)+"\n")

    write()
    args = [rust, "-f", "model.inp", "-s", seed, "-c", "coords",
            "--serial-neighbors", "--until", "0", "--out", "rotations"]
    assert not invoke(folder, "rotations", args)
    assert labels(folder/"rotations", n) == order
    xyz = [list(map(float, line.split()[1:])) for line in
           (folder/"rotations/trajectory.xyz").read_text().splitlines()[2:]]
    assert len(xyz) == 2*n+17
    side = int(order[0] != "U")
    k, i = n+2+side, 2*n+11+3*side
    assert points[k] == xyz[i]
    shift = [a-b for a, b in zip(xyz[1], xyz[i+2])]
    shift[2] += 1.005
    bottom = min(p[2] for p in xyz[i:i+3])+shift[2]
    lift = max(0., ceil((-246.999-bottom)*1000)/1000)
    shift[2] += lift
    points[k] = [x+d for x, d in zip(points[k], shift)]
    write()
    return lift


def measure(order, label, seed, history):
    key = [order, label, seed, stop]
    folder = root/"-".join(key)
    lift = setup(folder, order, label, seed)
    result = run(44, folder.name, seed, (folder, lift))
    countfile = "copy_numbers_time.dat"
    parent = rows(folder/"parent", countfile)
    observed = rows(folder/"direct", "observables_time.dat")
    counts = rows(folder/"direct", countfile)
    assert parent[1][1:4] == [str(order.count(s)) for s in population]
    assert len(counts) == len(observed) == 11 and counts[1] == parent[2]
    assert ("otherP" in observed[0]) == (label == "distinct")
    last = [0, 0]
    for t, row in enumerate(counts[1:], 1):
        u, p, q = map(int, row[1:4])
        assert u+p+q == len(order)
        visits = [order.count("U")-u, q-order.count("Q")]
        assert all(a <= b for a, b in zip(last, visits))
        values = dict(zip(observed[0], observed[t]))
        syn = int(values["pip2P"])
        alt = int(values.get("otherP", 0))
        assert syn == visits[0]+visits[1]*(label == "shared")
        assert alt == visits[1]*(label == "distinct")
        history.writerow([*key, t, u, p, q, *visits, syn, alt])
        last = visits
    states = [labels(folder/tag, len(order)) for tag in ("parent", "cut", "direct")]
    original = ["unavailable"]*4
    if (folder/"RESTARTS/restart1.dat").is_file():
        stock = rows(folder/"DATA", countfile)
        original = ["ok" if a else "different" for a in (
            stock[:2] == parent[:2], stock[2] == parent[2],
            rows(folder/"DATA", "observables_time.dat")[:2] == rows(folder/"parent", "observables_time.dat"),
            (folder/"RESTARTS/rng_state1").read_bytes()[:4996] == (folder/"parent/rng_state").read_bytes()[:4996])]
    return [*key, *states, *last, *original, *result[5:]]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"initial.tsv").open("w") as file, (root/"steps.tsv").open("w") as output:
        writer = csv.writer(file, delimiter="\t", lineterminator="\n")
        history = csv.writer(output, delimiter="\t", lineterminator="\n")
        writer.writerow(("order label seed edit one four final first second initial copies obs generator "
                         "native serial incoming back1 back4 counts observables xyz last rng centers lift").split())
        history.writerow("order label seed edit step U P Q first second pip2P otherP".split())
        for case in product(orders, ("distinct", "shared", "silent"), ("1", "17", "123")):
            print(*case, stop)
            result = measure(*case, history)
            writer.writerow(result)
            print(*result[4:18])
            file.flush()
            output.flush()
