"""Compare two rate edits on mixed free, binding and contact declarations."""
from collections import Counter
import csv
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory

from point_contact_exchange import RUN, digest, incoming, run
from point_contact_stages import native, options, text
from point_mixed_exchange import load

FIELDS = ("stage case origin step delay reads histories order same_first same_second "
          "same_end first_order restored_order final_sha256 rng_sha256 reason first_templates second_templates restored_rules").split()


def edit(src, kind):
    def make(reset):
        body = "start reactions\n"
        if kind != "oneway":
            on,off = ("988.19","99.15") if reset else ("205","302")
            body += ("A(s)+B(s~U)<->A(s)+B(s~P)\n"
                     f"onRate3Dka={on}\noffRatekb={off}\n")
        if kind in ("middle","last","double"):
            body += "B(s~U)->B(s~P)\nrate="+("2000000" if reset else "250000")+"\n"
        if kind not in ("middle","last"):
            body += "B(s~P)->B(s~U)\nrate="+("1000000" if reset else "750000")+"\n"
        if kind not in ("before","after"):
            on,off = ("988.19","1000000") if reset else ("602","1300000")
            body += ("C(s)+D(s)<->C(s!1).D(s!1)\n"
                     f"onRate3Dka={on}\noffRatekb={off}\n")
        return body+"end reactions\n"
    (src/"change.inp").write_text(make(False))
    (src/"reset.inp").write_text(make(True))
    (src/"schedule.inp").write_text("start parameters\ntransitionWrite=2\nend parameters\n")


def blocks(saved):
    raw = (saved/"restart.dat").read_bytes()
    data = raw.split(b"#MolTemplates",1)[1].split(b"#All Molecules and coordinates",1)[0]
    assert b"#Reactions" in data
    return data.split(b"#Reactions",1)


def records(saved):
    return sha256(b"#Reactions".join(blocks(saved))).hexdigest()


def equal(a,b):
    return int(all((a/name).read_bytes()==(b/name).read_bytes()
                   for name in ("restart.rsdat","restart.dat","rng_state")))


def stage(row, src, root, parent):
    step = row["step"]+row["delay"]
    first = options("schedule","change")
    both = first+options("reset")
    row["first_order"] = records(parent)
    changed = run(src,root/"first",step,native(parent)+first)
    saved = (changed/"restart.dat").read_text()
    assert (" PS1 " in saved)==(row["stage"]=="9rw")
    row["histories"] = int(saved.split(" PC1 ")[1].split()[2])
    assert records(changed)!=row["first_order"]
    reset = run(src,root/"reset",step,native(changed)+both)
    row["restored_order"] = records(reset)
    row["order"] = int(row["first_order"]==row["restored_order"])
    # Templates include transition statistics. Compare every byte
    # on the two sides of each edit at a common simulation time.
    immediate = changed if not row["delay"] else run(
        src,root/"immediate",row["step"],native(parent)+first)
    row["first_templates"] = int(blocks(parent)[0]==blocks(immediate)[0])
    row["second_templates"] = int(blocks(changed)[0]==blocks(reset)[0])
    row["restored_rules"] = int(blocks(parent)[1]==blocks(reset)[1])
    origin = run(src,root/"origin",step,text(parent)+first)
    selected = run(src,root/"import",step,text(changed)+first+["--cpp-stage","1"])
    row["same_first"] = equal(changed,origin)*equal(changed,selected)
    again = run(src,root/"again",step,text(changed)+both)
    row["same_second"] = equal(reset,again)
    direct = run(src,root/"direct",10,native(changed)+both)
    returned = run(src,root/"returned",10,text(reset)+both+["--cpp-stage","2"])
    row["same_end"] = equal(direct,returned)
    row["final_sha256"] = digest(direct/"restart.rsdat")
    row["rng_sha256"] = digest(direct/"rng_state")


def cases(root, label, prior):
    with Path(f"rust/reports/{prior}/exchange.tsv").open() as f:
        old = {(r["case"],int(r["step"])):r for r in csv.DictReader(f,delimiter="\t")}
    srcdir = root/label
    srcdir.mkdir()
    for case in sorted({r["case"] for r in load(srcdir,label)}):
        src = srcdir/case
        edit(src,case.split("-")[1])
        for t in (1,4):
            for origin,args in (("cpp",incoming(src,t)),("rust",["-s",case[-1],"-c","initial.txt"])):
                record = old[case,t]
                try:
                    parent = run(src,src/f"{origin}-{t}",t,args)
                except ValueError as e:
                    assert origin=="cpp" and record["read"]=="0" and str(e)==record["reason"]
                    parent = None
                else:
                    assert origin=="rust" or record["read"]=="1"
                for delay in (0,2):
                    row = dict(stage=label,case=case,origin=origin,step=t,delay=delay,
                               reads=int(parent is not None))
                    if parent is None:
                        row["reason"] = record["reason"]
                    else:
                        with TemporaryDirectory(dir=root) as folder:
                            try:
                                stage(row,src,Path(folder),parent)
                            except ValueError as e:
                                row["reason"] = str(e)
                    yield row


def main():
    failed = Counter()
    with TemporaryDirectory(dir="/tmp") as root, (RUN/"edits.tsv").open("x") as f:
        out = csv.DictWriter(f,fieldnames=FIELDS,restval="-",delimiter="\t",lineterminator="\n")
        out.writeheader()
        n = 0
        for label,prior in (("9rq","9rs"),("9rw","9ry")):
            for r in cases(Path(root),label,prior):
                n += 1
                out.writerow(r)
                if r["reads"] and any(r.get(k)!=1 for k in (
                        "first_templates","second_templates","restored_rules",
                        "same_first","same_second","same_end")):
                    key = r.get("reason","records differ")
                    if not failed[key]:
                        print(r)
                    failed[key] += 1
                if n%32==0:
                    f.flush()
                    print(label,n,"rows",sum(failed.values()),"failed")
        assert n==1024 and not failed, (n,failed)


if __name__=="__main__":
    main()
