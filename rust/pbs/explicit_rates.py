"""Two rate edits at the same step in three explicit membrane layouts."""
import csv
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
import shutil
import subprocess

from site_switch import root, rust, cpp

fixtures = Path("rust/tests/fixtures")
inputs = Path("sample_inputs")
cases = {
    9: ["fast-" + tag for tag in ("mem", "memcycle", "pair", "paircycle")],
    16: [size + "_" + tag for size, tag in product(
        ("small", "large"), ("plane_held", "plane_cycle", "arm1_held", "arm2_cycle",
                             "arm3_held", "chain_held", "chain_cycle", "survive"))],
    19: ["switch", "ordinary", "plane", "release", "survive", "side", "arm1", "arm2", "arm3"],
}
stop = os.environ["PLANE_EDIT"]
assert stop in ("slow", "stop")
outputs = ("copy_numbers_time.dat", "observables_time.dat", "trajectory.xyz",
           "final_coords.xyz", "rng_state")
native_outputs = outputs + ("restart.rsdat", "bound_pair_time.dat", "event_counters_time.dat")


def prepare(folder, version, name):
    folder.mkdir()
    if version == 9:
        src = inputs / "VALIDATE_SUITE/mem_localization/SmallBox/FastDsol"
        model = (fixtures / "localization" / (name + ".inp")).read_text()
        coords = (fixtures / "localization" / (name + ".txt")).read_text()
    else:
        if version == 19:
            src = inputs / "enzyme"
            path = fixtures / "state_plane"
            base = src / "parms_clat_enzyme.inp"
        else:
            src = inputs / "clathrin_coat/flat_clat-ap2-pip2.dir"
            path = fixtures / "explicit_plane"
            base = src / ("parms.inp" if name.startswith("large") else "parms_clath_ap_pip.inp")
        lines = base.read_text().splitlines()
        changes, coords, _ = (path / (name + ".case")).read_text().split("---\n")
        for item in changes.splitlines():
            index, text = item.split(" ", 1)
            if index.startswith("+"):
                lines.insert(int(index), text)
            else:
                lines[int(index)] = text
        model = "\n".join(lines) + "\n"
    for template in src.glob("*.mol"):
        shutil.copy(template, folder)
    (folder / "coords").write_text(coords)
    model = model.replace("start parameters", "start parameters\n    RNGwrite = 1")
    (folder / "model.inp").write_text(model)
    rules = [line.strip() for line in model.splitlines()
             if "->" in line and not line.lstrip().startswith("#")]
    assert len(rules) == {9: 3, 16: 10, 19: 12}[version]
    selected = rules if version == 9 else rules[:4] + rules[10:]
    for edit in ("middle", "active"):
        parts = ["start reactions"]
        for r in reversed(selected):
            parts.append(r)
            if edit == "middle":
                on, off = ("0" if stop == "stop" else "1"), "0"
            else:
                on, off = "1e7", "1e9"
            parts.append("onRate3Dka = " + on)
            if "<->" in r:
                parts.append("offRatekb = " + off)
        (folder / edit).write_text("\n".join(parts + ["end reactions", ""]))


def invoke(where, tag, args):
    with (where / (tag + ".log")).open("w") as log:
        return subprocess.run(args, cwd=where, stdout=log, stderr=log, timeout=45).returncode


def rows(folder, key):
    with (folder / key).open() as f:
        return list(csv.reader(f))


def compare(a, b, keys=outputs):
    return next((k for k in keys if (a/k).read_bytes() != (b/k).read_bytes()), "ok")


