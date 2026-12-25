"""Compare multiple compartment transfers while other bodies compete to bind."""
import csv
from itertools import product
import math


def frames(directory, start):
    text = (directory/"trajectory.xyz").read_text().splitlines()
    if len(text) == 50*(12-start):
        assert text[-50:] == text[-100:-50]
        text = text[:-50]
    assert len(text) == 50*(11-start)
    result = {}
    for t in range(start,11):
        pos = 50*(t-start)
        assert int(text[pos]) == 48 and text[pos+1] == f"iteration: {t}"
        result[t] = [line.split() for line in text[pos+2:pos+50]]
    return result


def counts(directory, start):
    with (directory/"copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    if len(rows) == 12-start:
        assert rows[-1] == rows[-2]
        rows.pop()
    assert len(rows) == 11-start
    return header, {t: list(map(int,row[1:])) for t,row in enumerate(rows,start)}


def physical(folder, output):
    views = {}
    for side in ("rs","DATA"):
        directory = folder/side
        poses = frames(directory, 0)
        names, rows = counts(directory,0)
        labels = names[1:]
        old = "OOOIII"
        for t, coords in poses.items():
            mask, invalid = "", []
            for i in range(6):
                body = coords[8*i:8*i+8]
                kind = body[0][0]
                assert kind in ("clat","inr") and all(r[0] == kind for r in body)
                inside = kind == "inr"
                mask += "I" if inside else "O"
                distance = math.sqrt(sum(float(x)**2 for x in body[0][1:]))
                if (inside and distance > 400.000001) or (not inside and distance < 399.999999):
                    invalid.append(str(i))
            values = rows[t]
            bonds = []
            for name, mark in (("clat","O"),("inr","I")):
                n = mask.count(mark)
                free = [values[labels.index(name+f"(cd{s})")] for s in (1,2,3)]
                assert n == values[labels.index(name+"(td1)")]
                both = sum(values[i] for i,key in enumerate(labels) if key.startswith(name+"(") and "!" in key)
                # The ref site also has its own reversible channel.
                assert sum(free)+values[labels.index(name+"(ref)")]+2*both == 4*n
                bonds.append(both)
            changes = ["".join(str(i) for i,p in enumerate(zip(old,mask)) if p == step) or "-"
                       for step in (("O","I"),("I","O"))]
            output.writerow([folder.name,side,t,mask,*changes,*bonds,"".join(invalid) or "-"])
            old = mask
        views[side] = (poses,rows)
    model, numbers = views["rs"]
    metrics = []
    for name, rng, start in (("DATA",".",0),("import","import",3),("back/DATA","back",4)):
        directory = folder/name
        if not (directory/"trajectory.xyz").is_file():
            metrics.extend(["na"]*4)
            continue
        actual = frames(directory,start)
        _, values = counts(directory,min(start,3))
        same_counts = all(v == numbers[t] for t,v in values.items())
        same_types = all(a[0] == b[0] for t in actual for a,b in zip(actual[t],model[t]))
        delta = max(abs(float(x)-float(y)) for t in actual for a,b in zip(actual[t],model[t])
                    for x,y in zip(a[1:],b[1:]))
        same_rng = all((folder/rng/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                       (folder/"rs"/f"RESTARTS/rng_state{i}").read_bytes()[:4996]
                       for i in range(4 if start else 1,11))
        metrics.extend([int(same_counts),int(same_types),int(same_rng),f"{delta:.9g}"])
    return metrics


def check(root, compare, competing):
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"groups.tsv").open("w") as f, (root/"group_steps.tsv").open("w") as g:
        out, status = [csv.writer(file, delimiter="\t", lineterminator="\n") for file in (f,g)]
        out.writerow(("case seed distance direction result count xyz rng native from_cpp to_cpp").split()+
                     [mode+"_"+key for mode in ("fresh","import","return") for key in ("counts","types","rng","delta")])
        status.writerow("case engine step sides enter exit outside inside radial".split())
        for seed in (1,17,123,832,7,11,29,83):
            isolated = [(name,x,y,0) for name,x in (("clat",445),("inr",0)) for y in (-60,0,60)]
            calibration = compare("held",1,"cal",seed=seed,scene=isolated)
            assert calibration[4] == 1
            rows = (root/f"held-{seed}-cal/DATA/trajectory.xyz").read_text().splitlines()[2:50]
            points = [tuple(map(float,r.split()[1:])) for r in rows]
            for case,distance,direction in product(("held","cycle"),(1.05,2.0),("enter","exit","swap")):
                scene = competing(points,distance)
                if direction == "enter":
                    scene[:3] = [("clat",-401,0,0),("clat",0,-401,0),("clat",0,0,-401)]
                elif direction == "exit":
                    scene[3:] = [("inr",-399,0,0),("inr",0,-399,0),("inr",0,0,-399)]
                else:
                    scene[2],scene[5] = ("clat",-401,0,0),("inr",0,-399,0)
                folder = root/f"{case}-{seed}-{distance}-{direction}"
                row = compare(case,1,distance,direction,seed,scene)
                print(folder.name,*row[:7])
                values = physical(folder,status) if row[0] in ("same","different") else ["na"]*12
                out.writerow([case,seed,distance,direction,*row[:7],*values])
                f.flush()
                g.flush()
