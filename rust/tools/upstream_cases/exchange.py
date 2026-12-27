"""Bidirectional executable checks, with real scheduled RNG continuations."""
import json
import os
from pathlib import Path

from runner import RUN, TEST, RUST, CONVERT, CPP, invoke, identical

src = Path(os.environ["GROOVE_ARCHIVES"])
ref = src / "cases"
mode = ["--nerdss-1.4"]
points = TEST / "point_types"
pair = TEST / "pair"
problems = []
rows = []


def load(path):
    return json.loads(path.read_bytes())


def check(name, fn, *args):
    try:
        fn(name, *args)
        rows.append((name, "pass", ""))
    except (AssertionError, OSError, ValueError, KeyError, IndexError) as e:
        why = (str(e) if isinstance(e, OSError) else repr(e)).replace("\t", " ").replace("\n", " ")[:600]
        print("FAILED", name, why, flush=True)
        rows.append((name, "fail", why))
        problems.append(name)


def scheduled(name, fmt, flags, extras):
    model = (pair/"short.inp").read_text().replace("end parameters",
        "    RNGwrite = true\n    checkPoint = 4\n"+extras+"end parameters")
    args = ["-f", "case.inp", "-m", pair, "-s", "17"]
    inputs = {"case.inp": model}
    full = invoke(name, RUST, *flags, *args, inputs=inputs)
    data = full/"DATA"
    cut = data/"RESTARTS"/("restart4."+fmt)
    stream = cut.with_name("rng_state4")
    assert all(f.stat().st_size for f in (stream, data/"rng_state", data/"restart.rsdat", cut))
    if name == "historical":
        assert b"#NumericalSettings" not in cut.read_bytes()
    else:
        peer = invoke(name+"_convert", CONVERT, cut, "canonical.json", "other.dat")
        checkpoint = load(peer/"canonical.json")["parameters"]
        assert checkpoint["simItr"] == 4 and checkpoint["nItr"] == 11, checkpoint
        if name == "json":
            assert checkpoint["histogramMolStates"]
        if fmt == "dat":
            assert b"#NumericalSettings" in cut.read_bytes()
        resume = invoke(name+"_peer", CPP, "-r", "restart."+fmt, "-s", "1",
                        inputs={"restart."+fmt:cut.read_bytes(),"rng_state":stream.read_bytes()})
        end = resume/"DATA"/("restart."+fmt)
        done = invoke(name+"_end", CONVERT, end, "canonical.json", "other.dat")
        assert load(done/"canonical.json")["parameters"]["simItr"] == 10
    # With an explicit saved stream the imported Rust trajectory must end
    # at the same state as the uninterrupted Rust run.
    again = invoke(name+"_again", RUST, "-r", cut, "--export-cpp")
    identical([p/"rng_state" for p in (data, again/"DATA")], name+" final streams")
    if name == "json":
        a, b = (load(p/"restart.json") for p in (data, again/"DATA"))
        for key in ("molecules","complexes","reactions","counterArrays"):
            assert a[key] == b[key], (name,key)
        assert b["parameters"]["histogramMolStates"]
        peer = invoke("original", CPP, *args, inputs=inputs)
        given = peer/"RESTARTS/restart4.json"
        left = invoke("original_read", RUST, "-r", given, "--export-cpp")
        right = invoke("original_model", RUST, *mode, "-f", "case.inp", "-m", pair,
                       "--import-cpp", given, "--cpp-rng", given.with_name("rng_state4"),
                       "--export-cpp", inputs=inputs)
        identical([p/"DATA/rng_state" for p in (left,right)], "original split streams")
        for key in ("molecules","complexes","reactions","counterArrays"):
            assert load(left/"DATA/restart.json")[key] == load(right/"DATA/restart.json")[key],key


def populated(name):
    args = ["-f",points/"mixed.inp","-c",points/"mixed.txt","-s","123"]
    d = invoke(name,RUST,*mode,*args,"--until","4","--export-cpp")/"DATA"
    cut = d/"restart.json"
    original = load(cut)
    assert any(i["isBound"] for m in original["molecules"]["list"] for i in m["interfaceList"])
    peer = invoke(name+"_peer",CPP,"-r","restart.json","-s","1",
                  inputs={"restart.json":cut.read_bytes(),"rng_state":(d/"rng_state").read_bytes()})
    assert load(peer/"DATA/restart.json")["parameters"]["simItr"]==24
    follow = invoke(name+"_again",RUST,"-r",cut,"--export-cpp")
    assert load(follow/"DATA/restart.json")["parameters"]["simItr"]==24


