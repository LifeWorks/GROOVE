"""Compare fresh, plain and RX1 slot orders with the same serial Rust history."""
from collections import Counter
import csv
import os
from pathlib import Path
import re
import shutil

from mixed_bodies import invoke, name
from mixed_body_inputs import Mixture
from site_switch import root, rust
from turnover_bridge import marker, read

source = root.parent/os.environ["REFERENCE_JOB"]
append_rigid = os.environ.get("APPEND_RIGID") == "1" or os.environ.get("MATCH_ORDER") == "9jw"


def frames(path, mix):
    lines = path.read_text().splitlines()
    starts = [i for i,line in enumerate(lines) if line.startswith("iteration:")]
    result = {}
    for start, stop in zip(starts, starts[1:]+[len(lines)+1]):
        step = int(lines[start].split()[1])
        header = int(lines[start-1])
        rows = [r.split() for r in lines[start+1:stop-1] if r.strip()]
        bodies, pos = [], 0
        while pos < len(rows):
            label = rows[pos][0]
            sites = 1+mix.member("ABC".index(label))[1]
            block = rows[pos:pos+sites]
            assert len(block) == sites and all(r[0] == label and len(r) == 4 for r in block), (path,step,block)
            bodies.append((label, tuple(tuple(map(float,r[1:])) for r in block)))
            pos += sites
        if step in result:
            assert step == 10 and result[step][0] == bodies
        result[step] = bodies, int(header != len(rows))
    return result


def counts(folder):
    with (folder/"copy_numbers_time.dat").open() as f:
        _, *rows = csv.reader(f)
    result = {}
    for row in rows:
        step = round(float(row[0])/3e-7)
        values = tuple(map(int,row[1:]))
        assert result.setdefault(step,values) == values
    return result


def generator(folder, t):
    data = (folder/f"RESTARTS/rng_state{t}").read_bytes()
    assert len(data) == 5000
    return data[:4996]


def starts(folder, old, seed, exe):
    folder.mkdir()
    for path in ("coords","model.inp","A.mol","B.mol","C.mol"):
        shutil.copy(old/path,folder)
    invoke(folder,"initial",[rust,"-f","model.inp","-s",seed,"-c","coords","--serial-neighbors",
                              "--until","0","--export-cpp","--out","initial"])
    initial = folder/"initial"
    assert marker(initial/"restart.dat") == (0,3,[0,1,2])
    raw = (initial/"restart.dat").read_bytes()
    plain, n = re.subn(rb" RX1 [^\n]+", b"", raw)
    assert n == 1
    for tag, data in (("plain", plain), ("tagged", raw)):
        restart = folder/tag
        restart.mkdir()
        (restart/"restart.dat").write_bytes(data)
        shutil.copy(initial/"rng_state",restart)
        invoke(restart,"return",[exe,"-r","restart.dat","-s",seed])
    assert (folder/"plain/rng_state").read_bytes() == (folder/"tagged/rng_state").read_bytes()


def analyze(build, row, out, details, structures):
    target, sink = int(row["target"]), int(row["sink"])
    schedule, seed = row["mode"], row["seed"]
    key = name(target,schedule,seed,sink)
    old = source/build/key
    folder = root/f"{build}-{key}"
    starts(folder,old,seed,source/(build+"-cpp"))
    mix = Mixture(target,sink)
    expected = old/"rs"
    bodies = frames(expected/"trajectory.xyz", mix)
    series = counts(expected)
    assert set(series) == set(bodies) == set(range(11))
    ids = {t:marker(expected/f"RESTARTS/restart{t}.dat") for t in range(1,11)}
    retired = next((t for t,(_,n,live) in ids.items() if sink not in live), 0)
    issued = ids[retired][1]-ids.get(retired-1,(0,3,[]))[1] if retired else 0
    for tag, cut, peer, marked in (("fresh",0,old,False),("plain",0,folder/"plain",False),
                                  ("tagged",0,folder/"tagged",True),("second",2,old/"2/back",True),
                                  ("sixth",6,old/"6/back",True)):
        output = peer/"DATA"
        pose = frames(output/"trajectory.xyz",mix)
        other = counts(output)
        first = {}
        for t in range(cut+1,11):
            actual, header = pose[t]
            if structures and marked:
                import mixed_frames
                structures.writerow([build,key,tag,t,*mixed_frames.check(peer,t,mix,actual,header)])
            reference = bodies[t][0]
            match = actual == reference
            same = Counter(actual) == Counter(reference)
            control = generator(peer,t)
            wanted = generator(expected,t)
            identical = marker(peer/f"RESTARTS/restart{t}.dat") == ids[t] if marked else None
            flags = dict(header=bool(header),reorder=same and not match,motion=not same,
                         counts=series[t] != other[t],rng=control != wanted,ids=identical is False)
            for k, value in flags.items():
                if value:
                    first.setdefault(k,t)
            before = int.from_bytes(wanted[-4:],"little")
            after = int.from_bytes(control[-4:],"little")
            details.writerow([build,key,tag,t,len(reference),len(actual),before,after,*map(int,flags.values())])
        xyz = int((expected/"final_coords.xyz").read_bytes() == (output/"final_coords.xyz").read_bytes())
        values = [first.get(k,"-") for k in flags]
        if tag == "fresh":
            assert [str(first.get(k,"-")) for k in ("counts","rng")] == [row["counts_diff"],row["rng_diff"]]
            assert str(xyz) == row["xyz"]
        elif cut:
            agreement = int(not first.keys() & {"counts","rng"} and xyz)
            assert agreement == int(row["to_cpp"+str(cut)]), (key,tag,values)
        out.writerow([build,key,tag,cut,retired,issued,*values,xyz])
    print(build,key,retired,issued)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"order.tsv").open("w") as summary, (root/"frames.tsv").open("w") as log:
        out = csv.writer(summary,delimiter="\t",lineterminator="\n")
        structures = None
        if os.environ.get("FRAME_CHECK") == "1":
            extra = (root/"structures.tsv").open("w")
            structures = csv.writer(extra,delimiter="\t",lineterminator="\n")
            structures.writerow("control case leg step atoms members".split())
        details = csv.writer(log,delimiter="\t",lineterminator="\n")
        out.writerow("control case leg cut retired same_step_births header reorder motion counts rng ids xyz".split())
        details.writerow("control case leg step rust_live cpp_live rust_mt cpp_mt header reorder motion counts rng ids".split())
        for build in ("standard","diagnostic"):
            path = source/(build+".tsv")
            prior = Path("rust/reports/9jt/bridge")/path.name
            if not append_rigid:
                assert prior.read_bytes() == path.read_bytes()
            entries, old = read(path), read(prior)
            assert len(entries) == len(old) == 48
            for row, expected in zip(entries, old):
                assert row.keys() == expected.keys()
                assert all(row[k] == expected[k] for k in row if not k.startswith("to_cpp"))
                analyze(build,row,out,details,structures)
                summary.flush()
                log.flush()
    if structures:
        extra.close()
        import mixed_frames
        mixed_frames.compare(root, append_rigid)
