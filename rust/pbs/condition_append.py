"""Compare the scheduled addition to the same rigid condition present from step zero."""
import csv
import shutil
import subprocess

from conditional_join import prepare, source
from site_switch import cpp, rust, root

condition = "A(a1!*,a2) + C(c1) <-> A(a1!*,a2!1).C(c1!1)"


def inputs(d):
    d.mkdir()
    prepare(d, "box", "two", None)
    base = source.read_text().split("#Trimer reactions")[0]
    base = base.replace("start parameters", "start parameters\n    RNGwrite = 1")
    base = base.replace("offRatekb = 0", "offRatekb = 0\n    observeLabel = old", 1)
    branch = condition + "\n    onRate3Dka = 1e7\n    offRatekb = 0\n"
    for name, prefix, rule in [("model", base, ""), ("full", base, branch),
                               ("branch", "start reactions\n", branch)]:
        (d / (name + ".inp")).write_text(prefix + rule + "end reactions\n")


def execute(d, name, command):
    with (d / (name + ".log")).open("w") as log:
        result = subprocess.run(command, cwd=d, stdout=log, stderr=log, timeout=90)
    print(d.name, name, result.returncode)
    return result.returncode


def records(d, stock=False, restart=False):
    data = d / "DATA" if stock else d
    with (data / "copy_numbers_time.dat").open() as table:
        labels, *rows = csv.reader(table)
    xyz = (data / "trajectory.xyz").read_bytes().splitlines()
    assert len(xyz) % 11 == 0
    poses = [xyz[i + 2:i + 11] for i in range(0, len(xyz), 11)]
    if stock:
        assert rows[-2:] == [rows[-1]] * 2 and poses[-1] == poses[-2]
        rows.pop()
        poses.pop()
    assert len(rows) == 11 - int(restart) and len(poses) == len(rows) - int(stock and restart)
    print(d.name, labels, [r[-3:] for r in rows])
    return {t: (rows[t-int(restart)][1:], poses[t-int(restart)-int(stock and restart)],
                (d / f"RESTARTS/rng_state{t}").read_bytes()[:4996])
            for t in range(1 + int(restart), 11)}


def main():
    seed = ["-s", "123"]
    start = seed + ["-c", "coords"]
    for name in ("model", "full"):
        d = root / name
        inputs(d)
        model = ["-f", name + ".inp"]
        assert execute(d, "origin", [cpp, *model, *start]) == 0
        assert execute(d, "rust", [rust, *model, *start, "--serial-neighbors",
                                    "--export-cpp", "--out", "rs"]) == 0
    d = root / "model"
    cmd = [rust, "-f", "model.inp", "--serial-neighbors", "-a", "branch.inp", "--export-cpp"]
    for tag, args in [("native", ["-r", "cut/restart.rsdat"]),
                      ("stock", ["--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng", "RESTARTS/rng_state1"])]:
        if tag == "native":
            assert execute(d, "cut", [rust, "-f", "model.inp", *start, "--serial-neighbors",
                                       "--until", "1", "--out", "cut"]) == 0
        assert execute(d, tag, [*cmd, *args, "--out", tag]) == 0
    returned = root / "added"
    inputs(returned)
    for src, dst in [("restart1.dat", "restart.dat"), ("rng_state1", "rng_state")]:
        shutil.copy(d / "RESTARTS" / src, returned / dst)
    status = execute(returned, "cpp", [cpp, "-r", "restart.dat", *seed, "-a", "branch.inp"])
    data = {"cpp_initial": records(root / "full", True),
            "rust_initial": records(root / "full/rs"),
            "rust_append": records(d / "native", restart=True),
            "from_stock": records(d / "stock", restart=True)}
    if not status:
        data["cpp_append"] = records(returned, True, True)
    ok = not status
    with (root / "branches.tsv").open("w") as out:
        table = csv.writer(out, delimiter="\t", lineterminator="\n")
        table.writerow("source step ab ac cb same_counts same_xyz same_generator".split())
        for name, trace in data.items():
            for t, row in trace.items():
                matches = [int(a == b) for a, b in zip(row, data["cpp_initial"][t])]
                table.writerow([name, t, *row[0][-3:], *matches])
                ok &= all(matches)
    assert ok


if __name__ == "__main__":
    main()
