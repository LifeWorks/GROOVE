"""Check first-join history, including records whose loss did not change the final pose."""
import csv
from hashlib import sha256
from itertools import product
import math
from pathlib import Path
import re
import sys

here = Path(__file__).resolve().parent
initial = "895fc278ac5d603b05717b6968ae264d096763c3"
gated = "80a4da624f540af13eac726bdbdaca5707586108"
probe = "02dd66fda396db7bf40011c2633fe0cb11b80343"
solver = "3e958356a992cd8650f1a5c4f965477206dd070e"
widths = dict(two=2,three=3,mixed=2,all=7,state=4)
survivals = {"1":0.9999690269413557,"100":0.9972334179681708,
             "1e4":0.9765832141676672,"1e7":0.9747027417712950}
hashes = {
    "conditional_before": "5f70e4709bae8ac4ed0acdcfa869cfd58db8964a97930d2aee42473b4ea1f183",
    "conditional": "ad975cac5348a47a23496295a1476259c20420d0c37106a84d3706a27f15e69e",
    "unconditional_before": "01558a6065008e66c52a73967489d53157655a18a212a57f6725a6091ca5e605",
    "unconditional": "3e1ce020f632a892ecab0858e6a32aa376115c2fd38fe893a68866eec27a8823",
}


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def check(name):
    p = here/(name+".tsv")
    assert digest(p)==hashes[name]
    with p.open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    free = name.startswith("unconditional")
    old = name.endswith("_before")
    missing = set(product(("box","sphere"),widths,["123","17"] if free else ["123","17","1","832"],
                          survivals if free else [None]))
    for r in rows:
        key = (r["boundary"],r["case"],r["seed"],r.get("rate"))
        missing.remove(key)
        joined = key[2]=="123"
        lost = old and joined and (free or key[:2]!=("box","two"))
        changed = lost and (not free or key[3] in ("1e4","1e7"))
        if free:
            if old:
                assert r["input_rate"]==r["rate"]
            assert r["survivor"]==("missing" if lost else "match" if joined else "skip")
        assert r["cpp_bonds"]==("01111111111" if joined else "00000000000")
        assert r["rust_bonds"]==("01233333333" if changed else r["cpp_bonds"])
        assert r["labels"]==r["native"]==r["from_cpp"]==r["to_cpp"]=="1"
        assert r["counts"]==r["xyz"]==r["rng"]==("2" if changed else "-")
        assert r["result"]==("different" if lost else "same")
    assert not missing
    print(name, sum(r["result"]=="same" for r in rows),"/",len(rows))
    return rows


def job(root, n, revision, count=0, status=0):
    d = root/f"{n}.bcm11"
    log = (d/"job.log").read_text()
    assert log.startswith("Testing "+revision+"\n") and log.endswith(f"exit={status}\n"),n
    if count:
        assert sum(map(int,re.findall(r"^test result: ok\. (\d+) passed",log,re.M)))==count,n
    return d


def contact(f, n):
    block = f.read_text().split("#All Molecules and coordinates")[1].splitlines()
    assert block[6].split()==["1","0"]
    start = 10+2*n
    channels = [line.split()[1:] for line in block[start:start+6]]
    return next((list(map(float,row[3:])) for row in zip(*channels) if row[:3]==("2","1","0")),None)


def verify(root,tables):
    for n, rev, serial in [(317488,gated,640),(317497,solver,641)]:
        job(root,n,rev,serial)
        job(root,n+1,rev,serial-89)
    for n,rev,file,want in [
        (317490,gated,"wide_rates","6f1f2f9c4d7fe5b80e3a97954bbf9f20b4a02ee5bef0f6f4346df6cc2d2a8f5a"),
        (317501,solver,"state_competition","6253f03369bc290b3744f22ce3b4149b92d0a23cbbbb054cb2f4ad51682fc67b")]:
        assert digest(job(root,n,rev)/(file+".tsv"))==want
    for start,rev in [(317491,gated),(317499,solver)]:
        assert digest(job(root,start,rev)/"wide_add.tsv")=="bc596280708ec8619b686c744a71dcf6a1971c7eb1ebc0e7ad70b72da1283658"
        assert digest(job(root,start+1,rev)/"wide_sphere_add.tsv")=="50aecb670cb15d9c6839dc8c0b5c84a182a64eae21d19cc20339f0476d6d2d0f"
    for n,rev,name in [(317479,initial,"conditional_before"),(317487,gated,"conditional"),
                       (317494,probe,"unconditional_before"),(317495,solver,"unconditional"),
                       (317496,solver,"conditional")]:
        old = name.endswith("_before")
        free = name.startswith("unconditional")
        d = job(root,n,rev,status=int(old))
        assert digest(d/"cpp")=="cd8c5542146856514bd64d279b74ceb2fddbfb363d1f6f29778774cbfbd9fad4"
        assert digest(d/"sphere")=="c089ecc250bc2f00c0351c821a3812022d115031e61c8ee542798af1347faa1b"
        table = d/("join_history.tsv" if free else "conditional_join.tsv")
        if n==317494:
            assert digest(table)=="61dacd5abffe225cf4b80c44fcf9efcfd23523b545ecac98eeee7b0fb620f73c"
            assert table.read_bytes().replace(b"seed\tresult",b"seed\tinput_rate\tresult",1)==(here/(name+".tsv")).read_bytes()
        else:
            assert digest(table)==hashes[name]
        for r in tables[name]:
            path = d/"-".join([r["boundary"],r["case"],r["seed"]]+([r["rate"]] if free else []))
            if r["seed"]=="123":
                for file in ("RESTARTS/restart1.dat", "split/restart.dat"):
                    actual = contact(path/file,widths[r["case"]])
                    if file.startswith("split") and r["result"]=="different":
                        assert actual is None
                    else:
                        expected = [1.,survivals[r.get("rate","1")],7.893832966487952]
                        assert actual and all(math.isclose(x,y,rel_tol=1e-9) for x,y in zip(actual,expected)), (path,file,actual)
            if rev!=solver:
                continue
            assert digest(path/"rs/restart.rsdat")==digest(path/"native/restart.rsdat")
            for folder in ("DATA","import","back/DATA"):
                assert digest(path/folder/"final_coords.xyz")==digest(path/"rs/final_coords.xyz")
            for t in range(1,11):
                f = f"RESTARTS/rng_state{t}"
                value = (path/"rs"/f).read_bytes()[:4996]
                assert len(value)==4996
                for folder in (["."] if t==1 else [".","import","back","native"]):
                    assert (path/folder/f).read_bytes()[:4996]==value
    print("120 trajectories, 360 continuations and the original surviving and missing contact records verified")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    tables = {name:check(name) for name in hashes}
    if len(sys.argv)>1:
        verify(Path(sys.argv[1]),tables)
