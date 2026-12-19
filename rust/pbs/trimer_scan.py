"""Resample one update at real snapshots. Geometry and candidates stay untouched."""
import sys
import os
import shutil
import subprocess
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path


def instrument():
    with Path("rust/src/lib.rs").open("a") as f:
        f.write("""
pub static TRIMER:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
impl Simulation<'_> {
    pub fn fork_motion(&mut self,seed:u32){self.rng=math::Rng::new(seed);}
}
""")
    p=Path("rust/src/assembly/cluster.rs")
    s=p.read_text()
    marker="self.redraw(sim, i + 1, dt)?;"
    assert s.count(marker)==1
    p.write_text(s.replace(marker,marker+"""
        let length=self.pairs.len()+self.carrier_visits;
        if matches!(length,29|31) && self.pairs[i].owners.into_iter()
            .any(|k| !self.fixed[k] && self.groups[k].len()==3) {
            crate::TRIMER.store(length,std::sync::atomic::Ordering::Relaxed);
            eprintln!("collision {} {} {} {} {} {} {:?} {:?}",sim.iteration,length,
                self.pairs.len(),steps,step,i,self.pairs[i].key,self.pairs[i].owners);
        }
    """))


def trial(item):
    (seed,block),targets=item
    dest=run/f"{seed}-{block}"
    dest.mkdir()
    d=trace/str(seed)
    for path in [d/"model.inp",*d.glob("*.mol")]:
        shutil.copy(path,dest)
    shutil.copy(d/f"{block}.rsdat",dest/"block.rsdat")
    args=[run/"cargo/release/examples/trimer_scan",*map(str,sorted(targets))]
    with (dest/"trace").open("w") as log,(dest/"rows").open("w") as out:
        subprocess.run(args,cwd=dest,stdout=out,stderr=log,check=True,timeout=950)
    return [f"{seed}\t{block}\t{s}" for s in (dest/"rows").read_text().splitlines()]


if sys.argv[1]=="instrument":
    instrument()
else:
    trace,run=map(Path,sys.argv[1:])
    successful=(trace/"job.log").read_text().splitlines()[-1]=="exit=0"
    if not successful:
        assert os.environ.get("COMPLETE_SEEDS_ONLY")=="1"
    jobs=defaultdict(set)
    for seed in range(1,17):
        if not successful and not (trace/str(seed)/"80000.rsdat").exists():
            continue
        replay=False
        with (trace/str(seed)/"trace").open() as src:
            for line in src:
                tag,*args=line.split()
                if tag in ("primary","replay"):
                    replay=tag=="replay"
                elif not replay and tag=="sweep":
                    step,_,real,virtual,steps,size=map(int,args)
                    if size==3 and real+virtual in (29,31) and step>5000:
                        jobs[seed,(step-1)//5000*5000].add(step)
    print("windows",len(jobs),"targets",sum(map(len,jobs.values())))
    with ThreadPoolExecutor(16) as pool,(run/"scan.tsv").open("w") as out:
        for rows in pool.map(trial,jobs.items()):
            print(*rows,sep="\n",file=out,flush=True)
