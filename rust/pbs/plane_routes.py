"""Compare an optional shortcut at the exact same coordinates, including the first trial."""
import csv
from hashlib import sha256
from itertools import product
from math import dist
from explicit_rates import align, cpp, invoke, root, rows, rust
from plane_cascade import prepare_cascade
from plane_catalysts import setup
from plane_multi import split_targets


def shortcut(folder, first, style, order, direct, rate=None):
    # The catalyst with the second edge can also convert U directly.
    other, via, end = ("alt", "P", "Q") if first == "syn" else ("syn", "Q", "P")
    prefix = f"{other}(pi) + pip2(head~"
    for name in ("model.inp", "middle", "active"):
        path = folder/name
        text = path.read_text()
        assert text.count(prefix) == 2
        start = text.index(prefix)
        if name == "model.inp":
            stop = text.index("### SYN - AP2 ###", start)
        else:
            stop = text.index("\n", text.index("onRate3Dka", start))+1
        block = text[start:stop]
        assert prefix+end+")" in block
        extended = block.replace(prefix+"U)", prefix+via+")")
        short = block.replace(prefix+via+")", prefix+"U)")
        if name == "model.inp":
            if rate is not None:
                assert "onRate3Dka = 10000000" in short
                short = short.replace("onRate3Dka = 10000000", "onRate3Dka = "+rate)
            if style != "shared":
                old = "observeLabel = " + ("otherP" if first == "syn" else "pip2P")
                new = "observeLabel = shortcut" if style == "distinct" else ""
                short = short.replace(old, new)
        assert (short if direct else extended).split("->")[0] == block.split("->")[0]
        pair = extended.rstrip()+"\n    "+short if order == "last" else short.rstrip()+"\n    "+extended
        path.write_text(text[:start]+pair.rstrip()+"\n    "+text[stop:])


def setup_route(folder, first, style, seed, order, direct, gap="1.005", rate=None):
    if direct:
        leader = "alt" if first == "syn" else "syn"
        setup(folder, "switch", "123", leader, style)
        split_targets(folder)
        lift = 0. if seed == "123" else align(folder, 19, "switch", seed)
    else:
        lift = prepare_cascade(folder, first, style, seed, gap)
    if order != "none":
        shortcut(folder, first, style, order, direct, rate)
    return lift


def frames(folder):
    lines = (folder/"trajectory.xyz").read_text().splitlines()
    return [lines[21*t:21*(t+1)] for t in range(3)]


def distance(frame):
    xyz = [tuple(map(float, row.split()[1:])) for row in frame[2:]]
    assert len(xyz) == 19
    return dist(xyz[1], xyz[18])


def fingerprint(blob):
    return sha256(blob).hexdigest()


def test(out, first, label, branch, order, rate):
    name = "-".join([first, label, branch, order, str(rate)])
    folder = root/name
    setup_route(folder, first, label, "123", order, branch == "shortcut", rate=rate)
    initial = ["-f", "model.inp", "-s", "123", "-c", "coords"]
    for step in (1, 2):
        target = f"at{step}"
        assert invoke(folder, target, [rust, *initial, "--serial-neighbors", "--export-cpp",
                                       "--until", str(step), "--out", target]) == 0
    rc = invoke(folder, "cpp", [cpp, *initial])
    ref = folder/"DATA"
    direct = frames(folder/"at2")
    stock = [] if rc else frames(ref)
    for step in (1, 2):
        native = folder/f"at{step}"
        outputs = ["copy_numbers_time.dat", "observables_time.dat"]
        raw = (native/"rng_state").read_bytes()[:4996]
        counts, labels = [rows(native, f) for f in outputs]
        assert len(direct[step]) == 21
        comparisons = ["-"]*5
        if not rc:
            expected = (folder/f"RESTARTS/rng_state{step}").read_bytes()[:4996]
            comparisons = [*map(int, (direct[step] == stock[step], raw == expected,
                                        counts == rows(ref, outputs[0])[:step+2],
                                        labels == rows(ref, outputs[1])[:step+1])), distance(stock[step])]
        out.writerow([first, label, branch, order, rate, step, rc, *counts[-1][1:4],
                      distance(direct[step]), *comparisons, fingerprint((folder/"coords").read_bytes()),
                      fingerprint(raw), fingerprint("\n".join(direct[step]).encode())])
        print(name, step, rc, *counts[-1][1:4], distance(direct[step]), *comparisons)


if __name__ == "__main__":
    with (root/"routes.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("first label branch order rate step cpp U P Q distance poses rng counts labels "
                      "stock_distance coords generator frame").split())
        for first, label in product(("syn", "alt"), ("distinct", "shared")):
            test(out, first, label, "via", "none", "-")
            for order in ("first", "last"):
                test(out, first, label, "shortcut", order, "10000000")
                for rate in ("0", "1", "10000000"):
                    test(out, first, label, "via", order, rate)
            f.flush()
