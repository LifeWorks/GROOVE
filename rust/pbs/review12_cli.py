"""Controlled readback of an old study. Test copies stay inside the current allocation."""
from pathlib import Path
import csv
import hashlib
import json
import os
import shutil
import subprocess
import sys
import xml.etree.ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parent))
from review12_numbers import NAMES, REF, TIMES, GROUPS, read_csv, verify

ID = "4143365cf4542701"
BUILD = "ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37"
ALL = [a for name in NAMES for a in ("--column", name)]
ONE = ALL[:2]


def load(path):
    return json.loads(Path(path).read_bytes())


def inventory(folder):
    return {str(p.relative_to(folder)): hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else "directory"
            for p in sorted(folder.rglob("*"))}


def check_bundle(root, expanded, *, original=True):
    index = load(root/"index.json")
    assert index["format"] == expanded["format"] == "groove-experiment-review/1"
    assert index["id"] == expanded["id"] == ID and index["primary"] == "A(c)"
    assert index["complete"] is True and "Independent" in index["method"]
    assert index["analysis"] == expanded["analysis"]
    for name in ["rows", "times_s", "selection", "traces"]:
        assert index[name] == expanded[name]
    expected = {"index.json", "sources.csv", "plan.json", "status.json"}
    assert load(root/"plan.json")["id"] == load(root/"status.json")["id"] == ID
    if original:
        for name in ("plan.json", "status.json"):
            assert (root/name).read_bytes() == (Path(os.environ["seven"])/name).read_bytes()
    origins = read_csv(root/"sources.csv")
    stamps = dict(zip(index["rows"], index["times_s"], strict=True))
    kept = {(s["task"], int(s["row"])): s for s in origins if s["retained"] == "true"}
    assert len(kept) == len(stamps)*9 == len([s for s in origins if s["retained"] == "true"])
    assert all(s["plan"] == ID and s["time_s"] == stamps[int(s["row"])] for s in origins)
    if original:
        assert len(origins) == len(kept)
        for s in origins:
            assert s["selected_attempt"] == s["attempt"] == "1" and not s["parent"]
            assert s["row"] == s["source_row"] and s["effective_seed"] == s["seed"]
            assert s["revision"] == BUILD and s["job_id"] == "382242.bcm11" and s["version"] == "1.1.0"
    else:
        shared = [s for s in origins if s["retained"] == "false"]
        assert len(shared) == 1
        c = shared[0]
        assert [c[k] for k in ["task","attempt","parent","row","source_row","revision"]] == ["c001-r001","2","1","3","1",""]
        assert kept[c["task"],3]["source_row"] == "3" and kept[c["task"],3]["attempt"] == "1"
        assert kept[c["task"],4]["source_row"] == "2" and kept[c["task"],4]["attempt"] == "2"
    for j, (mapping, r) in enumerate(zip(index["columns"], expanded["columns"], strict=True), 1):
        relative = f"columns/{j:04}"
        folder = root/relative
        column = r["column"]
        assert mapping == {"column":column, "directory":relative, "role":r["role"]}
        assert r["role"] == ("planned" if column == "A(c)" else "post_hoc")
        assert r == load(folder/"comparison.json") and r["format"] == "groove-experiment-column/1"
        assert r["id"] == ID and r["primary"] == "A(c)" and r["rows"] == index["rows"] and r["times_s"] == index["times_s"]
        for member in ("comparison.json", "observations.csv", "summary.csv", "sensitivity.csv", "comparison.svg"):
            expected.add(relative+"/"+member)
        obs = read_csv(folder/"observations.csv")
        sums = read_csv(folder/"summary.csv")
        slopes = read_csv(folder/"sensitivity.csv")
        assert len(obs) == 9*len(stamps) and len(sums) == 3*len(stamps) and len(slopes) == len(stamps)
        k = m = 0
        xml = ET.parse(folder/"comparison.svg")
        labels = " ".join(xml.getroot().itertext())
        assert all(s in labels for s in (column, "Time (s)", "Copies", "±1 SEM", *GROUPS))
        assert labels.count("n = 3") == 3
        circles = xml.findall(".//{*}circle")
        errors = xml.findall(".//{*}path[@data-sem]")
        assert len(circles) == len(errors) == len(sums)
        for group in r["groups"]:
            for o in group["observations"]:
                for row, value in zip(r["rows"],o["counts"],strict=True):
                    entry = obs[k]
                    source = kept[o["task"],row]
                    assert source["condition"] == group["name"] and source["seed"] == str(o["seed"])
                    assert source["file"] in o["sources"] and int(source["replica"]) == int(o["task"][-3:])
                    assert entry == dict(task=o["task"], row=str(row), time_s=stamps[row], condition=group["name"],
                                         seed=str(o["seed"]), column=column, count=str(value))
                    k += 1
            for row, p in zip(r["rows"],group["points"],strict=True):
                entry = sums[m]
                assert entry["condition"] == group["name"] and entry["parameters"] == group["parameters"]
                assert (entry["column"], entry["row"], entry["time_s"]) == (column, str(row), stamps[row])
                assert entry["n"] == entry["planned"] == entry["completed"] == "3"
                for key, val in p.items():
                    assert entry[key] == "" if val is None else float(entry[key]).hex() == float(val).hex()
                marker = circles[m].attrib
                assert marker["data-row"] == str(row) and marker["data-x"] == stamps[row]
                assert float(marker["data-y"]) == p["mean"] and float(errors[m].get("data-sem")) == p["sem"]
                lo, hi = map(float, (r["times_s"][0], r["times_s"][-1]))
                x = 540 if hi == lo else 100 + 880*((float(stamps[row])-lo)/(hi-lo))
                assert float(marker["cx"]) == x
                m += 1
        for entry, row, slope in zip(slopes,r["rows"],r["local_slope"]["values"],strict=True):
            assert entry["unit"] == "copies / (s^-1)" and not entry["unavailable_reason"]
            assert entry["column"] == column and entry["time_s"] == stamps[row] and int(entry["row"]) == row
            assert float(entry["local_slope"]).hex() == float(slope).hex()
    assert expected == {str(f.relative_to(root)) for f in root.rglob("*") if f.is_file()}
    assert set(index["files_fnv1a64"]) == expected-{"index.json"}
    print(f"PASS {root} / {len(expected)} files / {len(kept)} retained rows / {len(origins)-len(kept)} extra boundary records")


