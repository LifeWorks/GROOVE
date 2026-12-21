"""Isolated PBS probe for final binary64 coordinates and serial continuations."""
import csv
import math
import re
import shutil
import subprocess
import sys
from array import array
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path.cwd().parent
cpp = Path("bin/nerdss").resolve()
exe = root / "cargo/release/nerdss-rs"


def instrument():
    def insert(file, key, code):
        p = Path(file)
        s = p.read_text()
        assert s.count(key) == 1
        p.write_text(s.replace(key, code + key))
    insert("src/io/write_xyz.cpp", "    int numWritten", """
    std::ofstream raw(filename+".raw", std::ios::binary);
    auto dump = [&](const Coord& p) {
        for (double v: {p.x,p.y,p.z}) raw.write(reinterpret_cast<char*>(&v),sizeof(v));
    };
    for (const auto& m : moleculeList) {
        if (molTemplateList[m.molTypeIndex].isImplicitLipid) continue;
        dump(m.comCoord);
        for (const auto& site : m.interfaceList) dump(site.coord);
    }
""")
    insert("rust/src/output.rs", "                        self.frame(&mut out, false)", """
                        if i == end {
                            let mut raw = BufWriter::new(File::create(dir.join("final_coords.xyz.raw")).map_err(io_err)?);
                            for p in &self.particles {
                                for d in std::iter::once(&[0.; 3]).chain(&p.offsets) {
                                    for (a,b) in p.center.iter().zip(d) {
                                        raw.write_all(&(a+b).to_ne_bytes()).map_err(io_err)?;
                                    }
                                }
                            }
                            raw.flush().map_err(io_err)?;
                        }
""")


def record(d, label, args):
    with (d/(label+".log")).open("wb") as out:
        try:
            return subprocess.run(args, cwd=d, stdout=out, stderr=out, timeout=360).returncode
        except subprocess.TimeoutExpired:
            return "timeout"


def numbers(p):
    a = array("d")
    a.frombytes(p.read_bytes())
    assert all(math.isfinite(v) for v in a) and len(a) % 3 == 0
    return a


def rx(p):
    return next((r.split(b" RX1 ")[1] for r in p.read_bytes().splitlines() if b" RX1 " in r), None)


def compare(case):
    i, version, model, seed, t, end = case
    axial = i.startswith("fiber-")
    coords_file = (model.parent / "contact.txt").resolve()
    base = root/f"{i}-{seed}-{t}"
    base.mkdir()
    inp = base/"model.inp"
    text = model.read_text()
    for p in model.parent.glob("*.mol"):
        shutil.copy(p, base)
    shape = i
    if i.startswith("fiber-multi-"):
        _, _, promoter, name = i.split("-")
        shape = "fiber-" + name
        bulk = base / ("R.mol" if promoter == "A" else "A.mol")
        shutil.copy(model.parent / ("bulk-" + promoter) / bulk.name, bulk)
    if shape == "fiber-parallel":
        coords_file = (model.parent / "parallel.txt").resolve()
    if shape in ("fiber-chain","fiber-dense","fiber-double"):
        x = {"fiber-chain":([-3,1],[-1,3]),
             "fiber-dense":([-7,-3,1,5],[-5,-1,3,7]),
             "fiber-double":([-81,79],[-79,81])}[shape]
        text = text.replace("A : 1",f"A : {len(x[0])}").replace("R : 1",f"R : {len(x[1])}")
        positions = "".join(f"{line[:30]}{v:8.3f}{line[38:]}\n"
                            for line,group in zip(coords_file.read_text().splitlines(),x) for v in group)
        coords_file=base/"coords"
        coords_file.write_text(positions)
    if i in ("empty", "reuse", "zero"):
        text = text.replace("gag : 1", {"empty":"gag : 1", "zero":"gag : 0", "reuse":"gag : 12"}[i])
        text = text.replace("0.000033", "0.005" if i == "empty" else "0.02")
        text = text.replace("onRate3Dka = 1\n", "onRate3Dka = "+("5000000" if i == "empty" else "500000")+"\n")
    text = re.sub(r"(?mi)^[ \t]*(?:RNGwrite|checkPoint|timeWrite|trajWrite|restartWrite|nItr)[ \t]*=.*\n", "", text)
    period = math.gcd(end, t)
    text, n = re.subn(r"(?mi)^([ \t]*start parameters.*)$", rf"\1\n    nItr = {end+1}\n    timeWrite = {period}\n    trajWrite = {period}\n    restartWrite = {period}\n    checkPoint = {period}\n    RNGwrite = 1", text)
    assert n == 1
    inp.write_text(text)
    model_args = [exe, "-f", inp, "--serial-neighbors", "--export-cpp"]
    def rust(label, stop, source=None, state=None):
        args = ["-s", str(seed)] if source is None else ["--import-cpp", source, "--cpp-rng", state]
        if axial and source is None:
            args.extend(["-c", coords_file])
        status = record(base, label, model_args + args + ["--until",str(stop),"--out",label])
        return status
    rows = []
    live = "-"
    def save(path, status, xyz=None, rng=None, archive=None):
        row = [i, version, seed, t, end, live, path, status]
        fields = ["-"]*6
        if not status and xyz:
            ref = base/"direct"
            a, b = (numbers(Path(str(x)+".raw")) for x in (ref/"final_coords.xyz",xyz))
            assert len(a) == 3 * int((ref/"final_coords.xyz").read_bytes().splitlines()[0])
            fields = [int((ref/"final_coords.xyz").read_bytes()==xyz.read_bytes()),
                      int((ref/"rng_state").read_bytes()==rng.read_bytes()),len(b),
                      "-", "-", "-"]
            if len(a)==len(b):
                fields[3:5] = [sum(x!=y for x,y in zip(a,b)),max((abs(x-y) for x,y in zip(a,b)),default=0)]
            if version=="18":
                assert rx(ref/"restart.dat")
                fields[5] = int(rx(ref/"restart.dat")==rx(archive))
        rows.append(row+fields)
    def check_rust(label, data, state):
        here = base/label
        save(label, rust(label,end,data,state), here/"final_coords.xyz",here/"rng_state",here/"restart.dat")
    for label,stop in (("split",t),("direct",end)):
        code = rust(label,stop)
        if code:
            save(label,code)
            return rows
    data, state = base/"split/restart.dat",base/"split/rng_state"
    if version=="18":
        live = int(rx(data).split()[3])
    check_rust("reload",data,state)
    d = base/"cpp"
    d.mkdir()
    raw,n = re.subn(b"(?m)^RNGwrite = [01]$",b"RNGwrite = 1",data.read_bytes())
    assert n==1
    (d/"restart.dat").write_bytes(raw)
    shutil.copy(state,d)
    code = record(d,"cpp",[cpp,"-r","restart.dat","-s",str(seed)])
    back,stream = d/f"RESTARTS/restart{end}.dat", d/f"RESTARTS/rng_state{end}"
    save("cpp",code,d/"DATA/final_coords.xyz",stream,back)
    if not code:
        check_rust("back",back,stream)
    if version!="18":
        fresh = base/"fresh"
        fresh.mkdir()
        shutil.copy(inp, fresh)
        for p in base.glob("*.mol"):
            shutil.copy(p, fresh)
        coords = ["-c", coords_file] if axial else []
        code = record(fresh,"original",[cpp,"-f","model.inp","-s",str(seed),*coords])
        if not code:
            check_rust("original",fresh/f"RESTARTS/restart{t}.dat",fresh/f"RESTARTS/rng_state{t}")
        else:
            save("fresh",code)
    return rows


