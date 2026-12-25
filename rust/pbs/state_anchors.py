"""A newly converted explicit point becomes eligible for an adapter bond."""
import csv
from hashlib import sha256
from itertools import product
import os
from math import ceil, dist, sqrt

from explicit_rates import root, rust, cpp, invoke, rows, outputs, prepare, align, returned, compare

TARGETS = {"up": (0, 0), "east": (.3, 0), "west": (-.3, 0), "north": (0, .3),
           "south": (0, -.3), "far": (0, 0)}
BOND = "pip2(head~{}!1).ap2(m2muh!1)"


def points(path):
    return [[float(x) for x in line.split()[1:]] for line in path.read_text().splitlines()[2:]]


def setup(folder, order, seed, target):
    prepare(folder, 19, "switch")
    path = folder/"ap2.mol"
    diffusion = os.environ.get("ANCHOR_DIFFUSION", "0.001")
    assert diffusion in ("0.001", "1", "25")
    mobility = "["+",".join([diffusion]*3)+"]"
    text = path.read_text().replace("[25.0,25.0,25.0]", mobility)
    path.write_text(text.replace("[0.5,0.5,0.5]", "[0.0001,0.0001,0.0001]"))
    assert "0.0001" in path.read_text() and mobility in path.read_text()
    path = folder/"model.inp"
    text = path.read_text()
    begin = text.index("    pip2(head~U) + ap2")
    end = text.index("    #### AP2 - CLAT")
    row = text[begin:end]
    assert row.count("onRate3Dka = 10") == 1 and row.count("ap2Mem") == 1
    blocks = "".join(row.replace("head~U", "head~"+s).replace("ap2Mem", "attach"+s)
                     .replace("onRate3Dka = 10", "onRate3Dka = "+("1e7" if s == "P" else "0"))
                     for s in order)
    path.write_text(text[:begin]+blocks+text[end:])
    if seed != "123":
        align(folder, 19, "switch", seed)
    cmd = [rust, "-f", "model.inp", "-s", seed, "-c", "coords", "--serial-neighbors"]
    assert not invoke(folder, "trial", cmd+["--until", "1", "--out", "trial"])
    pose = points(folder/"trial/final_coords.xyz")
    first = points(folder/"trial/trajectory.xyz")[:16]
    assert len(pose) == 16 and first[2] == [-60., 0., 0.]
    dx, dy = TARGETS[target]
    dz = 20. if target == "far" else sqrt(1.005**2-dx*dx-dy*dy)
    delta = [a-b+c for a, b, c in zip(pose[1], pose[3], (dx, dy, dz))]
    bottom = min(v[2] for v in first[2:6])
    lift = max(0, ceil((-246.999-bottom-delta[2])*1000))/1000
    delta[2] += lift
    center = [x+d for x, d in zip(first[2], delta)]
    path = folder/"coords"
    lines = path.read_text().splitlines()
    center = [round(v, 3) for v in center]
    def gap(site, partner, shift):
        moved = [x-y+z for x, y, z in zip(first[site], first[2], center)]
        moved[0] += shift
        return dist(moved, first[partner])

    # Check the two free contacts independently of the state after conversion.
    for tick in range(4001):
        shift = tick/1000
        head, side = gap(3, 1, shift), gap(5, 14, shift)
        if min(head, side) >= 1.001:
            break
    else:
        raise ValueError("failed to separate the initial sites")
    center[0] += shift
    lines[1] = lines[1][:30]+"".join(f"{x:8.3f}" for x in center)
    path.write_text("\n".join(lines)+"\n")
    return [f"{v:.8f}" for v in (lift, shift, dist(first[1], first[15]), head, side)]


