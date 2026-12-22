"""Two ordered unary rate edits with native and marked serial continuations."""
import csv
from hashlib import sha256
from itertools import product
import os
from pathlib import Path
import shutil
import subprocess

import compartment_states
import population_rates
from site_switch import cpp, root, rust


def cases(group):
    seeds = (1, 17, 123, 832)
    if group in ("box", "sphere"):
        yield from product((3, 7), (0, 1), ("pulse", "recover", "mix"), seeds)
    elif group in ("switch_pair", "switch_reverse"):
        yield from product(("enter", "exit"), (1, 5), ("first", "second", "both"), seeds)
    else:
        raise ValueError(group)


def edit(path, rules, binding=None):
    rows = [f"    {name}\n    rate = {value}\n" for name, value in rules]
    if binding:
        name, on, off = binding
        rows.append(f"    {name}\n    onRate3Dka = {on}\n    offRatekb = {off}\n")
    path.write_text("start reactions\n"+"".join(rows)+"end reactions\n")


def prepare(d, group, a, b, schedule):
    d.mkdir()
    model = d/"model.inp"
    if group in ("box", "sphere"):
        population_rates.prepare(d, a, b, "both", "retune", group, "")
        text = model.read_text()
        if schedule != "mix":
            text = text.replace("onRate3Dka = 1\n", "onRate3Dka = 0\n")
        for rate, label in (("0.2", "gain"), ("2e5", "loss"), ("1e6", "switch")):
            text = text.replace("rate = "+rate+"\n", "rate = 0\n    observeLabel = "+label+"\n")
        model.write_text(text)
        rows = [s.strip() for s in text.splitlines() if "->" in s and not s.strip().startswith("#")]
        bind, *switch, create, remove = rows
        assert len(switch) == b and create.startswith("0 ->") and remove.endswith("-> 0")
        schedules = {
            "pulse": ((1.5, 0, 0), (0, 1e11, 0)),
            "recover": ((0, 1e11, 0), (1.5, 0, 0)),
            "mix": ((0.15, 2e5, 1e6), (0, 1e5, 1e11)),
        }
        for i, (on, off, free) in enumerate(schedules[schedule]):
            rules = [(remove, off), (create, on)] + [(s, free) for s in switch]
            binding = (bind, 1e7 if i else 100, 1e9 if i else 0) if schedule == "mix" else None
            edit(d/("first", "second")[i], rules if i == 0 else rules[::-1], binding)
        return ["--serial-neighbors"], None
    _, dest = compartment_states.prepare(d, a, "alternate", b, layout=group, switches=True,
                                        scheme="distinct" if group == "switch_pair" else "shared")
    text = model.read_text()
    assert text.count("rate = 1e10") == 2
    model.write_text(text.replace("rate = 1e10", "rate = 0"))
    x = f"{dest}(td1~U) -> {dest}(td1~P)"
    y = f"{dest}(td2~B) -> {dest}(td2~A)"
    first = (int(schedule == "first"), int(schedule == "second"))
    edit(d/"first", [(x, first[0]*1e11), (y, first[1]*1e11)])
    edit(d/"second", [(y, 1e11), (x, 1e11)])
    return [], dest


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def summary(path):
    lines = (path/"restart.rsdat").read_text().splitlines()
    v = int(lines[0].split()[1])
    fields = list(map(int, lines[1].split()))
    assert v == 44
    _, layout, step, n, _, watermark, bonds, *_ = fields
    return layout, step, n, watermark, bonds


def track(d, dest, schedule):
    switched = [0, 0]
    arrival = "-"
    for part in ("base", "middle", "full"):
        with (d/part/"copy_numbers_time.dat").open() as f:
            frame = csv.DictReader(f)
            for i, row in enumerate(frame):
                if i == 0 and part != "base":
                    continue
                step = i + {"base": 0, "middle": 1, "full": 3}[part]
                got = [int(row[f"{dest}({state})"]) for state in ("td1~P", "td2~A")]
                if arrival != "-":
                    for j in range(2):
                        active = step > 3 or (step > 1 and schedule == ("first", "second")[j])
                        if active and not switched[j]:
                            switched[j] = 1
                            break
                if int(row[f"{dest}(td1~U)"])+got[0] == 1 and arrival == "-":
                    arrival = step
                assert got == switched, (d, step, got, switched)
    return arrival, "".join(map(str, switched))


