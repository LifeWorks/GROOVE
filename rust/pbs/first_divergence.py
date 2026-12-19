"""Reproduce each first mismatch with decision, cursor and geometric probes."""
from pathlib import Path
import sys
import re
import math
import shutil
import subprocess
from concurrent.futures import ThreadPoolExecutor


def mark(path,token,after):
    f=Path(path)
    s=f.read_text()
    assert s.count(token)==1,token
    f.write_text(s.replace(token,token+"\n"+after))


def instrument():
    mark("main.cpp","int crossIndex2{0};",'fprintf(stderr,"turn %lld %d\\n",(long long)simItr,(int)molItr);')
    mark("draw.cpp","double rand1 { rand_gsl64() };",
         'fprintf(stderr,"draw %d %d %d %.17g %.17g\\n",mol.index,mol.mycrossint[crossMolItr],mol.crossbase[crossMolItr],rand1,mol.probvec[crossMolItr]);')
    path=Path("check_for_structure_overlap_system.cpp")
    s=path.read_text()
    assert s.count("if (r2 < tol2) {")==2
    path.write_text(s.replace("if (r2 < tol2) {",r'if (r2 < tol2) { fprintf(stderr,"veto com %d %d %.17g %.17g\n",pp,mp,r2,tol2);'))
    for kind,sites in [("free_","relIface1,relIface2"),("","i,m")]:
        mark(f"measure_overlap_{kind}protein_interfaces.cpp","if (d2 < bindrad2) {",
             'fprintf(stderr,"veto site %d %d %d %d %.17g %.17g\\n",base1.index,baseTmp.index,'+sites+',d2,bindrad2);')
    for path in Path(".").glob("associate*box.cpp"):
        checks = r"^(\s*)(check_for_structure_overlap(?:_system)?|check_if_spans_box|measure_complex_displacement)\(cancelAssoc,[^;]+;"
        def report(m):
            return m[0] + m[1] + ('fprintf(stderr,"pose %d %d %s %d\\n",reactMol1.index,reactMol2.index,'
                                  f'"{m[2]}",(int)cancelAssoc);')
        s,n=re.subn(checks,report,path.read_text(),flags=re.M)
        assert n in (3,4),path
        path.write_text(s)
    for path in [Path("trace.cpp"), Path("class_Cluster.cpp")]:
        path.write_text(re.sub(r"didMove.push_back\((k[12]?)\);",
            r'\g<0> fprintf(stderr,"resampled %s %d\\n",__FILE__,\1);',path.read_text()))
    mark("trace.cpp","int maxPairs = 30;",r'for(auto& m:moleculeList) fprintf(stderr,"status %d %d %d\n",m.index,m.myComIndex,(int)m.trajStatus);')
    mark("rust/src/assembly/cluster.rs","let members = &self.groups[group];",
         'eprintln!("resampled rust {:?} {}",members,sim.rng.next);')
    a="rust/src/assembly.rs"
    mark(a,"let mut scan = crate::selection::Selection::new(self.model.force_assoc);",
         'eprintln!("turn {} {}",trial.iteration,i+1);')
    mark(a,"let (x, y) = (trial.slot(a.particle), trial.slot(b.particle));\n                if (i != x && !selected[x])\n                    || (chains && (cleared[x] || cleared[y]))\n                    || blocked(x, &frozen)\n                    || blocked(y, &frozen)\n                {",
         'eprintln!("blocked {} {:?} {:?} {draw}",i+1,a,b);')
    mark(a,'if scan.consider(Association::Pair(key), prob, draw) {',
         'eprintln!("pair-hit {} {:?} {:?} {draw} {prob}",i+1,a,b);')
    mark(a,'// reject the physical step and advance only time and RNG.',
         'eprintln!("rollback {} cursor={}",trial.iteration,trial.rng.next);')
    mark(a,'let mut history = std::mem::take(&mut trial.sites.history);',
         'eprintln!("accepted {} {:?} {:?}",trial.iteration,frozen,trial.sites.anchor_sites);')
    mark('rust/src/reservoir.rs','// An invalid additional anchor leaves the other contacts available',
         'eprintln!("surface {} {} {draw} {probability}",i+1,contact.site);')
    mark('rust/src/reservoir.rs','if overlap || invalid {',
         'eprintln!("denied {} {} {overlap} {invalid}",i+1,contact.site);')
    mark('rust/src/assembly/cluster.rs','let dt = sim.model.dt / steps as f64;',
         'eprintln!("counts {} {} {} {}",sim.iteration,self.pairs.len(),self.carrier_visits,steps);')
    mark(a,'let draw = scan.draw(&mut trial.rng);',
         'if let Visit::Reaction([a,b],_,_)=visit {eprintln!("pair {} {} {} {draw}",i+1,if trial.slot(a.particle)==i{a.site}else{b.site},if trial.slot(a.particle)==i{trial.slot(b.particle)+1}else{trial.slot(a.particle)+1});}')
    mark(a,'// If retries failed or a long jump generated a new conflict,',
         '''for c in trial.assembly_contacts(rule.radius)? {
            if let Some(p)=rule.lookup(&trial,[c.a,c.b]) {
                if c.distance < p.radius && trial.complexes.owner(c.a.particle)!=trial.complexes.owner(c.b.particle) {
                    eprintln!("invalid {:?} {:?} {} {}",c.a,c.b,c.distance,p.radius);
                }
            }
        }''')