def returned(folder, source, step, seed):
    back = folder / ("back" + str(step))
    back.mkdir()
    for file in ("restart.dat", "rng_state"):
        shutil.copy(folder / source / file, back)
    status = invoke(back, "cpp", [cpp, "-r", "restart.dat", "-s", seed])
    if status:
        return f"exit-{status}"
    ref = folder / "direct"
    for key in outputs[:2]:
        saved = rows(ref, key)
        if not (back/"DATA"/key).is_file():
            # C++ skips the entire file on an unlabeled continuation.
            if (key == "observables_time.dat" and not saved and
                    "observelabel" not in (folder/"model.inp").read_text().lower()):
                continue
            return "missing-" + key
        cpp_rows = rows(back/"DATA", key)
        if key == "copy_numbers_time.dat":
            if cpp_rows[:1] != saved[:1]:
                return "header"
            expected = saved[step:]
            cpp_rows = cpp_rows[1:]
        else:
            expected = saved[step+1:]
        if cpp_rows not in (expected, expected + expected[-1:]):
            return key
    actual = (back/"DATA/trajectory.xyz").read_bytes().splitlines()
    series = (ref/"trajectory.xyz").read_bytes().splitlines()
    frame = int(series[0]) + 2
    assert len(series) == frame * 10
    expected = series[step*frame:]
    if actual not in (expected, expected + expected[-frame:]):
        return "trajectory"
    if (back/"DATA/final_coords.xyz").read_bytes() != (ref/"final_coords.xyz").read_bytes():
        return "final"
    for i in range(step+1, 11):
        state = f"RESTARTS/rng_state{i}"
        if (back/state).read_bytes()[:4996] != (ref/state).read_bytes()[:4996]:
            return "rng-" + str(i)
    return "ok"


def run(version, name, seed):
    folder = root / f"{name}-{seed}"
    prepare(folder, version, name)
    args = ["-f", "model.inp"]
    initial = ["-s", seed, "-c", "coords"]

    def solve(tag, source, prefix, end, serial=False):
        cmd = [rust, *args, "--serial-neighbors", "--until", str(end), "--export-cpp", "--out", tag]
        for edit in ("middle", "active")[:prefix]:
            cmd.extend(["-a", edit])
        if source is None:
            cmd.extend(initial)
        elif source == "cpp":
            cmd.extend(["--import-cpp", "RESTARTS/restart1.dat", "--cpp-rng", "RESTARTS/rng_state1"])
        elif serial:
            cmd.extend(["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state"])
        else:
            cmd.extend(["-r", source+"/restart.rsdat"])
        rc = invoke(folder, tag, cmd)
        assert rc == 0 or source == "cpp", (folder, tag, rc)
        return rc

    solve("parent", None, 0, 1)
    solve("direct", "parent", 2, 10)
    solve("one", "parent", 1, 1)
    solve("two", "one", 2, 1)
    solve("cut", "two", 2, 4)
    solve("tail", "cut", 2, 10)
    direct = folder / "direct"
    assert (folder/"tail/restart.rsdat").read_bytes() == (direct/"restart.rsdat").read_bytes()
    for stage in ("parent", "one", "two"):
        solve("n"+stage, stage, 2, 10)
        assert compare(direct, folder/("n"+stage), native_outputs) == "ok"
        solve("s"+stage, stage, 2, 10, True)
        assert compare(direct, folder/("s"+stage)) == "ok", (name, seed, stage)
    solve("scut", "cut", 2, 10, True)
    assert compare(folder/"tail", folder/"scut") == "ok"
    layouts = [(folder/tag/"restart.rsdat").read_text().split()[1]
               for tag in ("parent", "one", "two", "cut", "direct")]
    assert layouts[0] == layouts[3] == layouts[4] == str(version)
    assert layouts[1] == layouts[2] and layouts[1] in ("49", str(version))
    rc = invoke(folder, "cpp", [cpp, *args, *initial])
    if rc:
        incoming = "exit-" + str(rc)
    elif solve("incoming", "cpp", 2, 10):
        incoming = "import"
    else:
        incoming = compare(direct, folder/"incoming")
    back = returned(folder, "two", 1, seed), returned(folder, "cut", 4, seed)
    counts = rows(direct, outputs[0])
    assert len(counts) == 11
    if version == 19:
        assert all(sum(int(r[k]) for k in (1,2,14)) == 1 for r in counts[1:])
        assert [int(r[2]) for r in counts[1:]] == sorted(int(r[2]) for r in counts[1:])
    return [*layouts, 4, 4, incoming, *back, *(sha256((direct/k).read_bytes()).hexdigest() for k in outputs)]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"explicit_rates.tsv").open("w") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow("version name seed edit parent middle active cut final native serial incoming first later counts labels xyz last rng".split())
        for version, names in cases.items():
            for name, seed in product(names, ("123", "17")):
                print(version, name, seed, stop, flush=True)
                result = run(version, name, seed)
                w.writerow([version, name, seed, stop, *result])
                f.flush()
                print(*result[:10], flush=True)
