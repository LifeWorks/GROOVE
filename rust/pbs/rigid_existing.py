"""Trimer binding channels declared after the templates, in either product order."""
import csv
from hashlib import sha256
from itertools import product
import os
import shutil
import subprocess

from conditional_join import prepare, widths
from site_switch import root, rust, cpp

late_ab = os.environ.get("DELAY_AB") == "1"
turnover = os.environ.get("RESIDENT_TURNOVER") == "1"
cuts = (0,2) if turnover else (0,1)
initial, alternate = ("ac","ab") if late_ab else ("ab","ac")
orders = ("joint",alternate,"cb")
profiles = ("two","mixed","state")
seeds = (1,17,123)
parts = ("parent","first","added","held","stop","free","open")
outputs = ("copy_numbers_time.dat","trajectory.xyz","final_coords.xyz","rng_state")
if turnover:
    outputs += ("observables_time.dat",)


def setup(folder, boundary, profile, order, distributed=False):
    folder.mkdir()
    prepare(folder,boundary,profile,None)
    path = folder/"model.inp"
    text = path.read_text()
    if distributed:
        text = text.replace("pdbWrite = 100000","pdbWrite = 1\n    bondedComplexWrite = 2\n    assocDissocWrite = true")
    header, data = text.split("start reactions")
    blocks = {"ab":[],"ac":[],"cb":[]}
    formulas = []
    for line in data.split("end reactions")[0].splitlines():
        if "<->" in line:
            left = line.split("<->")[0]
            key = "ab" if "C(" not in left else "ac" if "A(" in left else "cb"
            formulas.append(line)
            blocks[key].append(line)
        elif formulas and line.strip() and not line.lstrip().startswith("#"):
            blocks[key].append(line)
    assert len(formulas) == 9

    def write(name, items, base=""):
        (folder/(name+".inp")).write_text(base+"start reactions\n"+"\n".join(items)+"\nend reactions\n")
    if turnover:
        for kind in "ABC":
            mol = folder/(kind+".mol")
            contents = mol.read_text()
            assert "countTransition = true" in contents
            mol.write_text(contents.replace("countTransition = true","countTransition = false"))
        suffix = {"two":"", "mixed":",x,y,z,w,v", "state":",x~P,y~U"}[profile]
        body = f"C(c1,c2{suffix})"
        rate = "6.4" if boundary == "box" else "2.56"
        blocks[initial].extend([f"    0 -> {body}\n    rate = {rate}\n    observeLabel = fresh",
                                f"    {body} -> 0\n    rate = 2e6\n    observeLabel = lost"])
    write("model",blocks[initial],header)
    seq = {"joint":["joint"],alternate:[alternate,"cb"],"cb":["cb",alternate]}[order]
    blocks["joint"] = blocks[alternate]+blocks["cb"]
    full = blocks[initial].copy()
    for name in seq:
        write(name,blocks[name])
        full.extend(blocks[name])
    write("complete",full,header)
    for name,rate,off in (("disable","0","1e9"),("enable","1e7","0")):
        write(name,[row+f"\n    onRate3Dka = {rate}\n    offRatekb = {off}" for row in reversed(formulas)])
    return seq


