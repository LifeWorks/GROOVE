"""Full-precision spherical soluble poses before and after release."""
import csv
from itertools import product
import os
from mixed_bodies import root, rust, run, name, invoke, sphere


def cpp_poses(path):
    lines = iter(path.read_text().split("#All Molecules and coordinates")[1].strip().splitlines())
    total,count = map(int,next(lines).split())
    assert total == count
    for i in range(total):
        index,empty,_,kind,_ = map(int,next(lines).split())
        assert (index,empty) == (i,0)
        next(lines)
        pose = [tuple(map(float,next(lines).split()))]
        for _ in range(3):
            next(lines)
        links = []
        for j in range(int(next(lines))):
            fields = next(lines).split()
            assert (int(fields[1]),int(fields[2])) == (j,kind)
            pose.append(tuple(map(float,next(lines).split())))
            if int(fields[-1]):
                partner,site,_ = map(int,next(lines).split())
                links.append((j,partner,site))
        for _ in range(6):
            next(lines)
        yield kind,pose,links
    assert next(lines).strip() == "0"


def native(path,t):
    lines = path.read_text().splitlines()
    assert lines[0].startswith("NERDSS-RS 44 ")
    _,version,time,n,_,issued,*_ = map(int,lines[1].split())
    assert (version,time,n) == (18,t,issued)
    for i,row in enumerate(lines[3:3+n]):
        fields = row.split()
        assert int(fields[0]) == i
        kind = int(fields[1])
        width,rem = divmod(len(fields)-5,4)
        assert not rem and width >= 2
        points = [tuple(map(float,fields[2:5]))]
        for site in range(width):
            first = 5+site*3
            points.append(tuple(x+float(y) for x,y in zip(points[0],fields[first:first+3])))
        yield kind,points


def trace(target,mode,seed,summary,details):
    d = root/name(target,mode,seed)
    for t in range(1,11):
        dest = f"through-{t}"
        invoke(d,dest,[rust,"-f","model.inp","-s",str(seed),"-c","coords","--serial-neighbors",
                       "--until",str(t),"--export-cpp","--out",dest])
        assert (d/dest/"rng_state").read_bytes()[:4996] == (d/f"RESTARTS/rng_state{t}").read_bytes()[:4996]
        cpp = list(cpp_poses(d/f"RESTARTS/restart{t}.dat"))
        tagged = list(cpp_poses(d/dest/"restart.dat"))
        actual = list(native(d/dest/"restart.rsdat",t))
        assert len(cpp) == len(actual) == len(tagged)
        worst = (0.,0,0,0)
        total = pairs = 0
        for i,((kind,points,edges),(ty,sites),(back,saved,links)) in enumerate(zip(cpp,actual,tagged)):
            assert kind == ty == back and len(points) == len(sites) == len(saved)
            assert edges == links
            pairs += len(edges)
            for j,(p,q,s) in enumerate(zip(points,sites,saved)):
                assert len(p) == len(q) == len(s) == 3
                assert max(abs(x-y) for x,y in zip(q,s)) < 1e-12
                total += 1
                worst = max(worst,max((abs(x-y),i,j,k) for k,(x,y) in enumerate(zip(p,q))))
                if target == seed == 1 and mode == "birth" and i in (0,13):
                    details.writerow([t,i,kind,j,*p,*q])
        assert pairs%2 == 0
        summary.writerow([target,mode,seed,t,len(cpp),pairs//2,total,*worst])


if __name__ == "__main__":
    assert __debug__ and sphere
    os.environ["MANY_SOURCES"] = "1"
    with (root/"serial.tsv").open("w") as a,(root/"motion.tsv").open("w") as b,(root/"probe.tsv").open("w") as c:
        records,summary,details = (csv.writer(f,delimiter="\t",lineterminator="\n") for f in (a,b,c))
        records.writerow("target mode seed live births deaths bonds changed cpp header counts_diff rng_diff xyz native2 from_cpp2 to_cpp2 native6 from_cpp6 to_cpp6".split())
        summary.writerow("target mode seed step live bonds points maximum id point axis".split())
        details.writerow("step id kind point cpp_x cpp_y cpp_z rust_x rust_y rust_z".split())
        for target,mode,seed in product(range(3),("birth","reverse"),(1,17,123,832)):
            print(target,mode,seed)
            row = run(target,mode,seed)
            records.writerow([target,mode,seed,*row])
            trace(target,mode,seed,summary,details)
            a.flush()
            b.flush()
            c.flush()
