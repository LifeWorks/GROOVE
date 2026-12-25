"""Continue every activation prefix with the Rust native, text and stock readers."""
import csv
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys

from point_mixed_exchange import frame, compare
from rank_regions import ROOT, invoke
from resident_contacts import seeds, prepare, first, both, paused, active

stock = Path(sys.argv[2])
cuts = (("source", [], 0), ("first", first, 0), ("both", both, 0),
        ("held", both, 4), ("paused", paused, 4), ("on", active, 6),
        ("late", active, 8))


def trial(seed, reversible, order, writer):
    case = f"{seed}-{reversible}-{order}"
    folder = ROOT/case
    prepare(folder, reversible, order)
    errors = 0
    origin = ["-s",str(seed),"-c","coords"]
    for tag, edits, t in cuts:
        # Run the two paused steps before re-enabling capture.
        if tag == "on":
            stop = invoke(folder,"stopped",[*origin,*paused,"--serial-neighbors","--export-cpp"],6)
            origin = ["-r",stop/"restart.rsdat"]
        args = [*edits,"--serial-neighbors","--export-cpp"]
        src = invoke(folder,tag,[*origin,*args],t)
        origin = ["-r",src/"restart.rsdat"]
        native = invoke(folder,tag+"-native",[*origin,*args],10)
        serial = invoke(folder,tag+"-text",["--import-cpp",src/"restart.dat","--cpp-rng",src/"rng_state",*args],10)
        same = int((native/"restart.rsdat").read_bytes() == (serial/"restart.rsdat").read_bytes())
        path = folder/(tag+"-stock")
        path.mkdir()
        for filename in ("restart.dat","rng_state"):
            shutil.copy(src/filename,path)
        with (path/"return.log").open("wb") as out:
            p = subprocess.run([stock,"-r","restart.dat","-s",str(seed)],cwd=path,
                               stdout=out,stderr=out,timeout=60)
        if p.returncode:
            print(case,tag,"stock exit",p.returncode)
        for j in range(t+1,11):
            ref = frame(native/"RESTARTS",j)
            assert len(ref[0][0]) == 7 and not ref[0][1]
            restored, re = compare(ref,frame(serial/"RESTARTS",j))
            if not p.returncode:
                actual = frame(path/"RESTARTS",j)
                direct, ce = compare(ref,actual)
            else:
                direct, ce = ["-"]*5,"-"
            writer.writerow([seed,reversible,order,tag,t,j,same,*restored,re,p.returncode,*direct,ce])
            errors += int(not same or not all(restored) or p.returncode != 0 or not all(direct))
    print(case,errors,"differing frames")
    return errors


if __name__ == "__main__":
    errors = 0
    with (ROOT/"returns.tsv").open("w") as stream:
        writer = csv.writer(stream,delimiter="\t",lineterminator="\n")
        writer.writerow(("seed reversible free_first stage start step native text_state text_pose text_labels "
                         "text_associations text_rng text_error exit stock_state stock_pose stock_labels "
                         "stock_associations stock_rng stock_error").split())
        for key in product(seeds,(0,1),(0,1)):
            errors += trial(*key,writer)
            stream.flush()
    print(errors,"total differing frames")
    sys.exit(int(errors != 0))
