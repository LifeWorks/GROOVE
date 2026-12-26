"""Replay the two A/R bindings and the independent free target from 9yw."""
import csv
from pathlib import Path
from zipfile import ZipFile
from transfer_site import root, run, rust


def series(path, first, pair):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert header[1:3] == ["A(a)", "R(r)"] and len(header) == 3+pair, header
    assert len(rows) == 11-first or (len(rows) == 12-first and rows[-1] == rows[-2])
    data = (path / "trajectory.xyz").read_text().splitlines()
    marks = [i for i,line in enumerate(data) if line.startswith("iteration: ")]
    assert len(marks) in (11-first,12-first)
    stops = [i-1 for i in marks[1:]] + [len(data)]
    frames = {}
    for offset, (start,end) in enumerate(zip(marks,stops)):
        step = min(10,first+offset)
        assert data[start] == f"iteration: {step}"
        row = rows[step-first]
        assert abs(float(row[0])-step*1e-7) < 1e-17
        counts = list(map(int,row[1:]))
        records = [s.split() for s in data[start+1:end]]
        assert records[::2] == records[1::2]
        labels = [p[0] for p in records[::2]]
        bound = counts[2] if pair else 0
        assert [labels.count(k) for k in ("A","R")] == [c+bound for c in counts[:2]]
        if step in frames:
            assert records == frames[step][1]
        frames[step] = (counts,records,int(data[start-1]))
    return frames


def audit(table,name):
    d = root/name
    original = series(d/"DATA",0,name != "independent")
    paths = [(0,"fresh",["-f","model.inp","-s","123","-c","initial.txt"])]
    if name != "independent":
        paths += [(1,"paired",["-f","model.inp","--import-cpp"]),(2,"alone",["-r"])]
    passed = True
    for first,tag,args in paths:
        if first:
            args += [f"RESTARTS/restart{first}.dat", "--cpp-rng",f"RESTARTS/rng_state{first}"]
        status = run(d,tag,[rust,*args,"--out",tag,"--until","10","--export-cpp"])
        print(name,tag,status)
        if status:
            print((d/f"{tag}.log").read_text()[-720:])
            table.writerow([name,tag,status,first]+["-"]*7)
            passed = False
            continue
        frames = series(d/tag,first,name != "independent")
        for step,(counts,pose,height) in frames.items():
            saved,ref,printed = original[step]
            same = "-"
            if step > first:
                p = Path("RESTARTS")/f"rng_state{step}"
                same = int((d/tag/p).read_bytes()[:4996] == (d/p).read_bytes()[:4996])
            assert height == len(pose)
            table.writerow([name,tag,status,step,",".join(map(str,saved)),",".join(map(str,counts)),
                            int(pose==ref),int(sorted(pose)==sorted(ref)),same,printed,len(ref)])
            if counts != saved or pose != ref or same == 0:
                passed = False
                print(name,tag,step,counts,saved,pose==ref,same)
    return passed


with ZipFile("rust/reports/9yw/reference.zip") as archive:
    archive.extractall(root)
with (root/"points.tsv").open("w",buffering=1) as out:
    table = csv.writer(out,delimiter="\t",lineterminator="\n")
    table.writerow("case source exit step orig_counts counts poses pose_set rng orig_printed orig_live".split())
    results = [audit(table,name) for name in ("ordinary","bound","independent")]
    assert all(results)
