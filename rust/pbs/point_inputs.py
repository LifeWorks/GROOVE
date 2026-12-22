"""Prepare identical point edit inputs for serial and deterministic worker runs."""
from pathlib import Path
import shutil

fixtures = Path("rust/tests/fixtures")


def track_inputs(folder,base,constraint):
    # Start with a pair on the central line. A soluble template in
    # the second rule changes the serial TwoD flag after the restart.
    free = {"axial": "", "axial_bulk": "D", "bulk_axial": "C"}[constraint]
    for k in "ARCD":
        if k!=free:
            path=folder/f"{k}.mol"
            text=path.read_text()
            old="D       = [20.0,20.0,20.0]"
            assert old in text
            path.write_text(text.replace(old,"isPromoter = true\nD = [20.0,0.0,0.0]"))
    return base.replace("[32,32,32]","[128,16,8]")


def planar_inputs(folder,base,constraint):
    for k in "ARCD":
        if constraint=="flat" or k in "RC":
            path=folder/f"{k}.mol"
            text=path.read_text()
            old="D       = [20.0,20.0,20.0]"
            assert old in text
            path.write_text(text.replace(old,"isLipid = true\nD = [2.0,2.0,0.0]"))
    (folder/"contact.txt").write_text(''.join(
        f'ATOM  {i+1:5} COM    {k} {i+1:5}    {x:8.3f}{0:8.3f}{-5:8.3f}\n'
        for i,(k,x) in enumerate(zip("AR",(-1,1)))))
    return base.replace("[32,32,32]","[32,32,10]")


def prepare(folder,case,order,*,constraint=None,sphere=False,dynamic=False,two_batches=True):
    folder.mkdir()
    if dynamic:
        for name in ("A","R","RNA"):
            shutil.copy(Path("sample_inputs/VALIDATE_SUITE/clock_model")/f"{name}.mol",folder)
        shutil.copy(fixtures/f"turnover/{case}.txt",folder/"contact.txt")
        base=(fixtures/f"turnover/{case}.inp").read_text().replace(
            "start parameters","start parameters\n    RNGwrite = 1\n    checkPoint = 1")
        (folder/"rates.inp").write_text("start reactions\nA(a) + R(r) <-> A(a!1).R(r!1)\n"
                                        "onRate3Dka = 1e9\noffRatekb = 0\nend reactions\n")
    else:
        for name in ("A.mol","R.mol","contact.txt"):
            shutil.copy(fixtures/"pair"/name,folder)
        base=(fixtures/f"rate_restart/pair-{case}.inp").read_text().replace("939.993","32")
        shutil.copy(fixtures/f"rate_restart/pair-{case}.add",folder/"rates.inp")
    if sphere:
        box = "waterBox = [1612,1612,1612]" if dynamic else "WaterBox = [32,32,32]"
        assert box in base
        base=base.replace(box,f"isSphere = true\n    sphereR = {806 if dynamic else 16}")
    for kind in ("C","D"):
        (folder/f"{kind}.mol").write_text((folder/"R.mol").read_text().replace("Name    = R",f"Name    = {kind}"))
    if constraint in ("flat","combined"):
        base=planar_inputs(folder,base,constraint)
    elif constraint:
        base=track_inputs(folder,base,constraint)
    (folder/"model.inp").write_text(base)
    source=(fixtures/"rate_restart/pair-release.inp").read_text().split("start reactions")[1]
    extra=source.replace("A(a","C(r").replace("R(r","D(r")
    (folder/"extra.inp").write_text("start molecules\nC : 12\nD : 12\nend molecules\nstart reactions"+extra)
    changes=["rates.inp","extra.inp"]
    if order=="add-first":
        changes.reverse()
    if two_batches:
        (folder/"c.inp").write_text("start molecules\nC : 12\nend molecules\n")
        (folder/"d.inp").write_text("start molecules\nD : 12\nend molecules\nstart reactions"+extra)
        (folder/"cd.inp").write_text("start reactions\nC(r) + D(r) <-> C(r!1).D(r!1)\n"
                                     "onRate3Dka = 1e6\noffRatekb = 0\nend reactions\n")
        idx=changes.index("extra.inp")
        changes[idx:idx+1]=["c.inp","d.inp"]
        changes.append("cd.inp")
    return changes
