"""Hold a bond through a first edit, then change its release and free rates."""
import csv
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
import shutil
import subprocess

from site_switch import cpp, root, rust
import state_binding


def cases(group):
    variants = ("convert", "left", "right", "sink") if group == "point" else ("c", "q", "cr", "qr")
    yield from product(variants, ("catalytic", "release", "free", "mixed"), (1, 17, 123, 832))


def prepare(folder, group, variant, action):
    if group == "point":
        folder.mkdir()
        directory, name, model, types = {
            "convert": ("coupled", "convert", "michaelis_menten", ("E", "S")),
            "left": ("state_pair", "left", "unimolecular_reverse", ("A",)),
            "right": ("state_pair", "right", "unimolecular_reverse", ("A",)),
            "sink": ("turnover", "bound_parent", "clock_model", ("A", "R", "RNA")),
        }[variant]
        source = Path("rust/tests/fixtures")/directory/name
        for kind in types:
            shutil.copy(Path("sample_inputs/VALIDATE_SUITE")/model/(kind+".mol"), folder)
        shutil.copy(source.with_suffix(".txt"), folder/"coords")
        text = source.with_suffix(".inp").read_text()
        text = text.replace("start parameters", "start parameters\n    RNGwrite = 1")
        if variant == "sink":
            text = text.split("    A(a!*)")[0]+"""    coupledRxnLabel = gone
    kcat = 1e9
    A(a) -> NULL
    rate = 0
    rxnLabel = gone
end reactions
"""
    else:
        order = "reverse" if variant.endswith("r") else "forward"
        state_binding.prepare(folder, "U", "absent", order, "catalytic", (variant[0], "0"),
                              "shared" if group=="leading" else "distinct", group=="leading")
        text = (folder/"model.inp").read_text()
    (folder/"model.inp").write_text(text)
    rows = [r.strip() for r in text.splitlines() if "->" in r and not r.strip().startswith("#")]
    pair, = [r for r in rows if "<->" in r]
    change, = [r for r in rows if "<->" not in r]
    (folder/"pause").write_text(f"start reactions\n{pair}\nkcat = 1e-12\nend reactions\n")
    cat, off, free = {"catalytic": (1e10, 0, 0), "release": (0, 1e10, 0),
                      "free": (0, 1e10, 1e10), "mixed": (1e9, 1e9, 2e5)}[action]
    edits = [f"{pair}\nkcat = {cat}"]
    if action != "catalytic":
        edits[0] += f"\nonRate3Dka = 0\noffRatekb = {off}"
        edits.insert(0, f"{change}\nrate = {free}")
    (folder/"resume").write_text("start reactions\n"+"\n".join(edits)+"\nend reactions\n")


def table(path):
    with path.open() as f:
        return list(csv.reader(f))


def run(folder, group, variant, action, seed):
    prepare(folder, group, variant, action)
    def launch(label, stop, stages, source=None, imported=False, export=False):
        cmd = [rust, "-f", "model.inp", "--serial-neighbors", "--out", label, "--until", str(stop)]
        for name in ("pause", "resume")[:stages]:
            cmd += ["-a", name]
        if not source:
            cmd += ["-s", str(seed), "-c", "coords"]
        elif imported:
            cmd += ["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state"]
        else:
            cmd += ["-r", source+"/restart.rsdat"]
        if export:
            cmd.append("--export-cpp")
        with (folder/(label+".log")).open("w") as f:
            subprocess.run(cmd, cwd=folder, timeout=45, stdout=f, stderr=f, check=True)
    launch("base", 1, 0, export=True)
    launch("pause_cut", 1, 1, "base", export=True)
    launch("held", 3, 1, "pause_cut", export=True)
    launch("earlier", 3, 1, "base", True)
    launch("cut", 3, 2, "held", export=True)
    launch("full", 10, 2, "held")
    launch("staged", 10, 2, "cut")
    launch("later", 6, 2, "cut", export=True)
    launch("tail", 10, 2, "later")
    launch("from_held", 10, 2, "held", True)
    launch("from_cut", 10, 2, "cut", True)
    launch("from_tail", 10, 2, "later", True)
    def data(name, filename):
        return (folder/name/filename).read_bytes()
    for source, target in (("held", "earlier"), ("full", "from_held"),
                           ("full", "from_cut"), ("tail", "from_tail")):
        for name in ("trajectory.xyz", "final_coords.xyz", "rng_state", "copy_numbers_time.dat", "observables_time.dat"):
            if (folder/source/name).is_file():
                assert data(source, name)==data(target, name), (folder, source, target, name)
    final = data("full", "restart.rsdat")
    assert all(final == data(label, "restart.rsdat") for label in ("staged", "tail"))
    dest = folder/"back"
    dest.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(folder/"cut"/name, dest)
    with (dest/"run.log").open("w") as f:
        rc = subprocess.run([cpp, "-r", "restart.dat", "-s", str(seed)], cwd=dest,
                            stdout=f, stderr=f, timeout=45).returncode
    expected = table(folder/"full/copy_numbers_time.dat")
    assert len(expected) == 9
    held = table(folder/"held/copy_numbers_time.dat")
    assert len(held) == 4 and held[-1] == expected[1]
    comparisons = [0, 0, 0]
    if not rc:
        actual = table(dest/"DATA/copy_numbers_time.dat")
        if len(actual) == len(expected)+1 and actual[-1] == actual[-2]:
            actual.pop()
        xyz = data("full", "final_coords.xyz") == data("back/DATA", "final_coords.xyz")
        rng = all(data("full", f"RESTARTS/rng_state{i}")[:4996] == data("back", f"RESTARTS/rng_state{i}")[:4996]
                  for i in range(4,11))
        comparisons = [int(actual==expected), int(xyz), int(rng)]
    trace = "/".join(",".join(row[1:]) for row in (held[1], *expected[1:]))
    return [trace, rc, *comparisons, sha256(final).hexdigest()]


if __name__ == "__main__":
    group = os.environ["CAT_GROUP"]
    assert __debug__ and group in ("point", "leading", "trailing")
    failures = 0
    with (root/"catalytic_rates.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow("group variant action seed counts cpp_exit cpp_counts cpp_xyz cpp_rng sha256".split())
        for key in cases(group):
            print(group, *key, flush=True)
            result = run(root/"-".join(map(str,key)), group, *key)
            writer.writerow([group, *key, *result])
            f.flush()
            failures += result[1:5] != [0, 1, 1, 1]
    assert failures == 0, failures
