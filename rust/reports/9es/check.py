"""Check the planar carrier fix and the shared surface and contact baselines."""
from collections import Counter
from itertools import product
from pathlib import Path
from runpy import run_path
import sys

from measure import helpers, here, revision, collect

table,digest = helpers["table"],helpers["digest"]
controls = "d87fbbee9c10e0b47cc7f44a71acd6c1f4f25738"
sys.path.insert(0,str(here.parent/"9eo"))
contacts = run_path(str(here.parent/"9eo/check.py"))


def check():
    manifest = (here/"tables.sha256").read_text().splitlines()
    assert len(manifest)==4
    for line in manifest:
        expected,name = line.split()
        assert digest(here/name)==expected
    rows = table(here/"cycles.tsv")
    prior = table(here.parent/"9er/317670.tsv")
    grid = product(("box","sphere"),("1","4"),("rapid","mixed","held"),("123","61","17","23"))
    assert [(r["case"],r["step"]) for r in rows]==[("-".join(key),i) for key in grid for i in ("1","4","7")]
    assert rows[72:]==prior[72:]
    assert Counter(r["layout"] for r in rows)=={"41":118,"42":26}
    assert [sum(int(r[k]) for r in rows[:72:3]) for k in
            ("captures","releases","rebindings","cpp_events")]==[724,595,488,595]
    assert [(r["case"],r["step"],r["returned"]) for r in rows if r["returned"]!="-"]==[
        ("sphere-4-mixed-123","4","9")]
    for r,p in zip(rows,prior):
        assert all(r[k]==p[k] for k in ("case","step","captures","releases","rebindings","old_final"))
        assert r["own"]==r["incoming"]==r["xyz"]==r["compared"]=="-"
        assert r["cpp_self"]==r["returned"] and r["out_error"]==r["self_error"]
        assert all(float(r[k])==0 for k in ("error","dummy","own_error","own_dummy","in_error",
                   "in_dummy","out_dummy","self_dummy","compared_error","compared_dummy"))
        assert float(r["out_error"])<3.27e-8 if r["case"].startswith("sphere") else float(r["out_error"])==0
    base,stats = contacts["load"]()
    full = table(here/"contacts.tsv")
    planar = table(here/"planar.tsv")
    assert len(full)==32 and len(planar)==16
    for old,now in [(base,full),(full[:16],planar)]:
        for a,b in zip(old,now):
            for key in ("boundary","dx","seed","control","series","after"):
                assert a[key]==b[key]
            case = "-".join(list(b.values())[:3])
            expected = dict.fromkeys(contacts["keys"],"ok")
            if "111" in b["series"]:
                expected["returned"]=expected["back"]="xyz-"+str(contacts["cases"][case][1])
            assert {k:b[k] for k in expected}==expected
            if now is planar:
                assert b["stop"]==b["keep"]=="41"
    print("48 direct, 144 incoming and 144 own serial suffixes match at full precision")
    print("143 printed returns match uninterrupted output, 144 match C++ self restart")
    print("29 of 32 contact cases match across all directions, including 15 of 16 planar")
    return full,planar


def raw(root,full,planar):
    def job(n,rev,code=0):
        path = root/f"{n}.bcm11"
        log = (path/"job.log").read_text().splitlines()
        assert log[0]=="Testing "+rev and log[-1]==f"exit={code}",n
        return path

    assert collect(root)==(here/"cycles.tsv").read_bytes()
    previous = helpers["jobs"][317670]
    all_cases = job(317679,previous,1)
    first = job(317706,controls,1)
    second = job(317708,controls)
    def load(d):
        return table(d/"surface_contacts.tsv")
    assert load(all_cases)==full and load(first)+load(second)==planar
    original = [root/f"{n}.bcm11" for n in contacts["groups"]]
    for rows,runs in [(full,[all_cases]*4),(planar+full[16:],[first,second,all_cases,all_cases])]:
        count = contacts["replay"](rows,runs,original)
        print(count,"recomputed C++ returns,",96-count,"identical archived inputs")
    regression = table(here/"regression.tsv")
    assert len(regression)==15
    for r in regression:
        n = int(r["job"])
        rev = previous if n<317690 else revision if n<317700 else controls
        path = job(n,rev,int(r["exit"]))/(r["table"]+".tsv")
        assert digest(path)==r["sha"]
        current = table(path)
        baseline = table(here.parent/(r["baseline"]+".tsv"))
        assert len(current)==len(baseline)>0
        for a,b in zip(current,baseline):
            assert a.keys()==b.keys()
            for k,v in a.items():
                if k.endswith("_sha") and v!=b[k]:
                    assert len(bytes.fromhex(v))==32
                elif k=="versions":
                    assert len(v.split(","))==len(b[k].split(","))
                else:
                    assert v==b[k],(n,k,v,b[k])
    for n,total in [(317702,677),(317703,586)]:
        log = (job(n,controls)/"job.log").read_text().splitlines()
        assert sum(int(l.split()[3]) for l in log if l.startswith("test result: ok"))==total
    print("15 regression tables, 677 serial checks, 586 functional tests")


if __name__=="__main__":
    rows = check()
    if len(sys.argv)>1:
        raw(Path(sys.argv[1]),*rows)