def run(cli, name, *args, fails=None):
    cmd = [str(cli), "experiment", *map(str,args)]
    result = subprocess.run(cmd, capture_output=True)
    path = Path("commands")/name
    path.with_suffix(".stdout").write_bytes(result.stdout)
    path.with_suffix(".stderr").write_bytes(result.stderr)
    with Path("cli-returns.jsonl").open("a") as f:
        print(json.dumps(dict(name=name,expected=1 if fails else 0,exit=result.returncode,command=cmd)),file=f)
    assert result.returncode == (1 if fails else 0), (name,result.returncode,result.stderr[:450])
    if fails:
        assert fails in result.stderr.decode(), (name, result.stderr.decode())
        print("Expected rejection", name, result.stderr.decode().splitlines()[0][:145])
        return
    return json.loads(result.stdout)


def partial(folder, tasks):
    folder.mkdir()
    for filename in ("plan.json", "experiment.id"):
        shutil.copyfile(Path("study")/filename, folder/filename)
    for task in tasks:
        shutil.copytree(Path("study/tasks")/task, folder/"tasks"/task)

def controls(cli):
    def test(*args,**kwargs):
        return run(cli,*args,**kwargs)
    for name, flags, message in [
        ("duplicate",ONE*2,"repeated count column"),
        ("blank",["--column",""],"expected a value"),
        ("time-field",["--column","Time (s)"],"exact count column"),
        ("unknown",["--column","a(c)"],"exact count column"),
        ("partial-export",["--partial"],"unexpected option"),
        ("row-time",["--row","2","--last"],"unexpected option"),
        ("twice",["--last","--last"],"repeated"),
        ("outside",["--row","6"],"choose a saved row"),
        ("nonexact",["--time","0.0000003"],"exact printed time"),
        ("unrecognized",["--metric","A(c)"],"unexpected option")
    ]:
        test(name,"export","study","--out","invalid",*flags,fails=message)
        assert not Path("invalid").exists()
    test("not-compare","status","study",*ALL,fails="only available")
    test("collision","export","study","--out","full",*ALL,fails="already exists")
    test("inside","export","study","--out","study/new",*ALL,fails="outside")
    test("implicit-inside","export","study","--out","study/nested",fails="outside")
    assert not Path("study/nested").exists()
    test("legacy-source","compare","legacy",*ALL,fails="full study")
    test("absent","compare","absent-study",*ALL,fails="absent-study")
    complete=test("explicit-primary","compare","study",*ONE)
    assert [r["column"] for r in complete["columns"]] == [NAMES[0]]
    assert complete["columns"][0]["role"]=="planned"
    q=test("only-post","compare","study","--column",NAMES[1],"--row",2)
    assert q["primary"]==NAMES[0] and [r["column"] for r in q["columns"]]==[NAMES[1]]
    assert q["columns"][0]["role"]=="post_hoc"
    inverse=test("reverse","compare","study","--column",NAMES[1],*ONE,"--time",TIMES[1])
    assert [r["column"] for r in inverse["columns"]]==[NAMES[1],NAMES[0]]
    assert inverse["columns"][0]==q["columns"][0] and inverse["columns"][1]["role"]=="planned"
    last=test("last","compare","study",*ALL,"--last")
    assert last["rows"]==[5] and all(c["local_slope"]["values"]==[0.] for c in last["columns"])
    p=Path("subset")
    partial(p,["c001-r001","c002-r001","c002-r002"])
    test("incomplete","compare",p,*ALL,fails="incomplete study")
    test("incomplete-export","export",p,"--out","invalid",*ALL,fails="incomplete study")
    assert not Path("invalid").exists()
    preview=test("partial","compare",p,*ALL,"--partial")
    assert not preview["complete"]
    for c in preview["columns"]:
        a,b,empty=c["groups"]
        assert (a["n"],b["n"],empty["n"])==(1,2,0) and not empty["points"] and len(empty["excluded"])==3
        assert all(t["sd"] is None and t["sem"] is None for t in a["points"])
        assert all(t["percent"] is None and t["difference"] is None for g in (a,b) for t in g["points"])
        assert not c["local_slope"]["values"] and c["local_slope"]["unavailable"]
    partial(Path("none"),[])
    empty=test("none","compare","none",*ALL,"--partial")
    assert empty["rows"] == empty["times_s"] == [] and empty["traces"] == []
    # Exercise the retained failed and cancelled attempts without their later retries.
    failed=Path("previous-attempts")
    partial(failed,[])
    for task in ["c002-r002","c003-r003"]:
        part=Path("tasks")/task/"attempt-1"
        shutil.copytree(Path("recovery")/part,failed/part)
    old=test("failed","compare",failed,*ALL,"--partial")
    assert old["traces"]==[]
    reasons={e["task"]:e["reason"] for g in old["columns"][0]["groups"] for e in g["excluded"]}
    assert reasons["c002-r002"]=="failed" and reasons["c003-r003"]=="cancelled"
    duplicate=Path("linked")
    partial(duplicate,[])
    shutil.copytree("study/tasks",duplicate/"tasks",ignore=shutil.ignore_patterns("copy_numbers_time.dat"))
    common=duplicate/"common"
    for t in load("legacy/status.json")["tasks"]:
        sub=Path(t["attempts"][0]["directory"])/"DATA/copy_numbers_time.dat"
        source=Path("study")/sub
        if t["seed"]==123:
            shutil.copyfile(source,duplicate/sub)
        else:
            if not common.exists():
                shutil.copyfile(source,common)
            os.link(common,duplicate/sub)
    test("linked","compare",duplicate,*ALL,"--partial",fails="repeated count file")
    # Each damaged receipt is a fresh fault in a private copy, never a new run.
    for name,file,reason in [
            ("missing","DATA/copy_numbers_time.dat","copy_numbers_time.dat"),
            ("bad-data","DATA/copy_numbers_time.dat","count data changed"),
            ("bad-receipt","run.json","batch receipt")]:
        dst=Path(name)
        partial(dst,["c001-r001"])
        target=dst/"tasks/c001-r001/attempt-1/1"/file
        if name=="missing":
            target.rename(target.with_suffix(".held"))
        else:
            target.write_text("{}" if name=="bad-receipt" else target.read_text().replace("2,2,1","3,3,0"))
        test(name,"compare",dst,*ALL,"--partial","--last",fails=reason)
    dst=Path("no-parent")
    partial(dst,[])
    part=Path("tasks/c001-r001/attempt-2")
    shutil.copytree(Path("recovery")/part,dst/part)
    test("no-parent","compare",dst,*ALL,"--partial",fails="missing attempt record")
    recovered=test("recovery","export","recovery",*ALL,"--out","continued")
    check_bundle(Path("continued"),recovered,original=False)
    verify(recovered["columns"],Path("study"))
    print("PASS B1–B7 CLI controls, interruption/relocation checks in shared_review_receipts")


