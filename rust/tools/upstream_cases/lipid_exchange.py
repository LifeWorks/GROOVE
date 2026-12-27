"""Reuse the upstream lookup model for a single checkpoint exchange."""
from runner import RUST, CPP, CASES, invoke, identical
from lipid_models import args, mode, matrix
import csv
import json

files=matrix()
files["parms.inp"]=files["parms.inp"].replace("end parameters",
      "    RNGwrite = true\n    checkPoint = 4\nend parameters")
original=invoke("original",CPP,*args[:4],inputs=files)
given=original/"RESTARTS/restart4.json"
assert given.is_file() and given.with_name("rng_state4").is_file()
problems=[]
def check(tag,task):
    try:
        task()
    except (AssertionError,ValueError,OSError,KeyError) as e:
        print("FAILED",tag,str(e)[-300:].replace("\0","?"))
        problems.append(tag)

def compare(out):
    data=json.loads((out/"restart.json").read_bytes())
    assert data["parameters"]["simItr"]==9
    with (out/"copy_numbers_time.dat").open() as src:
        t=list(csv.reader(src))
    with (original/"DATA/copy_numbers_time.dat").open() as src:
        ref=list(csv.reader(src))
    assert ref[0]==t[0] and ref[-1][1:]==t[-1][1:]
    print(out.parent.name,"20 species and end iteration agree")
def from_peer(name):
    opts=["-r",given] if name=="alone" else [
        *mode,"-f","parms.inp","--import-cpp",given,"--cpp-rng",given.with_name("rng_state4")]
    out=invoke(name,RUST,*opts,"--export-cpp",inputs=files)/"DATA"
    compare(out)
def towards_peer():
    data=invoke("rust",RUST,*mode,*args[:4],"--export-cpp",inputs=files)/"DATA"
    compare(data)
    cut=data/"RESTARTS/restart4.json"
    out=invoke("cpp",CPP,"-r","restart.json","-s","1",inputs={
        "restart.json":cut.read_bytes(),"rng_state":cut.with_name("rng_state4").read_bytes()})/"DATA"
    compare(out)
    back=invoke("back",RUST,"-r",cut,"--export-cpp")/"DATA"
    compare(back)
    identical([p/"rng_state" for p in (back,data)],"matrix Rust JSON split")

check("paired",lambda:from_peer("paired"))
check("alone",lambda:from_peer("alone"))
check("outgoing",towards_peer)
if not problems:
    identical([CASES/p/"DATA/rng_state" for p in ("paired","alone")],"matrix incoming streams")
    ref,alone,generated=[json.loads((CASES/c/"DATA/restart.json").read_bytes())
                         for c in ("paired","alone","rust")]
    for key in ("molecules","complexes","reactions","counterArrays"):
        assert ref[key]==alone[key], key
    expected=json.loads(given.read_bytes())
    assert expected["reactions"]==generated["reactions"]
    print("Matched incoming state, clocks, counters and every declared outgoing reaction field")
assert not problems, problems
