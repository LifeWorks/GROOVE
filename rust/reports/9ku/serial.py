"""Compare the free partner sites of two reversible A(c,q) molecules after one step."""
import csv
import math
from pathlib import Path
import re
import subprocess
import sys
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

here = Path(__file__).resolve().parent
refs = ["cpp", "before", "after", "current"]
seeds = (1, 2, 7, 17, 29, 83, 123, 832)


def sample(data):
    lines = data.decode().split("#All Molecules and coordinates")[1].splitlines()
    free = list(map(int, lines[5].split()))
    bonded = list(map(int, lines[6].split()))
    assert free[0]+bonded[0] == 2
    assert sorted(free[1:]+bonded[1:]) == [0, 1]
    first = 13+bonded[0]
    channels = [r.split() for r in lines[first:first+6]]
    assert all(int(r[0]) == len(r)-1 == len(channels[0])-1 for r in channels)
    records = {}
    for other, own, site, w, survival, distance in zip(*(r[1:] for r in channels)):
        if other == "1" and int(own) in free[1:]:
            assert int(site) == 1-int(own)
            assert own not in records
            records[own] = tuple(map(float, (w, survival, distance)))
    return free[1:], records


def take(run, root):
    with ZipFile(run/"serial.zip", "x") as z:
        for case in ("birth_box", "birth_sphere"):
            for file in ("A.mol", "coords", "model.inp"):
                data = (root/"344524.bcm11"/case/file).read_bytes()
                assert data == (root/"344512.bcm11"/case/file).read_bytes()
                if file == "model.inp":
                    # 344709 stops before step 1 in the narrow box (#214).
                    # Scale both volumes and preserve the mean number of births.
                    old, new = (("[24, 24, 24]", "[96, 96, 96]") if case == "birth_box"
                                else ("sphereR = 15", "sphereR = 60"))
                    text = data.decode()
                    assert text.count(old) == 1
                    text, count = re.subn(r"(?m)^    rate = (\S+)$",
                                          lambda m: f"    rate = {float(m[1])/64}",
                                          text.replace(old, new))
                    assert count == 1
                    data = text.encode()
                z.writestr(ZipInfo(case+"/"+file), data, compress_type=ZIP_DEFLATED)
            for seed in seeds:
                name = f"{case}-{seed}"
                d = run/name
                d.mkdir()
                for file in ("A.mol", "coords", "model.inp"):
                    (d/file).write_bytes(z.read(case+"/"+file))
                for tag in refs:
                    if tag == "cpp":
                        program = run/("cpp" if case == "birth_box" else "sphere")
                        args = []
                        result = d/"RESTARTS/restart1.dat"
                    else:
                        program = run/tag
                        args = ["--serial-neighbors", "--until", "1", "--export-cpp", "--out", tag]
                        result = d/tag/"restart.dat"
                    print(name, tag, flush=True)
                    with (d/(tag+".log")).open("w") as f:
                        cmd = [program,"-f","model.inp","-s",str(seed),"-c","coords",*args]
                        status = subprocess.run(cmd, stdout=f, stderr=f, cwd=d, timeout=60)
                    if status.returncode:
                        log = (d/(tag+".log")).read_bytes()
                        assert tag != "cpp" and b"overlapping free sites in supplied coordinates" in log
                        z.writestr(ZipInfo(f"{name}/{tag}.log"), log, compress_type=ZIP_DEFLATED)
                        continue
                    z.writestr(ZipInfo(f"{name}/{tag}.dat"), result.read_bytes(), compress_type=ZIP_DEFLATED)
                pose = (d/"DATA/trajectory.xyz").read_bytes().splitlines(keepends=True)[:8]
                z.writestr(ZipInfo(f"{name}/initial.xyz"), b"".join(pose), compress_type=ZIP_DEFLATED)


def separation(frame):
    rows = frame.decode().splitlines()
    assert rows[:2] == ["6", "iteration: 0"] and len(rows) == 8
    points = [tuple(map(float, line.split()[1:])) for line in rows[2:]]
    return min(math.dist(points[i], points[j]) for i,j in ((1,5), (2,4)))


def compare(bundle, target):
    with ZipFile(bundle) as z, target.open("w") as f:
        assert len(set(z.namelist())) == len(z.namelist()) == 2*(3+(1+len(refs))*len(seeds))
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("case seed source free_site bound weight survival distance comparison initial".split())
        for case in ("birth_box", "birth_sphere"):
            for seed in seeds:
                name = f"{case}-{seed}"
                start = separation(z.read(f"{name}/initial.xyz"))
                rejects = [tag for tag in refs if f"{name}/{tag}.log" in z.namelist()]
                if rejects:
                    assert rejects == refs[1:] and start < 0.729108-2e-6
                    for tag in rejects:
                        assert b"overlapping free sites in supplied coordinates" in z.read(f"{name}/{tag}.log")
                    out.writerow([case, seed, "all", "-", "-", "-", "-", "-", "rejected", start])
                    continue
                values = [sample(z.read(f"{name}/{tag}.dat")) for tag in refs]
                free, reference = values[0]
                for label, (sites, record) in zip(refs, values):
                    for site in map(str, sorted(set(free+sites))):
                        ref, data = reference.get(site), record.get(site)
                        if set(sites) != set(free):
                            status = "other-bond"
                        elif ref is None:
                            status = "none" if data is None else "extra"
                        elif data is None:
                            status = "missing"
                        elif all(math.isclose(x, y, rel_tol=1e-9, abs_tol=1e-14)
                                 for x, y in zip(ref, data)):
                            status = "match"
                        else:
                            status = "different"
                        out.writerow([case, seed, label, site, 2-len(sites),
                                      *(data or ["-"]*3), status, start])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    run = Path(sys.argv[1])
    if len(sys.argv) == 3:
        take(run, Path(sys.argv[2]))
        bundle = run/"serial.zip"
    else:
        bundle = here/"control/serial.zip"
    compare(bundle, run/"serial.tsv")