def export_original(name, root):
    first = root/"DATA/restart.json"
    tree = load(first)
    step = tree["parameters"]["simItr"]
    d = invoke(name+"_write",RUST,"-r",first,"-s","12345","--export-cpp","--until",step)/"DATA"
    cut = d/"restart.json"
    peer = invoke(name+"_convert",CONVERT,cut,"canonical.json","canonical.dat")
    result = load(peer/"canonical.json")
    assert result["parameters"]["simItr"] == step
    assert len(result["molecules"]["list"])==len(tree["molecules"]["list"])
    actual = dict(result["parameters"])
    expected = dict(tree["parameters"])
    if name=="create_destroy":
        # #58. Source metadata may include slots retired before this cut.
        # The emitted values must agree with the current particle records.
        molecules = result["molecules"]["list"]
        assert actual.pop("numTotalComplex")==len(molecules)
        assert actual.pop("numTotalUnits")==sum(1+len(m["interfaceList"]) for m in molecules)
        print("LIVE HEADER",len(molecules),expected.pop("numTotalComplex"),expected.pop("numTotalUnits"))
    assert actual==expected, [(k,v,actual.get(k)) for k,v in expected.items() if v!=actual.get(k)]
    assert result["counterArrays"]==tree["counterArrays"], name
    if "implicitLipid" in tree:
        key="numberOfProteinEachState"
        assert result["implicitLipid"][key]==tree["implicitLipid"][key]
    print("PARAMETERS AND COUNTERS", name, actual["rMaxLimit"])
    if name in {"two_site", "secretion_kd10"}:
        print("COUNTERS",name,tree["counterArrays"]["nAssocSuccess"],
              tree["counterArrays"]["nCancelDisplace3Dto2D"])
    if name=="two_site":
        occupied=lambda doc:[m["bndlist"] for m in doc["molecules"]["list"][1:]]
        assert occupied(result)==occupied(tree)
        assert sum(map(len,occupied(result)))==183
        fresh=invoke("fresh_arms",RUST,*mode,"-f",root/"parms.inp","-m",root,
                     "-s","12345","--until","100","--export-cpp")
        arms=occupied(load(fresh/"DATA/restart.json"))
        assert {i for sites in arms for i in sites}=={0,1}
        print("FRESH ARMS",sum(map(len,arms)),sum(len(a)==2 for a in arms))
    # Check the original reaction assignments in both directions, including
    # asymmetric relative indices and explicit state-change endpoints.
    for direction in ("forward","back"):
        actual = result["reactions"][direction]
        expected = tree["reactions"][direction]
        assert len(actual)==len(expected), (direction,len(actual),len(expected))
        for x,y in zip(actual,expected):
            for k in ("absRxnIndex","relRxnIndex","conjForwardRxnIndex","conjBackRxnIndex",
                      "intProductList","intReactantList","stateChangeIface"):
                assert x.get(k)==y.get(k),(direction,k,x.get(k),y.get(k))
    again=invoke(name+"_back",RUST,"-r",cut,"--until",step)
    assert (again/"DATA/restart.rsdat").stat().st_size
    print("RELOADED", name,step,len(result["molecules"]["list"]))


check("json",scheduled,"json",[*mode,"--export-cpp"],"    histogramMolStates = true\n")
check("positional",scheduled,"dat",[*mode,"--export-cpp"],"    legacyRestartFormat = true\n")
check("forced",scheduled,"json",["--export-cpp-json"],"")
check("historical",scheduled,"dat",["--export-cpp"],"")
check("populated",populated)
for row in (src/"upstream/cases.tsv").read_text().splitlines():
    if row and not row.startswith("#"):
        name = row.split("\t")[0]
        check(name,export_original,ref/name)
gathered = Path(os.environ.get("GROOVE_GATHERED", RUN.parent/"376095.bcm11/cases/upmpi_on"))
check("gathered",export_original,gathered)
(RUN/"exchange.tsv").write_text("path\tresult\tdetail\n"+"".join("\t".join(row)+"\n" for row in rows))
assert len(rows)==17 and not problems, problems
print("PASS serial 1.4 JSON, positional, historical, gathered and external exchange")
