"""Compare independent site transitions, coordinates and MT state each step."""
import csv
from pathlib import Path
import shutil
import subprocess

root = Path.cwd().parent
fixture = Path("rust/tests/fixtures/site_switch")
cpp = root/"cpp"
rust = root/"cargo/debug/nerdss-rs"


def exchange(d, seed, initial=(), options=(), reference=cpp, step=3):
    """Compare a native split and both serial directions after the selected step."""
    def simulate(where, log, cmd):
        with (where/(log+".log")).open("w") as f:
            return subprocess.run(cmd, cwd=where, stdout=f, stderr=f, timeout=45).returncode == 0

    base = [rust, "-f", "model.inp", *options]
    if not simulate(d, "split", [*base, "-s", str(seed), *initial, "--until", str(step), "--export-cpp", "--out", "split"]):
        return ["failed"] * 3
    native = (simulate(d, "native", [*base, "-r", "split/restart.rsdat", "--out", "native"])
              and (d/"native/restart.rsdat").read_bytes() == (d/"rs/restart.rsdat").read_bytes())
    imported = simulate(d, "import", [*base, "--import-cpp", f"RESTARTS/restart{step}.dat", "--cpp-rng",
                                        f"RESTARTS/rng_state{step}", "--out", "import"])
    back = d/"back"
    back.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(d/"split"/name, back)
    returned = simulate(back, "return", [reference, "-r", "restart.dat", "-s", str(seed)])

    def suffix(folder, rng):
        with (folder/"copy_numbers_time.dat").open() as f:
            actual = [row[1:] for row in list(csv.reader(f))[1:]]
        with (d/"rs/copy_numbers_time.dat").open() as f:
            expected = [row[1:] for row in list(csv.reader(f))[step+1:]]
        if len(actual) == len(expected)+1 and actual[-2] == actual[-1]:
            actual.pop()
        return (actual == expected
                and (folder/"final_coords.xyz").read_bytes() == (d/"rs/final_coords.xyz").read_bytes()
                and all((rng/f"rng_state{i}").read_bytes()[:4996] ==
                        (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(step+1,11)))
    return [int(native), int(imported and suffix(d/"import", d/"import/RESTARTS")),
            int(returned and suffix(back/"DATA", back/"RESTARTS"))]


def run_case(model, seed, n):
    d = root/f"{model}-{seed}-{n}"
    d.mkdir()
    shutil.copy(fixture/"A.mol", d)
    text = (fixture/("conditional.inp" if model.startswith("guard") else "order.inp")).read_text()
    if model.endswith("random"):
        text = text.replace("1e10", "4e6")
    if model == "forward":
        text = text.replace("y~", "temp~").replace("x~", "y~").replace("temp~", "x~")
    (d/"model.inp").write_text(text.replace("A : 1", f"A : {n}"))
    args = ["-f", "model.inp", "-s", str(seed)]
    for name, cmd in (("cpp", [cpp,*args]), ("rust", [rust,*args,"--out","rs"])):
        with (d/(name+".log")).open("w") as out:
            rc = subprocess.run(cmd, cwd=d, stdout=out, stderr=out, timeout=45).returncode
        if rc:
            return [name+"-failed", "-", "-", "-", 0, 0, 0]
    def counts(path):
        with (path/"copy_numbers_time.dat").open() as f:
            header, *rows = csv.reader(f)
        assert len(header) == 5 and len(rows) in (11,12)
        values = [tuple(map(int,r[1:])) for r in rows]
        assert all(a+b == c+e == n for a,b,c,e in values)
        if len(rows) == 12:
            assert values[-1] == values[-2]
        return values[:11]
    def frames(path):
        rows = (path/"trajectory.xyz").read_text().splitlines()
        size = 3*n+2
        assert len(rows) in (11*size,12*size)
        return [rows[i+2:i+size] for i in range(0,11*size,size)]
    a,b = d/"DATA",d/"rs"
    def first(x,y):
        return next((i for i,(l,r) in enumerate(zip(x,y)) if l!=r),"-")
    count = first(counts(a),counts(b))
    xyz = first(frames(a),frames(b))
    rng = next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]
                != (b/f"RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    return ["same" if count == xyz == rng == "-" else "different", count, xyz, rng, *exchange(d,seed)]


if __name__ == "__main__":
    with (root/"site.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow("model seed copies result count xyz rng native from_cpp to_cpp".split())
        matched = 0
        for model in ("order", "forward", "random", "guard", "guard-random"):
            for seed in (1, 17, 123, 832):
                for copies in (1, 8):
                    row = run_case(model,seed,copies)
                    matched += row[0] == "same" and row[-3:] == [1, 1, 1]
                    print(model,seed,copies,*row)
                    writer.writerow([model,seed,copies,*row])
                    out.flush()
        assert matched == 40, matched
