"""Serial point conversion continuations with repeated rate changes."""
from pathlib import Path
from tempfile import TemporaryDirectory
import csv
import re
import math
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo
import sys
import tarfile
from point_contact_exchange import BASE, RUN, cut, digest, incoming, run

FIELDS = ("case source start edit elapsed histories active previous switched restored "
          "origin_sha256 edited_sha256 returned_sha256 final_sha256 rng_sha256 status").split()
EDITS = {"live":("205","302"), "stop":("988.19","0"), "near":("988.19","988.190000001")}


def options(*names):
    return [arg for name in names for arg in ("-a", name+".inp")]


def rates(on,off):
    return ("start reactions\nA(s)+B(s~U)<->A(s)+B(s~P)\n"
            f"onRate3Dka={on}\noffRatekb={off}\nend reactions\n")


def native(path):
    return ["-r",path/"restart.rsdat"]


def text(path):
    return ["--import-cpp",path/"restart.dat","--cpp-rng",path/"rng_state"]


def marker(path):
    row, = (line for line in (path/"restart.dat").read_text().splitlines() if " PC1 " in line)
    writer,source,n,*entries = map(int,row.split(" PC1 ")[1].split())
    assert len(entries) == n
    return writer,source,n


def reject(src,work,label,t,arguments,message):
    try:
        run(src,work/label,t,arguments)
    except ValueError as error:
        assert message in str(error), str(error)
        return
    raise AssertionError((src,label,"expected refusal"))


def same(a,b):
    for file in ("restart.rsdat","restart.dat","rng_state"):
        assert (a/file).read_bytes() == (b/file).read_bytes(), (a,b,file)
    return digest(a/"restart.rsdat")


def stage(src,work,case,source,t,key,parent,original,plain,initial,delta):
    step = t+delta
    first = options("schedule",key)
    both = first+options("restore")
    if not delta:
        selected = run(src,work/"stage0",t,plain+["--cpp-stage","0"]+both)
        marked = run(src,work/"marked",t,text(parent)+both)
        base = run(src,work/"base",t,native(parent)+both)
        same(selected,base)
        same(marked,base)
        reject(src,work,"unset",t,plain+both,"--cpp-stage")
        reject(src,work,"wrong",t,text(parent)+["--cpp-stage","1"]+both,"disagrees with PC1")
    edited = run(src,work/"edited",step,native(parent)+first)
    writer,history,active = marker(edited)
    assert writer != original and history in (writer,original)
    selected = run(src,work/"selected",step,text(edited)+["--cpp-stage","1"]+first)
    saved = same(edited,selected)
    sites,coords,*_ = cut(edited)
    separation = math.dist(coords[:3],coords[3:])
    if key=="stop" and delta and sites[1][-2]=="P" and "-zero-back-" not in case and separation < 2-1e-10:
        # With no active P channel, the old geometry can be valid under
        # the writer and incompatible with the requested reactivation.
        same(edited,run(src,work/"previous",step,native(edited)+first))
        for label,begin in (("native",native(edited)),("serial",text(edited))):
            reject(src,work,label,step,begin+both,"overlapping free pair")
        assert not active
        name = f"{case}/{source}/{t}/{delta}"
        with ZipFile(RUN/"refused.zip","a") as z:
            for file in ("restart.rsdat","restart.dat","rng_state"):
                z.writestr(ZipInfo(name+"/"+file),(edited/file).read_bytes(),compress_type=ZIP_DEFLATED)
        print(name,"reactivation refused",separation)
        return [case,source,t,key,delta,initial,active,int(writer!=history),"-","-",
                digest(parent/"restart.rsdat"),saved,"-","-","-","reactivation"]
    returned = run(src,work/"native",step,native(edited)+both)
    imported = run(src,work/"serial",step,text(edited)+both)
    resumed = same(returned,imported)
    last,prev,restored = marker(returned)
    assert last not in (writer,original) and prev in (writer,original,last)
    assert restored <= active
    if not delta:
        same(base,returned)
    final = run(src,work/"final",10,native(edited)+both)
    replay = run(src,work/"replay",10,text(returned)+["--cpp-stage","2"]+both)
    result = same(final,replay)
    return [case,source,t,key,delta,initial,active,int(writer!=history),int(last!=prev),
            restored,digest(parent/"restart.rsdat"),saved,resumed,result,digest(final/"rng_state"),"continued"]


def cases(tar,root):
    with (BASE/"archive.tsv").open() as f:
        original = {(row["case"],int(row["step"])):row for row in csv.DictReader(f,delimiter="\t")
                    if row["variant"] == "nominal"}
    for case in sorted({key for key,_ in original}):
        if not re.fullmatch("(box|sphere)-(reverse|back|zero-back|equal-back)-[1-4]",case):
            continue
        print(case)
        src = root/case
        src.mkdir()
        for file in ("parms.inp","initial.txt","A.mol","B.mol"):
            (src/file).write_bytes(tar.extractfile(f"{case}/nominal/{file}").read())
        off, = re.findall(r"offRatekb = (\S+)",(src/"parms.inp").read_text())
        (src/"restore.inp").write_text(rates("988.19",off))
        (src/"schedule.inp").write_text("start parameters\ntransitionWrite=2\nend parameters\n")
        for key,edit in EDITS.items():
            (src/(key+".inp")).write_text(rates(*edit))
        for t in (1,4):
            for key,file in [("text",f"restart{t}.dat"),("gsl",f"rng_state{t}")]:
                (src/file).write_bytes(tar.extractfile(f"{case}/nominal/{file}").read())
                assert digest(src/file) == original[case,t][key]
            for source in ("cpp","rust"):
                initial = incoming(src,t) if source=="cpp" else ["-s",case[-1],"-c","initial.txt"]
                parent = run(src,src/(source+str(t)),t,initial)
                writer,history,n = marker(parent)
                assert writer == history
                if source=="cpp":
                    plain = initial
                else:
                    path = parent/"plain.dat"
                    path.write_text(re.sub(r" PC1 [^\n]*","",(parent/"restart.dat").read_text()))
                    plain = ["--import-cpp",path,"--cpp-rng",parent/"rng_state"]
                for key in EDITS:
                    for delta in (0,1,3):
                        with TemporaryDirectory(dir=root) as tmp:
                            yield stage(src,Path(tmp),case,source,t,key,parent,writer,plain,n,delta)


def main():
    n = 0
    refused = 0
    with tarfile.open(BASE/"serial.tar.gz") as tar, TemporaryDirectory(dir="/tmp") as tmp, \
            (RUN/"stages.tsv").open("x") as f:
        out = csv.writer(f,delimiter="\t",lineterminator="\n")
        out.writerow(FIELDS)
        for row in cases(tar,Path(tmp)):
            out.writerow(row)
            n += 1
            refused += row[-1] != "continued"
            if n%9==0:
                f.flush()
    assert n == 1152, n
    print(n-refused,"paired continuations",refused,"reactivation refusals")
    assert not refused, refused


if __name__ == "__main__":
    main()
