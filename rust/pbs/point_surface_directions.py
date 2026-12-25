"""Test whether separate one-way contact declarations reproduce the signed implementation."""
import csv
from hashlib import sha256
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

from point_mixed_exchange import RUN, MATCH, compare, frame, run
sys.path.insert(0, "rust/reports/9st")
from check import verify


def split(text):
    start = text.index("    A(s) + B(s~U) <-> A(s) + B(s~P)")
    end = text.index("    excludeVolumeBound = False\n",start)+len("    excludeVolumeBound = False\n")
    block = text[start:end]
    assert block.count("observeLabel = net") == 1 and block.count("offRatekb = 99.15") == 1
    direct = block.replace("<->", "->").replace("    offRatekb = 99.15\n", "")
    up = direct.replace("observeLabel = net", "observeLabel = up")
    back = up.replace("B(s~U) -> A(s) + B(s~P)", "B(s~P) -> A(s) + B(s~U)")
    back = back.replace("observeLabel = up", "observeLabel = back").replace("988.19", "99.15")
    assert "B(s~P) -> A(s) + B(s~U)" in back
    return text[:start]+up+"\n"+back+text[end:]


def signed(state):
    labels = state[2].copy()
    labels["net"] = labels.pop("up") - labels.pop("back")
    return (*state[:2], labels, *state[3:])


def check(folder, case, out, seconds):
    edited = folder/"directions"
    edited.mkdir()
    for name in ("initial.txt","A.mol","B.mol"):
        shutil.copyfile(folder/name, edited/name)
    text = split((folder/"parms.inp").read_text())
    (edited/"parms.inp").write_text(text)
    args = ["-s", case[-1], "-c", "initial.txt"]
    standard = run(folder, folder/"standard", 10, args)/"RESTARTS"
    direct = run(edited, edited/"rust", 10, args)/"RESTARTS"
    with (RUN/(case+".log")).open("w") as log:
        subprocess.run([sys.argv[2], "-f", "parms.inp", *args], check=True, timeout=seconds,
                       cwd=edited, stdout=log, stderr=log)
    ok = 0
    for t in range(1,11):
        a = frame(folder, t)
        b = frame(standard, t)
        c = frame(edited/"RESTARTS", t)
        d = frame(direct, t)
        assert b == signed(d), (case,t)
        old, prior = compare(a,b)
        new, error = compare(c,d)
        out.writerow([case,t,sha256(text.encode()).hexdigest(),*old,prior,*new,error,
                      a[2]["net"], b[2]["net"], c[2]["up"], c[2]["back"], d[2]["up"], d[2]["back"],
                      sha256(c[4]).hexdigest(),sha256(d[4]).hexdigest()])
        ok += int(all(new))
    return ok


def main(root, stream):
    rows = verify(Path("rust/reports/9st"), root)
    kinds = ("reverse", "before", "after")
    if len(sys.argv) == 4:
        kind = sys.argv[3]
        assert kind in kinds
        rows = verify(Path("rust/reports/9su") / kind, root)
        cases = sorted({r["case"] for r in rows})
        assert len(cases) == 4 and len(rows) == 40
        seconds = 540
    else:
        cases = sorted({r["case"] for r in rows if r["kind"] in kinds})
        assert len(sys.argv) == 3 and len(cases) == 24
        seconds = 30
    out = csv.writer(stream, delimiter="\t", lineterminator="\n")
    out.writerow(["case","step","deck",*("old_"+k for k in MATCH),"old_error",*MATCH,"error",
                  "old_net","rust_net","cpp_up","cpp_back","rust_up","rust_back","cpp_gsl","rust_gsl"])
    total = 0
    for case in cases:
        count = check(root/case,case,out,seconds)
        stream.flush()
        total += count
        print(case,count)
    print(total,"of",len(cases)*10)
    assert total == len(cases)*10


if __name__ == "__main__":
    with TemporaryDirectory(dir="/tmp") as tmp, (RUN/"directions.tsv").open("x") as stream:
        main(Path(tmp), stream)
