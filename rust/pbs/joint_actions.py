"""Compare stable per-particle choices after serial tail replacement."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, root, rust

fixtures = Path("rust/tests/fixtures")
orders = ("DacAC", "aDcAC", "aADcC", "aAcCD", "CDAca", "cCDAa")
seeds = (1, 17, 123, 832)
modes = ("free", "A", "C")
files = ("copy_numbers_time.dat", "observables_time.dat", "final_coords.xyz", "trajectory.xyz", "rng_state")


def prepare(d, order, mode):
    d.mkdir()
    for kind in "BACR":
        base = "B" if kind == "R" else kind
        text = (fixtures/f"point_types/{base}.mol").read_text()
        (d/f"{kind}.mol").write_text(text.replace(f"Name = {base}", f"Name = {kind}"))
    prefix = (fixtures/"coupled/convert.inp").read_text().split("start molecules")[0]
    prefix = prefix.replace("restartWrite = 10", "restartWrite = 1\n    RNGwrite = 1")
    text = prefix + """start molecules
    B : 1
    A : 1 (x~L)
    R : 1
    C : 1 (x~P)
end molecules
start reactions
"""
    rows = {"D": "    B(x) -> NULL\n    rate = 1e9\n    observeLabel = left\n"}
    for kind, start, end in (("A", "L", "H"), ("C", "P", "Q")):
        a, b = f"{kind}(x~{start})", "R(x)"
        if kind == "C":
            a, b = b, a
        bound = ".".join(p.replace(")", "!1)") for p in (a, b))
        rows[kind.lower()] = f"""    {a} + {b} <-> {bound}
    onRate3Dka = 1e8
    offRatekb = 0
    kcat = 1e9
    sigma = 1
    coupledRxnLabel = change{kind}
    observeLabel = bound
    norm1 = [0,0,1]
    norm2 = [0,0,1]
    assocAngles = [nan,nan,nan,nan,nan]
"""
        rate = "0" if mode == kind else "2e5"
        rows[kind] = f"""    {kind}(x~{start}) -> {kind}(x~{end})
    rate = {rate}
    rxnLabel = change{kind}
    observeLabel = done{kind}
"""
    assert sorted(order) == sorted(rows)
    (d/"model.inp").write_text(text+"\n".join(rows[k] for k in order)+"end reactions\n")
    xs = {"B": -40., "R": .501, "A": -20., "C": 20.}
    if mode != "free":
        xs[mode] = -.501
    (d/"coords").write_text("".join(
        f"ATOM  {i:5} COM    {k} {i:5}    {xs[k]:8.3f}{0.:8.3f}{0.:8.3f}\n"
        for i, k in enumerate("BARC", 1)))


def invoke(d, label, args):
    with (d/(label+".log")).open("w") as out:
        return subprocess.run(args, cwd=d, stdout=out, stderr=out, timeout=45).returncode


def table(path):
    with path.open() as stream:
        return list(csv.reader(stream))


def same(d, label):
    return all((d/label/f).read_bytes() == (d/"native"/f).read_bytes() for f in files)


def compare(d, sub, step):
    out = d/sub/"DATA"
    def identical(file, start):
        true = table(d/"full"/file)
        rows = table(out/file)
        expected = true if step is None else true[:start]+true[step+1:]
        return int(rows == expected or rows == expected + expected[-1:])
    try:
        result = [identical(files[0], 1), identical(files[1], 0)]
        result.append(int((out/files[2]).read_bytes() == (d/"full"/files[2]).read_bytes()))
        result.append(int(all((d/sub/f"RESTARTS/rng_state{t}").read_bytes()[:4996] ==
                              (d/f"full/RESTARTS/rng_state{t}").read_bytes()[:4996]
                              for t in range((step or 0)+1, 11))))
        return result
    except FileNotFoundError:
        return ["-"]*4


def frames(path):
    lines = path.read_bytes().splitlines()
    starts = [i for i, line in enumerate(lines) if line.startswith(b"iteration:")]
    stale, data = [], []
    for t, (i, j) in enumerate(zip(starts, starts[1:] + [len(lines)+1])):
        body = lines[i+1:j-1]
        if int(lines[i-1]) != len(body):
            stale.append(t)
        data.append(body)
    return data, stale


def run(order, mode, seed):
    d = root/f"{order}-{mode}-{seed}"
    prepare(d, order, mode)
    cut = 1 if seed in (1, 832) else 3
    base = [rust, "--serial-neighbors", "-f", "model.inp"]
    initial = ["-s", str(seed), "-c", "coords"]

    def start(label, params):
        return invoke(d, label, [*base, *params, "--out", label])

    assert start("full", initial) == 0
    assert start("split", [*initial, "--until", str(cut), "--export-cpp"]) == 0
    assert start("native", ["-r", "split/restart.rsdat"]) == 0
    assert start("self", ["--import-cpp", "split/restart.dat", "--cpp-rng", "split/rng_state"]) == 0
    saved = (d/"full/restart.rsdat").read_bytes()
    assert (d/"native/restart.rsdat").read_bytes() == saved and same(d, "self")
    assert saved.startswith(b"NERDSS-RS 47 ")
    coords, old = frames(d/"full"/files[3])
    assert not old and len(coords) == 11 and list(map(len, coords)) == [8]+[6]*10
    header, *rows = table(d/"full"/files[0])
    assert len(rows) == 11
    def path(key):
        return "".join(r[header.index(key)] for r in rows)
    a, c = path("A(x~H)"), path("C(x~Q)")
    assert path("B(x)") == "1" + "0"*10
    if mode != "free":
        assert (a if mode == "A" else c) == "00"+"1"*9
    source = invoke(d, "stock", [cpp, "-f", "model.inp", *initial])
    front, status, stale, ok, read = ["-"]*4, "-", "-", "-", "-"
    if source == 0:
        front = compare(d, "", None)
        observed, extra = frames(d/"DATA"/files[3])
        status = int(observed[:11] == coords)
        stale = ",".join(map(str, extra)) or "-"
        read = start("import", ["--import-cpp", f"RESTARTS/restart{cut}.dat",
                                "--cpp-rng", f"RESTARTS/rng_state{cut}"])
        ok = int(read == 0 and same(d, "import"))
    back = d/"back"
    back.mkdir()
    for name in ("rng_state", "restart.dat"):
        shutil.copy(d/"split"/name, back)
    returned = invoke(back, "back", [cpp, "-r", "restart.dat", "-s", str(seed)])
    rear = compare(d, "back", cut) if returned == 0 else ["-"]*4
    return [order, mode, seed, cut, a, c, sha256(saved).hexdigest(), source,
            *front, status, stale, read, ok, returned, *rear]


if __name__ == "__main__":
    assert __debug__
    with (root/"joint.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(("order mode seed cut A C restart_sha256 stock counts obs final rng frames stale "
                         "read from_cpp returned back_counts back_obs back_final back_rng").split())
        failed = 0
        for key in product(orders, modes, seeds):
            row = run(*key)
            writer.writerow(row)
            out.flush()
            print(*row[:6], *row[7:])
            failed += row[7:] != [0]+[1]*5+["-", 0, 1, 0]+[1]*4
        assert not failed, failed
