"""Compare the two serial writers at each point conversion and continue the same streams."""
import csv
from hashlib import sha256
from itertools import groupby
from pathlib import Path
import re
import subprocess
import sys
import tarfile
from tempfile import TemporaryDirectory

RUN = Path(sys.argv[1])
EXE = RUN/"cargo/debug/nerdss-rs"
BASE = Path("rust/reports/9qw")
COLS = ("case variant program step read own native recut cut_rng cut_state cut_pose cut_label "
        "cut_error histories retained start_error state_rows pose_rows label_rows rng_rows "
        "peak_error tail_digest reason").split()


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def run(source, dest, t, args):
    proc = subprocess.run([EXE, "-f", "parms.inp", "--serial-neighbors", *args,
                           "--until", str(t), "--export-cpp", "--out", dest],
                          cwd=source, capture_output=True, text=True, timeout=45)
    if proc.returncode:
        raise ValueError(proc.stderr.strip().splitlines()[-1] if proc.stderr.strip() else proc.returncode)
    return dest


def cut(path, step=None):
    suffix = "" if step is None else str(step)
    text = (path/f"restart{suffix}.dat").read_text()
    stream = (path/f"rng_state{suffix}").read_bytes()
    assert len(stream) == 5000
    sites, xyz, histories = [], [], 0
    rows = iter(text.split("#All Molecules and coordinates")[1].split("#")[0].strip().splitlines())
    assert next(rows).split() == ["2", "2"]
    for i in range(2):
        fields = next(rows).split()
        assert fields[:2] == [str(i), "0"]
        next(rows)
        coords = tuple(map(float, next(rows).split()))
        xyz += coords
        for k in ("1 0", "0", "0", "1"):
            assert next(rows).split() == k.split()
        site = next(rows).split()
        assert site[-1] == "0" and site[2] == fields[3]
        sites.append(tuple(site))
        assert tuple(map(float, next(rows).split())) == coords
        lengths = [int(next(rows).split()[0]) for _ in range(6)]
        assert len(set(lengths)) == 1
        histories += lengths[0]
    assert list(rows) == ["0"]
    obs = text.split("#Observables")[1].split("#")[0].strip().splitlines()
    labels = {name: int(count) for name,count in (line.split() for line in obs[1:])}
    assert int(obs[0]) == len(labels)
    return (tuple(sites), tuple(xyz), labels, stream[:4996], histories)


def distance(a, b):
    return max(abs(x-y) for x,y in zip(a[1], b[1]))


def incoming(path, t):
    return ["--import-cpp", path/f"restart{t}.dat", "--cpp-rng", path/f"rng_state{t}"]


def test(row, root, src, full, originals, direct):
    t = int(row["step"])
    r = {k:row[k] for k in COLS[:4]}
    r.update(read=0, own=0, native=0, recut=0, reason="-")
    first = originals[t]
    r["start_error"] = distance(first, direct[t])
    r["histories"] = first[4]
    with TemporaryDirectory(dir=root) as tmp:
        work = Path(tmp)
        try:
            own = run(src, work/"own", 10, incoming(full/"RESTARTS", t))
            r["own"] = int(digest(own/"restart.rsdat") == digest(full/"restart.rsdat"))
            now = run(src, work/"cut", t, incoming(src, t))
            sample = cut(now)
            r.update(read=1, cut_state=int(first[0] == sample[0]), cut_pose=int(first[1] == sample[1]),
                     cut_label=int(first[2] == sample[2]), cut_rng=int(first[3] == sample[3]),
                     cut_error=distance(first,sample), retained=sample[4])
            active = run(src, work/"raw", 10, incoming(src, t))
            restored = run(src, work/"native", 10, ["-r", now/"restart.rsdat"])
            recut = run(src, work/"recut", 10, incoming(now, ""))
            r["tail_digest"] = digest(active/"restart.rsdat")
            for key, restart in [("native",restored), ("recut",recut)]:
                r[key] = int(all(digest(active/name) == digest(restart/name) for name in (
                    "restart.rsdat", "rng_state", "trajectory.xyz", "copy_numbers_time.dat",
                    "observables_time.dat", "transition_matrix_time.dat")))
            tails = [(originals[i], cut(active/"RESTARTS",i)) for i in range(t+1,11)]
            for j, name in enumerate(("state","pose","label","rng")):
                r[name+"_rows"] = sum(a[j] == b[j] for a,b in tails)
            r["peak_error"] = max((distance(a,b) for a,b in tails), default=0.)
        except (ValueError, FileNotFoundError) as exc:
            r["reason"] = str(exc).replace(str(root), "work").replace("\t"," ")[:220]
    return r


def main():
    with (BASE/"archive.tsv").open() as data:
        records = list(csv.DictReader(data, delimiter="\t"))
    errors = 0
    with tarfile.open(BASE/"serial.tar.gz") as tar, TemporaryDirectory(dir="/tmp") as tmp, \
            (RUN/"exchange.tsv").open("w") as f:
        root = Path(tmp)
        out = csv.DictWriter(f, delimiter="\t", fieldnames=COLS, restval="-", lineterminator="\n")
        out.writeheader()
        for name, items in groupby(records, key=lambda r: (r["case"],r["variant"])):
            case, variant = name
            assert re.fullmatch("[a-z0-9-]+", case) and variant in ("nominal","adjusted")
            src = root/case/variant
            src.mkdir(parents=True)
            rows = list(items)
            assert [int(r["step"]) for r in rows] == list(range(1,11))
            for file in ("parms.inp","initial.txt","A.mol","B.mol"):
                (src/file).write_bytes(tar.extractfile(f"{case}/{variant}/{file}").read())
            for row in rows:
                t = row["step"]
                for key,file in [("text",f"restart{t}.dat"),("gsl",f"rng_state{t}")]:
                    (src/file).write_bytes(tar.extractfile(f"{case}/{variant}/{file}").read())
                    assert digest(src/file) == row[key]
            full = run(src, src/"direct", 10, ["-s",case.split("-")[-1],"-c","initial.txt"])
            originals = {t:cut(src,t) for t in range(1,11)}
            direct = {t:cut(full/"RESTARTS",t) for t in range(1,11)}
            for row in rows:
                result = test(row, root,src,full,originals,direct)
                out.writerow(result)
                if any(result.get(k) != 1 for k in COLS[4:12]):
                    errors += 1
                    if errors <= 10:
                        print(name,row["step"],result["reason"])
            print(case, variant, "cumulative failures", errors)
            f.flush()
    assert errors == 0, errors


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
