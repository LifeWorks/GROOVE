"""Inspect two-site text eligibility using the original trimer cuts."""
import csv
import os
from pathlib import Path
import shutil
from transfer_site import root, run, rust, cpp

fixture = Path("rust/tests/fixtures/sites/homoTrimer-cycle.inp")
template = Path("sample_inputs/VALIDATE_SUITE/homoTrimer/A.mol")


def prepare(label):
    d = root / label
    d.mkdir()
    shutil.copy(template, d)
    shutil.copy(fixture.with_suffix(".txt"), d / "coords")
    inp = fixture.read_text().replace("checkPoint = 1", "checkPoint = 1\n    RNGwrite = 1")
    if label in ("symmetric", "contact"):
        inp = inp.replace("A(q", "A(c")
        if label == "contact":
            # The original c-to-q coordinates never bind two c sites.
            # Subtract the c-site offsets measured in 371635 for seed 123.
            # (-1.117247, 1.208647, -0.436151) minus
            # (0.719775, -1.262941, -0.886680) plus 0.732 nm on x.
            path = d/"coords"
            path.write_text(path.read_text().replace("-1.363   1.496   0.791", "-1.105   2.472   0.451"))
    elif label == "cluster":
        inp = inp.replace("end parameters", "clusterOverlapCheck = true\nend parameters")
    elif label == "vacant":
        inp = inp.replace("A : 2", "A : 2\n    B : 0")
        (d/"B.mol").write_text(template.read_text().replace("Name  = A", "Name  = B"))
    else:
        raise ValueError(label)
    (d/"model.inp").write_text(inp)
    return d


def counts(path):
    with (path / "copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    if len(rows) >= 2 and rows[-1] == rows[-2]:
        rows.pop()
    return header, rows


def exercise(label, table):
    d = prepare(label)
    args = ["-f", "model.inp", "-s", "123", "-c", "coords"]
    source = os.environ.get("STOCK_JOB")
    if source and label != "contact":
        base = root.parent / (source+".bcm11") / label
        for f in d.iterdir():
            assert f.read_bytes() == (base/f.name).read_bytes()
    else:
        base = d
        rc = run(d, "cpp", [cpp, *args])
        print(label, "original", rc)
        if rc or not (base/"DATA/restart.dat").exists():
            table.writerow([label, "cpp", 0, rc, "-", "-", "-", "-"])
            return False
    reference = base/"DATA"
    header, rows = counts(reference)
    assert len(rows) == 11
    passes = []
    def record(path, mode, status, k=0):
        print(label, mode, k, status)
        result = [label, mode, k, status]
        if status:
            table.writerow(result + ["-"]*4)
            passes.append(False)
            return
        hdr, actual = counts(path)
        coords = (reference/"final_coords.xyz").read_bytes() == (path/"final_coords.xyz").read_bytes()
        same = sum((base/f"RESTARTS/rng_state{n}").read_bytes() ==
                   (path.parent if mode == "back" else path).joinpath(f"RESTARTS/rng_state{n}").read_bytes()
                   for n in range(k+1,11))
        table.writerow(result + [int(hdr == header), int(rows[k:] == actual), int(coords), same])
        passes.append(hdr == header and actual == rows[k:] and coords and same == 10-k)
    def attempt(tag, params, mode, k=0):
        status = run(d, tag, [rust, *params, "--serial-neighbors", "--out", tag])
        if status:
            print((d/(tag+".log")).read_text().splitlines()[-1:])
        record(d/tag, mode, status, k)
        return status
    native = attempt("native", args, "native")
    failed = attempt("export", [*args, "--export-cpp"], "export")
    for k in (1, 2):
        for mode, source in [("stock", base), ("tagged", d/"export")]:
            if mode == "tagged" and failed:
                continue
            cut = source/f"RESTARTS/restart{k}.dat"
            rng = source/f"RESTARTS/rng_state{k}"
            attempt(mode+str(k), ["-f", "model.inp", "--import-cpp", cut, "--cpp-rng", rng, "--export-cpp"], mode, k)
        if not failed:
            back = d/f"back{k}"
            back.mkdir()
            shutil.copy(cut, back/"restart.dat")
            shutil.copy(rng, back/"rng_state")
            status = run(back, "cpp", [cpp, "-r", "restart.dat","-s","123"])
            record(back/"DATA", "back", status, k)
    if label == "contact":
        assert any(row[-1] == "1" for row in rows[1:3])
    return not native and not failed and all(passes)


with (root/"rigid.tsv").open("w") as out:
    table = csv.writer(out, delimiter="\t", lineterminator="\n")
    table.writerow(["case", "path", "cut", "exit", "header", "counts", "pose", "streams"])
    cases = ["symmetric", "cluster", "vacant"]
    if os.environ.get("CONTACT") == "1":
        cases = ["contact"]
    results = [exercise(case, table) for case in cases]
assert all(results), results
