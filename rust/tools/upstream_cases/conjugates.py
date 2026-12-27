"""Cross-read conjugate reaction records at and after reverse ID zero."""
import json
import re
from runner import CPP, RUST, RUN, invoke

reg=RUN/"upstream/benchmarks/nerdss_optimized/regression"
mode=["--nerdss-1.4"]
errors=[]


def attempt(label, task):
    try:
        return task()
    except (AssertionError,OSError,ValueError) as e:
        print("FAILED",label,str(e)[-490:].replace("\x00","?"))
        errors.append(label)


def metadata(d):
    archive=json.loads((d/"DATA/restart.json").read_text())
    rx=archive["reactions"]
    template=[s for t in archive["molTemplates"]["templates"]
              for i in t["interfaces"] for s in i["states"]]
    return rx,template


for prefix in ["bimol_state_change_rates","bimol_state_change"]:
    d=reg/prefix
    files={p.name:p.read_text() for p in d.glob("*.mol")}
    files["parms.inp"]=re.sub(r"(?im)^\s*nItr\s*=.*$","    nItr = 11",(d/"parms.inp").read_text())
    args=["-f","parms.inp","-s",20260810]
    peer=invoke(prefix+"_cpp",CPP,*args,inputs=files)
    original=peer/"DATA/restart.json"
    attempt(prefix+"_load",lambda:invoke(prefix+"_load",RUST,"-r",original,"-s",41,"--until",10))
    attempt(prefix+"_paired",lambda:invoke(prefix+"_paired",RUST,*mode,"-f","parms.inp",
            "--import-cpp",original,"-s",41,"--until",10,inputs=files))
    our=attempt(prefix+"_write",lambda:invoke(prefix+"_write",RUST,*mode,*args,"--export-cpp",
                                             "--until",4,inputs=files))
    if our is None:
        continue
    cut=our/"DATA/restart.json"
    def check():
        reference,rt=metadata(peer)
        rx,t=metadata(our)
        assert t==rt,(t,rt)
        for k in rx:
            if k in ("forward","back"):
                assert len(rx[k])==len(reference[k])
                for entry,ref in zip(rx[k],reference[k]):
                    for field,v in ref.items():
                        if isinstance(v,float):
                            assert abs(entry[field]-v)<1e-10,(field,entry[field],v)
                        else:
                            assert entry[field]==v,(field,entry[field],v)
            else:
                assert rx[k]==reference[k],(k,rx[k],reference[k])
        print("MATCH",prefix,"all template states and reaction records",rx["numForward"],
              rx["numBack"],"conjugate",rx["back"][0]["conjForwardRxnIndex"])
    attempt(prefix+"_metadata",check)
    resumed=attempt(prefix+"_peer",lambda:invoke(prefix+"_peer",CPP,"-r","restart.json","-s",1,
             inputs={"restart.json":cut.read_bytes(),"rng_state":(our/"DATA/rng_state").read_bytes()}))
    if resumed:
        assert json.loads((resumed/"DATA/restart.json").read_text())["parameters"]["simItr"]==10
    attempt(prefix+"_self",lambda:invoke(prefix+"_self",RUST,"-r",cut,"--until",10))
assert not errors,errors
print("PASS reversible rigid contact archive exchange")
