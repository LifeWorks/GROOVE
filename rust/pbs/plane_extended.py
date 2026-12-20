"""Read every C++ and Rust binary64 position before XYZ formatting on a PBS node."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from array import array
import math
import subprocess
import sys
import shutil

src = Path.cwd()


def insert(name, key, body):
    p = Path(name)
    code = p.read_text()
    assert code.count(key) == 1
    p.write_text(code.replace(key, body + key))


if sys.argv[1] == "instrument":
    insert("src/io/write_traj.cpp", "    int numWritten", '''
    std::ofstream raw("cpp.bin",std::ios::app|std::ios::binary);
    auto dump = [&](const Coord& c) {
        for(double v: {c.x,c.y,c.z}) raw.write(reinterpret_cast<char*>(&v),sizeof(v));
    };
    for (const auto& m : moleculeList) {
        if (!m.isEmpty && !m.isImplicitLipid) {
            dump(m.comCoord);
            for(const auto& i:m.interfaceList) dump(i.coord);
        }
    }
''')
    insert("rust/src/output.rs", '        writeln!(out, "{count}")?;', '''
        if trajectory {
            let mut raw=BufWriter::new(std::fs::OpenOptions::new().append(true).create(true).open("rs.bin")?);
            for p in &self.particles {
                for offset in std::iter::once(&[0.;3]).chain(&p.offsets) {
                    for i in 0..3 {raw.write_all(&(p.center[i]+offset[i]).to_ne_bytes())?;}
                }
            }
            raw.flush()?;
        }
''')
    sys.exit()


def frames(path):
    with path.open("rb") as f:
        while (n := f.readline()):
            assert int(n) == 46400
            step = int(f.readline().split()[-1])
            data = [f.readline() for _ in range(46400)]
            assert all(data)
            yield step, data


def trial(seed):
    d = run / str(seed)
    if not review:
        d.mkdir(exist_ok=True)
        for p in [src/"cpp.inp", *src.glob("*.mol")]:
            shutil.copy(p, d)
        for name, cmd in [
            ("cpp", [src/"bin/nerdss", "-s", str(seed), "-f", "cpp.inp"]),
            ("rs", [run/"cargo/release/nerdss-rs", "-f", "cpp.inp", "--serial-neighbors",
                    "--import-cpp", "RESTARTS/restart20.dat", "--cpp-rng",
                    "RESTARTS/rng_state20", "--out", "rs"])]:
            if name=="cpp" and sys.argv[2:]==["resume"]:
                continue
            with (d/(name+".log")).open("w") as log:
                subprocess.run(cmd, cwd=d, stdout=log, stderr=log, check=True)
            print(seed, name, "complete", flush=True)
    n = 46400*3
    def raw(f):
        a = array("d")
        a.fromfile(f, n)
        return a
    f1, f2 = [frames(d/file) for file in ("DATA/trajectory.xyz", "rs/trajectory.xyz")]
    rows = []
    with (d/"cpp.bin").open("rb") as a, (d/"rs.bin").open("rb") as b:
        for i in range(201):
            j, x = next(f1)
            assert j == i
            u = raw(a)
            if i < 20:
                continue
            k, y = next(f2)
            assert i == k
            v = raw(b)
            delta = [abs(p-q) for p,q in zip(u,v)]
            assert all(map(math.isfinite, delta))
            changed = [r for r in range(len(x)) if x[r] != y[r]]
            rng = "-"
            if i % 20 == 0 and i > 20:
                path = f"RESTARTS/rng_state{i}"
                rng = int((d/path).read_bytes() == (d/"rs"/path).read_bytes())
            peak = max(delta)
            index = delta.index(peak)
            rows.append((seed,i,len(changed),changed[0] if changed else "-",rng,
                         n-delta.count(0.),peak,index,u[index],v[index]))
        for step, extra in f1:
            assert step == 200 and extra == x and raw(a) == u
        assert not a.read(1) and not b.read(1) and next(f2,None) is None
    return rows


run = Path(sys.argv[1])
review = sys.argv[2:] == ["review"]
with ThreadPoolExecutor(3) as pool, (run/"precision.tsv").open("w") as out:
    print("seed step printed_rows first_row rng different max_nm axis cpp rust", file=out)
    for batch in pool.map(trial, (123, 321, 989)):
        for row in batch:
            print(*row, file=out)
        out.flush()
        print(batch[0][0], "changed frames", sum(bool(row[2]) for row in batch),
              "peak", max(row[6] for row in batch), flush=True)
