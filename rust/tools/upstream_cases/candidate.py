"""Replay selected 1.4 checks on one release build. Each driver has a private run tree."""
import csv
import os
from pathlib import Path
import runpy
import subprocess
import sys
import time

import runner

# outputs supplies the gathered 1.4 checkpoint consumed by exchange.
checks = ("inputs", "outputs", "imports", "exchange", "lipid_exchange",
          "rank_tables", "groups", "gathered", "workers", "chemistry",
          "spherical", "creation", "facilitated")


def quick_start():
    """Exercise the documented short run, native continuation and standalone JSON."""
    args = ["--nerdss-1.4", "-f", runner.TEST/"pair/short.inp"]
    first = runner.invoke("first", runner.RUST, *args, "-s",123,"--until",4,"--export-cpp","--out","first")/"first"
    assert (first/"rng_state").stat().st_size
    last = runner.invoke("last", runner.RUST, *args,"-r", first/"restart.rsdat","--out","last")/"last"
    runner.invoke("counts",runner.DATA,"counts",last/"copy_numbers_time.dat")
    resumed = runner.invoke("json",runner.RUST,"-r",first/"restart.json","--out","continued")/"continued"
    assert (resumed/"restart.rsdat").stat().st_size
    full = runner.invoke("continuous",runner.RUST,*args,"-s",123)/"DATA"
    runner.identical([p/"restart.rsdat" for p in (last,full)],"README native example")


def workers():
    """Match the existing native catalyst cut on all four deterministic runners."""
    root = runner.RUN/"upstream/benchmarks/nerdss_optimized/regression/bimol_state_change_rates"
    args = ["--nerdss-1.4","-f",root/"parms.inp","-m",root,"-s",20260810,"--until",202]
    serial = runner.RUST
    os.environ["RAYON_NUM_THREADS"] = "2"
    out = []
    for name in ("serial", "rayon", "mpi", "hybrid"):
        exe = serial if name=="serial" else serial.with_name("nerdss-rs-"+name)
        if name in ("mpi", "hybrid"):
            runner.MPI = exe
        out.append(runner.invoke(name, exe, *args)/"DATA")
    paths = [{f.relative_to(root) for f in root.rglob("*") if f.is_file()} for root in out]
    assert "restart.rsdat" in {str(p) for p in paths[0]}
    assert all(p==paths[0] for p in paths)
    for p in sorted(paths[0]):
        content = (out[0]/p).read_bytes()
        assert all((d/p).read_bytes()==content for d in out[1:]), p
    runner.identical((d/"restart.rsdat" for d in out), "serial, Rayon, MPI and hybrid catalyst")
    print("MATCH all",len(paths[0]),"files on four runners")


def launch(label):
    assert label in checks
    runner.CASES = runner.CASES/label
    runner.CASES.mkdir()
    release = runner.RUN/"cargo/release"
    runner.RUST = release/"nerdss-rs"
    runner.DATA = release/"nerdss-data"
    runner.MPI = release/"nerdss-rs-mpi"
    if label=="workers":
        quick_start()
        workers()
    else:
        runpy.run_path(str(Path(__file__).with_name(label+".py")),run_name="__main__")


def main():
    failed = []
    with (runner.RUN/"candidate.tsv").open("w") as f:
        writer = csv.writer(f,delimiter="\t",lineterminator="\n")
        writer.writerow(["check","exit","seconds"])
        for label in checks:
            print("BEGIN",label)
            start = time.monotonic()
            result = subprocess.run([sys.executable,"-B","-u",__file__,label])
            writer.writerow([label,result.returncode,f"{time.monotonic()-start:.3f}"])
            f.flush()
            print("END",label,"exit",result.returncode)
            if result.returncode:
                failed.append(label)
    assert not failed, failed
    print("PASS",len(checks),"release checks")


if __name__=="__main__":
    if sys.argv[1:]:
        launch(sys.argv[1])
    else:
        main()
