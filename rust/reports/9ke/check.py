"""Verify the exact #308 correction and all unrounded pose comparisons."""
import csv
from itertools import product
from pathlib import Path
import re

here = Path(__file__).resolve().parent


def read(name):
    with (here/(name+".tsv")).open() as f:
        return list(csv.DictReader(f,delimiter="\t"))


def main():
    jobs,receipts = read("queue"),read("receipts")
    assert len(jobs) == len(receipts) == 8
    for job,status in zip(jobs,receipts):
        assert all(job[k] == status[k] for k in ("job","test","queue"))
        assert (status["state"],status["exit"]) == ("F","0")
        log = (here/(job["job"]+".log.txt")).read_text()
        assert log.startswith("Testing "+job["variables"].split(",")[0].split("=")[1]+"\n")
        assert log.endswith("exit=0\n")
        if job["test"] in ("serial","functional"):
            counts = re.findall(r"test result: ok\. (\d+) passed",log)
            assert sum(map(int,counts)) == (799 if job["test"] == "serial" else 689)

    for old,new in [("9jl","single"),("9jt","distinct"),("9jz","sinks")]:
        assert (here.parent/old/"sphere.tsv").read_bytes() == (here/(new+".tsv")).read_bytes()
    cases = list(product(range(3),("birth","reverse"),(1,17,123,832)))
    before,after = read("../9kc/sphere"),read("sources")
    assert len(before) == len(after) == 72
    key = lambda r:(int(r["target"]),r["mode"],int(r["seed"]))
    changes = [(key(a),k,a[k],b[k]) for a,b in zip(before,after) for k in a if a[k]!=b[k]]
    assert changes == [((1,"birth",1),k,"0","1") for k in ("xyz","to_cpp2","to_cpp6")]
    for prefix,serial in (("before",before),("after",after)):
        expected = [r for r in serial if r["mode"] in ("birth","reverse")]
        assert list(map(key,expected)) == cases and read(prefix+"/serial") == expected
        for r in expected:
            assert r["cpp"] == "0" and r["counts_diff"] == r["rng_diff"] == "-"
            assert all(r[k] == "1" for k in ("native2","native6","from_cpp2","from_cpp6","header"))
            if prefix == "after":
                assert r["xyz"] == r["to_cpp2"] == r["to_cpp6"] == "1"

    old,new = read("before/motion"),read("after/motion")
    assert [(key(r),int(r["step"])) for r in old] == list(product(cases,range(1,11)))
    assert len(new) == len(old)
    for a,b in zip(old,new):
        assert all(a[k] == b[k] for k in ("target","mode","seed","step","live","bonds","points"))
        assert float(b["maximum"]) < 1e-12
    left,right = read("before/probe"),read("after/probe")
    assert len(left) == len(right) == 78
    for a,b in zip(left,right):
        assert all(a[k] == b[k] for k in a if not k.startswith("rust_"))
        if (a["step"],a["id"]) == ("7","13"):
            assert abs(float(a["cpp_x"])-float(a["rust_x"])-1e-9) < 1e-13
        for axis in "xyz":
            assert abs(float(b["cpp_"+axis])-float(b["rust_"+axis])) < 1e-12
    for data in (left,right):
        z = next(r for r in data if (r["step"],r["id"],r["point"]) == ("10","0","2"))
        assert format(float(z["cpp_z"]),".6f") == "6.124611"
        assert format(float(z["rust_z"]),".6f") == ("6.124610" if data is left else "6.124611")
    print("run\tsteps\tpoints\tmaximum_nm\tabove_1e-12")
    for tag,rows in (("before",old),("after",new)):
        values = [float(r["maximum"]) for r in rows]
        print(tag,len(rows),sum(int(r["points"]) for r in rows),max(values),sum(x>1e-12 for x in values),sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    main()