def stock(d, seed):
    back = d/"back"
    back.mkdir()
    for name in ("restart.dat", "rng_state"):
        shutil.copy(d/"cut"/name, back)
    with (back/"run.log").open("w") as f:
        subprocess.run([cpp, "-r", "restart.dat", "-s", str(seed)], cwd=back, check=True,
                       stdout=f, stderr=f, timeout=45)
    def numbers(path):
        with path.open() as f:
            return list(csv.reader(f))
    # Both writers include the column labels and step 3. Only C++ can
    # repeat the terminal sample, including its timestamp (#240).
    expected = numbers(d/"full/copy_numbers_time.dat")
    assert len(expected) == 9 and expected[0][0] == "Time (s)"
    actual = numbers(back/"DATA/copy_numbers_time.dat")
    if len(actual) == len(expected)+1 and actual[-1] == actual[-2]:
        actual.pop()
    exact = digest(back/"DATA/final_coords.xyz") == digest(d/"full/final_coords.xyz")
    rng = all((back/f"RESTARTS/rng_state{i}").read_bytes()[:4996] ==
              (d/f"full/RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(4, 11))
    return [int(actual == expected), int(exact), int(rng)]


def run(d, group, a, b, schedule, seed):
    options, dest = prepare(d, group, a, b, schedule)
    def invoke(name, until, edits, source, serial=False, export=False):
        cmd = [rust, "-f", "model.inp", *options, "--out", name, "--until", str(until)]
        for edit_name in ("first", "second")[:edits]:
            cmd += ["-a", edit_name]
        if source is None:
            cmd += ["-s", str(seed), "-c", "coords"]
        elif serial:
            cmd += ["--import-cpp", source+"/restart.dat", "--cpp-rng", source+"/rng_state"]
            if source == "base":
                cmd += ["--cpp-stage", "0"]
        else:
            cmd += ["-r", source+"/restart.rsdat"]
        if export:
            cmd.append("--export-cpp")
        with (d/(name+".log")).open("w") as f:
            subprocess.run(cmd, cwd=d, stdout=f, stderr=f, timeout=45, check=True)
        return summary(d/name)

    def compare(name, other):
        for filename in ("trajectory.xyz", "final_coords.xyz", "copy_numbers_time.dat",
                         "observables_time.dat", "rng_state"):
            assert digest(d/name/filename) == digest(d/other/filename), (d, name, other, filename)
    base = invoke("base", 1, 0, None, export=True)
    first = invoke("stage", 1, 1, "base", export=True)
    middle = invoke("middle", 3, 1, "stage", export=True)
    invoke("incoming", 3, 1, "base", serial=True)
    invoke("first_read", 3, 1, "stage", serial=True)
    for name in ("incoming", "first_read"):
        compare("middle", name)
    cut = invoke("cut", 3, 2, "middle", export=True)
    assert base[1:] == first[1:] and middle[1:] == cut[1:]
    final = invoke("full", 10, 2, "middle")
    invoke("marked", 10, 2, "cut", serial=True)
    invoke("before", 10, 2, "middle", serial=True)
    for name in ("marked", "before"):
        compare("full", name)
    invoke("staged", 10, 2, "cut")
    invoke("later", 6, 2, "cut", export=True)
    invoke("tail", 10, 2, "later")
    invoke("restored", 10, 2, "later", serial=True)
    compare("restored", "tail")
    expected = digest(d/"full/restart.rsdat")
    for name in ("staged", "tail"):
        assert digest(d/name/"restart.rsdat") == expected
    if dest is None:
        if schedule == "recover":
            assert middle[2] == 0 and final[2] > 0
        if schedule == "pulse":
            assert middle[2] > 2 and final[2] == 0
        extra = ["-", "-", "-", "-", "-"]
    else:
        extra = [*track(d, dest, schedule), *stock(d, seed)]
    return [first[0], cut[0], middle[2], final[2], final[3]-2 if not dest else 0,
            final[3]-final[2], *extra, expected]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("run with assertions enabled")
    group = os.environ["UNARY_GROUP"]
    assert (group.startswith("switch_")) == (os.environ["SUITE"] == "compartment_unary")
    failures = 0
    with (root/"unary_rates.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow(("group shape variant schedule seed first edited middle final births losses "
                      "arrival states cpp_counts cpp_xyz cpp_rng sha256").split())
        for key in cases(group):
            print(group, *key, flush=True)
            folder = root/"-".join(map(str, key))
            result = run(folder, group, *key)
            out.writerow([group, *key, *result])
            f.flush()
            if group.startswith("switch_"):
                failures += result[-4:-1] != [1, 1, 1]
    assert failures == 0, failures
