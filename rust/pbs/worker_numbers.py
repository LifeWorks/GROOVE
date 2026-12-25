"""Reconstruct changed absolute reaction numbers in serial point restarts."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

from point_workers import fingerprint, signature

groups = {"sphere":(355522,359584), "population_box":(355941,359873),
          "population_sphere":(355963,359878)}
stages = ("9ra","9ta")


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def declarations(folder):
    def expressions(path):
        return ["".join(row.split()) for row in path.read_text().splitlines() if "->" in row]
    initial = expressions(folder/"model.inp")
    addition = expressions(folder/"d.inp")
    assert initial[0] == "A(a)+R(r)<->A(a!1).R(r!1)"
    assert addition == ["C(r)+D(r)<->C(r!1).D(r!1)"]
    assert initial[1] in ("A(a)->A(a)+RNA(a)", "A(a!*).R(r!*)->A(a!*).R(r!*)+RNA(a)")
    assert initial[2:] in ([], ["RNA(a)->NULL"])
    return len(initial)-1


def renumber(raw, count):
    lines = raw.splitlines(keepends=True)
    start, = [i for i,x in enumerate(lines) if x.strip() == b"#Reactions"]
    end = next(i for i in range(start+1,len(lines)) if lines[i].startswith(b"#"))
    assert list(map(int,lines[start+1].split())) == [4+count,2,2,count,0,7]
    # Identify the four binding records and the production/removal
    # headers by their following type rows. Preserve all relative IDs.
    ids = [i-1 for i in range(start+3,end) if lines[i].split() == [b"1",b"0",b"0",b"0"]]
    assert len(ids) == 4
    assert lines[ids[0]+2].split() == [b"0",b"A(a!1).R(r!1)"]
    assert lines[ids[1]+2].split() == [b"0",b"C(r!1).D(r!1)"]
    # The first population ID can itself be "4 0". A type row
    # only identifies a record together with its preceding ID pair.
    headers = [(b"4 0",b"5 0"), (b"5 1",b"4 0")][:count]
    others = []
    for pair in headers:
        i, = [j for j in range(ids[-1]+2,end-1)
              if (lines[j].strip(), lines[j+1].strip()) == pair]
        others.append(i)
    assert others == sorted(others)
    old = [0,2,1,3,*range(4,4+count)]
    new = [0,2+count,1,3+count,*range(2,2+count)]
    for j,(i,a,b) in enumerate(zip(ids+others,old,new)):
        rel = j%2 if j < 4 else j-4
        label = " nonspecified" if j < 2 else ""
        assert lines[i] == f"{a} {rel}{label}\n".encode(), lines[i]
        lines[i] = f"{b} {rel}{label}\n".encode()
    return b"".join(lines)


def verify(src,dest,archive):
    total = Counter()
    with (dest/"changes.tsv").open("x") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow("suite case part population files changed old current native".split())
        for group, jobs in groups.items():
            tables = []
            for stage,job in zip(stages,jobs):
                path = src/f"{job}.bcm11"/"workers.tsv"
                index = Path("rust/reports")/stage/"tables.tsv"
                row, = (r for r in read(index) if r["job"] == str(job) and r["file"] == "workers.tsv")
                assert sha256(path.read_bytes()).hexdigest() == row["sha256"]
                archive(path)
                tables.append(read(path))
            assert len(tables[0]) == len(tables[1])
            for a,b in zip(*tables):
                total["rows"] += 1
                if a == b:
                    continue
                assert [k for k in a if a[k] != b[k]] == ["full_sha256"]
                case = "-".join(list(a.values())[:4])
                part = a["part"]
                dirs, versions = [], []
                for job,row in zip(jobs,(a,b)):
                    scenario = src/f"{job}.bcm11"/case
                    path = scenario/part
                    files = fingerprint(path)
                    assert len(files) == int(row["files"]) and signature(files) == row["full_sha256"]
                    assert files["restart.rsdat"] == row["restart_sha256"]
                    for name in files:
                        archive(path/name)
                    for name in ("model.inp","d.inp"):
                        archive(scenario/name)
                    dirs.append(path)
                    versions.append(files)
                left,right = versions
                assert set(left) == set(right)
                for name in ("model.inp","d.inp"):
                    assert (dirs[0].parent/name).read_bytes() == (dirs[1].parent/name).read_bytes()
                count = declarations(dirs[1].parent)
                changed = sorted(k for k in left if left[k] != right[k])
                assert "restart.dat" in changed
                for k in changed:
                    assert k == "restart.dat" or k.startswith("RESTARTS/restart") and k.endswith(".dat")
                    assert renumber((dirs[0]/k).read_bytes(),count) == (dirs[1]/k).read_bytes()
                writer.writerow([group,case,part,count,len(left),",".join(changed),
                                 a["full_sha256"],b["full_sha256"],a["restart_sha256"]])
                total[group] += 1
                total["new text"] += len(changed)
                total["unchanged"] += len(left)-len(changed)
    print(total)
    assert [total[k] for k in ("rows", *groups)] == [1968,32,48,48]


def main(src,dest):
    if src == "--replay":
        stored = Path("rust/reports/9us")
        with TemporaryDirectory(dir=dest) as tmp, ZipFile(stored/"proof.zip") as z:
            root = Path(tmp)
            entries = set(z.namelist())
            assert len(entries) == len(z.namelist())
            z.extractall(root)
            used = set()
            verify(root,dest,lambda p: used.add(p.relative_to(root).as_posix()))
            assert entries == used and (dest/"changes.tsv").read_bytes() == (stored/"changes.tsv").read_bytes()
            print("replayed",len(z.namelist()),"files")
    else:
        root = Path(src)
        saved = set()
        with ZipFile(dest/"proof.zip","x") as z:
            def archive(path):
                key = path.relative_to(root).as_posix()
                if key not in saved:
                    z.writestr(ZipInfo(key),path.read_bytes(),compress_type=ZIP_DEFLATED)
                    saved.add(key)
            verify(root,dest,archive)
            print("captured",len(saved),"files")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main(sys.argv[2],Path(sys.argv[1]))
