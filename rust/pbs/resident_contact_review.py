"""Single-step tests for the first differing frames on 9vr."""
import csv
from pathlib import Path
import subprocess
import sys
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

from point_mixed_exchange import compare, frame
from rank_regions import BIN, ROOT, invoke, table
from resident_contacts import prepare, both, paused, active, plane

app = Path(sys.argv[2])
prefix = "plane" if plane else "bulk"


def match(a,b):
    result, error = compare(a,b)
    return "".join(map(str,result)), error


def stock(folder, name, raw, rng):
    dst = folder/name
    dst.mkdir()
    (dst/"restart.dat").write_bytes(raw)
    (dst/"rng_state").write_bytes(rng)
    with (dst/"run.log").open("wb") as out:
        subprocess.run([app,"-r","restart.dat","-s","1"],cwd=dst,stdout=out,
                       stderr=out,check=True,timeout=60)
    return dst/"RESTARTS"


def cut(folder, name, at, shift):
    seed,rev,order = map(int,name.split("-"))
    prepare(folder,rev,order)
    if shift:
        path = folder/"model.inp"
        text = path.read_text()
        assert text.count("->") == 1 and "<->" not in text
        path.write_text(text.replace("->","<->").replace("sigma=2","offRatekb=0\nsigma=2"))
    args = ["--export-cpp","--serial-neighbors"]
    src = invoke(folder,"start",["-s",str(seed),"-c","coords",*args],0)
    def go(tag, edits, step):
        return invoke(folder,tag,["-r",src/"restart.rsdat",*edits,*args],step)
    src = go("both",both,4)
    src = go("pause",paused,min(at,6))
    edits = paused
    if at > 4:
        src = go("on",active,at)
        edits = active
    rust = go("rust",edits,10)
    cpp = stock(folder,"cpp",(src/"restart.dat").read_bytes(),(src/"rng_state").read_bytes())
    return rust/"RESTARTS", cpp, edits


def case(row, out, archive):
    name = "-".join(row[k] for k in ("seed","reversible","free_first"))
    tag = row["stage"]
    at, t = int(row["start"]), int(row["step"])
    label = name+"-"+tag
    folder = ROOT/label
    rust, cpp, edits = cut(folder,name,at,False)
    left, right = frame(rust,t), frame(cpp,t)
    assert match(left,right)[0] != "11111" and match(frame(rust,t-1),frame(cpp,t-1))[0] == "11111"
    raw = (cpp/f"restart{t-1}.dat").read_bytes()
    rng = (cpp/f"rng_state{t-1}").read_bytes()
    def save(key,data):
        archive.writestr(ZipInfo(label+"/"+key),data,ZIP_DEFLATED)
    save("restart.dat",raw)
    save("rng_state",rng)
    save("rust.dat",(rust/f"restart{t}.dat").read_bytes())
    save("stock.dat",(cpp/f"restart{t}.dat").read_bytes())
    save("rust.rng",(rust/f"rng_state{t}").read_bytes())
    save("stock.rng",(cpp/f"rng_state{t}").read_bytes())
    again = stock(folder,"again",raw,rng)
    base = frame(again,t)
    cmd = [BIN/"nerdss-rs","-f","model.inp","--serial-neighbors",*edits,
           "--import-cpp","again/restart.dat","--cpp-rng","again/rng_state",
           "--cpp-stage",str(len(edits)//2),"--until",str(t),"--export-cpp","--out","single"]
    run = subprocess.run(cmd,cwd=folder,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=45)
    (folder/"import.log").write_bytes(run.stdout)
    if run.returncode:
        single = None
        cause = run.stdout.decode().strip().splitlines()[-1].split(": ",1)[-1]
        save("import.log",run.stdout)
    else:
        single = frame(folder/"single")
        cause = "-"
    info = ["-"]*3
    if tag == "paused":
        lines = raw.splitlines(keepends=True)
        start = next(i for i,s in enumerate(lines) if s.startswith(b"#All Molecules"))+2
        assert lines[start].split()[0] == b"0"
        assert lines[start+9].split() == [b"1",b"1"]
        assert lines[start+15].split()[0] == b"1" and lines[start+22].split()[-2] == b"P"
        info = [float(v.split()[1]) for v in lines[start+12:start+15]]
        lines[start+9:start+15] = [b"0\n"]*6
        changed = b"".join(lines)
        save("changed.dat",changed)
        ref = left
        other = frame(stock(folder,"changed",changed,rng),t)
    else:
        shifted = ROOT/(label+"-index")
        rr, cc, _ = cut(shifted,name,at,True)
        ref = frame(rr,t)
        other = frame(cc,t)
        save("changed.dat",(cc/f"restart{t-1}.dat").read_bytes())
    evidence = [label,t,*info]
    for src,dst in [(left,right),(base,right),(single,left),(single,right),
                    (ref,left),(other,left),(other,right)]:
        evidence.extend(match(src,dst) if src else ("-","-"))
    out.writerow([*evidence,cause])
    print(label,t,*evidence[5::2],cause)


bad = {}
for r in table(Path("rust/reports/9vr")/(prefix+".tsv")):
    if any(r["stock_"+k]=="0" for k in ("state","pose","labels","associations","rng")):
        key = tuple(r[k] for k in ("seed","reversible","free_first","stage"))
        bad.setdefault(key,r)
assert len(bad)==8
with (ROOT/"review.tsv").open("w") as data, ZipFile(ROOT/"cases.zip","w") as z:
    out = csv.writer(data,delimiter="\t",lineterminator="\n")
    names = ("original","self","import_vs_rust","import_vs_cpp","control_rust","control_vs_rust","control_vs_cpp")
    out.writerow(["case","step","weight","survival","distance"]+
                 [k+s for k in names for s in ("","_nm")]+["refused"])
    for row in bad.values():
        case(row,out,z)
        data.flush()
