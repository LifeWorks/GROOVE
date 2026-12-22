"""Check spectator labels during active transmission through the spherical interface."""
import csv
import os
from itertools import product
from pathlib import Path
import subprocess
from site_switch import cpp,rust,root,exchange

templates=Path("sample_inputs/compartment")
src=templates/"clath_compartment.inp"
switches=os.getenv("SUITE")=="compartment_switch"
layout=os.getenv("COMPARTMENT_LAYOUT","first")
reordered=("switch_first","switch_after_transfer","switch_middle","switch_pair","switch_reverse")
assert layout in ("first","only","middle","last","after_switch",*reordered)
assert layout not in ("after_switch",*reordered) or switches
observed=os.getenv("COMPARTMENT_OBSERVE","")
split_at=int(os.getenv("TRANSFER_SPLIT","3"))
assert split_at in (1,2,3,4)
if observed:
    assert observed in ("distinct","shared","overlap")
    assert switches and layout in ("switch_pair","switch_reverse")


def prepare(d,direction,case,gap,layout=layout,switches=switches,scheme=observed):
    entering=direction=="enter"
    origin,destination=("clat","inr") if entering else ("inr","clat")
    for name,old in (("clat","clat"),("inr","clatComp")):
        t=(templates/(old+".mol")).read_text().replace(old,name)
        (d/(name+".mol")).write_text(t+"\nstate = td1~U~P\nstate = td2~B~A\n")
    changes=Path("rust/tests/fixtures/compartment/pair1_held.case").read_text().split("---")[0]
    lines=src.read_text().splitlines()
    for entry in changes.splitlines():
        i,value=entry.split(" ",1)
        lines[int(i)]=value
    model="\n".join(lines).replace("start parameters","start parameters\n    RNGwrite = 1")
    model=model.replace("compartmentSiteRho = 0.02","compartmentSiteRho = 0.09")
    if entering:
        model=model.replace("onRate3Dka = 0.0","onRate3Dka = 10000000",1).replace("offRatekb = 50.0","offRatekb = 0")
    else:
        model=model.replace("offRatekb = 50.0","offRatekb = 10000000")
    initial="td1~P,td2~A" if case=="alternate" else "td1~U,td2~B"
    model=model.replace("inr : 2","inr : 0").replace(origin+" : 0",f"{origin} : 1({initial})")
    if layout!="first":
        header,rows=model.split("start reactions")
        transfer,products=rows.split("### Clathrin reactions inside compartment ###")
        products=products.split("end reactions")[0]
        if layout=="only":
            header=header.replace("overlapSepLimit = 7.0","")
            products=""
        if layout=="middle":
            cut=products.index("    inr(cd3) + inr(cd3)")
            products,transfer=products[:cut],transfer+products[cut:]
        model=header+"start reactions"+products+transfer+"end reactions"
    if switches:
        change=f"{destination}(td1~U) -> {destination}(td1~P)\n    rate = 1e10\n"
        if layout=="after_switch":
            model=header+"start reactions"+products+change+transfer+"end reactions"
        elif layout in reordered:
            change="\n"+change
            if layout=="switch_first":
                rows=change+transfer+products
            elif layout=="switch_after_transfer":
                rows=transfer+change+products
            else:
                first=products.index("    inr(cd3) + inr(cd3)")
                last=products.index("    inr(cd1) + inr(cd3)")
                rows=products[:first]+change+products[first:last]+transfer+products[last:]
                if layout in ("switch_pair","switch_reverse"):
                    second=f"\n{destination}(td2~B) -> {destination}(td2~A)\n    rate = 1e10\n"
                    if scheme:
                        names={"distinct":("one","two"),"shared":("total","total"),
                               "overlap":("leg","leg")}[scheme]
                        extra=f"    observeLabel = {names[0]}\n"
                        rows=rows.replace(change,change+extra)
                        change+=extra
                        second+=f"    observeLabel = {names[1]}\n"
                    rows=rows.replace("    inr(ref) + inr(ref)",
                                      second+"    inr(ref) + inr(ref)")
                    if layout=="switch_reverse":
                        left,rest=rows.split(change)
                        middle,right=rest.split(second)
                        rows=left+second+middle+change+right
            model=header+"start reactions"+rows+"\nend reactions"
        else:
            model=model.replace("end reactions",change+"end reactions")
    (d/"model.inp").write_text(model+"\n")
    x=-400-gap if entering else -400+gap
    (d/"coords").write_text(f"ATOM  {1:5d} COM  {origin:4} {1:4d}    {x:8.3f}{0:8.3f}{0:8.3f}\n")
    return origin,destination


