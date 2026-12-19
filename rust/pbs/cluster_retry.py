"""Record serial and Rust retry positions without modifying either checkout."""
from pathlib import Path
import os
import shutil
from concurrent.futures import ThreadPoolExecutor
import subprocess
import sys


def instrument():
    p = Path("rust/src/assembly/cluster.rs")
    text = p.read_text().replace("let steps = if self.pairs", '''
        let order = self.pairs.iter().map(|p| {
            let [a,b] = p.owners;
            let mut ends = p.key;
            if sim.slot(ends[0].particle) != a { ends.reverse(); }
            format!("{}:{}-{}:{}",a+1,ends[0].site,b+1,ends[1].site)
        }).collect::<Vec<_>>().join(",");
        eprintln!("sweep {} {} {}",sim.iteration,sim.rng.next,order);
        let steps = if self.pairs''')
    text = text.replace("self.redraw(sim, i + 1, dt)?;", '''
                let cursor = sim.rng.next;
                self.redraw(sim, i + 1, dt)?;
                eprintln!("retry {} {} {} {} {}",sim.iteration,step,i,cursor,sim.rng.next);''')
    p.write_text(text)
    cpp = Path("original.cpp").read_text()
    cpp = cpp.replace("int maxPairs = 30;",r'''
    auto cursor = [](){int pos; memcpy(&pos,(char*)gsl_rng_state(::r)+624*sizeof(unsigned long),sizeof(int));return pos;};
    if(!pairList.empty()){
        fprintf(stderr,"sweep %d %d ",simItr,cursor());
        for(size_t k=0;k<pairList.size();++k){
            const auto &v=pairList[k];
            fprintf(stderr,"%s%d:%d-%d:%d",k?",":"",v.p1,v.i1,v.p2,v.i2);
        }
        fprintf(stderr,"\n");
    }
    int maxPairs = 30;''').replace("int currStop = i + 1;", "int before=cursor(); int currStop = i + 1;")
    cpp = cpp.replace("                it++;",r'''                fprintf(stderr,"retry %d %d %d %d %d\n",simItr,ns,i,before,cursor());
                it++;''')
    Path("trace.cpp").write_text("#include <cstring>\n"+cpp)


def trace(log):
    return [s for s in log.read_text(errors="replace").splitlines()
            if s.startswith(("sweep ", "retry "))]


def probe(run, exe, cluster, multi):
    def execute(cmd, cwd):
        with (cwd / "run.log").open("w") as log:
            subprocess.run(cmd, cwd=cwd, stdout=log, stderr=log, timeout=90, check=True)

    def series(folder, prefix=""):
        return [(folder / (prefix+"trajectory.xyz")).read_bytes()] + [
            (folder / f"RESTARTS/rng_state{i}").read_bytes() for i in range(1, 11)]

    def trial(name, src, seed, gap=None):
        case = run/name
        case.mkdir()
        for f in [*src.glob("*.mol"), src/"cpp.inp", src/"start.txt"]:
            shutil.copy(f, case)
        args = ["-f","cpp.inp","-s",str(seed),"-c","start.txt"]
        if gap is not None:
            p = case/"cpp.inp"
            p.write_text(p.read_text().replace("clat : 1","clat : 2"))
            with (case/"start.txt").open("a") as out:
                out.write(f"ATOM      2 COM  clat    2    {gap:8.3f}{0.:8.3f}{-493.:8.3f}\n")
        if gap is not None or name.startswith("three"):
            orig = case/"stock"
            orig.mkdir()
            for f in [*case.glob("*.mol"),case/"cpp.inp",case/"start.txt"]:
                shutil.copy(f, orig)
            execute([exe,*args], orig)
        else:
            orig = src
        execute([run/"probe",*args], case)
        if series(orig, "DATA/") != series(case,"DATA/"):
            raise ValueError((name, "instrumentation changed trajectory or stream"))
        rust = case/"rs"
        rust.mkdir()
        execute([run/"cargo/release/nerdss-rs", "-f", case/"cpp.inp", "-c", case/"start.txt",
                 "-s", str(seed), "--serial-neighbors","--out","out"], rust)
        a,b = trace(case/"run.log"),trace(rust/"run.log")
        x,y = series(case,"DATA/"),series(rust/"out")
        same = x[1:] == y[1:]
        xyz = x[0].startswith(y[0])
        print(name,len(a),sum(v.startswith("retry") for v in a),len(b),a==b,same,xyz)
        for label,rows in [("cpp",a), ("rust",b)]:
            (case/label).write_text("".join(s+"\n" for s in rows))
        return a,b,same,xyz

    if os.environ.get("THREE") == "1":
        def run_three(seed):
            trial(f"three{seed}", cluster/"prefix_true", seed)
        with ThreadPoolExecutor(max_workers=4) as pool:
            list(pool.map(run_three, range(1, 65)))
        return

    for sample in ("retry1_true","retry2_true","retry3_true","prefix_true"):
        trial(sample,cluster/sample,5 if sample=="prefix_true" else 123)
    for seed in range(1,13):
        trial(f"dual{seed}",multi/"cluster_held1",seed,17.)


if __name__=="__main__":
    if sys.argv[1:] == ["instrument"]:
        instrument()
    else:
        probe(*map(Path,sys.argv[1:]))
