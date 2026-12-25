"""Check each completed direct integral against the two independent grids."""
import argparse
import csv
from hashlib import sha256
import math
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

reports = Path(__file__).resolve().parents[1]
rate = 250000


def table(path):
    with (reports/path).open() as stream:
        yield from csv.DictReader(stream, delimiter="\t")


def capture(zip_path, sources):
    initial = (reports/"9jo/rows.tsv").read_bytes()
    parents = {r["case"]: r for r in table("9jo/parents.tsv") if r["case"].startswith("original-")}
    assert len(parents) == 16
    with ZipFile(zip_path, "x") as z:
        def write(key, data):
            z.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
        for source in sources:
            job = source.name.split(".")[0]
            assert job.isdigit() and (source/"rows.tsv").read_bytes() == initial
            # Values are published with a rename. Read the list before the logs
            # so a result must already have its request and elapsed time.
            rows = sorted((source/"cache").glob("*.tsv"), key=lambda p: int(p.stem))
            assert rows
            write(job+"/manifest.sha256",(source/"manifest.sha256").read_bytes())
            for path in rows:
                write(job+"/cache/"+path.name,path.read_bytes())
            for case, parent in sorted(parents.items()):
                folder = source/case
                if not (folder/"demand.tsv").exists():
                    continue
                for key, column in (("restart.dat","restart"),("rng_state","generator")):
                    assert sha256((folder/key).read_bytes()).hexdigest() == parent[column]
                for file in ("requests","sample","demand"):
                    path = folder/(file+".tsv")
                    data = path.read_bytes() if path.is_file() else b""
                    write(job+"/"+case+"/"+file+".tsv",data[:data.rfind(b"\n")+1])


def lines(z, key):
    return [row.split() for row in z.read(key).decode().splitlines()]


def check(path):
    initial = {}
    for line in (reports/"9jo/rows.tsv").read_text().splitlines():
        k,i,r,p = line.split()
        initial[float(k),int(i)] = float(r),float(p)
    assert len(initial) == 708
    rust = {int(r["index"]): r for r in table("9hq/plane-grid.tsv") if float(r["rate"]) == rate}
    independent = {int(r["index"]): r for r in table("9hr/comparison.tsv") if float(r["rate"]) == rate}
    assert len(rust) == len(independent) == 352
    prior = {}
    for r in table("9jo/requests.tsv"):
        if r["case"].startswith("original-") and r["leg"] == "return":
            prior.setdefault(r["case"],[]).append((float(r["k"]),int(r["index"]),r["value"]))
    assert len(prior) == 16
    saved, samples, history, manifest = {}, {}, {}, None
    with ZipFile(path) as z:
        names = set(z.namelist())
        assert len(names) == len(z.namelist())
        for job in sorted(set(name.split("/")[0] for name in names),key=int):
            key = job+"/manifest.sha256"
            manifest = manifest or z.read(key)
            assert z.read(key) == manifest
            current = {}
            for item in sorted(name for name in names if name.startswith(job+"/cache/")):
                (i,r,p), = lines(z,item)
                i, r, p = int(i), float(r), float(p)
                assert item == f"{job}/cache/{i}.tsv" and (rate,i) not in initial
                assert initial[2500000,i][0] == r and math.isfinite(p)
                assert i not in current
                current[i] = r,p
            assert current and saved.items() <= current.items()
            for case in sorted(prior):
                prefix = job+"/"+case+"/"
                if prefix+"demand.tsv" not in names:
                    continue
                demand = []
                for k,i,r in lines(z,prefix+"demand.tsv"):
                    assert int(k) == rate and initial[2500000,int(i)][0] == float(r)
                    assert (rate,int(i)) not in initial
                    demand.append(int(i))
                assert len(set(demand)) == len(demand)
                selected = [i for k,i,v in prior[case] if v == "missing" and k == rate]
                assert demand[:len(selected)] == selected[:len(demand)]
                request = None
                for kind,k,i,r,*tail in lines(z,prefix+"sample.tsv"):
                    i, r = int(i), float(r)
                    assert int(k) == rate and i in demand and initial[2500000,i][0] == r
                    if kind == "request":
                        assert not tail and request is None
                        request = i
                    else:
                        assert kind == "result" and request == i
                        request = None
                        value, elapsed = map(float,tail)
                        assert math.isfinite(elapsed) and elapsed > 0
                        if i in current:
                            assert i not in samples and current[i] == (r,value)
                            samples[i] = job,case,elapsed
                calls = []
                for k,i,r,p in lines(z,prefix+"requests.tsv"):
                    k, i, r, p = float(k), int(i), float(r), float(p)
                    # The release channel also uses previously completed
                    # rate tables. The cache alone has a single fixed rate.
                    if (k,i) in initial:
                        assert (r,p) == initial[k,i]
                    else:
                        assert k == rate and i in demand
                        if i not in current:
                            break  # published after this snapshot
                        assert (r,p) == current[i]
                    if len(calls) % 2:
                        assert (k,i) == (calls[-1][0],calls[-1][1]+1)
                    if len(calls) < len(prior[case]):
                        old_k, j, v = prior[case][len(calls)]
                        assert (old_k,j) == (k,i) and (v == "missing" or float(v) == p)
                    calls.append((k,i))
                missing = list(dict.fromkeys(i for k,i in calls if (k,i) not in initial))
                assert demand[:len(missing)] == missing
                history[job,case] = len(calls),len(demand)
            assert current.keys() == samples.keys()
            saved = current
    assert saved and history
    output = []
    for i,(r,p) in sorted(saved.items()):
        source,case,elapsed = samples[i]
        expected = float(rust[i]["probability"])
        refined = float(independent[i]["refined"])
        assert abs(r-float(rust[i]["radius"])) < 1e-12
        assert expected == float(independent[i]["rust"]) and abs(expected-refined) < 1e-9
        errors = abs(expected-p),abs(refined-p)
        output.append((i,r,p,expected,refined,*errors,source,case,elapsed,int(max(errors)<1.1e-5)))
    return output,history


def main():
    args = argparse.ArgumentParser()
    args.add_argument("archive",type=Path)
    args.add_argument("--capture",type=Path,nargs="+")
    args.add_argument("--history",type=Path)
    options = args.parse_args()
    if options.capture:
        capture(options.archive,options.capture)
    rows, history = check(options.archive)
    if options.history:
        with options.history.open("w") as f:
            print("job\tcase\tcalls\tdemands",file=f)
            for key, values in sorted(history.items()):
                print(*key,*values,sep="\t",file=f)
    print("index radius direct rust refined rust_error refined_error job case seconds pass".replace(" ","\t"))
    for row in rows:
        print(*row,sep="\t")
    if not all(row[-1] for row in rows):
        raise SystemExit("direct integral outside the registered tolerance")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
