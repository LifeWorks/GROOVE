"""Trace actual candidate lists and retries in a private Rust source snapshot."""
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
import subprocess
import sys
import shutil


def instrument(turnover=False):
    path = Path("rust/src/assembly/cluster.rs")
    code = path.read_text()
    marker = "let dt = sim.model.dt / steps as f64;"
    assert code.count(marker) == 1
    code = code.replace(marker, '''
        let largest=self.pairs.iter().flat_map(|p| p.owners)
            .filter(|&i|!self.fixed[i]).map(|i|self.groups[i].len()).max().unwrap_or(0);
        eprintln!("sweep {} {} {} {} {} {}",sim.iteration,sim.rng.next,
            self.pairs.len(),self.carrier_visits,steps,largest);
    ''' + marker)
    marker = "self.redraw(sim, i + 1, dt)?;"
    assert code.count(marker) == 1
    if turnover:
        path.write_text(code.replace(marker, marker + """
        let largest_mover=|pairs: &[Pair]| pairs.iter().flat_map(|p| p.owners)
            .filter(|&k| !self.fixed[k]).map(|k|self.groups[k].len()).max().unwrap_or(0);
        if matches!(self.pairs.len()+self.carrier_visits,29|31) && self.pairs[i].owners.iter().any(|&k|!self.fixed[k] && self.groups[k].len()==3) {
            eprintln!("odd {} {} {} {} {}",sim.iteration,self.pairs.len(),self.carrier_visits,step,i);
        }
        eprintln!("retry {} {}",largest_mover(&self.pairs[i..=i]),largest_mover(&self.pairs[..=i]));
        """))
        sample = Path("rust/examples/anchor_survival.rs")
        sample.write_text(sample.read_text().replace("let mut probe = sim.clone();",
            'eprintln!("replay"); let mut probe = sim.clone();').replace(
            "assert!(other.snapshot() == probe.snapshot());\n                }",
            'assert!(other.snapshot() == probe.snapshot());\n                } eprintln!("primary");'))
        assert 'eprintln!("primary")' in sample.read_text()
        return
    path.write_text(code.replace(marker, marker + '''
        eprintln!("retry {} {} {}",step,i,sim.rng.next);
    '''))
    Path("rust/examples").mkdir()
    Path("rust/examples/natural.rs").write_text(r'''
use nerdss_rs::{Model,Simulation};
use std::fs;
fn main(){
    let model=Model::load("model.inp").unwrap().with_serial_neighbors().unwrap();
    for seed in 1..=128 {
        eprintln!("seed {seed}");
        let mut sim=Simulation::with_coordinates(&model,seed,"start.txt").unwrap();
        for _ in 0..50 {sim.step().unwrap();}
        fs::write("mid.rsdat",sim.snapshot()).unwrap();
        let mut resumed=Simulation::restore(&model,"mid.rsdat").unwrap();
        for _ in 50..100 {sim.step().unwrap();}
        eprintln!("replay");
        for _ in 50..100 {resumed.step().unwrap();}
        assert!(sim.snapshot()==resumed.snapshot());
    }
}''')


def trial(args):
    n, gap, rate = args
    folder = run / f"n{n}-d{gap}-k{rate}"
    folder.mkdir()
    src = Path("cpp.inp").read_text().replace("clat : 2", f"clat : {n}").replace("nItr = 11", "nItr = 101")
    if rate:
        src = src.replace("onRate3Dka = 0.277 ", f"onRate3Dka = {rate} ").replace(
            "onRate3Dka = 0.1385 ", f"onRate3Dka = {rate/2} ")
    (folder/"model.inp").write_text(src)
    for mol in Path.cwd().glob("*.mol"):
        shutil.copy(mol, folder)
    with (folder/"start.txt").open("w") as f:
        for j in range(n):
            x, y = (j % 2 + (j//2 % 2)*.5)*gap, j//2 * gap * .8660254
            print(f"ATOM  {j+1:5d} COM  clat {j+1:4d}    {x:8.3f}{y:8.3f}-493.000",file=f)
    with (folder/"log").open("w") as f:
        result=subprocess.run([run/"cargo/release/examples/natural"],cwd=folder,stderr=f,timeout=600)
    rows = []
    for line in (folder/"log").read_text().splitlines():
        if line.startswith("seed "):
            seed = line.split()[1]
            replay = False
        elif line == "replay":
            replay = True
        elif line.startswith("sweep ") and not replay:
            step,cursor,real,virtual,steps,largest = map(int,line.split()[1:])
            assert steps == (10 if real+virtual>30 else 1)
            rows.append([folder.name,seed,step,cursor,real,virtual,steps,largest,0])
        elif line.startswith("retry ") and not replay:
            rows[-1][-1]+=1
    print(folder.name,result.returncode,len(rows),sum(r[-1] for r in rows))
    return result.returncode,rows


def aggregate_traces(run, first, end):
    from collections import Counter
    bins = Counter()
    for seed in range(first, first+16):
        replay = False
        windows = 0
        with (run/str(seed)/"trace").open() as f:
            for line in f:
                tag,*values = line.split()
                if tag == "replay":
                    replay = True
                elif tag == "primary":
                    replay = False
                    windows += 1
                elif not replay and tag == "odd":
                    print("trimer",seed,*values)
                elif not replay and tag == "sweep":
                    step,cursor,real,carrier,steps,members = map(int,values)
                    assert steps == (10 if real+carrier > 30 else 1)
                    bins[seed,"sweep",members,steps] += 1
                elif not replay and tag == "retry":
                    hit,moved = map(int,values)
                    assert 1 <= hit <= moved <= members
                    bins[seed,"retry",hit,moved] += 1
        assert windows == end//5000 - 1 and not replay
    with (run/"turnover.tsv").open("w") as f:
        print("seed","event","largest","substeps_or_redrawn","count",sep="\t",file=f)
        for key,count in sorted(bins.items()):
            print(*key,count,sep="\t",file=f)


if sys.argv[1:] == ["instrument-turnover"]:
    instrument(True)
elif sys.argv[1] == "aggregate":
    aggregate_traces(Path(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]))
elif sys.argv[1:] == ["instrument"]:
    instrument()
else:
    run=Path(sys.argv[1])
    failed=0
    with ThreadPoolExecutor(max_workers=4) as pool, (run/"natural.tsv").open("w") as f:
        print("model\tseed\tstep\tcursor\treal\tcarrier\tsubsteps\tmembers\tretries",file=f)
        for code, rows in pool.map(trial,[(n,g,r) for n in (3,5) for g in (17,23) for r in (0,100)]):
            failed+=int(code!=0)
            for row in rows:
                print(*row,sep="\t",file=f)
    assert failed==0
