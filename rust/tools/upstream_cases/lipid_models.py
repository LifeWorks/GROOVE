"""Small inputs for the upstream lipid lookup and direction changes."""
import re
from runner import RUN, SRC, TEST

seed=123
mode=["--nerdss-1.4"]
args=["-f","parms.inp","-s",seed,"-c","contacts.pdb"]


def inputs(sphere, change, lipid_first):
    base=SRC/"sample_inputs/VALIDATE_SUITE/sphere"
    files={p.name:p.read_text() for p in base.glob("*.mol")}
    text=(TEST/"sphere/cycle.inp").read_text()
    source="A(a) + IL(m) <-> A(a!1).IL(m!1)"
    if change:
        files["IL.mol"]+="\nstate = m~U~P\n"
        expr=("IL(m~U) + A(a) <-> IL(m~P) + A(a)" if lipid_first else
              "A(a) + IL(m~U) <-> A(a) + IL(m~P)")
        text=(text.replace(source,expr).replace("IL : 15000","IL : 15000 (m~P)")
              .replace("offRatekb = 1000000000.0","offRatekb = 88.0\n    observeLabel = converted"))
    elif lipid_first:
        text=text.replace(source,"IL(m) + A(a) <-> IL(m!1).A(a!1)")
    if sphere:
        coords=(TEST/"sphere/cycle.txt").read_text()
    else:
        text=text.replace("isSphere = true\n    sphereR  = 100","WaterBox = [200,200,200]")
        files["A.mol"]=re.sub(r"(?m)^Dr\s*=.*$","Dr = [1,1,1]",files["A.mol"])
        files["IL.mol"]=re.sub(r"(?m)^Dr\s*=.*$","Dr = [0,0,0]",files["IL.mol"])
        coords=f"ATOM  {1:5d} {'COM':<4} {'A':<4}{'':9}{0:8.3f}{0:8.3f}{-97:8.3f}\n"
    files.update({"parms.inp":text,"contacts.pdb":coords})
    return files


def matrix():
    src=(RUN/"upstream/lipid_lookup_check.cpp").read_text()
    models=re.findall(r'const char\* lipidStates(\w+) = R"\((.*?)\)";',src,re.S)
    assert len(models)==6
    return {("parms.inp" if k=="Parm" else k[3:]+".mol"):v for k,v in models}
