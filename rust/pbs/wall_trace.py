"""Observe first-step proposals in independent copies of both 9kl sources."""
import csv
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd().parent
reference = root/"reference"


def insert(path, marker, text, after=False):
    src = path.read_text()
    assert src.count(marker) == 1, marker
    path.write_text(src.replace(marker, marker+"\n"+text if after else text+"\n"+marker))


def instrument():
    cpp = reference/"src/reactions/associate_box.cpp"
    def show(tag, member):
        fields = ["reactMol1.index", "ifaceIndex1", "reactMol2.index", "ifaceIndex2"]
        fields.extend(f"reactMol{i}.{member}.{axis}" for i in (1,2) for axis in "xyz")
        return ('    if (iter == 1) std::cerr << std::setprecision(15) << "WALL '+tag+
                ' " << '+' << " " << '.join(fields)+' << std::endl;')
    insert(cpp, "    update_complex_tmp_com_crds(reactCom1, moleculeList);", show("pose","tmpComCoord"))
    insert(cpp, "    calc_angular_displacement(ifaceIndex1, ifaceIndex2, reactMol1, reactMol2,",
           show("temporary","tmpComCoord"))
    insert(cpp, "    if (cancelAssoc) {",
           '    if (iter == 1 && cancelAssoc) std::cerr << "WALL cancel " << counterArrays.nCancelOverlapPartner'
           ' << " " << counterArrays.nCancelSpanBox << " " << counterArrays.nCancelOverlapSystem'
           ' << " " << counterArrays.nCancelDisplace3D << std::endl;')
    insert(cpp, "    reflect_complex_rad_rot(membraneObject, reactCom1, moleculeList, 0.0, isInsideCompartment);",
           show("merged","comCoord"), True)
    angles = Path("rust/src/angles.rs")
    insert(angles, "    let mut shift = [0.; 3];\n    for group in groups.iter() {\n        let (r, point) = furthest(",
           '    eprintln!("WALL pose {:?} {:?}", groups[0].members[0].1.center, groups[1].members[0].1.center);')
    assembly = Path("rust/src/assembly.rs")
    insert(assembly, "        // Pose failures leave every member in its pre-association frame.",
           '        eprintln!("WALL trial {} {} {} {}",i,a.site,j,b.site);')
    insert(assembly, "        // The reference checks external sites only inside the sum",
           '        eprintln!("WALL temporary {} {} {} {} {:?} {:?}",i,a.site,j,b.site,trial.particles[i].center,trial.particles[j].center);')
    # v51 splits the rejection count by dimension. Keep the observer
    # usable with the archived serial sources as well.
    source = assembly.read_text()
    move, = [marker for field in ("3", "3 + dimension")
             if (marker := f"                    self.sites.rejected[{field}] += 1;") in source]
    insert(assembly, move,
           '                    eprintln!("WALL move {} {} {}",idx, distance(self.particles[idx].center,p.center),limit);')
    insert(assembly, "                        self.sites.rejected[usize::from(!partner)] += 1;",
           '                        eprintln!("WALL overlap {} {} {} {} {}",idx,q_index,separation,rule.separation,overlap);')
    insert(assembly, "        trial.record_change(&left, &right, true)?;",
           '        eprintln!("WALL merged {} {} {} {} {:?} {:?}",i,a.site,j,b.site,trial.particles[i].center,trial.particles[j].center);')


def compare(parent):
    with (root/"trace.tsv").open("w") as out:
        writer = csv.writer(out, delimiter="\t", lineterminator="\n")
        writer.writerow(["case","engine","event","fields"])
        for seed, distance in ((1,1.05),(17,1.05),(123,2.0),(832,1.05)):
            for gap in (1,3,8):
                name = f"held-{seed}-{distance}-enter-{gap}"
                folder = root/name
                folder.mkdir()
                for item in ("model.inp","clat.mol","inr.mol","coords"):
                    shutil.copy(parent/name/item, folder)
                print(name)
                for kind, exe, opt, sub in (
                        ("cpp",reference/"bin/nerdss",[],"DATA"),
                        ("rust",root/"cargo/debug/nerdss-rs",["--out","rs"],"rs")):
                    log = folder/(kind+".log")
                    with log.open("w") as f:
                        subprocess.run([exe,"-f","model.inp","-s",str(seed),"-c","coords",*opt],
                                       cwd=folder,stdout=f,stderr=f,check=True,timeout=45)
                    observed = [s.split(" ",2)[1:] for s in log.read_text().splitlines() if s.startswith("WALL ")]
                    for event, fields in observed:
                        writer.writerow((name,kind,event,fields))
                    out.flush()
                    for item in ("trajectory.xyz","copy_numbers_time.dat","final_coords.xyz"):
                        assert (folder/sub/item).read_bytes() == (parent/name/sub/item).read_bytes(), (name,kind,item)
                    base = Path("rs") if kind == "rust" else Path()
                    for t in range(1,11):
                        p = base/"RESTARTS"/f"rng_state{t}"
                        assert (folder/p).read_bytes()[:4996] == (parent/name/p).read_bytes()[:4996]
                    print(kind,len(observed),"records, original histories verified")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    if sys.argv[1] == "instrument":
        instrument()
    else:
        compare(Path(sys.argv[1]))
