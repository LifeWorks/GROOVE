"""Compare state-specific loss and catalytic splitting at either binding endpoint."""
import csv
from itertools import product
import os
import shutil
import subprocess

from site_switch import cpp, rust, root, exchange
from wide_states import base, source, template, pair, extras, first

sphere = os.getenv("BODY_VOLUME", "box") == "sphere"
executable = root/"sphere" if sphere else cpp
controls = {"split": ("0", "1e9", "0"), "mixed": ("4e8", "6e8", "1e6")}


def prepare(d, width, site, mode, schedule, shared):
    names = "cqxyzwv"[:width]
    text = template+"\n"+"\n".join(extras[:width-2])+"\n"
    (d/"A.mol").write_text(text+"".join(f"state = {s}~U~P\n" for s in names))
    (d/"coords").write_text(source.with_suffix(".txt").read_text())
    initial = ",".join(s+"~U" for s in names)
    active = initial.replace(site+"~U", site+"~P")
    model = base.replace("A : 2", f"A : 2({initial})")
    model = model.replace(pair, "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)")
    if sphere:
        model = model.replace("WaterBox = [321.47, 321.47, 321.47]", "isSphere = true\n    sphereR = 160")

    def label(name):
        return "\n    observeLabel = "+("net" if shared else name)

    off, catalytic, free = controls[schedule]
    split = f"offRatekb = {off}\n    kcat = {catalytic}\n    coupledRxnLabel = turn"+label("bound")
    model = model.replace("offRatekb = 1000000000.0", split)
    change = (f"A({site}~U) -> A({site}~P)\n    rate = {free}\n    rxnLabel = turn"+label("changed"))
    rows = []
    if mode != "loss":
        rows.append(f"0 -> A({initial})\n    rate = 0.2"+label("added"))
    if mode != "birth":
        rows.append(f"A({active}) -> 0\n    rate = 1e10"+label("lost"))
    if site == "q":
        model = model.replace("start reactions", "start reactions\n    "+change)
    else:
        rows.append(change)
    (d/"model.inp").write_text(model.replace("end reactions", "\n    ".join(rows)+"\nend reactions"))


def invoke(d, name, args):
    with (d/(name+".log")).open("w") as log:
        subprocess.run(args, cwd=d, stdout=log, stderr=log, check=True, timeout=45)


def counts(folder):
    with (folder/"copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert len(rows) in (11, 12)
    return header, [list(map(int, row[1:])) for row in rows[:11]]


def live(folder):
    lines = (folder/"restart.rsdat").read_text().splitlines()
    _, version, step, n, _, issued, *_ = map(int, lines[1].split())
    assert step == 10 and 0 <= n <= issued
    assert lines[0].startswith("NERDSS-RS 44 ") and version in (18, 24)
    ids = [int(row.split()[0]) for row in lines[3:3+n]]
    assert len(set(ids)) == n and all(0 <= i < issued for i in ids)
    return issued, ids


def validate(folder, width, site, mode, shared, rows):
    activated = 2*int(site == "q")+1
    for row in rows:
        assert len(row) == 2*width+1
        n = sum(row[:2])+row[-1]
        for i in range(width):
            assert sum(row[2*i:2*i+2])+(row[-1] if i < 2 else 0) == n
            if i*2+1 != activated:
                assert row[i*2+1] == 0
    issued, ids = live(folder)
    assert n == len(ids)
    births, losses = issued-2, issued-n
    assert mode != "loss" or births == 0
    assert mode != "birth" or losses == 0
    switched = row[activated]+losses
    expected = {"changed":switched, "bound":row[-1]}
    if mode != "loss":
        expected["added"] = 2+births
    if mode != "birth":
        expected["lost"] = 2-losses
    if shared:
        expected = {"net":switched+row[-1]+births-losses}
    with (folder/"observables_time.dat").open() as f:
        header, *samples = csv.reader(f)
    assert header[1:] == sorted(expected)
    assert dict(zip(header[1:], map(int, samples[-1][1:]))) == expected
    return n, births, losses, switched, sum(row[-1] for row in rows)


def run(width, site, mode, schedule, seed):
    d = root/f"{width}-{site}-{mode}-{schedule}-{seed}"
    d.mkdir()
    shared = seed == 17
    prepare(d, width, site, mode, schedule, shared)
    return compare(d, seed, mode, lambda folder, rows: validate(folder, width, site, mode, shared, rows))


def compare(d, seed, mode, check):
    start = ["-c", "coords"]
    options = ["--serial-neighbors"]
    arguments = ["-f", "model.inp", "-s", str(seed), *start]
    invoke(d, "rust", [rust, *arguments, *options, "--out", "rs"])
    header, observations = counts(d/"rs")
    totals = check(d/"rs", observations)
    reference = not sphere or mode == "birth"
    comparisons = ["na"]*4
    if reference:
        invoke(d, "cpp", [executable, *arguments])
        labels, standard = counts(d/"DATA")
        stream = next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]
                       != (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]), "-")
        coordinates = (d/"rs/final_coords.xyz").read_bytes() == (d/"DATA/final_coords.xyz").read_bytes()
        comparisons = [int(labels == header), first(observations, standard), stream, int(coordinates)]
    splits = []
    for step in (2, 3):
        folder = d/str(step)
        folder.mkdir()
        for name in ("coords", "model.inp", "A.mol"):
            shutil.copy(d/name, folder)
        if reference:
            for name in ("RESTARTS", "rs"):
                (folder/name).symlink_to(d/name, target_is_directory=True)
            native, imported, returned = exchange(folder, seed, start, options, executable, step)
            assert native == 1
            if not imported and "requires RX1" in (folder/"import.log").read_text():
                imported = "RX1"
        else:
            invoke(folder, "split", [rust, *arguments, *options, "--until", str(step),
                                     "--export-cpp", "--out", "split"])
            invoke(folder, "native", [rust, "-f", "model.inp", *options, "-r",
                                      "split/restart.rsdat", "--out", "native"])
            assert (folder/"native/restart.rsdat").read_bytes() == (d/"rs/restart.rsdat").read_bytes()
            native, imported, returned = 1, "na", "na"
        invoke(folder, "reimport", [rust, "-f", "model.inp", *options, "--import-cpp",
                                     "split/restart.dat", "--cpp-rng", "split/rng_state", "--out", "reimport"])
        assert live(folder/"reimport") == live(d/"rs")
        for file in ("copy_numbers_time.dat", "final_coords.xyz", "observables_time.dat"):
            assert (folder/"native"/file).read_bytes() == (folder/"reimport"/file).read_bytes()
        for i in range(step+1, 11):
            assert (folder/f"reimport/RESTARTS/rng_state{i}").read_bytes() == (
                d/f"rs/RESTARTS/rng_state{i}").read_bytes()
        splits.extend((native, imported, returned))
    return *totals, *comparisons, *splits


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"coupled_turnover.tsv").open("w") as f:
        records = csv.writer(f, delimiter="\t", lineterminator="\n")
        records.writerow(("sites endpoint mode schedule seed live births losses changes bonds header "
                          "counts_diff rng_diff xyz native2 from_cpp2 to_cpp2 native3 from_cpp3 to_cpp3").split())
        for case in product((2, 4, 7), "cq", ("birth", "loss", "both"), controls, (123, 17)):
            print(*case)
            records.writerow([*case, *run(*case)])
            f.flush()
