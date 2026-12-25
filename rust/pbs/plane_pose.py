"""Record intermolecular coordinates at the same stages in both implementations."""
from pathlib import Path
from itertools import product
from zipfile import ZipFile
import csv
import subprocess
import sys

ROOT = Path.cwd().parent
STAGES = ["start", "translate", "theta1", "theta2", "omega", "restore"]


def instrument():
    path = Path("original.cpp")
    text = path.read_text()
    for anchor, extra in [
        ("    Coord startCOM;", """
    auto report = [&](const char *stage) {
        std::cerr << "POSE " << stage << std::scientific << std::setprecision(17);
        for (Coord point : {facilitatorMol.tmpComCoord, reactIface1, stateChangeMol.tmpComCoord, reactIface2}) {
            std::cerr << ' ' << point.x << ' ' << point.y << ' ' << point.z;
        }
        std::cerr << std::endl;
    };
    report("start");
"""),
        ("    // TODO: do something else if only one is a point", '    report("translate");\n'),
        ("        theta_rotation(reactIface2,", '        report("theta1");\n'),
        ("        /* OMEGA */", '        report("theta2");\n'),
        ("    /*FINISHED ROTATING,", '    report("omega");\n'),
        ("    double zchg = 0;", '    report("restore");\n'),
    ]:
        assert text.count(anchor) == 1, anchor
        text = text.replace(anchor, extra+anchor)
    path.write_text(text)
    path = Path("rust/src/angles/plane_change.rs")
    text = path.read_text()
    for anchor, extra in [
        ("    let initial = center(&poses);", '''
    let report = |stage:&str, pose:&[Vec<Vec3>;2]| {
        eprint!("POSE {}",stage);
        for i in [0,1] {
            for point in [pose[i][0],pose[i][site[i]]] {
                for value in point {eprint!(" {:.17e}",value);}
            }
        }
        eprintln!();
    };
    report("start",&poses);
'''),
        ("    // Only the soluble partner rotates.", '    report("translate",&poses);\n'),
        ("        let origin = poses[i][site[i]];", '        if i == 1 {report("theta1",&poses);}\n'),
        ("    let sites = [poses[0][site[0]]", '    report("theta2",&poses);\n'),
        ("    let mut shift = sub(initial", '    report("omega",&poses);\n'),
        ("    for (i, pose) in order.into_iter()", '''
    let mut final_pose=poses.clone();
    for body in &mut final_pose {for p in body {*p=add(*p,shift);}}
    report("restore",&final_pose);
'''),
    ]:
        assert text.count(anchor) == 1, anchor
        text = text.replace(anchor, extra+anchor)
    path.write_text(text)


def poses(folder, engine, args):
    with (folder/(engine+".log")).open("w") as f:
        subprocess.run(args, cwd=folder, stdout=f, stderr=f, check=True, timeout=90)
    lines = [s.split() for s in (folder/(engine+".log")).read_text().splitlines() if s.startswith("POSE ")]
    assert [line[1] for line in lines] == STAGES*2, (folder, engine, len(lines))
    assert all(len(line) == 14 for line in lines)
    return [list(map(float, s[2:])) for s in lines]


def measure():
    with ZipFile("rust/reports/9mp/reference/slow.zip") as z, (ROOT/"poses.tsv").open("w") as f:
        out = csv.writer(f, delimiter="\t", lineterminator="\n")
        out.writerow("first seed step stage position component cpp rust difference".split())
        for first, seed in product(("syn", "alt"), ("123", "17", "832")):
            name = f"{first}-distinct-1.005-{seed}"
            folder = ROOT/name
            folder.mkdir()
            for file in z.namelist():
                if file.startswith(name+"/") and "/RESTARTS/" not in file:
                    (ROOT/file).write_bytes(z.read(file))
            args = ["-f", "model.inp", "-s", seed, "-c", "coords"]
            cpp = poses(folder, "cpp", [ROOT/"cpp", *args])
            for step in (1, 2):
                file = f"RESTARTS/restart{step}.dat"
                def particles(text):
                    return text.split(b"#All Molecules and coordinates")[1].split(b"#All Complexes")[0]
                assert particles((folder/file).read_bytes()) == particles(z.read(name+"/"+file))
                file = f"RESTARTS/rng_state{step}"
                assert (folder/file).read_bytes()[:4996] == z.read(name+"/"+file)[:4996]
            rust = poses(folder, "rust", [ROOT/"cargo/debug/nerdss-rs", *args, "--serial-neighbors",
                                          "--until", "2", "--out", "rust"])
            for i, (stage, a, b) in enumerate(zip(STAGES*2, cpp, rust)):
                for k, (expected, value) in enumerate(zip(a, b)):
                    out.writerow([first, seed, 1+i//6, stage, ("catalyst", "tip", "plane", "head")[k//3],
                                  "xyz"[k%3], expected, value, value-expected])
            print(name, len(cpp), flush=True)


if __name__ == "__main__":
    assert __debug__
    {"instrument": instrument, "measure": measure}[sys.argv[1]]()
