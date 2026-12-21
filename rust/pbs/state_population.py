"""State changes with a whole-body source or sink in a box."""
import csv
import shutil
from itertools import product
from pathlib import Path
import subprocess
from site_switch import cpp, rust, root, exchange

base=Path("rust/tests/fixtures/sites/homoTrimer-cycle.inp")
template=Path("sample_inputs/VALIDATE_SUITE/homoTrimer/A.mol").read_text()
model=base.read_text().replace("start parameters","start parameters\n    RNGwrite = 1")
model=model.replace("A : 2","A : 2(c~U,q~U)").replace("A(c)","A(c~U)").replace("A(c!1)","A(c~U!1)")
model=model.replace("A(q)","A(q~U)").replace("A(q!1)","A(q~U!1)")
changes={"birthU":"0 -> A(c~U,q~U)\n    rate = 0.2",
         "birthP":"0 -> A(c~P,q~U)\n    rate = 0.2",
         "loss":"A(c~U,q~U) -> 0\n    rate = 2e5"}

def run(mode,seed,rate):
    d=root/f"{mode}-{seed}-{rate}"
    d.mkdir()
    (d/"A.mol").write_text(template+"\nstate = c~U~P\nstate = q~U~P\n")
    body=f"    A(c~U) -> A(c~P)\n    rate = {rate}\n    {changes[mode]}\nend reactions"
    (d/"model.inp").write_text(model.replace("end reactions",body))
    (d/"coords").write_text(base.with_suffix(".txt").read_text())
    def invoke(name, cmd):
        with (d/(name+".log")).open("w") as log:
            return subprocess.run(cmd,cwd=d,stdout=log,stderr=log,timeout=30).returncode==0
    start=["-s",str(seed),"-c","coords"]
    args=[rust,"-f","model.inp","--serial-neighbors"]
    assert invoke("run",[*args,*start,"--out","rs"])
    assert invoke("first",[*args,*start,"--until","3","--out","first"])
    assert invoke("last",[*args,"-r","first/restart.rsdat","--out","last"])
    assert (d/"rs/restart.rsdat").read_bytes()==(d/"last/restart.rsdat").read_bytes()
    def counts(where):
        with (d/where/"copy_numbers_time.dat").open() as f:
            header,*rows=csv.reader(f)
        return header,[list(map(int,r[1:])) for r in rows[:11]]
    a,rs=counts("rs")
    assert len(rs)==11 and all(len(r)==5 and sum(r[:2])==sum(r[2:4]) for r in rs)
    populations=[sum(r[:2])+r[4] for r in rs]
    assert populations[0]==2 and populations==sorted(populations,reverse=mode=="loss")
    summary=[1,populations[-1],rs[-1][1],sum(r[4] for r in rs)]
    if not invoke("cpp",[cpp,"-f","model.inp",*start]):
        return [*summary,"failed","-","-","-"]
    split = exchange(d, seed, ("-c", "coords"), ("--serial-neighbors",))
    if mode == "loss" and seed == 832:
        assert split[1] == 0 and "requires RX1" in (d/"import.log").read_text()
    early = d/"early"
    early.mkdir()
    for name in ("coords","model.inp","A.mol"):
        shutil.copy(d/name,early)
    for name in ("RESTARTS","rs"):
        (early/name).symlink_to(d/name, target_is_directory=True)
    initial = exchange(early, seed, ("-c", "coords"), ("--serial-neighbors",), step=1)
    transfers.writerow([mode, seed, rate, *initial, *split])
    b,cc=counts("DATA")
    def divergence(control,actual):
        return next((i for i,(v,w) in enumerate(zip(control,actual)) if v!=w),"-" if len(control)==len(actual) else min(len(control),len(actual)))
    def rng(where):
        return [(d/where/f"RESTARTS/rng_state{i}").read_bytes()[:4996] for i in range(1,11)]
    return [*summary,int(a==b),divergence(cc,rs),divergence(rng("."),rng("rs")),int((d/"DATA/final_coords.xyz").read_bytes()==(d/"rs/final_coords.xyz").read_bytes())]

with (root/"state_population.tsv").open("w") as file, (root/"state_exchange.tsv").open("w") as output:
    transfers=csv.writer(output,delimiter="\t",lineterminator="\n")
    transfers.writerow("mode seed rate native1 from_cpp1 to_cpp1 native3 from_cpp3 to_cpp3".split())
    w=csv.writer(file,delimiter="\t",lineterminator="\n")
    w.writerow("mode seed rate native final active bonds header counts_diff rng_index xyz".split())
    for case in product(changes,(1,17,123,832),("0","1e6")):
        result=run(*case)
        w.writerow([*case,*result])
        file.flush()
        print(*case,*result)