def trial(spec):
    n,gap,rate,seed,target=map(int,spec.split(":"))
    src=base/spec
    t=int((src/"row").read_text().split()[-1])
    dest=run/spec
    dest.mkdir()
    for f in [*src.glob("*.mol"),src/"model.inp",src/"start.txt"]:
        shutil.copy(f,dest)
    for tag,exe,opts,d,ref in [("cpp",run/"probe",[],"DATA","RESTARTS"),
                                ("rs",run/"cargo/release/nerdss-rs",["--serial-neighbors","--out","rs"],"rs","rs/RESTARTS")]:
        with (dest/f"{tag}.log").open("w") as log:
            subprocess.run([exe,"-f","model.inp","-c","start.txt","-s",str(seed),*opts],
                           cwd=dest,stdout=log,stderr=log,timeout=180,check=True)
        assert (dest/d/"trajectory.xyz").read_bytes()==(src/d/"trajectory.xyz").read_bytes(),spec
        for i in range(1,t+1):
            assert (dest/ref/f"rng_state{i}").read_bytes()==(src/ref/f"rng_state{i}").read_bytes()
        lines=(dest/f"{tag}.log").read_text(errors="replace").splitlines()
        cut=[i for i,l in enumerate(lines) if l.startswith(f"turn {t} ")]
        end=next((i for i,l in enumerate(lines) if l.startswith(f"turn {t+1} ")),len(lines))
        keep=("veto ","pose ","resampled ","status ","turn ","draw ","surface ","accepted ","denied ","rollback ","pair ","pair-hit ","blocked ","sweep ","counts ","retry ","invalid ")
        (dest/f"{tag}.step").write_text("\n".join(l for l in lines[min(cut):end] if l.startswith(keep))+"\n")
    def frame(d):
        width=n*8+2
        lines=(dest/d/"trajectory.xyz").read_text().splitlines()[t*width+2:][:n*8]
        return [list(map(float,l.split()[1:])) for l in lines]
    a,b=frame("DATA"),frame("rs")
    closest=min((math.dist(x,y),i,j) for i,x in enumerate(a) for j,y in enumerate(a)
                if i//8<j//8 and i%8 in (1,2,3) and j%8 in (1,2,3))
    delta=[str(j+1) for j in range(n) if a[8*j:8*j+8]!=b[8*j:8*j+8]]
    return spec,t,",".join(delta),*closest


if sys.argv[1]=="instrument":
    instrument()
else:
    run,base=map(Path,sys.argv[1:])
    specs=[d.parent.name for d in sorted(base.glob("*/row")) if d.read_text().split()[-1]!="-"]
    assert len(specs)==6
    with ThreadPoolExecutor(4) as pool, (run/"first.tsv").open("w") as f:
        print("case\tstep\tchanged_bodies\tclosest_cd_nm\trow1\trow2",file=f)
        for row in pool.map(trial,specs):
            print(*row,sep="\t",file=f,flush=True)
