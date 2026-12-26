"""Check the omitted reverse against previously saved controls in both directions."""
from collections import Counter
import csv
from pathlib import Path
import subprocess
from zipfile import ZipFile

from point_classes_exchange import fields, sample, delta, unpack_archive
from point_release_reference import cases, inputs, reports
from point_mixed_exchange import compare, frame
from rank_regions import ROOT, BIN, table
from resident_contacts import prepare, active

DATA = Path("rust/reports")


def transfer():
    for d in ("back", "zero"):
        unpack_archive(DATA/"9ud"/d, [x[0] for x in cases(d)], inputs, reports)
    sheets = {}
    for direction in ("back","zero"):
        for mode in ("history", "cuts"):
            records = table(DATA/"9ue/fixed"/direction/(mode+".tsv"))
            assert len(records) == 360
            sheets[direction,mode] = {(r["case"],int(r["step"])):r for r in records}
    stats = Counter()
    with (ROOT/"stock.tsv").open("w") as fp:
        out = csv.writer(fp,delimiter="\t",lineterminator="\n")
        out.writerow("case step reverse fields raw rng rate imported suffix equal_zero reason".split())
        for name, order, _, _ in cases("back"):
            control = name.replace("back-", "zero-")
            a, b = ROOT/name, ROOT/control
            p, q = [(folder/"parms.inp").read_text() for folder in (a,b)]
            assert p.count("offRatekb = 988.19") == 1 and p.replace("offRatekb = 988.19","offRatekb = 0") == q
            assert all((a/k).read_bytes() == (b/k).read_bytes() for k in inputs if k != "parms.inp")
            for step in range(1,11):
                left, right = a/"RESTARTS", b/"RESTARTS"
                checks, error = delta(sample(left,step),sample(right,step))
                txt = [(f/f"restart{step}.dat").read_bytes() for f in (left,right)]
                equal_rng = (left/f"rng_state{step}").read_bytes() == (right/f"rng_state{step}").read_bytes()
                parts = [raw.split(b"#") for raw in txt]
                assert all(row[3].strip().startswith(b"Reactions") for row in parts)
                equal_data = parts[0][:3]+parts[0][4:] == parts[1][:3]+parts[1][4:]
                x,y = [row[3].splitlines() for row in parts]
                assert len(x)==len(y)
                different = [(s,t) for s,t in zip(x,y) if s!=t]
                single = len(different)==1 and tuple(map(float,different[0])) == (988.19,0.)
                yes = checks==[1]*6 and error==0 and equal_rng and equal_data and single
                stats["identical" if yes else "residual"] += 1
                zero = sheets["zero","cuts"][control,step]
                other = sheets["back","cuts"][name,step]
                fresh = sheets["zero","history"][control,step]
                n = 10-step
                hit = all(fresh[k]=="1" and zero["cut_"+k]=="1" and int(zero["tail_"+k])==n for k in fields)
                assert zero["read"]=="1" and hit
                stats["zero_suffix"] += n
                if other["read"] == "1":
                    assert all(other["cut_"+k]=="1" for k in fields)
                    stats["accepted"] += 1
                    stats["suffix"] += n
                    for k in fields:
                        stats["active_"+k] += int(other["tail_"+k])
                else:
                    assert step==1 and "overlapping free pair" in other["reason"]
                    stats["refused"] += 1
                out.writerow([name,step,int(order.index("b")<order.index("c")),"".join(map(str,checks)),
                              int(equal_data),int(equal_rng),int(single),other["read"],n,int(hit),other["reason"]])
    print("original pairs",dict(stats))
    assert (stats["accepted"],stats["suffix"],stats["refused"],stats["zero_suffix"]) == (354,1566,6,1620)
    assert [stats["active_"+k] for k in fields] == [1494,642,1494,1494,642,1494]
    return stats["identical"] == 360


def resident():
    base = DATA/"9vs"
    original = [r["case"] for r in table(base/"plane.tsv") if r["step"]=="10" and not r["case"].endswith("paused")]
    assert len(original)==4
    ok = True
    with ZipFile(base/"plane.zip") as z, (ROOT/"resident.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t",lineterminator="\n")
        out.writerow("case incoming active stock parked active_match active_nm old_match old_nm off_match off_nm".split())
        for case in original:
            folder = ROOT/case
            prepare(folder,1,int(case.split("-")[2]))
            def saved(name,path,rng):
                dst = folder/name
                dst.mkdir()
                (dst/"restart.dat").write_bytes(z.read(case+"/"+path))
                (dst/"rng_state").write_bytes(z.read(case+"/"+rng))
                return frame(dst)
            source=saved("source","restart.dat","rng_state")
            prior=saved("prior","rust.dat","rust.rng")
            stock=saved("stock","stock.dat","stock.rng")
            (folder/"off.inp").write_text("start reactions\nC(s)+B(s~U)<->C(s)+B(s~P)\nonRate3Dka=1e6\noffRatekb=0\nend reactions\n")
            def replay(dest,edit):
                cmd=[BIN/"nerdss-rs","-f","model.inp","--serial-neighbors",*active,*edit,
                     "--import-cpp","source/restart.dat","--cpp-rng","source/rng_state",
                     "--cpp-stage","4","--until","10","--export-cpp","--out",dest]
                subprocess.run(cmd,cwd=folder,check=True,timeout=45)
                return frame(folder/dest)
            live=replay("live",[])
            parked=replay("parked",["-a","off.inp"])
            def record(state):
                return "".join(s[4] for s in state[0][0] if s[2]=="1")+"/"+str(state[2]["byC"])
            item = [case,*map(record,(source,live,stock,parked))]
            for a,b,expected in [(live,prior,"11111"), (live,stock,"00010"), (parked,stock,"11111")]:
                bits,error=compare(a,b)
                value="".join(map(str,bits))
                item.extend([value,error])
                ok &= value==expected
            changed=[(a[4],b[4]) for a,b in zip(source[0][0], live[0][0]) if a[2]=="1" and a[4]!=b[4]]
            ok &= changed==[("P","U")] and stock[2]["byC"]==2 and live[2]["byC"]==1
            out.writerow(item)
            print(*item)
    return ok


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    original = transfer()
    order = resident()
    raise SystemExit(int(not (original and order)))
