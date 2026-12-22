"""Exercise rate-only v8 and v22 stages before the first species addition."""
import csv
from hashlib import sha256
from itertools import product
import shutil
from site_switch import cpp, root, rust
from surface_sequence import prepare, run, counts
from surface_exchange import frames, compare

files = ("low","stop","pulse","open","B.inp","C.inp","D.inp")


def make(d,boundary,case,copies):
    sites = prepare(d,boundary,case,copies)
    for i,letter in enumerate("BCD"):
        path = d/(letter+".inp")
        text = path.read_text().replace(f"nItr = {21+10*i}","nItr = 11")
        path.write_text(text.replace("offRateMacro = 1.0","offRateMacro = 0").replace("offRateMacro = 1 #","offRateMacro = 0 #"))
    formula = next(row.strip() for row in (d/"model.inp").read_text().splitlines() if "<->" in row)
    for name,on,off in [("low","10","0"),("stop","0","0"),("pulse","0","1e12"),("open","2","0")]:
        ka,kb = ("onRate3DMacro","offRateMacro") if name=="open" else ("onRate3Dka","offRatekb")
        (d/name).write_text(f"start reactions\n    {formula}\n    {ka} = {on}\n    {kb} = {off}\nend reactions\n")
    return sites


def check(boundary,case,copies,seed):
    d = root/"-".join(map(str,(boundary,case,copies,seed)))
    sites = make(d,boundary,case,copies)
    initial = ["-s",str(seed)]
    if case=="held":
        initial.extend(["-c","start.txt"])

    def solve(label,n,args,end=10,stage=None):
        cmd = [rust,"-f","model.inp","--out",label,"--until",str(end),"--export-cpp"]
        for file in files[:n]:
            cmd.extend(["-a",file])
        if n>4:
            cmd.append("--serial-neighbors")
        if stage is not None:
            cmd.extend(["--cpp-stage",str(stage)])
        run(d,label,[*cmd,*args])

    def native(label):
        return ["-r",label+"/restart.rsdat"]

    def serial(label):
        return ["--import-cpp",label+"/restart.dat","--cpp-rng",label+"/rng_state"]

    def state(label):
        return (d/label/"restart.rsdat").read_bytes()

    def single(where):
        with (where/"copy_numbers_time.dat").open() as f:
            header,*rows = csv.reader(f)
        result = {}
        for t,*fields in rows:
            m,a,x,ma = map(int,fields)
            assert m+ma==sites and x+ma==a==copies
            i = round(float(t)*1e7)
            assert i not in result or result[i]==fields
            result[i]=fields
        return header,result

    def comparison(want,other,at,foreign=False):
        source = d/want
        actual = other/"DATA" if foreign else other
        labels,ref = single(source)
        header,rows = single(actual)
        assert header==labels and sorted(rows)==list(range(at,11))
        xyz,poses = frames(source),frames(actual)
        assert sorted(poses)==list(range(at+int(foreign and at>0),11))
        for i in range(at,11):
            if rows[i]!=ref[i]:
                return f"count-{i}"
            if i>at:
                name = f"RESTARTS/rng_state{i}"
                if (source/name).read_bytes()[:4996]!=(other/name).read_bytes()[:4996]:
                    return f"rng-{i}"
            if i in poses and xyz[i]!=poses[i]:
                return f"xyz-{i}"
        if (source/"final_coords.xyz").read_bytes()!=(actual/"final_coords.xyz").read_bytes():
            return "final"
        return "ok"

    def returned(label,cut,want,at,grown=False):
        dest = d/label
        dest.mkdir()
        for file in ("restart.dat","rng_state"):
            shutil.copy(d/cut/file,dest)
        run(dest,"reader",[cpp,"-r","restart.dat","-s",str(seed)])
        if grown:
            return compare(d/want,dest,at,sites,copies,True)
        return comparison(want,dest,at,True)

    run(d,"cpp",[cpp,"-f","model.inp",*initial])
    solve("fresh",0,initial)
    fresh = comparison("fresh",d,0,True)
    solve("parent",0,initial,1)
    bound = int(single(d/"parent")[1][1][-1])
    solve("direct",7,native("parent"))
    counts(d/"direct",sites,copies)
    old = ["--import-cpp","RESTARTS/restart1.dat","--cpp-rng","RESTARTS/rng_state1"]
    solve("original",7,old)
    assert compare(d/"direct",d/"original",1,sites,copies)=="ok"
    previous = "parent"
    versions = []
    for n in range(1,8):
        name = f"p{n}"
        solve(name,n,native(previous),1)
        versions.append(state(name).split()[1].decode())
        solve(f"n{n}",7,native(name))
        assert state(f"n{n}")==state("direct")
        solve(f"s{n}",7,serial(name),stage=n)
        assert compare(d/"direct",d/f"s{n}",1,sites,copies)=="ok"
        previous = name

    solve("parked",2,native("parent"))
    assert all(int(v[-1])==bound for v in single(d/"parked")[1].values())
    park = returned("held_back","p2","parked",1)
    solve("wait",2,native("p1"),3)
    solve("pulsed",3,native("wait"))
    solve("pending",3,serial("wait"),3)
    solve("released",3,native("pending"),4)
    assert int(single(d/"released")[1][4][-1])==0
    pulse = returned("pulse_back","pending","pulsed",3)
    solve("reopen",4,native("released"),4)
    solve("active",4,native("released"))
    solve("active_split",4,native("reopen"))
    assert state("active_split")==state("active")
    solve("active_import",4,serial("reopen"))
    assert comparison("active",d/"active_import",4)=="ok"
    active = returned("active_back","reopen","active",4)
    solve("later",7,native("released"))
    solve("after",7,serial("reopen"))
    assert compare(d/"later",d/"after",4,sites,copies)=="ok"
    solve("cut",7,native("reopen"),6)
    solve("split",7,native("cut"))
    assert state("split")==state("later")
    solve("read",7,serial("cut"))
    assert compare(d/"later",d/"read",6,sites,copies)=="ok"
    final = returned("grown_back","cut","later",6,True)
    return [bound,",".join(versions),9,12,fresh,park,pulse,active,final,
            *[sha256(state(name)).hexdigest() for name in ("direct","pulsed","active","later")]]


if __name__=="__main__":
    with (root/"surface_prefix.tsv").open("w") as out:
        w = csv.writer(out,delimiter="\t",lineterminator="\n")
        w.writerow("boundary case copies seed bound versions native imports fresh park pulse active grown direct_sha pulsed_sha active_sha later_sha".split())
        passed = 0
        for b,(c,n),s in product(("box","sphere"),(("held",1),("free",8)),(123,17,1,832,23,61,99,314)):
            row = check(b,c,n,s)
            w.writerow([b,c,n,s,*row])
            out.flush()
            print(b,c,n,s,*row[:9])
            passed += row[4:9]==["ok"]*5
        assert passed==32,passed