def main():
    cli=Path(sys.argv[1]).resolve()
    Path("commands").mkdir()
    study=Path("study")
    before=inventory(study)
    test=lambda *args,**kwargs:run(cli,*args,**kwargs)
    details=test("columns","columns",study)
    assert details["verified_tasks"]==9 and details["complete"]
    legacy=test("implicit","export",study,"--out","legacy")
    assert inventory(Path("legacy"))==inventory(Path(os.environ["seven"]))
    test("default","compare",study)
    assert (REF/"compare-readback.json").read_bytes()==Path("commands/default.stdout").read_bytes()==Path("commands/implicit.stdout").read_bytes()
    assert legacy["column"]==NAMES[0]
    full=test("compare","compare",study,*ALL)
    assert full==test("full","export",study,*ALL,"--out","full")
    verify(full["columns"],study)
    check_bundle(Path("full"),full)
    selected=test("selected","export",study,*ALL,"--row",2,"--out","selected")
    assert selected["rows"]==[2] and selected["times_s"]==["3e-07"]
    check_bundle(Path("selected"),selected)
    assert selected["columns"]==test("time","compare",study,*ALL,"--time","3e-07")["columns"]
    if "--controls" in sys.argv:
        controls(cli)
    assert before==inventory(study)
    print("PASS implicit seven files and stdout, all and single rows, task tree unchanged",len(before))


if __name__ == "__main__":
    main()
