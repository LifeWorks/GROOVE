"""Three distinct selection decisions on the existing 9eh model (#460)."""
import csv
import os
import subprocess

from site_switch import cpp, rust, root, exchange
from wide_states import template, extras, base, source, pair, frames, first

# x and y both start in U. In the last case only the default matches.
cases = {
    "specific": [("", "", 0), (",x~U", ",y~U", 10000000)],
    "tie": [(",x~U", "", 10000000), ("", ",y~U", 0)],
    "default": [("", "", 0), (",x~P", ",y~U", 10000000)],
}


def prepare(d, rows):
    text = template + "\n" + "\n".join(extras[:2]) + "\n"
    text += "".join(f"state = {s}~U~P\n" for s in "cqxy")
    (d/"A.mol").write_text(text)
    (d/"coords").write_bytes(source.with_suffix(".txt").read_bytes())
    header, rest = base.replace("A : 2", "A : 2(c~U,q~U,x~U,y~U)").split(pair)
    geometry = "    sigma =" + rest.split("    sigma =")[1].split("end reactions")[0]
    for i, (x, y, on) in enumerate(rows):
        header += f"A(c~U{x}) + A(q~U{y}) <-> A(c~U!1{x}).A(q~U!1{y})\n"
        header += f"    onRate3Dka = {on}\n    offRatekb = 1000000000\n"
        if i == 0:
            header += geometry
    (d/"model.inp").write_text(header + "end reactions\n")


def run(name, rows):
    d = root/name
    d.mkdir()
    prepare(d, rows)
    seed = 17
    args = ["-f", "model.inp", "-s", str(seed), "-c", "coords"]
    opts = ["--serial-neighbors"]
    with (d/"cpp.log").open("w") as out:
        subprocess.run([cpp, *args], cwd=d, stdout=out, stderr=out, timeout=45, check=True)
    h, c, p = frames(d/"DATA", 4)
    trace = "".join(str(r[-1]) for r in c)
    print("original", name, trace)
    assert trace == ("00000000000" if name == "default" else "01010101010")
    with (d/"rust.log").open("w") as out:
        result = subprocess.run([rust, *args, *opts, "--out", "rs"], cwd=d,
                                stdout=out, stderr=out, timeout=45)
    if result.returncode:
        error = (d/"rust.log").read_text().splitlines()[-1]
        print("rejection", error)
        assert "ambiguous site conditions" in error
        return [name, trace, result.returncode, error, "-", "-", "-", "-", "-", "-"]
    rh, rc, rp = frames(d/"rs", 4)
    same_rng = all((d/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
                   (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1, 11))
    paths = exchange(d, seed, ("-c", "coords"), opts, step=1)
    return [name, trace, 0, int(h == rh), first(c, rc), first(p, rp), int(same_rng), *paths]


with (root/"selection.tsv").open("w") as f:
    out = csv.writer(f, delimiter="\t", lineterminator="\n")
    out.writerow("case bonds status labels counts xyz rng native from_cpp to_cpp".split())
    results = []
    for name, rows in cases.items():
        row = run(name, rows)
        print(*row)
        out.writerow(row)
        f.flush()
        results.append(row)
    if os.getenv("BASELINE") == "1":
        assert all(row[2] != 0 and "ambiguous site conditions" in row[3] for row in results)
        print("Recorded all three pre-fix Rust rejections")
    else:
        assert all(row[2:] == [0, 1, "-", "-", 1, 1, 1, 1] for row in results)
