"""Same-side reaction additions on six original compartment types."""
import csv
from hashlib import sha256
from itertools import product

from compartment_partners import root, rust, fixture, outputs, prepare, invoke, compare, returned
from compartment_residents import seeds, trace

modes = ("joint", "inner", "outer", "linked")
parts = ("parent", "first", "added", "held", "release", "free", "restore")


def edits(folder, scene, mode, dotted=".add"):
    if scene == "new":
        rows = (folder/"coords").read_text().splitlines()
        # Move the old reaction partners away, replacing them with D and C.
        for i,j in ((1,4),(5,2)):
            rows[i], rows[j] = rows[i][:30]+rows[j][30:], rows[j][:30]+rows[i][30:]
        (folder/"coords").write_text("\n".join(rows)+"\n")
    text = (fixture/"residents.add").read_text().split("start reactions\n")[1].split("end reactions")[0]
    text = text.replace("T(x","O(x").replace("J(x","I(x").replace("= CT","= CO").replace("= DJ","= DI")
    pos = text.index("    D(z)")
    co, di = text[:pos], text[pos:]
    tx = ("    O(x) + compartment() <-> I(x) + compartment()\n"
          "    onRate3Dka = 1e7\n    offRatekb = 1e7\n    sigma = 0.8\n")
    groups = dict(joint=[text], inner=[di,co], outer=[co,di], linked=[di+tx+co])[mode]

    def save(name, body):
        (folder/(name+dotted)).write_text("start reactions\n"+body+"end reactions\n")
        return name

    seq = [save(f"new{i}",g) for i,g in enumerate(groups)]
    previous = (fixture/"release.add").read_text().split("start reactions\n")[1].split("end reactions")[0]
    changes = "".join(g.splitlines(keepends=True)[0]+"    onRate3Dka = 0\n    offRatekb = 1e9\n"
                      for g in (co,di))
    release = previous+changes
    if mode == "linked":
        release += tx.splitlines(keepends=True)[0]+"    onRate3Dka = 0\n    offRatekb = 0\n"
    save("unbind", release)
    reactivate = release.replace("onRate3Dka = 0","onRate3Dka = 1e7").replace("offRatekb = 1e9","offRatekb = 0")
    if mode == "linked":
        reactivate = reactivate.rsplit("offRatekb = 0", 1)[0]+"offRatekb = 1e7\n"
    save("enable", reactivate)
    return seq


def trial(key, writer, frames):
    scene, mode, seed = key
    folder = root/"-".join(key)
    assert prepare(folder, "cross" if scene == "cross" else "close") == "IBCODA"
    seq = edits(folder, scene, mode)
    n = len(seq)
    seq.extend(("unbind","enable"))

    def go(tag, source, count, end, stage=None):
        cmd = [rust,"-f","model.inp","--export-cpp","--until",str(end),"--out",tag]
        for edit in seq[:count]:
            cmd.extend(["-a", edit+".add"])
        if not source:
            cmd.extend(["-s",seed,"-c","coords"])
        elif stage is None:
            cmd.extend(["-r",source+"/restart.rsdat"])
        else:
            cmd.extend(["--import-cpp",source+"/restart.dat","--cpp-rng",source+"/rng_state",
                        "--cpp-stage",str(stage)])
        code = invoke(folder, tag, cmd)
        if code:
            print(key, tag, (folder/(tag+".log")).read_text()[-400:])
        return code

    def saved(tag):
        lines = (folder/tag/"restart.rsdat").read_text().splitlines()
        step, count = map(int, lines[1].split()[1:3])
        assert count == 6 and list(range(6)) == [int(r.split()[0]) for r in lines[3:9]]
        return step, int(lines[1].split()[5]), lines[2:9]

    cut = 1 if scene == "old" else 0
    timeline = (("parent",0,cut),("first",1,cut),("added",n,cut),("held",n,3),
                ("release",n+1,3),("free",n+1,6),("restore",n+2,6),("last",n+2,10))
    source = None
    for tag, count, end in timeline:
        assert go(tag, source, count, end) == 0
        source = tag
    assert saved("parent") == saved("first") == saved("added")
    assert saved("held") == saved("release") and saved("free") == saved("restore")
    bonds = [saved(t)[1] for t in ("parent","held","free","last")]
    assert bonds[0] == 2*(scene == "old") and bonds[2] == 0, (key, bonds)
    assert go("continued","held",n,10) == go("paused","release",n+1,10) == 0
    results = []
    for (src, written, _), (dest, count, end) in zip(timeline, [timeline[i] for i in (3,3,3,5,5,7,7)]):
        for prefix, stage in (("n-",None), ("s-",written)):
            tag = prefix+src
            code = go(tag,src,count,end,stage)
            decision = "exit-"+str(code) if code else compare(folder/tag,folder/dest)
            if stage is None:
                assert not code and (folder/tag/"restart.rsdat").read_bytes() == (folder/dest/"restart.rsdat").read_bytes()
            results.append(decision)
    for src, target, t in (("held","continued",3),("release","paused",3),("restore","last",6)):
        results.append(returned(folder, src, target, t, seed, True))
    pairs = ["AB","CD"]+(["OI"] if mode == "linked" else [])
    history = []
    for label, first, end in (("parent",0,cut),("held",cut,3),("free",3,6),("last",6,10)):
        series = trace(folder/label, pairs, first, end)
        if history:
            assert series.pop(0) == history[-1]
        history.extend(series)
    assert len(history) == 11
    for i,kinds in enumerate(history):
        if 4 <= i <= 6:
            assert all(kinds[j] == history[3][j] for j in (0,3))
        frames.writerow([*key, i, kinds])
    writer.writerow([*key,*bonds,*results,*(sha256((folder/"last"/name).read_bytes()).hexdigest() for name in outputs)])
    print(*key, *bonds, *results)
    return any(r != "ok" for r in results)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    failed = 0
    with (root/"returns.tsv").open("w") as f, (root/"history.tsv").open("w") as g:
        writer, frames = [csv.writer(h, delimiter="\t", lineterminator="\n") for h in (f,g)]
        writer.writerow(["scene","mode","seed","before","step3","step6","step10",
                         *(p+"_"+name for name in parts for p in ("n","s")),
                         "cpp_held","cpp_free","cpp_reopen",*outputs])
        frames.writerow(["scene","mode","seed","step","kinds"])
        for key in product(("old","new","cross"), modes, seeds):
            failed += trial(key,writer,frames)
            f.flush()
            g.flush()
    raise SystemExit(int(failed != 0))
