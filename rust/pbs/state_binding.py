"""Compare binding on stateful two-site bodies and check product ordering."""
import csv
import os
import re
from pathlib import Path
import subprocess
from itertools import product
from site_switch import cpp, rust, root, exchange

base=Path("rust/tests/fixtures/sites/homoTrimer-cycle.inp")
template=Path("sample_inputs/VALIDATE_SUITE/homoTrimer/A.mol").read_text()
header,reactions=base.read_text().split("start reactions")
header=header.replace("start parameters","start parameters\n    RNGwrite = 1")
body=reactions.split("end reactions")[0]
before=os.getenv("SWITCH_BEFORE_PAIR")=="1"
checkpoint=int(os.getenv("RELEASE_SPLIT","3"))
assert checkpoint in (1,3)
observe=os.getenv("SUITE")=="assembly_observables"
returning=os.getenv("SWITCH_TO_FIRST")=="1"
assert not returning or observe
assert observe or os.getenv("SUITE")=="state_release" or (not before and checkpoint==3)


def binding(state, guard):
    aux="" if guard=="absent" else ",q~"+guard
    return (body.replace("A(c)",f"A(c~{state}{aux})").replace("A(c!1)",f"A(c~{state}!1{aux})")
            .replace("A(q)","A(q~U)").replace("A(q!1)","A(q~U!1)"))


def sample(d,scheme,site):
    def rows(folder):
        path=d/folder/"observables_time.dat"
        if not path.is_file():
            return []
        with path.open() as f:
            return list(csv.reader(f))
    with (d/"rs/copy_numbers_time.dat").open() as f:
        _,*counts=csv.reader(f)
    switch=2*int(returning and (scheme!="shared" or before))
    columns={"bond":["bound"],"single":["changed"],"shared":["changed"],
             "distinct":["bound","changed"]}[scheme]
    expected=[["Time (s)",*columns]]
    for step,line in enumerate(counts):
        if step==0:
            if len(columns)==1:
                expected.append([line[0],"0"])
            continue
        bound=int(line[-1])
        changed=int(line[1+2*int(site=="q")+int(not returning)])+switch
        values={"bound":bound,"changed":changed+bound*int(scheme=="shared")}
        expected.append([line[0],*(str(values[k]) for k in columns)])
    def same(folder):
        actual=rows(folder)
        if folder in ("rs","DATA"):
            target=expected
        else:
            start=checkpoint+int(len(columns)==1)
            target=[expected[0],*expected[start:]]
            if folder=="back/DATA":
                target=target[2:]
        return int(actual==target or actual==target+[target[-1]])
    return [same(name) for name in ("rs","DATA","native","import","back/DATA")]


def prepare(d,state,guard,order,mode,switch=None,scheme="",before=False,returning=False):
    d.mkdir()
    (d/"A.mol").write_text(template+"\nstate = c~U~P\nstate = q~U~P\n")
    text=header.replace("A : 2",f"A : 2(c~{state},q~U)")+"start reactions\n"
    text+="\n".join(binding(s,guard) for s in order)+"\nend reactions\n"
    if mode=="held":
        text=text.replace("offRatekb = 1000000000.0","offRatekb = 0")
    if switch:
        site,rate=switch
        text=header.replace("A : 2","A : 2(c~U,q~U)")+"start reactions\n"
        pair=binding("U","absent")
        if order=="reverse":
            pair=pair.replace("A(c~U) + A(q~U) <-> A(c~U!1).A(q~U!1)",
                              "A(q~U) + A(c~U) <-> A(q~U!1).A(c~U!1)")
            pair=pair.replace("2.664786,2.493340,0.333380,-0.238772","2.493340,2.664786,-0.238772,0.333380")
        if mode=="free":
            pair=pair.replace("offRatekb = 1000000000.0","offRatekb = 0")
        else:
            pair=pair.replace("offRatekb = 1000000000.0","offRatekb = 0\n    kcat = 1e10\n    coupledRxnLabel = activate")
        change=f"\n    A({site}~U) -> A({site}~P)\n    rate = {rate}\n"
        if mode!="free":
            change+="    rxnLabel = activate\n"
        if scheme:
            if returning:
                text=text.replace("~U","~P")
                pair=pair.replace("~U","~P")
                change=change.replace("~U) -> A("+site+"~P)", "~P) -> A("+site+"~U)")
            if scheme!="single":
                pair+="    observeLabel = "+("changed" if scheme=="shared" else "bound")+"\n"
            if scheme!="bond":
                change+="    observeLabel = changed\n"
        text+=change+pair if before else pair+change
        text+="end reactions\n"
    (d/"model.inp").write_text(text)
    (d/"coords").write_text(base.with_suffix(".txt").read_text())


