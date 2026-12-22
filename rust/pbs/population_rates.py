"""Reproduce a pair of rapid rate edits before and after a turnover event."""
import csv
from hashlib import sha256
from itertools import product
import os
import subprocess
from site_switch import root, rust
from wide_states import base, source, template, extras, pair


def prepare(d, width, ordered, mode, schedule, geometry, labelled):
    names = "cqxyzwv"[:width]
    mol = template + "\n" + "\n".join(extras[:width-2]) + "\n"
    text = base
    if geometry == "sphere":
        text = text.replace("WaterBox = [321.47, 321.47, 321.47]",
                            "isSphere = true\n    sphereR = 160")
    if schedule in ("retune", "reopen"):
        text = text.replace("10000000.0", "1")
    if schedule != "released":
        text = text.replace("1000000000.0", "0")
    label = "\n    observeLabel = net" if labelled else ""
    rows = []
    if ordered:
        mol += "".join(f"state = {s}~U~P\n" for s in names)
        whole = ",".join(s+"~U" for s in names)
        text = text.replace("A : 2", f"A : 2({whole})")
        expr = "A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)"
        rows.append(f"A({names[-1]}~U) -> A({names[-1]}~P)\n    rate = 1e6"+label)
    else:
        whole = ",".join(names)
        expr = pair
    if mode != "loss":
        rows.append(f"0 -> A({whole})\n    rate = 0.2"+label)
    if mode != "birth":
        rows.append(f"A({whole}) -> 0\n    rate = 2e5"+label)
    text = text.replace(pair, expr).replace("loopCoopFactor = 1", "loopCoopFactor = 1"+label)
    (d/"model.inp").write_text(text.replace("end reactions", "\n    ".join(rows)+"\nend reactions"))
    (d/"A.mol").write_text(mol)
    (d/"coords").write_bytes(source.with_suffix(".txt").read_bytes())
    for name, on, off in [("weak","100","0"), ("fast","1e7","1e9"), ("stop","0","0"),
                          ("release","0","1e9"), ("macro","100","1e6")]:
        a,b = ("onRate3DMacro","offRateMacro") if name=="macro" else ("onRate3Dka","offRatekb")
        (d/name).write_text(f"start reactions\n    {expr}\n    {a} = {on}\n    {b} = {off}\nend reactions\n")


def snapshot(path):
    lines = (path/"restart.rsdat").read_bytes().splitlines()
    v = int(lines[0].split()[1])
    meta = list(map(int, lines[1].split()))
    assert (v == 44) == bool(labelled)
    if labelled:
        v = meta.pop(1)
    _, step, count, _, next_id, *_ = meta
    ids = [int(line.split()[0]) for line in lines[3:3+count]]
    assert ids == sorted(set(ids)) and all(0 <= i < next_id for i in ids)
    assert count <= next_id and next_id >= 2
    return v, step, next_id, ids


def changes(schedule):
    start = 2 if schedule=="released" else 1
    updates = {"retune": ("weak","fast"), "reopen": ("stop","macro"),
               "release": ("stop","release"), "released": ("stop","fast")}[schedule]
    return start, updates


def run(width, ordered, mode, seed, schedule):
    d = root/f"{width}-{ordered}-{mode}-{seed}-{schedule}"
    d.mkdir()
    prepare(d, width, ordered, mode, schedule, geometry, labelled)
    start, updates = changes(schedule)

    def invoke(name, edits, *args, until=10, export=False):
        cmd = [rust, "-f", "model.inp", "--serial-neighbors"]
        for edit in edits:
            cmd += ["-a", edit]
        if export:
            cmd += ["--export-cpp"]
        with (d/(name+".log")).open("w") as log:
            subprocess.run([*cmd, *args, "--until", str(until), "--out", name],
                           cwd=d, stdout=log, stderr=log, check=True, timeout=45)
        return snapshot(d/name)

    def native(name):
        return ["-r", f"{name}/restart.rsdat"]

    def serial(name):
        return ["--import-cpp", f"{name}/restart.dat", "--cpp-rng", f"{name}/rng_state"]

    def compare(name, expected, step):
        assert snapshot(d/name) == snapshot(d/expected), name
        paths = ["copy_numbers_time.dat", "observables_time.dat", "final_coords.xyz", "trajectory.xyz"]
        paths += [f"RESTARTS/rng_state{i}" for i in range(step+1,11)]
        for path in paths:
            assert (d/name/path).read_bytes() == (d/expected/path).read_bytes(), (name, path)

    initial = invoke("first", (), "-s", str(seed), "-c", "coords", until=start, export=True)
    middle = invoke("middle", updates[:1], *native("first"), until=start, export=True)
    at_cut = invoke("cut", updates, *native("first"), until=start, export=True)
    assert initial[1:] == middle[1:] == at_cut[1:]
    for label in ("middle","cut"):
        text = (d/label/"restart.dat").read_text()
        assert " RX1 " in text and " BR1 " in text
    if schedule!="retune":
        assert 45 not in (middle[0], at_cut[0])
    final = invoke("full", updates, *native("first"))
    expected = (d/"full/restart.rsdat").read_bytes()
    assert final[0] == (24 if ordered and mode!="birth" else 18)
    for label in ("middle", "cut"):
        invoke(label+"_native", updates, *native(label))
        assert expected == (d/(label+"_native")/"restart.rsdat").read_bytes()
    # The original and final tables coincide in this schedule. Keep one
    # negative control per grid with pending contacts at the cut (#234).
    stage = ["--cpp-stage", "0"] if schedule=="released" else []
    if stage and (width,ordered,mode,seed)==(3,0,"loss" if geometry=="box" else "birth",17):
        cmd = [rust, "-f", "model.inp", "--serial-neighbors", "-a", "stop", "-a", "fast",
               *serial("first"), "--out", "ambiguous"]
        with (d/"ambiguous.log").open("w") as log:
            assert subprocess.run(cmd,cwd=d,stdout=log,stderr=log,timeout=45).returncode != 0
        assert "ambiguous rigid rate history" in (d/"ambiguous.log").read_text()
    for label in ("first", "middle", "cut"):
        invoke(label+"_serial", updates, *serial(label), *(stage if label=="first" else []))
        compare(label+"_serial", "full", start)
    invoke("later", updates, *native("cut"), until=5, export=True)
    invoke("resume", updates, *native("later"))
    assert expected == (d/"resume/restart.rsdat").read_bytes()
    invoke("return", updates, *serial("later"))
    compare("return", "resume", 5)
    _, _, new, ids = final
    if mode == "birth":
        assert ids == list(range(new))
    if mode == "loss":
        assert new == 2
    with (d/"full/copy_numbers_time.dat").open() as f:
        _, *values = csv.reader(f)
    bonds = "".join(row[-1] for row in values)
    return [start, initial[0], middle[0], at_cut[0], final[0], new-2, new-len(ids), len(ids),
            bonds, sha256(expected).hexdigest(), 3, 4]


if __name__=="__main__":
    geometry = os.environ["BODY_VOLUME"]
    labelled = os.getenv("BODY_LABELS", "")
    assert geometry in ("box", "sphere") and labelled in ("", "all")
    with (root/"population_rates.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow("geometry labels width ordered mode seed schedule start initial middle edited final births losses live bonds sha256 native serial".split())
        for key in product((3,4,7), (0,1), ("birth","loss","both"), (17,123),
                           ("retune","reopen","release","released")):
            print(geometry, labelled or "none", *key)
            writer.writerow([geometry, labelled or "none", *key, *run(*key)])
            f.flush()