def trial(key,writer):
    boundary,profile,order,cut,seed = key
    folder = root/"-".join(map(str,key))
    seq = setup(folder,boundary,profile,order)
    n = len(seq)
    seq.extend(("disable","enable"))

    def launch(tag,source,count,end,stage=None):
        cmd = [rust,"-f","complete.inp" if tag == "original" else "model.inp",
               "--export-cpp","--serial-neighbors","--out",tag,"--until",str(end)]
        for edit in seq[:count]:
            cmd.extend(["-a",edit+".inp"])
        if source is None:
            cmd.extend(["-s",str(seed),"-c","coords"])
        elif stage is None:
            cmd.extend(["-r",source+"/restart.rsdat"])
        else:
            cmd.extend(["--import-cpp",source+"/restart.dat","--cpp-rng",source+"/rng_state",
                        "--cpp-stage",str(stage)])
        with (folder/(tag+".log")).open("w") as f:
            code = subprocess.run(cmd,cwd=folder,stdout=f,stderr=f,timeout=50).returncode
        if code:
            print(*key,tag,(folder/(tag+".log")).read_text()[-290:])
        return code

    def compare(a,b):
        return next((name for name in outputs if (folder/a/name).read_bytes() != (folder/b/name).read_bytes()), "ok")

    def snapshot(tag):
        return (folder/tag/"restart.rsdat").read_bytes()

    def bonds(tag):
        lines = snapshot(tag).splitlines()
        if turnover:
            assert lines[0].split()[1] == b"44"
            assert lines[1].split()[1] in (b"24", b"45")
        return int(lines[1].split()[5+int(turnover)])

    def back(tag, dest, step):
        work = folder/("cpp-"+tag)
        work.mkdir()
        for name in ("restart.dat","rng_state"):
            shutil.copy(folder/tag/name,work)
        ref = cpp if boundary == "box" else root/"sphere"
        with (work/"return.log").open("w") as log:
            status = subprocess.run([ref,"-r","restart.dat","-s",str(seed)],cwd=work,
                                    stdout=log,stderr=log,timeout=45).returncode
        if status:
            return "exit-"+str(status)
        # Compare just the post-cut coordinates, particle counts, and stream.
        width = 5+sum(widths[profile])
        actual = work/"DATA"
        def rows(path):
            return list(csv.reader((path/"copy_numbers_time.dat").read_text().splitlines()))
        a,b = rows(actual), rows(folder/dest)
        if a not in (b,b+b[-1:]):
            return "counts"
        a,b = [(p/"trajectory.xyz").read_bytes().splitlines() for p in (actual,folder/dest)]
        if a not in (b[width:], b[width:]+b[-width:]):
            return "poses"
        if (actual/"final_coords.xyz").read_bytes() != (folder/dest/"final_coords.xyz").read_bytes():
            return "final"
        for i in range(step+1,11):
            p = f"RESTARTS/rng_state{i}"
            if (work/p).read_bytes()[:4996] != (folder/dest/p).read_bytes()[:4996]:
                return "rng-"+str(i)
        return "ok"

    timeline = (("parent",0,cut),("first",1,cut),("added",n,cut),("held",n,3),
                ("stop",n+1,3),("free",n+1,6),("open",n+2,6),("last",n+2,10))
    source = None
    for tag,count,end in timeline:
        assert launch(tag,source,count,end) == 0
        source = tag
    assert launch("continued","held",n,10) == launch("inactive","stop",n+1,10) == 0
    original = "-"
    if cut == 0:
        assert launch("original",None,0,3) == 0
        original = compare("original","held")
    results = []
    for (src,written,_),(dest,count,end) in zip(timeline,[timeline[i] for i in (3,3,3,5,5,7,7)]):
        for prefix,stage in (("n-",None),("s-",written)):
            tag = prefix+src
            code = launch(tag,src,count,end,stage)
            verdict = "exit-"+str(code) if code else compare(tag,dest)
            if stage is None and not code and snapshot(tag) != snapshot(dest):
                verdict = "native"
            results.append(verdict)
    if turnover:
        # v44 stores the live count and next ID at fields 3 and 5.
        def population(tag):
            header = snapshot(tag).splitlines()[1].split()
            return int(header[3]), int(header[5])
        assert population("parent") == population("first") == population("added")
        before, allocated = population("parent")
        live, issued = population("last")
        with (folder/"last"/"observables_time.dat").open() as f:
            names,*obs = csv.reader(f)
        assert names[1:] == ["fresh","lost"]
        # Both labels begin with the original C copy. Losses subtract.
        fresh, lost = map(int,obs[-1][1:])
        created, retired = fresh-1, 1-lost
        assert 3 + created == issued == live + retired
        returns = [before, allocated, live, issued, created, retired]
    else:
        returns = [back(src,dest,t) for src,dest,t in (("held","continued",3),("stop","inactive",3),("open","last",6))]
    counts = [bonds(tag) for tag in ("parent","added","held","free","last")]
    assert counts[0] == counts[1] and counts[3] == 0, counts
    if late_ab:
        with (folder/"held"/"copy_numbers_time.dat").open() as f:
            header,*rows = csv.reader(f)
        column, = [k for k,v in enumerate(header) if v.startswith("A(a1!1).B(")]
        witness = "".join(r[column] for r in rows)
        if cut == 0 and seed == 123 and not turnover:
            assert witness == "0111", (key, witness)
        returns.append(witness)
    writer.writerow([*key,*counts,original,*results,*returns,sha256(snapshot("last")).hexdigest()])
    print(*key,*counts,original,*results,*returns)
    return original not in ("-","ok") or any(x != "ok" for x in results+([] if turnover else returns[:3]))


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    boundary = os.environ["BODY_VOLUME"]
    assert boundary in ("box","sphere")
    failed = 0
    with (root/"bindings.tsv").open("w") as f:
        writer = csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow(["boundary","profile","order","cut","seed","before","added","held","free","last","original",
                         *(s+"_"+tag for tag in parts for s in ("n","s")),
                         *(["live_cut","issued_cut","live","issued","created","retired"] if turnover
                           else ["cpp_held","cpp_stop","cpp_open"]),*(["AB"] if late_ab else []),"native"])
        for key in product((boundary,),profiles,orders,cuts,seeds):
            failed += trial(key,writer)
            f.flush()
    raise SystemExit(int(failed != 0))