def series(path):
    with (path/"copy_numbers_time.dat").open() as f:
        labels,*rows=csv.reader(f)
    values=[tuple(map(int,row[1:])) for row in rows[:11]]
    assert len(values)==11
    coords=(path/"trajectory.xyz").read_text().splitlines()
    assert len(coords) in (110,120)
    poses=[tuple(coords[t+2:t+10]) for t in range(0,110,10)]
    return labels,values,poses


def difference(a,b):
    return next((i for i,(p,q) in enumerate(zip(a,b)) if p!=q),"-")


def observations(d,dest):
    def read(path):
        if not path.is_file():
            return []
        with path.open() as f:
            return list(csv.reader(f))
    # The target starts empty. Each terminal state is reached only by
    # its own switch. Incoming molecules start in the two initial states.
    columns={"distinct":["leg","one","two"],"shared":["leg","total"],"overlap":["leg"]}[observed]
    header=["Time (s)",*columns]
    names,*samples=read(d/"rs/copy_numbers_time.dat")
    expected=[]
    for row in samples:
        values=dict(zip(names[1:],map(int,row[1:])))
        first=values[f"{dest}(td1~P)"]
        second=values[f"{dest}(td2~A)"]
        total=first+second
        counts={"one":first,"two":second,"total":total,"leg":total if observed=="overlap" else 0}
        expected.append([row[0],*[str(counts[k]) for k in columns]])
    def same(folder):
        if folder in ("rs","DATA"):
            reference=[header,*expected[int(len(columns)>1):]]
        elif folder=="back/DATA":
            reference=expected[split_at+1:]
        else:
            reference=[header,*expected[split_at:]]
        actual=read(d/folder/"observables_time.dat")
        return int(actual==reference or actual==reference+[reference[-1]])
    return [same(folder) for folder in ("rs","DATA","native","import","back/DATA")]


def run(direction,case,gap,seed):
    d=root/f"{direction}-{case}-{gap}-{seed}"
    d.mkdir()
    origin,dest=prepare(d,direction,case,gap)
    args=["-f","model.inp","-s",str(seed),"-c","coords"]
    for name,cmd in [("cpp",[cpp,*args]),("rust",[rust,*args,"--out","rs"])]:
        with (d/(name+".log")).open("w") as f:
            if subprocess.run(cmd,cwd=d,stdout=f,stderr=f,timeout=45).returncode:
                return [name+"-failed"]+["-"]*11
    left,cc,poses=series(d/"DATA")
    right,rs,xyz=series(d/"rs")
    assert left==right
    cross=next((i for i,frame in enumerate(xyz) if frame[0].split()[0]==dest),"-")
    def states(values):
        if cross=="-":
            return "-"
        row=dict(zip(right[1:],values[cross]))
        return "".join(str(row[f"{dest}({name})"]) for name in ("td1~U","td1~P","td2~B","td2~A"))
    rng=next((i for i in range(1,11) if (d/f"RESTARTS/rng_state{i}").read_bytes()[:4996]!=
              (d/f"rs/RESTARTS/rng_state{i}").read_bytes()[:4996]),"-")
    for i,values in enumerate(rs):
        row=dict(zip(right[1:],values))
        arrived=cross!="-" and i>=cross
        live=dest if arrived else origin
        assert xyz[i][0].split()[0]==live
        assert row[f"{live}(td1~P)"]==int((switches and i>cross) if arrived else case=="alternate")
        # At most one unimolecular switch per molecule per step, in site order.
        second=layout in ("switch_pair","switch_reverse")
        assert row[f"{live}(td2~A)"]==int((second and i>cross+1) if arrived else case=="alternate")
    split=exchange(d,seed,("-c","coords"),step=split_at)
    return ["ok",cross,states(cc),states(rs),difference(cc,rs),difference(poses,xyz),rng,
            *split,origin,dest,*(observations(d,dest) if observed else ())]


if __name__=="__main__":
    with (root/(os.environ["SUITE"]+".tsv")).open("w") as f:
        writer=csv.writer(f,delimiter="\t",lineterminator="\n")
        columns="direction case gap seed result cross cpp_states rust_states counts_diff xyz_diff rng_diff native from_cpp to_cpp origin destination"
        if observed:
            columns+=" rs_obs cpp_obs native_obs import_obs return_obs"
        writer.writerow(columns.split())
        complete=0
        for item in product(("enter","exit"),("initial","alternate"),(1,5),(1,17,123,832)):
            row=run(*item)
            print(*item,*row)
            writer.writerow([*item,*row])
            f.flush()
            complete+=row[0]=="ok" and row[2]==row[3] and row[4:10]==["-","-","-",1,1,1] and all(row[12:])
        assert complete==32,complete
