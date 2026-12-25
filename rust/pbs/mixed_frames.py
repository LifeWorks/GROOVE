"""Compare each tagged coordinate block with this step's own RX1 and PDB."""
from hashlib import sha256
from pathlib import Path

from turnover_bridge import marker, read


def check(peer, step, mix, bodies, bad_length):
    path = peer/f"RESTARTS/restart{step}.dat"
    time, issued, live = marker(path)
    assert time == step and len(live) == len(bodies) and not bad_length, (peer,step)
    assert set(range(issued))-set(live) <= {mix.sink}
    rows = iter(path.read_text().split("#All Molecules and coordinates")[1].strip().splitlines())
    assert list(map(int,next(rows).split())) == [len(bodies)]*2
    atoms = iter(line.split() for line in (peer/f"PDB/{step}.pdb").read_text().splitlines()
                 if line.startswith("ATOM  "))
    count = 0
    for slot, (i, (label, block)) in enumerate(zip(live, bodies)):
        serial, empty, _, kind, _ = map(int,next(rows).split())
        ty, width = mix.member(i)
        assert (serial, empty, kind, label) == (slot,0,ty,"ABC"[ty])
        next(rows)
        coordinates = [tuple(map(float,next(rows).split()))]
        for _ in range(3):
            next(rows)
        assert int(next(rows)) == width
        for j in range(width):
            fields = next(rows).split()
            assert (int(fields[1]),int(fields[2])) == (j,kind)
            coordinates.append(tuple(map(float,next(rows).split())))
            if int(fields[-1]):
                next(rows)
        for _ in range(6):
            next(rows)
        assert len(block) == len(coordinates)
        for j, (point, expected) in enumerate(zip(block,coordinates)):
            count += 1
            assert len(point) == len(expected) == 3
            assert all(abs(a-b) <= 5.001e-7 for a,b in zip(point,expected)), (path,i,j,point,expected)
            atom = next(atoms)
            assert (int(atom[1]),atom[2]=="COM",atom[3],int(atom[4])) == (count,j==0,label,slot+1)
            assert all(abs(float(a)-21-b) <= .05000001 for a,b in zip(atom[5:8],expected)), (path,i,j,atom)
    assert next(atoms,None) is None and next(rows).strip() == "0"
    return count,sha256(repr((live,bodies)).encode()).hexdigest()


def compare(root, append_rigid=False):
    control = Path("rust/reports/9jv" if append_rigid else "rust/reports/9ju")
    prior = read(control/"frames.tsv")
    now = read(root/"frames.tsv")
    checked = read(root/"structures.tsv")
    assert len(prior) == len(now) == 4032 and len(checked) == 2112
    def ids(row):
        return tuple(row[k] for k in ("control","case","leg","step"))
    tagged = {ids(r) for r in checked}
    assert len(tagged) == len(checked)
    changed = 0
    for a,b in zip(prior,now):
        assert ids(a) == ids(b)
        if a["leg"] in ("plain","fresh"):
            assert a == b
        else:
            assert ids(a) in tagged and b["header"] == "0"
            if not append_rigid:
                assert all(a[k] == b[k] for k in a if k not in ("header","reorder")), (a,b)
            changed += int(a["reorder"]=="1" and b["reorder"]=="0")
            assert b["reorder"] == "0", b
    print("Verified",len(checked),"RX1/XYZ/PDB frames,",sum(int(r["atoms"]) for r in checked),
          "centers and sites,",changed,"order corrections")
    if append_rigid:
        baseline, trial = read(control/"order.tsv"), read(root/"order.tsv")
        assert len(baseline) == len(trial) == 480
        def match(row):
            return row["counts"] == row["rng"] == "-" and row["xyz"] == "1"
        for a,b in zip(baseline,trial):
            assert all(a[k] == b[k] for k in ("control","case","cut","leg","retired","same_step_births"))
            if b["leg"] in ("fresh","plain") or 0 < int(b["retired"]) <= int(b["cut"]):
                assert a == b
        for mode in ("standard","diagnostic"):
            for leg in ("tagged","second","sixth"):
                pairs = [(match(a),match(b)) for a,b in zip(baseline,trial)
                         if a["control"] == mode and a["leg"] == leg]
                assert len(pairs) == 48
                print(mode, leg, "gained", pairs.count((False,True)), "lost", pairs.count((True,False)))