def main():
    with open("rust/reports/567d38852001/exchange.tsv") as f:
        models = list(csv.DictReader(f,delimiter="\t"))
    cases = [(i,"18",Path(models[3]["path"]),s,t,end)
             for i,t,end in [("zero",0,10),("empty",1,10),("empty",4,16),("reuse",6,64)]
             for s in [1,17,123,832]]
    cases += [(m["id"],m["version"],Path(m["path"]),s,32,64)
              for m in models if m["version"]!="18" for s in [17,123,832]]
    fiber = sys.argv[1]=="fiber"
    if fiber:
        cases = [("fiber-"+name, "4", Path("rust/tests/fixtures/fiber")/(name+".inp"),seed,t,end)
                 for name in ("model","25","988.19","release","area")
                 for seed in (1,17,123,832)
                 for end in (64 if name in ("area","release") else 20,)
                 for t in (1, end//2)]
    mixed = sys.argv[1]=="mixed"
    if mixed:
        cases = [("fiber-bulk-"+name, "4", Path("rust/tests/fixtures/fiber")/("bulk-"+name)/"release.inp", seed,t,64)
                 for name in ("A","R") for seed in (1,17,123,832) for t in (1, 2, 16, 32)]
    many = sys.argv[1]=="many"
    if many:
        cases = [("fiber-"+name, "4", Path("rust/tests/fixtures/fiber/release.inp"),seed,t,64)
                 for name in ("double","chain","dense") for seed in (1,17,123,832)
                 for t in (1,2,7,9,32)]
    if sys.argv[1]=="mixed-many":
        cases = [(f"fiber-multi-{kind}-{name}", "4", Path("rust/tests/fixtures/fiber/988.19.inp"),seed,t,20)
                 for kind in ("A","R") for name in ("double","chain","dense")
                 for seed in (1,17,123,832) for t in (1,2,10)]
    if sys.argv[1]=="parallel":
        cases = [("fiber-parallel", "4", Path("rust/tests/fixtures/fiber/chain.inp"), seed,t,64)
                 for seed in (1,17,123,832) for t in (1,2,7,9,32)]
    if sys.argv[1]=="compete":
        cases = [("fiber-competition", "4", Path("rust/tests/fixtures/fiber/competition/release.inp"), seed,t,64)
                 for seed in (1,17,123,832) for t in (1,3,8,15,16,18,32)]
    with ThreadPoolExecutor(4) as pool, (root/"late.tsv").open("w") as out:
        table = csv.writer(out,delimiter="\t",lineterminator="\n")
        table.writerow("model version seed split end live path status xyz rng axes changed max_nm ids".split())
        results = []
        for rows in pool.map(compare,cases):
            results.extend(rows)
            table.writerows(rows)
            out.flush()
            print(rows[0][:6], [r[6:10] for r in rows])


    if len(results) != 4 * len(cases) or any(
        r[7:10] != [0, 1, 1] or r[12] == "-" or r[12] > 1e-8
        or (r[1] == "18" and r[13] != 1) for r in results
    ):
        raise SystemExit("exchange mismatch, inspect late.tsv")
    if sys.argv[1] == "compare" and not any(r[0]=="empty" and r[5]==0 and r[10]>0 for r in results):
        raise SystemExit("missing repopulation control")


if __name__ == "__main__":
    {"instrument":instrument, "compare":main, "fiber":main, "mixed":main, "many":main, "mixed-many":main, "compete":main, "parallel":main}[sys.argv[1]]()
