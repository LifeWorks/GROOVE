"""Cases for #581, #584 and #585 against the pinned readers."""
from runner import CASES, CPP, CPP_MPI, RUST, MPI, TEST, identical, invoke

base = TEST / "pair"
model = (base / "short.inp").read_text().replace("nItr = 11", "nItr = 1.1e1")
pdb = (base / "contact.txt").read_text().replace("1.000", "5.000")
formats = {
    "fixed.pdb": pdb,
    "count.XyZ": "2\n\nR 5 0 0\nA -5e0 0 0\n",
    "table.csv": "name, x, y, z\nA, -5, 0, 0\nR,5,0,0\n",
    "sniff": "R,5,0,0\nA,-5,0,0\n",
}
tree = CASES / "templates"
for name in ("A", "R"):
    d = tree / name
    d.mkdir(parents=True)
    (d / (name + ".mol")).write_bytes((base / (name + ".mol")).read_bytes())
# Check a mapping with a space and an otherwise ambiguous name.
alt = tree / "explicit choice"
alt.mkdir()
(alt / "A.mol").write_bytes((base / "A.mol").read_bytes())
mapped = model + "\nstart molFiles\nA = ../templates/explicit choice/A.mol\nend molFiles\n"
opts = ["-f", "case.inp", "-s", "123"]
for label, exe in [("rust", RUST), ("cpp", CPP)]:
    invoke(label + "_ambiguous", exe, *opts, "-M", tree, bad=True, inputs={"case.inp": model})
    invoke(label + "_missing", exe, *opts, "-m", tree, bad=True, inputs={"case.inp": model})
    invoke(label + "_short", exe, *opts, "-m", base, "-c", "short.xyz", bad=True,
           inputs={"case.inp": model, "short.xyz": "2\nmissing row\nA 1 2 3\n"})
    invoke(label + "_fraction", exe, *opts, "-m", base, bad=True,
           inputs={"case.inp": model.replace("1.1e1", "11.00000000000000001")})

results = {}
for label, exe in [("rust", RUST), ("rust_mpi", MPI), ("cpp", CPP), ("cpp_mpi", CPP_MPI)]:
    files = []
    for i, (filename, text) in enumerate(formats.items()):
        lookup = ["--mol-dir-recursive", tree] if i == 1 else ["-m", base]
        out = invoke(label + str(i), exe, *opts, *lookup, "--coordinate", filename,
                     inputs={"case.inp": mapped if i == 1 else model, filename: text}) / "DATA"
        files.append(out)
        coords = (out / "initial_crds.xyz").read_text().splitlines()[2:]
        centers = {row.split()[0]: list(map(float, row.split()[1:4])) for row in coords}
        assert centers == {"A": [-5, 0, 0], "R": [5, 0, 0]}, (label, centers)
    entries = ["initial_crds.xyz"]
    for suffix in (["_0", "_1"] if exe == CPP_MPI else [""]):
        entries.extend(["trajectory" + suffix + ".xyz", "copy_numbers_time" + suffix + ".dat"])
    for entry in entries:
        identical([d / entry for d in files], label + " " + entry)
    results[label] = files

identical([d / "initial_crds.xyz" for runs in results.values() for d in runs],
          "initial positions across engines and formats")
for entry in ["restart.rsdat", "trajectory.xyz", "histogram_complexes_time.dat"]:
    # Input text is part of a native snapshot. The mapped case is intentionally distinct.
    identical([d / entry for key in ("rust", "rust_mpi") for i, d in enumerate(results[key])
               if i != 1 or entry != "restart.rsdat"], "serial/mpi " + entry)
for i, filename in enumerate(formats):
    inp = {"case.inp": mapped if i == 1 else model, filename: formats[filename]}
    lookup = ["-M", tree] if i == 1 else ["-m", base]
    first = invoke("prefix" + str(i), RUST, *opts, *lookup, "-c", filename,
                   "--until", "4", inputs=inp)
    last = invoke("suffix" + str(i), RUST, "-f", "case.inp", *lookup,
                  "-r", first / "DATA/restart.rsdat", inputs=inp)
    identical([results["rust"][i] / "restart.rsdat", results["rust_mpi"][i] / "restart.rsdat",
               last / "DATA/restart.rsdat"], "continuation " + filename)

for i, (name, text) in enumerate([("partial.pdb", pdb.splitlines()[0] + "\n"),
                                  ("partial.csv", "A,-5,0,0\n")]):
    invoke("partial" + str(i), RUST, *opts, "-m", base, "-c", name,
           inputs={"case.inp": model, name: text})
identical([CASES / ("partial" + str(i)) / "DATA/restart.rsdat" for i in range(2)],
          "partial coordinates preserve seeded placement")
print("PASS input comparisons")
