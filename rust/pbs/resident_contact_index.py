"""Replay 9vs step nine with each reader-side input isolated."""
import csv
from hashlib import sha256
from itertools import product
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile

from point_mixed_exchange import frame, compare, RUN

app = Path(sys.argv[2])
assert sys.argv[3:] in ([],["--diagnostic"])
diagnostic = bool(sys.argv[3:])
base = Path("rust/reports/9vs")


def proposal(raw, index, partners, rate):
    rows = raw.splitlines(keepends=True)
    pos = next(i for i,x in enumerate(rows) if x.strip() == b"2 C")
    assert rows[pos+13].split() == [b"3",b"\x00"]
    assert rows[pos+14].split() == [b"1",b"1"]
    if partners:
        rows[pos+14] = b"2 1 2\n"
    reaction = next(i for i,x in enumerate(rows) if x.strip() == b"1 byC twoStates")
    assert int(rows[reaction+1].split()[1]) == index
    assert float(rows[reaction+26]) == 1e6
    reverse = next(i for i,x in enumerate(rows) if x.strip() == b"1 byC")
    assert float(rows[reverse+20]) == 988.19
    if rate:
        rows[reaction+26] = rows[reverse+20]
    return b"".join(rows)


def evidence(output, case, z):
    folder = RUN/case
    folder.mkdir()
    def source(name):
        return z.read(case+"/"+name)
    controls = []
    for k in ("rust","stock"):
        path = folder/k
        path.mkdir()
        (path/"restart.dat").write_bytes(source(k+".dat"))
        (path/"rng_state").write_bytes(source(k+".rng"))
        controls.append(frame(path))
    for index, partners, rate in product((0,1),repeat=3):
        path = folder/f"{index}-{partners}-{rate}"
        path.mkdir()
        original = source("changed.dat" if index else "restart.dat")
        changed = proposal(original,index,partners,rate)
        assert (original==changed) == (not partners and not rate)
        (path/"restart.dat").write_bytes(changed)
        (path/"rng_state").write_bytes(source("rng_state"))
        with (path/"return.log").open("wb") as f:
            subprocess.run([app,"-r","restart.dat","-s","1"],cwd=path,stdout=f,stderr=f,check=True,timeout=40)
        state = frame(path/"RESTARTS",10)
        record = [case,index,partners,rate,sha256(changed).hexdigest(),state[2]["byC"]]
        for ref in controls:
            bits,err = compare(state,ref)
            record.extend(["".join(map(str,bits)),err])
        if not diagnostic and not partners and not rate:
            assert record[-2] == "11111"
        output.writerow(record)
    print(case,"8 variants")


with (base/"plane.tsv").open() as stream:
    names = [r["case"] for r in csv.DictReader(stream,delimiter="\t") if not r["case"].endswith("paused")]
assert len(names)==4
with ZipFile(base/"plane.zip") as z, (RUN/"index.tsv").open("w") as f:
    w = csv.writer(f,delimiter="\t",lineterminator="\n")
    w.writerow("case reverse partner equal_rate digest byC rust rust_nm stock stock_nm".split())
    for name in names:
        evidence(w,name,z)
        f.flush()
