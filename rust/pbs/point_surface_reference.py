"""Capture bimolecular changes when one or both participants diffuse in a plane."""
import csv
import gzip
import itertools
import re
import subprocess
import sys
import tarfile

from point_mixed_reference import ARCHIVE, ROOT, CONTROL, add

PLANES = {"sheet": "AB", "catalyst": "A", "substrate": "B"}
KINDS = ("forward", "reverse", "mirror", "before", "after")


def prepare(src, folder, face, kind, seed):
    def original(name):
        return src.extractfile(f"box-reverse-{seed}/nominal/{name}").read().decode()
    text, rest = original("parms.inp").split("start reactions\n")
    block, end = rest.split("end reactions")
    if kind == "forward":
        block = block.replace("<->", "->").replace("    offRatekb = 99.15\n", "")
    if kind == "mirror":
        for state in "UP":
            block = block.replace(f"A(s) + B(s~{state})", f"B(s~{state}) + A(s)")
    free = "    B(s~P) -> B(s~U)\n    rate = 1000000\n    observeLabel = down\n\n"
    if kind == "before":
        block = free + block
    if kind == "after":
        block += free
    (folder/"parms.inp").write_text(text+"start reactions\n"+block+"end reactions"+end)
    lines = []
    for i, label in enumerate("AB", 1):
        mol = original(label+".mol")
        height = -48.8
        if label in PLANES[face]:
            mol = mol.replace("D = [10,10,10]", "isLipid = true\nD = [2,2,0]")
            mol = mol.replace("Dr = [0.1,0.1,0.1]", "Dr = [0,0,0]")
            assert "isLipid" in mol and "Dr = [0,0,0]" in mol
            height = -50.
        (folder/(label+".mol")).write_text(mol)
        x = (1. if face=="sheet" else .8) * (-1 if label=="A" else 1)
        lines.append(f"ATOM  {i:5} COM    {label} {i:5}    {x:8.3f}{0.:8.3f}{height:8.3f}\n")
    (folder/"initial.txt").write_text("".join(lines))


def capture(src, dest, out, face, kind, seed, seconds):
    case = f"box-{face}{kind}-{seed}"
    folder = ROOT/case
    folder.mkdir()
    prepare(src, folder, face, kind, seed)
    for name in ["parms.inp", "initial.txt", "A.mol", "B.mol"]:
        add(dest, case, name, (folder/name).read_bytes())
    with (folder/"run.log").open("w") as log:
        try:
            status = subprocess.run([CONTROL/"cpp", "-f", "parms.inp", "-c", "initial.txt", "-s", str(seed)],
                                    cwd=folder, stdout=log, stderr=log, timeout=seconds).returncode
        except subprocess.TimeoutExpired:
            status = "timeout"
    steps = 0
    for step in range(1, 11):
        path = folder/f"RESTARTS/restart{step}.dat"
        if not path.exists():
            break
        data = path.read_bytes()
        rng = (folder/f"RESTARTS/rng_state{step}").read_bytes()
        assert len(rng) == 5000 and int(re.search(rb"currItr\s*=\s*(\d+)", data)[1]) == step
        labels = data.split(b"#Observables")[1].split(b"#")[0].decode().strip().splitlines()
        assert int(labels[0]) == len(labels)-1
        out.writerow([case, face, kind, step, ",".join(labels[1:]),
                      add(dest, case, path.name, data), add(dest, case, f"rng_state{step}", rng)])
        steps += 1
    print(case, status, steps)
    return case, status, steps


def main():
    faces, kinds, seconds = PLANES, KINDS, 10
    if sys.argv[3] == "9su":
        assert sys.argv[4] in KINDS
        faces, kinds, seconds = ["sheet"], [sys.argv[4]], 240
    else:
        assert sys.argv[3] == "9st"
    with tarfile.open(ARCHIVE) as src, (ROOT/"archive.tsv").open("x") as records, \
            (ROOT/"status.tsv").open("x") as states, (ROOT/"surface.tar.gz").open("xb") as file, \
            gzip.GzipFile(fileobj=file, mode="wb", mtime=0) as z, tarfile.open(fileobj=z,mode="w|") as dest:
        out = csv.writer(records, delimiter="\t", lineterminator="\n")
        out.writerow("case face kind step labels text gsl".split())
        jobs = csv.writer(states, delimiter="\t", lineterminator="\n")
        jobs.writerow(["case", "exit", "steps"])
        passed = 0
        for face, kind, seed in itertools.product(faces, kinds, range(1, 5)):
            result = capture(src, dest, out, face, kind, seed, seconds)
            jobs.writerow(result)
            states.flush()
            records.flush()
            passed += int(result[1:] == (0, 10))
    assert passed == 4 * len(faces) * len(kinds), passed


if __name__ == "__main__":
    main()
