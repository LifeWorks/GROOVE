"""Supply archived serial GSL rows, keeping high-rate gaps distinct."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys

import plane_replay as replay
import plane_sample
from site_switch import root, rust

base = Path("rust/reports")
lookup = root/"lookup"


def build(demand=False):
    ref = root/"reference"
    plane_sample.prepare(ref)
    path = ref/"src/reactions/create_survMatrix.cpp"
    start, sep, sample = path.read_text().partition("static std::map<std::pair<double,double>, double> samples;")
    assert sep
    if demand:
        assert sample.count("void sample_plane(") == sample.count("ctr<=index+1") == 1
        sample = sample.replace("void sample_plane(", "void integrate_one(")
        start += sep + sample.replace("ctr<=index+1", "ctr<=index")
        start += Path("rust/pbs/plane_demand.cpp").read_text()
    path.write_text(start+Path("rust/pbs/plane_lookup.cpp").read_text())
    sources = [(988.19/4, base/"9fp/rate_988.tsv"), (2500000, base/"9hs/335805-rows.tsv")]
    rows = {}
    for k, p in sources:
        values = [tuple(map(float,line.split())) for line in p.read_text().splitlines()]
        assert len(values) == 352
        for i, pair in enumerate(values):
            rows[k,i] = pair
    for line in (base/"9hb/high.tsv").read_text().splitlines():
        if line.startswith("result"):
            _,k,i,r,p,_ = line.split()
            assert k == "250000"
            rows[int(k),int(i)] = float(r),float(p)
    assert len(rows) == 708
    with (root/"rows.tsv").open("w") as f:
        for (k,i),(r,p) in sorted(rows.items()):
            assert r == rows[2500000,i][0] == rows[988.19/4,i][0]
            print(k,i,r,p,file=f,sep="\t")


def invoke(folder, label, args, allowed=(0,)):
    with (folder/(label+".log")).open("w") as output:
        code = subprocess.run(args, cwd=folder, stdout=output, stderr=output, timeout=180).returncode
    assert code in allowed, (folder, label, code)
    return code


def stream(folder, step):
    data = (folder/f"RESTARTS/rng_state{step}").read_bytes()
    assert len(data) == 5000
    return data[:4996]


def counts(folder):
    with (folder/"copy_numbers_time.dat").open() as f:
        return [(float(row[0]), *map(int,row[1:])) for row in list(csv.reader(f))[1:]]


def compare_parent(d, prior):
    total = 0
    for part in ("DATA","RESTARTS"):
        files = {f.relative_to(prior) for f in (prior/part).rglob("*") if f.is_file()}
        assert files == {f.relative_to(d) for f in (d/part).rglob("*") if f.is_file()}
        for path in files:
            a,b = (source/path for source in (d,prior))
            if path.name.startswith("rng_state"):
                assert a.read_bytes()[:4996] == b.read_bytes()[:4996]
            else:
                assert replay.sha(a) == replay.sha(b), (d,path)
            total += 1
    return total


def requests(folder, name, leg, log):
    missing = set()
    lines = (folder/"requests.tsv").read_text().splitlines()
    assert len(lines)%2 == 0
    for i, line in enumerate(lines):
        k,index,r,value = line.split()
        if value == "missing":
            assert int(k) == 250000
            missing.add(int(index))
        log.writerow([name,leg,i,*line.split()])
    return missing


def run(item, moderate, prefix, log):
    case,seed,order = [item[k] for k in ("case","seed","order")]
    prior = root.parent/(item["job"]+".bcm11")/"-".join((case,seed,order))
    args = replay.trial(item,moderate,prefix)
    assert args[5:7] == [1,1] and args[9:11] == [1,1], args
    d = root/(("matched-" if moderate else "original-")+"-".join((case,seed,order)))
    invoke(d,"cpp",[lookup,"-f","model.inp","-s",seed,"-c","contact.txt"])
    assert not requests(d,d.name,"parent",log)
    assert counts(d/"DATA")[:2] == counts(d/"original")
    assert (d/"DATA/trajectory.xyz").read_bytes().startswith((d/"original/trajectory.xyz").read_bytes())
    assert stream(d,1) == stream(d/"original",1)
    parent_files = compare_parent(d,prior) if moderate or case=="history" else 0
    edits = ["rates.inp","c.inp","d.inp"] if order=="rate-first" else ["c.inp","d.inp","rates.inp"]
    command = [rust,"-f","model.inp","--serial-neighbors"]
    for edit in [*edits,"cd.inp"]:
        command.extend(["-a",edit])
    invoke(d,"parent_import",[*command,"--import-cpp","RESTARTS/restart1.dat","--cpp-rng",
                              "RESTARTS/rng_state1","--out","parent_import"])
    for path in ("copy_numbers_time.dat","final_coords.xyz","rng_state"):
        assert replay.sha(d/"parent_import"/path) == replay.sha(d/"rs"/path)
    back = d/"back"
    back.mkdir()
    for f in ("restart.dat","rng_state"):
        shutil.copy(d/"split"/f,back)
    status = invoke(back,"return",[lookup,"-r","restart.dat","-s",seed],(0,75))
    missing = requests(back,d.name,"return",log)
    assert (status == 75) == bool(missing)
    if not status:
        control = counts(back/"DATA")
        if len(control) == 9:
            assert control[-1] == control[-2]
            control.pop()
        assert control == counts(d/"resume")
        assert replay.sha(back/"DATA/final_coords.xyz") == replay.sha(d/"rs/final_coords.xyz")
        for t in range(4,11):
            assert stream(back,t) == stream(d/"rs",t)
    if moderate:
        assert not status and replay.stock(d) == item["all_sha256"]
    return [d.name,item["job"],parent_files,1,1,status,",".join(map(str,sorted(missing))) or "-",
            replay.sha(back/"restart.dat"),replay.sha(back/"rng_state"),*args[11:]]


def test():
    os.environ["GROOVE_ROWS"] = str(root/"rows.tsv")
    with (root/"parents.tsv").open("w") as f, (root/"requests.tsv").open("w") as g:
        table = csv.writer(f, delimiter="\t", lineterminator="\n")
        log = csv.writer(g, delimiter="\t", lineterminator="\n")
        table.writerow("case job control_files native imported return missing restart generator edits final xyz rng".split())
        log.writerow("case leg call k index radius value".split())
        for moderate in (True,False):
            sources = replay.read("comparison" if moderate else "timeouts")
            prefixes = replay.read("prefixes")
            assert len(sources) == len(prefixes) == 16
            for item,prefix in zip(sources,prefixes):
                assert all(item[k] == prefix[k] for k in ("case","seed","order"))
                row = run(item,moderate,prefix,log)
                print(*row[:7])
                table.writerow(row)
                f.flush()
                g.flush()


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in (["build"],["test"]):
        raise SystemExit("choose build or test")
    (build if sys.argv[1] == "build" else test)()
