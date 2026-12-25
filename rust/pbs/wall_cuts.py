"""All internal cut points from the pinned near-wall parent."""
import csv
from hashlib import sha256
import math
import os
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

from compartment_groups import frames
from site_switch import root, exchange, rust

legs = ("native", "import", "return")
fields = "counts types rng first delta".split()


def table(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def counts(folder, t):
    with (folder/"copy_numbers_time.dat").open() as stream:
        header, *rows = csv.reader(stream)
    if len(rows) == 12-t:
        assert rows[-1] == rows[-2]
        rows.pop()
    assert len(rows) == 11-t
    return header, [(float(r[0]), *map(int, r[1:])) for r in rows]


def stream(folder, t):
    data = (folder/f"RESTARTS/rng_state{t}").read_bytes()
    assert len(data) >= 4996
    return data[:4996]


def measure(folder, base, cut, leg):
    out, rng = {"native": ("native", "native"), "import": ("import", "import"),
                "return": ("back/DATA", "back")}[leg]
    path = folder/out
    header, rows, poses, states = base
    if not (path/"trajectory.xyz").is_file():
        return ["na"]*len(fields)
    labels, numbers = counts(path, cut)
    coordinates = frames(path, cut+int(leg == "return"))
    first, delta, types = "-", 0., True
    for t, frame in coordinates.items():
        assert len(frame) == len(poses[t]) == 48
        for p, q in zip(frame, poses[t]):
            assert len(p) == len(q) == 4
            types &= p[0] == q[0]
            if p != q and first == "-":
                first = t
            for a, b in zip(p[1:], q[1:]):
                d = abs(float(a)-float(b))
                assert math.isfinite(d)
                delta = max(delta, d)
    generators = [stream(folder/rng, t) == states[t] for t in range(cut+1, 11)]
    return [int(header == labels and rows[cut:] == numbers), int(types), int(all(generators)),
            first, f"{delta:.9g}"]


def check(parent, part):
    runs = table(parent/"wall.tsv")
    assert len(runs) == len({r["name"] for r in runs}) == 192 and part in range(4)
    steps = {(r["case"], int(r["step"])): r for r in table(parent/"wall_steps.tsv")
             if r["engine"] == "rs"}
    assert len(steps) == 192*11
    verdict = True
    with (root/"cuts.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("case cut entry exit outside inside native from_cpp to_cpp checkpoint".split()+
                     [mode+"_"+k for mode in legs for k in fields])
        for run in runs[part*48:(part+1)*48]:
            name = run["name"]
            parent_run = parent/name
            original = parent_run/"rs"
            base = (*counts(original, 0), frames(original, 0),
                    {t: stream(original, t) for t in range(1, 11)})
            for t in range(1, 10):
                with TemporaryDirectory(dir=root/"tmp") as working:
                    if t == 3:
                        d = parent_run
                        result = [int(run[k]) for k in ("native", "from_cpp", "to_cpp")]
                    else:
                        d = Path(working)
                        for key in ("model.inp", "coords", "clat.mol", "inr.mol", "rs", "RESTARTS"):
                            (d/key).symlink_to(parent_run/key)
                        result = exchange(d, run["seed"], ("-c", "coords"), step=t)
                    if t != 3 and result != [1,1,1]:
                        for file in ("split", "native", "import", "back/return"):
                            log = d/(file+".log")
                            if log.is_file():
                                print(name, t, file, *log.read_text().splitlines()[-3:], flush=True)
                    state = steps[name,t]
                    checkfile = d/"split/restart.rsdat"
                    digest = sha256(checkfile.read_bytes()).hexdigest() if checkfile.exists() else "-"
                    values = [measure(d, base, t, leg) for leg in legs]
                    out.writerow([name, t, *(state[k] for k in ("enter", "exit", "outside", "inside")),
                                  *result, digest, *(x for v in values for x in v)])
                    f.flush()
                    good = result[0] == 1 and digest != "-" and values[0] == [1,1,1,"-","0"]
                    good &= all(v[:3] == [1,1,1] and float(v[4]) <= 0.000001000001 for v in values[1:])
                    if not good:
                        print("difference",name,t,result,values,flush=True)
                        verdict = False
            print("checked", name, flush=True)
    if not verdict:
        raise SystemExit("a native continuation or serial comparison differs")


def diagnose(parent):
    runs = table(parent/"wall.tsv")
    assert len(runs) == 192
    with (root/"imports.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(["case","cut","exit","diagnostic"])
        for row in runs:
            name = row["name"]
            folder = parent/name
            with TemporaryDirectory(dir=root/"tmp") as working:
                d = Path(working)
                for key in ("model.inp", "clat.mol", "inr.mol", "RESTARTS"):
                    (d/key).symlink_to(folder/key)
                for t in (1,2,3):
                    proc = subprocess.run([rust, "-f", "model.inp", "--import-cpp",
                                           f"RESTARTS/restart{t}.dat", "--cpp-rng", f"RESTARTS/rng_state{t}",
                                           "--out", str(t)], cwd=d, stdout=subprocess.PIPE,
                                          stderr=subprocess.STDOUT, text=True, timeout=45)
                    message = proc.stdout.strip().splitlines()[-1] if proc.returncode else "-"
                    out.writerow([name,t,proc.returncode,message])
                    f.flush()
                    if proc.returncode:
                        print(name,t,proc.returncode,message,flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    parent = root.parent/os.environ["PARENT"]
    if os.getenv("WALL_IMPORTS") == "1":
        diagnose(parent)
    else:
        check(parent, int(os.environ["WALL_PART"]))
