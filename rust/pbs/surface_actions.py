"""Check the actual C++ state and carrier dispatch left in W09."""
import csv
import os
from pathlib import Path
import shutil
from subprocess import TimeoutExpired
from transfer_site import root, run, cpp, rust


def reduced(case, d, inputs, fixtures):
    # Reuse the ordered-birth and symmetric-contact controls. Remove
    # unrelated products without changing rates, geometry or initial data.
    if case=="sources":
        template=inputs/"gagLatticeRemodeling/1-initialAssemblyInSolution/parm.inp"
        params=fixtures/"two_sources/both.case"
        stop="gag(hx1) + gag(hx2)"
    else:
        template=inputs/"gagsphere/parms.inp"
        params=fixtures/"rotate_sphere/equal.case"
        stop="gag(het2) + gag(het1)"
    for path in template.parent.glob("*.mol"):
        shutil.copy(path,d)
    lines=template.read_text().splitlines()
    edits,coords,_=params.read_text().split("---\n")
    for edit in edits.splitlines():
        i,row=edit.split(" ",1)
        if i.startswith("+"):
            lines.insert(int(i),row)
        else:
            lines[int(i)]=row
    model="\n".join(lines)
    assert model.count(stop)==1
    model=model.split(stop)[0]+"end reactions\n"
    if "rngwrite" not in model.lower():
        model=model.replace("start parameters","start parameters\n    RNGwrite = 1")
    (d/"model.inp").write_text(model)
    (d/"coords").write_text(coords)
    return d


def configure(case):
    d=root/case
    d.mkdir()
    inputs=Path("sample_inputs")
    source=inputs/"VALIDATE_SUITE"
    fixtures=Path("rust/tests/fixtures")
    if case in ("sources","rotating"):
        return reduced(case,d,inputs,fixtures)
    if case=="bulk":
        # The earlier td1 edge converts a site. The other adapter
        # contacts remain reversible, with their own geometries.
        source=inputs/"clathrin_invitro_invivo/curved_clathrin_solution"
        model=fixtures/"mixed_body/cycle"
    elif case=="dual":
        source=source/"mem_localization/SmallBox/FastDsol/IL"
        model=fixtures/"localization/implicit-capture"
    else:
        source=source/("sphere" if case=="globe" else "implicit_lipid")
        model=fixtures/("sphere" if case=="globe" else "implicit")/"cycle"
    for path in source.glob("*.mol"):
        shutil.copy(path,d)
    text=model.with_suffix(".inp").read_text()
    coords=model.with_suffix(".txt").read_text()
    if case=="bulk":
        path=d/"clat.mol"
        path.write_text(path.read_text()+"\nstate = td1~U~P\n")
        text=text.split("###unbound CLAT")[0]+"end reactions\n"
        text=text.replace("ap2(b2clat) + clat(td1) <-> ap2(b2clat!1).clat(td1!1)",
                          "ap2(b2clat) + clat(td1~U) -> ap2(b2clat) + clat(td1~P)")
        text=text.replace("offRatekb = 1e9","observeLabel = converted",1)
    elif case=="dual":
        # Two independent soluble species meet a shared lipid.
        # Keep A and its first position. Use the original rotating B
        # from implicit_lipid at the same height in a separate region.
        shutil.copy(inputs/"VALIDATE_SUITE/implicit_lipid/B.mol",d)
        text=text.split("### A+B")[0]+"### A+M"+text.split("### A+M")[1]
        first,second=coords.splitlines()
        coords=first+"\n"+second[:-8]+first[-8:]+"\n"
    else:
        path=d/"IL.mol"
        path.write_text(path.read_text()+"\nstate = m~U~P\n")
        pair="A(a)" if case=="globe" else "B(m)"
        lines=[]
        for line in text.splitlines():
            if " <-> " in line:
                line=f"    {pair} + IL(m~U) -> {pair} + IL(m~P)"
            if "offRatekb" in line:
                line="    observeLabel = converted"
            lines.append(line)
        text="\n".join(lines)+"\n"
    if "rngwrite" not in text.lower():
        text=text.replace("start parameters","start parameters\n    RNGwrite = 1")
    (d/"model.inp").write_text(text)
    (d/"coords").write_text(coords)
    return d


if __name__ == "__main__":
    cases=("sources","rotating") if os.environ.get("REDUCED")=="1" else ("bulk","dual","lipid","globe")
    with (root/"scope.tsv").open("w",buffering=1) as f:
        table=csv.writer(f,delimiter="\t",lineterminator="\n")
        table.writerow("case solver exit row time counts".split())
        for case in cases:
            d=configure(case)
            args=["-f","model.inp","-s","123"]
            if (d/"coords").stat().st_size:
                args.extend(["-c","coords"])
            for solver,cmd,out in [("cpp",[cpp,*args],"DATA"),("rust",[rust,*args,"--out","rs"],"rs")]:
                try:
                    code=run(d,solver,cmd)
                except TimeoutExpired:
                    code=124
                print(case,solver,code)
                path=d/out/"copy_numbers_time.dat"
                if code or not path.exists():
                    table.writerow([case,solver,code,"-","-","-"])
                    print((d/f"{solver}.log").read_text()[-490:])
                    continue
                with path.open() as src:
                    header,*rows=csv.reader(src)
                print("rows",len(rows))
                for i,r in enumerate(rows):
                    table.writerow([case,solver,code,i,r[0],",".join(r[1:])])
                print("product count", [r[-1] for r in rows])
