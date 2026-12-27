"""Declaration order, signed conversion and continuation on two surfaces."""
import csv
import json
import math
from runner import CPP, RUST, CASES, invoke, identical
from lipid_models import args, inputs, mode

failures=[]
def run(label, task):
    try:
        task()
    except (OSError,AssertionError,ValueError,KeyError) as e:
        print("FAILED",label,str(e)[-390:].replace("\0","?"))
        failures.append(label)


def table(data,name="copy_numbers_time.dat"):
    return list(csv.reader((data/name).read_text().splitlines()))


def centers(data):
    return [tuple(map(float,row.split()[1:])) for row in
            (data/"trajectory.xyz").read_text().splitlines() if row.split()[0]=="A"]


def check(sphere,change):
    prefix=("sphere" if sphere else "box")+("_change" if change else "_bind")
    authoritative=None
    for first in (False,True):
        tag=prefix+("_lipid" if first else "_protein")
        files=inputs(sphere,change,first)
        if not sphere:
            if not first:
                rejected=invoke(tag+"_dense",RUST,*mode,*args,inputs=files,bad=True)
                assert "invalid surface probability" in (rejected/"run.log").read_text()
            # Match the sphere area at fixed lipid count, microscopic
            # rates, step size and normal clearance. Retain the high
            # density input above as a diagnostic.
            width=200*math.sqrt(math.pi)
            files["parms.inp"]=files["parms.inp"].replace(
                "[200,200,200]",f"[{width},{width},200]")
            # Retain the whole 10-step trajectory, which has no planar
            # events. Continue this same stream long enough to test an
            # actual capture and choose the first event for replay.
            files["parms.inp"]=files["parms.inp"].replace("nItr = 11","nItr = 1001").replace(
                "checkPoint = 1","checkPoint = 1000").replace("restartWrite = 10","restartWrite = 1000")
        full=invoke(tag,RUST,*mode,*args,"--export-cpp",inputs=files)/"DATA"
        rows=table(full)
        values=[list(map(int,row[1:])) for row in rows[1:]]
        print("COUNTS",tag,rows[0],len(values),values[0],values[-1],"range",min(values),max(values))
        assert len(values)==(11 if sphere else 1001)
        if not sphere:
            assert all(v==values[0] for v in values[:11])
        body=centers(full)
        assert len(body)==2*len(values)
        for com,site in zip(body[::2],body[1::2]):
            assert abs(math.dist(com,site)-.5)<3e-6
            if sphere:
                assert max(math.hypot(*com),math.hypot(*site))<=100.000002
            else:
                for point in (com,site):
                    assert all(abs(v)<=side/2+2e-6 for v,side in zip(point,(width,width,200))),point
        if authoritative:
            assert values==authoritative[0]
            assert body==authoritative[1]
        authoritative=(values,body)
        data=json.loads((full/"restart.json").read_text())
        f=data["reactions"]["forward"][0]
        assert f["reactantList"][0]["molTypeIndex"]==int(not first)
        if change:
            assert values[0]==[0,15000,1]
            assert all(min(v)>=0 and v[0]+v[1]==15000 and v[2]==1 for v in values)
            net=[int(float(x[-1])) for x in table(full,"observables_time.dat")[1:]]
            assert min(net)<0 and net==[-v[0] for v in values],net
            assert f["conjBackRxnIndex"]==0 and data["reactions"]["back"][0]["rateList"][0]["rate"]==88
        else:
            assert all(a+c==15000 and b+c==1 for a,b,c in values)
            assert any(c for a,b,c in values)
            if first:
                peer=invoke(tag+"_cpp",CPP,*args,inputs=files)/"DATA"
                ref=json.loads((peer/"restart.json").read_text())
                right=ref["reactions"]["forward"][0]
                for key in ["intReactantList","intProductList","productList","reactantList","rateList"]:
                    assert f[key]==right[key],(key,f[key],right[key])
                assert table(peer)[0]==rows[0]
                print("PEER",tag,"bound frames",sum(int(x[-1]) for x in table(peer)[1:]))
        split=next(i for i,r in enumerate(values) if r[0 if change else 2])
        print("CUT",tag,split)
        cut=invoke(tag+"_cut",RUST,*mode,*args,"--until",split,"--export-cpp",inputs=files)/"DATA"
        back=invoke(tag+"_back",RUST,*mode,"-f","parms.inp","-r",cut/"restart.rsdat",inputs=files)/"DATA"
        identical([s/"restart.rsdat" for s in (full,back)],tag+" native split")
        def resume(paired):
            extra=[*mode,"-f","parms.inp","--import-cpp",cut/"restart.json","--cpp-rng",cut/"rng_state"] if paired else ["-r",cut/"restart.json"]
            resumed=invoke(tag+("_paired" if paired else "_alone"),RUST,*extra,"--export-cpp",inputs=files)/"DATA"
            identical([s/"rng_state" for s in (full,resumed)],tag+" JSON stream")
            assert table(resumed)[-1]==rows[-1]
            assert centers(resumed)[-2:]==body[-2:]
        for paired in (True,False):
            run(tag+"_json",lambda:resume(paired))
    print("MATCH",prefix,"order-invariant counts and positions")


for sphere in (True,False):
    for change in (True,False):
        run(str((sphere,change)),lambda:check(sphere,change))
assert not failures,failures
print("PASS both lipid roles, geometry and signed reverse occupancy")
