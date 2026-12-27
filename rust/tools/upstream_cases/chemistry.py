"""Run the original reversible input with the upstream seed and criterion."""
import csv
import hashlib
import statistics

from runner import CPP, RUN, SRC, TEST, invoke
from outputs import bins, hist, hflag, mode, sample, pair, live, stop

rust = RUN / "cargo/release/nerdss-rs"
source = sample / "uni_state_rev.inp"
print("official sha256", hashlib.sha256(source.read_bytes()).hexdigest())
for name, exe, flags in [("rust", rust, mode), ("cpp", CPP, [])]:
    d = invoke("long_" + name, exe, *flags, "-s", "20260810", "-m", sample,
               "-f", source, timeout=480) / "DATA"
    with (d/"copy_numbers_time.dat").open() as stream:
        series = list(csv.DictReader(stream))
    rows = [r for r in series if float(r["Time (s)"]) > 0.001]
    assert rows and max(int(r["A(tag~P)"]) for r in series) == 0
    assert round(float(series[-1]["Time (s)"]) * 1e7) == 19999
    for target in ("A(ser~P)", "B(thr~P)"):
        values = [int(r[target]) for r in rows]
        fraction = statistics.mean(values)/200
        print("EQUILIBRIUM", name, target, "rows", len(rows), "min", min(values),
              "max", max(values), "fraction", fraction, "target 0.25 tolerance 0.06")
        assert abs(fraction-0.25) <= 0.06
    print("PASS tag remains U and both reverse channels fire", name)

# The implicit surface pool and anchors carry no member state.
root = SRC / "sample_inputs/VALIDATE_SUITE/implicit_lipid"
case = (TEST/"implicit/contact.inp").read_text()
runs = []
for label, text in [("plain", case), ("flag", case.replace("start parameters", "start parameters\n"+hflag))]:
    d = invoke("lipid_" + label, rust, *mode, "-m", root, "-s", "123", "-f", "case.inp",
               "-c", TEST/"implicit/contact.txt", inputs={"case.inp":text}) / "DATA"
    frames = bins(d / hist)
    assert all(sum(int(n)*copies for key, copies in f.items() for k,n in key if k=="IL")==3900 for f in frames)
    runs.append(frames)
assert runs[0] == runs[1] and len(runs[0])==11
print("PASS implicit surface pool and anchor names",len(runs[0]),"frames")
for label, case in [("on",live),("off",stop)]:
    d = invoke("archives_" + label,rust,*mode,"-m",pair,"-s","123","-f","case.inp",
               "--export-cpp",inputs={"case.inp":case}) / "DATA"
    assert (d/"restart.dat").stat().st_size
    numbered=sorted(p.name for p in (d/"RESTARTS").glob("restart*.dat"))
    assert numbered==(["restart6.dat"] if label=="on" else [])
    print("PASS export checkpoint schedule",label,numbered)