def events(folder, order, output, key):
    copies, obs = (rows(folder/"full", name) for name in outputs[:2])
    assert len(copies) == 12 and len(obs) == 11
    result = []
    for t, (counts, labels) in enumerate(zip(copies[2:], obs[1:]), 1):
        values = dict(zip(copies[0], counts))
        seen = dict(zip(obs[0], labels))
        u, p = [int(values[f"pip2(head~{s})"]) for s in "UP"]
        a, b = [int(values.get(BOND.format(s), "0")) for s in "UP"]
        obs_u, obs_p, converted = [int(seen.get(k, "0")) for k in ("attachU", "attachP", "pip2P")]
        output.writerow([*key, t, u, p, a, b, obs_u, obs_p, converted])
        result.append((u+p+a+b == 1 and (a,b,p+b) == (obs_u,obs_p,converted) and not a, b))
    return sum(ok for ok, _ in result), sum(held for _, held in result)


def tilt(lines):
    def vector(i):
        center, head = ([float(v) for v in line.split()[1:]] for line in lines[i:i+2])
        return [x-y for x, y in zip(head, center)]
    return f"{max(dist(vector(i), [0., 0., .0001]) for i in range(2, len(lines), 18)):.9f}"


def measure(key, output):
    order, seed, target = key
    folder = root/"-".join(key)
    placement = setup(folder, *key)
    model = ["-f", "model.inp"]
    start = ["-s", seed, "-c", "coords"]
    cmd = [rust, *model, "--serial-neighbors", "--export-cpp"]

    def solve(tag, args, end=10):
        rc = invoke(folder, tag, cmd+args+["--until", str(end), "--out", tag])
        if rc:
            print(tag, (folder/(tag+".log")).read_text().splitlines()[-1], flush=True)
        return rc

    assert not solve("full", start)
    full, direct = folder/"full", folder/"direct"
    xyz = (full/outputs[2]).read_text().splitlines()
    gap = dist(*([float(x) for x in xyz[i].split()[1:]] for i in (21,23)))
    ok, held = events(folder, order, output, key)
    assert not solve("cut", start, 2)
    assert not solve("direct", ["-r", "cut/restart.rsdat"])
    native = compare(full, direct, ("rng_state", "restart.rsdat", "final_coords.xyz"))
    rc = invoke(folder, "cpp", [cpp, *model, *start])
    stock = ["exit-"+str(rc)]*4
    original_tilt = "-"
    if not rc:
        data = folder/"DATA"
        stock = [int(rows(full, file) == rows(data, file)[:-1]) for file in outputs[:2]]
        actual = (data/outputs[2]).read_text().splitlines()
        stock.append(int(len(actual) == 216 and actual[:-18] == xyz))
        original_tilt = tilt(actual)
        stock.append(sum((folder/f"RESTARTS/rng_state{t}").read_bytes()[:4996] ==
                         (full/f"RESTARTS/rng_state{t}").read_bytes()[:4996] for t in range(1, 11)))
    imports = []
    for name, source, rng in (("self", "cut/restart.dat", "cut/rng_state"),
                              ("stock", "RESTARTS/restart2.dat", "RESTARTS/rng_state2")):
        if rc and name == "stock":
            imports.append("skipped")
            continue
        code = solve(name, ["--import-cpp", source, "--cpp-rng", rng])
        imports.append("exit-"+str(code) if code else compare(direct, folder/name))
    back = returned(folder, "cut", 2, seed, begin=2)
    return [*placement, f"{gap:.8f}", ok, held, native, *imports, back, *stock, tilt(xyz), original_tilt,
            *(sha256((full/k).read_bytes()).hexdigest() for k in outputs),
            sha256((folder/"coords").read_bytes()).hexdigest()]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"anchors.tsv").open("w") as f, (root/"anchor_events.tsv").open("w") as g:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        log = csv.writer(g, delimiter="\t", lineterminator="\n")
        keys = "order seed target".split()
        out.writerow(keys+("lift shift pi head side actual valid bound native serial incoming return2 stock_counts stock_obs "
                            "stock_xyz stock_rng tilt stock_tilt counts obs xyz last rng centers").split())
        log.writerow(keys+"step U P heldU heldP attachU attachP converted".split())
        for key in product(("P", "UP", "PU"), ("123", "17", "832"), TARGETS):
            print(*key, flush=True)
            values = measure(key, log)
            out.writerow([*key, *values])
            f.flush()
            g.flush()
            print(*values[:18], flush=True)
