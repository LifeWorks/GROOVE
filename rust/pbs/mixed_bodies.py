"""Compare turnover of one target among three soluble rigid binding partners."""
import csv
from itertools import product
import os
import shutil
import subprocess

from mixed_body_inputs import prepare
from site_switch import cpp, rust, root, exchange

sphere = os.getenv("BODY_VOLUME", "box") == "sphere"
executable = root/"sphere" if sphere else cpp


def invoke(d, name, args, required=True):
    with (d/(name+".log")).open("w") as log:
        status = subprocess.run(args, cwd=d, stdout=log, stderr=log, timeout=45).returncode
    if required:
        assert status == 0, (d, name, status)
    return status


def counts(folder):
    with (folder/"copy_numbers_time.dat").open() as f:
        header, *rows = csv.reader(f)
    assert len(rows) in (11, 12)
    return header, [list(map(int, row[1:])) for row in rows[:11]]


def identities(folder, mix):
    lines = (folder/"restart.rsdat").read_text().splitlines()
    assert lines[0].startswith("NERDSS-RS 44 ")
    _, version, t, n, _, issued, *_ = map(int, lines[1].split())
    assert version in (18, 24) and t == 10
    live = []
    for row in lines[3:3+n]:
        i, kind = map(int, row.split()[:2])
        assert 0 <= i < issued and kind == mix.member(i)[0]
        live.append(i)
    assert live == sorted(set(live)) and len(live) == n
    assert all(i in live for i in range(3) if i != mix.kind)
    return issued, live


def validate(folder, mix, mode, rows):
    for row in rows:
        ca, ab = row[-2:]
        assert min(row) >= 0 and ca+ab <= (1 if mix.kind != 0 else 2)
        pos = 0
        for kind, bound in enumerate(((ca+ab,0), (0,ab), (ca,0))):
            free, other = row[pos:pos+2]
            count = free+bound[0]
            assert other+bound[1] == count
            pos += 2
            if kind != mix.kind:
                assert count == 1
                continue
            population = count
            for _ in range(mix.width-2-int(mode == "state")):
                assert row[pos] == count
                pos += 1
            if mode == "state":
                assert row[pos]+row[pos+1] == count
                active = row[pos+1]
                pos += 2
        assert pos+2 == len(row)
    issued, live = identities(folder, mix)
    assert population+2 == len(live)
    births, deaths = issued-3, issued-len(live)
    expected = {"bound":ca+ab}
    if mode != "empty":
        expected["added"] = 1+births
    else:
        assert births == 0
    if mode != "birth":
        expected["lost"] = 1-deaths
    else:
        assert deaths == 0
    if mode == "state":
        expected["changed"] = active+deaths-births
        assert expected["changed"] in (0,1)
    with (folder/"observables_time.dat").open() as f:
        header, *samples = csv.reader(f)
    assert header[1:] == sorted(expected)
    observed = dict(zip(header[1:], map(int, samples[-1][1:])))
    assert observed == expected, (folder, observed, expected)
    return len(live), births, deaths, sum(sum(r[-2:]) for r in rows), expected.get("changed", 0)


def run(target, mode, seed, save_all=False):
    d, mix, _, _ = prepare(root/f"{target}-{mode}-{seed}", target, mode, sphere, True)
    start, opts = ["-c", "coords"], ["--serial-neighbors"]
    args = ["-f", "model.inp", "-s", str(seed), *start]
    flags = ["--export-cpp"] if save_all else []
    invoke(d, "rust", [rust, *args, *opts, *flags, "--out", "rs"])
    header, rows = counts(d/"rs")
    result = list(validate(d/"rs", mix, mode, rows))
    reference = not sphere or mode == "birth"
    status = invoke(d, "cpp", [executable, *args], False) if reference else "na"
    checks = ["na"]*4
    if status == 0:
        names, standard = counts(d/"DATA")
        count = next((t for t, (a,b) in enumerate(zip(rows, standard)) if a != b), "-")
        rng = next((t for t in range(1,11) if (d/f"RESTARTS/rng_state{t}").read_bytes()[:4996]
                    != (d/f"rs/RESTARTS/rng_state{t}").read_bytes()[:4996]), "-")
        same = (d/"rs/final_coords.xyz").read_bytes() == (d/"DATA/final_coords.xyz").read_bytes()
        checks = [int(header == names), count, rng, int(same)]
    result.extend([status, *checks])
    for t in (2,6):
        sub = d/str(t)
        sub.mkdir()
        for name in ("coords", "model.inp", "A.mol", "B.mol", "C.mol"):
            shutil.copy(d/name, sub)
        if status == 0:
            for name in ("RESTARTS","rs"):
                (sub/name).symlink_to(d/name, target_is_directory=True)
            native, imported, returned = exchange(sub, seed, start, opts, executable, t)
            assert native == 1
            if not imported:
                if "requires RX1" in (sub/"import.log").read_text():
                    imported = "RX1"
                elif not (sub/"import/restart.rsdat").exists():
                    imported = "refused"
        else:
            invoke(sub, "split", [rust, *args, *opts, "--until", str(t), "--export-cpp", "--out", "split"])
            invoke(sub, "native", [rust, "-f", "model.inp", *opts, "-r", "split/restart.rsdat", "--out", "native"])
            assert (sub/"native/restart.rsdat").read_bytes() == (d/"rs/restart.rsdat").read_bytes()
            native, imported, returned = 1, "na", "na"
        invoke(sub, "reimport", [rust, "-f", "model.inp", *opts, "--import-cpp", "split/restart.dat",
                                 "--cpp-rng", "split/rng_state", "--out", "reimport"])
        assert identities(sub/"reimport", mix) == identities(d/"rs", mix)
        for file in ("copy_numbers_time.dat", "observables_time.dat", "final_coords.xyz"):
            assert (sub/"native"/file).read_bytes() == (sub/"reimport"/file).read_bytes(), (sub, file)
        for step in range(t+1, 11):
            name = f"RESTARTS/rng_state{step}"
            assert (sub/"reimport"/name).read_bytes() == (d/"rs"/name).read_bytes()
        result.extend((native, imported, returned))
    return result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"mixed_bodies.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("target mode seed live births deaths bonds changed cpp header counts_diff rng_diff "
                      "xyz native2 from_cpp2 to_cpp2 native6 from_cpp6 to_cpp6").split())
        for args in product(range(3), ("birth", "empty", "replace", "state"), (1,17,123,832)):
            print(*args)
            out.writerow([*args, *run(*args)])
            f.flush()
