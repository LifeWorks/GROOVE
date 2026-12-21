"""Verify different site widths, two additions and the serial restart suffixes."""
import csv
import hashlib
from itertools import product
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
solver = "de230e6de4363ce44f140cebbda672212cb4906d"
driver = "f7082f1260d75872d32d3381c138221f43c9e9f5"
fixed = "032c3192d1a665c8d14b07f81d14e158ef3b6973"
refs = ["cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4",
        "c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b"]
prior = ["3d86089ed0054fa86e9a11667e8d945cff5d43e7acb60726b688b75150da2a07",
         "f8d0634bf165d20f5c5297c5f9a7dabcefec0c68512b2848a32ccd04ff406437"]
hashes = ["bc596280708ec8619b686c744a71dcf6a1971c7eb1ebc0e7ad70b72da1283658",
          "50aecb670cb15d9c6839dc8c0b5c84a182a64eae21d19cc20339f0476d6d2d0f"]


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def check(i, name):
    f = here/name
    assert digest(f) == hashes[i]
    with f.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    missing = set(product(("held", "cycle", "switch"), ("1", "17", "123", "832"), ("1", "12")))
    for row in rows:
        missing.remove(tuple(row[k] for k in ("mode", "seed", "copies")))
        assert re.fullmatch(r"[BCDE.]{10}", row["partners"])
        assert all(x=="1" for x in list(row.values())[4:])
        if "D" in row["partners"] or "E" in row["partners"]:
            assert row["copies"] == "12"
        if row["mode"] == "held":
            assert re.fullmatch(r"\.*(B*|C*|D*|E*)", row["partners"])
    assert not missing
    hits = [sum(c in row["partners"] for row in rows) for c in "BCDE"]
    assert hits == [[5,4,0,1],[8,1,2,3]][i]
    print(name, "24 direct and staged additions, traces with B C D E", *hits)
    return rows


def job(root, n, commit, count=0, status=0):
    base = root/f"{n}.bcm11"
    log = (base/"job.log").read_text()
    assert log.startswith("Testing "+commit+"\n") and log.endswith(f"exit={status}\n"), n
    if count:
        assert sum(map(int,re.findall(r"^test result: ok\. (\d+) passed",log,re.M))) == count, n
    return base


def series(path):
    with (path/"copy_numbers_time.dat").open() as f:
        labels, *rows = csv.reader(f)
    return labels[1:], [tuple(map(int, row[1:])) for row in rows]


def traces(path, width):
    xyz = (path/"trajectory.xyz").read_text().splitlines()
    block = width + 2
    assert len(xyz) % block == 0
    frames = [xyz[j:j+block] for j in range(0,len(xyz),block)]
    matrices = (path/"transition_matrix_time.dat").read_text().split("time: ")[1:]
    return frames, matrices


def verify(d, row):
    copies = int(row["copies"])
    width = 9 + copies*13 + (row["mode"] == "cycle")
    n = 0
    for kind, data, imported, resume, start, cut in [
        ("direct", "rs", "foreign", "resume", 1, 4),
        ("staged", "staged", "staged_in", "staged_resume", 3, 6)]:
        ref = d/data
        assert digest(ref/"restart.rsdat") == digest(d/resume/"restart.rsdat")
        header, values = series(ref)
        frames, matrices = traces(ref,width)
        assert len(values) == len(frames) == len(matrices) == 11-start
        partners = ""
        for index, values_at_step in enumerate(values):
            r = dict(zip(header, values_at_step))
            assert r["D(x~P)"] == (0 if index==0 and start==1 else copies)
            assert r["D(y~P)"] == r["E(y~P)"] == copies
            for b in "DE":
                assert r[f"{b}(x~U)"]+r[f"{b}(x~P)"] == copies
            if index == 0:
                assert r["E(x~U)"] == copies
            else:
                assert r["E(x~P)"] >= values[index-1][header.index("E(x~P)")]
            assert sum(values_at_step[-4:]) <= 1
            partners += next((p for p,k in zip("CBDE",values_at_step[-4:]) if k), ".")
        if kind == "direct":
            assert row["partners"] == partners
        n += values[-1][header.index("E(x~P)")]
        cases = [(imported,start), (resume,cut)]
        if kind == "direct":
            cases.append(("back/DATA",4))
        for folder, step in cases:
            target = d/folder
            back = folder == "back/DATA"
            labels, actual = series(target)
            poses, trans = traces(target,width)
            if back:
                # C++ outputs counts at restart, XYZ and clocks one step later.
                # It also repeats each final sample.
                for samples in (actual, poses, trans):
                    assert samples[-1] == samples[-2], (d, folder)
                    samples.pop()
            assert labels == header and actual == values[step-start:], (d, folder, "counts")
            assert poses == frames[step-start+back:], (d, folder, "poses")
            assert trans == matrices[step-start+back:], (d, folder, "transitions")
            assert digest(target/"final_coords.xyz") == digest(ref/"final_coords.xyz")
            for t in range(step+1,11):
                name = f"RESTARTS/rng_state{t}"
                expected = (ref/name).read_bytes()[:4996]
                assert len(expected) == 4996 and ((d/"back" if back else target)/name).read_bytes()[:4996] == expected
    return n


def archive(root, i, name, rows):
    for j, revision in [(317456,solver),(317460,driver)]:
        path = job(root,j+i,revision)
        assert digest(path/("sphere_add.tsv" if i else "body_add.tsv")) == prior[i]
    bad = job(root,317458+i,driver,status=1)/"cycle-17-1"
    assert "inconsistent C++ assembly unit count" in (bad/"foreign.log").read_text()
    assert "C(w)" not in series(bad/"DATA")[0] and "C(w)" in series(bad/"parent")[0]
    base = job(root,317463+i,fixed)
    assert digest(base/name) == hashes[i] and digest(base/("sphere" if i else "cpp")) == refs[i]
    n = sum(verify(base/"-".join(row[k] for k in ("mode","seed","copies")),row) for row in rows)
    print(name,"48 native continuations, 72 serial exchanges,",n,"E activations")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    for i,name in enumerate(("wide_add.tsv","wide_sphere_add.tsv")):
        rows = check(i,name)
        if len(sys.argv)>1:
            archive(Path(sys.argv[1]),i,name,rows)
    if len(sys.argv)>1:
        for n,c,t in [(317454,solver,637),(317455,solver,548),(317465,fixed,638),(317467,fixed,549)]:
            job(Path(sys.argv[1]),n,c,t)