def run(state, guard, order, mode, switch=None,scheme=""):
    d=root/f"{scheme+'-' if scheme else ''}{state}-{guard}-{order}-{mode}"
    prepare(d,state,guard,order,mode,switch,scheme,before,returning)
    def invoke(name, command):
        with (d/(name+".log")).open("w") as log:
            return subprocess.run(command,cwd=d,stdout=log,stderr=log,timeout=45).returncode==0
    start=["-s","123","-c","coords"]
    options=["-f","model.inp"]
    args=[rust,*options,"--serial-neighbors"]
    if not invoke("cpp",[cpp,*options,*start]):
        return ["cpp-failed"]
    if not invoke("rust",[*args,*start,"--out","rs"]):
        return ["rust-failed"]
    split=exchange(d,123,("-c","coords"),("--serial-neighbors",),step=checkpoint)
    def rows(name):
        with (d/name/"copy_numbers_time.dat").open() as f:
            labels,*values=csv.reader(f)
        return labels,[list(map(int,r[1:])) for r in values[:11]]
    a,p=rows("DATA")
    b,q=rows("rs")
    assert len(q)==11 and len(b)==(6 if switch else 7)
    assert all(sum(r[:2])+sum(r[4:])==sum(r[2:4])+sum(r[4:])==2 for r in q)
    if not switch:
        assert q[1][4:]==[int(s==state and guard!="P") for s in order]
    def frame(name):
        return (d/name/"trajectory.xyz").read_bytes().splitlines()[:88]
    x,y=frame("DATA"),frame("rs")
    assert len(x)==len(y)==88
    same=[int(a==b),int(p==q),int(x==y),int(all(
        (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]==(d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]
        for i in range(1,11)))]
    if switch:
        site,rate=switch
        if mode=="catalytic" and rate=="0":
            def interfaces(step):
                text=(d/f"RESTARTS/restart{step}.dat").read_text()
                part=text.split("#All Molecules and coordinates")[1].split("#All Complexes")[0]
                rows=re.findall(r"^\d+ [01] 0 [01] ([UP]) ([01])\s*$",part,re.MULTILINE)
                assert len(rows)==4
                return rows
            # The selected molecule must be the one that used this site.
            # A total of one modified molecule cannot distinguish the two.
            expected=[int(bound=="1" and "cq"[i%2]==site) for i,(_,bound) in enumerate(interfaces(1))]
            assert sum(expected)==1
            assert invoke("released",[*args,*start,"--until","2","--out","released"])
            native=(d/"released/restart.rsdat").read_text().splitlines()[3:5]
            assert [int(int(x)!=int(returning)) for line in native for x in line.split()[-2:]]==expected
            assert [int(label==("U" if returning else "P")) for label,_ in interfaces(2)]==expected
        changed=(1 if site=="c" else 3)-int(returning)
        first=lambda values:next((i for i,r in enumerate(values) if r[changed]),"-")
        obs=sample(d,scheme,site) if observe else []
        return ["same" if all(same+obs) and split==[1,1,1] else "different",*same,*split,first(p),first(q),max(r[-1] for r in q),*obs]
    return ["same" if all(same) and split==[1,1,1] else "different",*same,*split,*q[1][4:]]


if __name__=="__main__":
    if observe:
        with (root/"assembly_observables.tsv").open("w") as f:
            w=csv.writer(f,delimiter="\t",lineterminator="\n")
            w.writerow(("scheme site rate order mode result labels counts xyz rng native from_cpp to_cpp "
                        "cpp_change rs_change peak rs_obs cpp_obs native_obs import_obs return_obs").split())
            passed=0
            for scheme,*item in product(("single","distinct","shared","bond"),"cq",("0","1e6","1e10"),
                                        ("forward","reverse"),("free","catalytic")):
                row=run(*item,item[:2],scheme)
                print(scheme,*item,*row,flush=True)
                w.writerow([scheme,*item,*row])
                f.flush()
                passed+=row[0]=="same"
            assert passed==96,passed
        raise SystemExit

    if os.getenv("SUITE")=="state_release":
        with (root/"state_release.tsv").open("w") as f:
            w=csv.writer(f,delimiter="\t",lineterminator="\n")
            w.writerow("site rate order mode result labels counts xyz rng native from_cpp to_cpp cpp_change rs_change peak".split())
            passed=0
            for item in product("cq",("0","1e6","1e10"),("forward","reverse"),("free","catalytic")):
                row=run(*item,item[:2])
                print(*item,*row)
                w.writerow([*item,*row])
                f.flush()
                passed+=row[0]=="same"
            assert passed==24,passed
        raise SystemExit

    with (root/"state_binding.tsv").open("w") as f:
        w=csv.writer(f,delimiter="\t",lineterminator="\n")
        w.writerow("state guard order mode result labels counts xyz rng native from_cpp to_cpp first second".split())
        passed=0
        for item in product("UP",("absent","U","P"),("UP","PU"),("held","cycle")):
            row=run(*item)
            print(*item,*row)
            w.writerow([*item,*row])
            f.flush()
            passed+=row[0]=="same"
        assert passed==24,passed
