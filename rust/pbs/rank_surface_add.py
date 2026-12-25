"""Add three free points and compare their copied counters across changing ranks."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import shutil
import sys
from tempfile import TemporaryDirectory

from domain_coupled import frames
from rank_mixed import transitions
from rank_regions import ROOT, BIN, digest, invoke, merged
from rank_surface_conversions import PLANES, verify

PARTS = ["restart.rsdat", "restart.dat", "rng_state"]


def inputs(src, face, free_first, shared):
    mobile = face == "substrate"
    mol = Path("rust/tests/fixtures/gui/state/B.mol").read_text().replace("Name = B", "Name = C")
    if not mobile:
        mol = mol.replace("D = [10,10,10]", "isLipid = true\nD = [2,2,0]")
        mol = mol.replace("Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]")
    (src/"C.mol").write_text(mol)
    label = "extra" if shared else "returned"
    free = f"C(s~P)->C(s~U)\nrate=1e10\nobserveLabel={label}\n"
    contact = ("A(s)+C(s~U)->A(s)+C(s~P)\nonRate3Dka=988.19\nsigma=2\n"
               "length3Dto2D=10\nobserveLabel=extra\n")
    body = free+contact if free_first else contact+free
    (src/"add.inp").write_text("start parameters\nrestartWrite=1\nend parameters\n"
                               "start molecules\nC : 3 (s~P)\nend molecules\n"
                               f"start reactions\n{body}end reactions\n")
    (src/"slow.inp").write_text("start reactions\nC(s~P)->C(s~U)\nrate=1e6\n"
                                "A(s)+C(s~U)->A(s)+C(s~P)\nonRate3Dka=205\nend reactions\n")


def observe(path, n, face, start, end):
    poses, ph = frames(path, BIN/"nerdss-data", n, start, end, cache=False)
    counts = merged("counts", *(path/f"DATA/copy_numbers_time_{r}.dat" for r in range(n)))
    obs = merged("observables", *(path/f"DATA/observables_time_{r}.dat" for r in range(n)))
    labels = list(csv.DictReader(obs))
    rows = list(csv.reader(counts))[1:]
    assert len(rows) == len(poses) == len(labels)
    data = {}
    planar = PLANES[face] + ("C" if "A" in PLANES[face] else "")
    for step, row, raw in zip(poses, rows, labels):
        state = poses[step]
        assert sorted(state) == list(range(5))
        for i, molecule in enumerate("ABCCC"):
            kind, value, position, bond = state[i]
            assert kind == "ABC".index(molecule) and bond is None and value in (0,1)
            assert position[2] == -50. if molecule in planar else position[2] >= -50.
        b = state[1][1]
        c = sum(state[i][1] for i in (2,3,4))
        assert list(map(int, row[1:])) == [1, 1-b, b, 3-c, c], (path, step, row, state)
        assert abs(float(row[0])-step*1e-7) < 1e-15
        assert abs(float(raw.pop(next(iter(raw))))-step*1e-7) < 1e-15
        values = {k.strip():int(v) for k,v in raw.items()}
        assert values["net"] == b
        checkpoint = path/f"restart-{step}/manifest"
        if step > start or step == end or checkpoint.exists():
            manifest = checkpoint.read_text().splitlines()[0].split()
            assert manifest[0] == "NRDM7" and int(manifest[4]) == n
            assert list(map(int, manifest[-3:])) == [0, 0, 1], (path, step, manifest)
        data[step] = (state, row, values)
    report = path/"transition_matrix_time.dat"
    checked = transitions(report, start, end, "ABC", [0]*(end+1))
    return data, [len(poses),len(checked),ph,digest(counts),digest(obs),sha256(report.read_bytes()).hexdigest()]


def trial(src, face, seed, free_first, shared, out):
    inputs(src, face, free_first, shared)
    invoke(src, "parent", ["-s", str(seed), "-c", "initial.txt", "--export-cpp"], 1)
    text = ["--import-cpp", "parent/restart.dat"]
    add = ["-a", "add.inp"]
    twice = add + ["-a", "slow.inp"]
    initial = invoke(src, "new", ["-r", "parent/restart.rsdat", *add, "--export-cpp"], 4)
    second = invoke(src, "cp", [*text, "--cpp-rng", "parent/rng_state", *add, "--export-cpp"], 4)
    for name in PARTS:
        assert (initial/name).read_bytes() == (second/name).read_bytes(), name
    serial = invoke(src, "serial", ["-r", "new/restart.rsdat", *twice, "--export-cpp"], 10)
    returned = invoke(src, "ct", ["--import-cpp", "cp/restart.dat", "--cpp-rng", "cp/rng_state",
                                  *twice, "--export-cpp"], 10)
    for name in PARTS:
        assert (serial/name).read_bytes() == (returned/name).read_bytes(), name
    reference = {}
    native = ["-s",str(seed),"--import-native","parent/restart.rsdat"]
    cpp = ["-s",str(seed),*text]

    def resume(name,t):
        return ["-r",f"{name}/restart-{t}/manifest"]

    for name, args, start, end, n, workers, balance in [
        ("immediate", native+add, 1, 1, 2, 2, False),
        ("one", native+add, 1, 4, 1, 1, False),
        ("cpp", cpp+add, 1, 4, 4, 1, True),
        ("pause", resume("immediate",1)+add, 1, 2, 2, 2, False),
        ("resume", resume("pause",2)+add, 2, 4, 4, 1, False),
        ("slow", resume("one",4)+twice, 4, 10, 1, 1, False),
        ("balanced", resume("cpp",4)+twice, 4, 10, 4, 1, True),
        ("hybrid", resume("resume",4)+twice, 4, 10, 2, 2, False),
    ]:
        path = invoke(src, name, args, end, n, workers, balance)
        records, details = observe(path, n, face, start, end)
        for step, value in records.items():
            assert reference.setdefault(step,value) == value, (name,step,value,reference[step])
        out.writerow([face, seed, int(free_first), int(shared), name, start, end, n, workers,
                      *details, sha256((serial/"restart.rsdat").read_bytes()).hexdigest()])
    return reference


def main(root, face, stream):
    assert face in PLANES and len(verify(Path("rust/reports/9st"), root)) == 400
    out = csv.writer(stream, delimiter="\t", lineterminator="\n")
    out.writerow(("face seed free_first shared segment start end ranks workers frames reports "
                  "poses counts labels transitions serial").split())
    for seed, free_first in product(range(1,5), (False,True)):
        base = root/f"box-{face}reverse-{seed}"
        for shared in (False,True):
            src = root/f"{seed}-{int(free_first)}-{int(shared)}"
            src.mkdir()
            for name in ("A.mol","B.mol","initial.txt","parms.inp"):
                shutil.copyfile(base/name, src/("model.inp" if name == "parms.inp" else name))
            data = trial(src, face, seed, free_first, shared, out)
            stream.flush()
            if not shared:
                control = data
        for step in range(1,11):
            state, counts, labels = control[step]
            hits = labels["extra"]
            free = labels["returned"] - 3
            assert free >= 0 and hits >= 0
            assert 3+hits-free == int(counts[-1])
            assert free >= 3 if step >= 2 else free == hits == 0
            expected = {"net":labels["net"], "extra":3*int(free_first)+hits+free}
            assert data[step] == (state,counts,expected), (step,data[step],expected)
        print(face, seed, free_first, "complete")


if __name__ == "__main__":
    face = sys.argv[2]
    with TemporaryDirectory(dir="/tmp") as tmp, (ROOT/(face+".tsv")).open("x") as f:
        main(Path(tmp), face, f)
