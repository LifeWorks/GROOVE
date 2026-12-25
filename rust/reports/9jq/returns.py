"""Archive completed step-three returns and check raw C++ files against 9jo."""
import argparse
import csv
from hashlib import sha256
import io
import math
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

import check

streams = [f"rng_state{t}" for t in range(4,11)]
files = {"restart.dat":"restart.dat", "rng_state":"rng_state",
         "requests.tsv":"requests.tsv", "trajectory.xyz":"DATA/trajectory.xyz",
         "counts.csv":"DATA/copy_numbers_time.dat", "final.xyz":"DATA/final_coords.xyz",
         **{name:"RESTARTS/"+name for name in streams}}


def digest(data):
    return sha256(data).hexdigest()


def table(data, sep="\t"):
    return list(csv.DictReader(io.StringIO(data.decode()), delimiter=sep))


def capture(folder, sources, parents):
    # Read completed lists first. A later snapshot of the request cache
    # must contain all calls made by these completed simulations.
    with ZipFile(folder/"completed.zip","x") as saved:
        def write(name, data):
            saved.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
        for source in sources:
            job = source.name.split(".")[0]
            assert job.isdigit()
            data = (source/"finished.tsv").read_bytes()
            data = data[:data.rfind(b"\n")+1]
            write(job+"/finished.tsv",data)
            for record in table(data):
                case = record["case"]
                assert case in parents
                for name, path in files.items():
                    write(f"{job}/{case}/{name}",(source/case/path).read_bytes())
    check.capture(folder/"rows.zip",sources)


def counts(data):
    header, *rows = csv.reader(io.StringIO(data.decode()))
    if len(rows) == 9:
        assert rows[-1] == rows[-2]
        rows.pop()
    assert len(rows) == 8 and len(header) == 7
    values = [(float(r[0]),*map(int,r[1:])) for r in rows]
    for t,row in enumerate(values,3):
        assert len(row) == 7 and abs(row[0]-t*1e-7) < 1e-15
        assert all(x >= 0 for x in row[1:])
    return header,values


def frames(data, final):
    lines = data.splitlines()
    if len(lines) == 8*54:
        assert lines[-54:] == lines[-108:-54]
        lines = lines[:-54]
    assert len(lines) == 7*54
    for t in range(4,11):
        start = (t-4)*54
        assert int(lines[start]) == 52
        assert lines[start+1] == f"iteration: {t}".encode()
        for row in lines[start+2:start+54]:
            label,*coords = row.split()
            assert len(coords) == 3 and all(math.isfinite(float(v)) for v in coords)
    assert lines[-52:] == final.splitlines()[2:]
    return digest(b"\n".join(lines))


def verify(folder, parents, complete):
    direct, history = check.check(folder/"rows.zip")
    assert all(row[-1] for row in direct)
    seen = {}
    results = []
    with ZipFile(check.reports/"9jo/returns.zip") as targets, \
            ZipFile(folder/"rows.zip") as grid, ZipFile(folder/"completed.zip") as saved:
        names = set(saved.namelist())
        assert len(names) == len(saved.namelist())
        for job in sorted({name.split("/")[0] for name in names},key=int):
            log = job+"/finished.tsv"
            names.remove(log)
            for original in table(saved.read(log)):
                case = original["case"]
                assert case in parents and (job,case) in history
                prefix = job+"/"+case+"/"
                contents = {}
                for key in files:
                    contents[key] = saved.read(prefix+key)
                    names.remove(prefix+key)
                def expected(key):
                    return targets.read(case+"/"+key)
                for key,column in (("restart.dat","restart"), ("rng_state","generator")):
                    assert expected(key) == contents[key]
                    assert digest(contents[key]) == parents[case][column]
                calls = contents["requests.tsv"]
                assert calls == grid.read(prefix+"requests.tsv")
                rates = [float(s.split()[0]) for s in calls.splitlines()]
                assert rates and len(rates) % 2 == 0
                assert len(rates) == int(original["calls"]) == history[job,case][0]
                assert set(rates) <= {250000.,2500000.}
                xyz = contents["final.xyz"]
                trajectory = frames(contents["trajectory.xyz"],xyz)
                assert digest(expected("final.xyz")) == parents[case]["xyz"]
                assert digest(xyz) == original["xyz"]
                verdicts = [counts(contents["counts.csv"]) == counts(expected("counts.csv")),
                            xyz == expected("final.xyz")]
                for key in streams:
                    assert len(contents[key]) == len(expected(key)) == 5000
                    verdicts.append(contents[key][:4996] == expected(key)[:4996])
                flags = tuple(map(int,verdicts))
                assert flags == tuple(int(original[k]) for k in
                                      ("counts","final_xyz",*(f"mt{i}" for i in range(4,11))))
                fingerprint = (trajectory,digest(calls),digest(xyz),flags)
                assert seen.setdefault(case,fingerprint) == fingerprint
                results.append((job,case,len(rates),rates.count(250000.),rates.count(2500000.),
                                *flags,digest(xyz),trajectory,digest(calls)))
        assert not names
    assert results and (not complete or seen.keys() == parents.keys())
    return sorted(results)


def main():
    if not __debug__:
        raise SystemExit("enable assertions")
    cli = argparse.ArgumentParser()
    cli.add_argument("folder",type=Path)
    cli.add_argument("--capture",type=Path,nargs="+")
    cli.add_argument("--complete",action="store_true")
    args = cli.parse_args()
    parents = {r["case"]:r for r in check.table("9jo/parents.tsv") if r["case"].startswith("original-")}
    assert len(parents) == 16
    if args.capture:
        capture(args.folder,args.capture,parents)
    output = verify(args.folder,parents,args.complete)
    print("job case calls k250000 k2500000 counts final_xyz mt4 mt5 mt6 mt7 mt8 mt9 mt10 xyz trajectory requests".replace(" ","\t"))
    for row in output:
        print(*row,sep="\t")
    if not all(all(row[5:14]) for row in output):
        raise SystemExit("serial return differs")


if __name__ == "__main__":
    main()
