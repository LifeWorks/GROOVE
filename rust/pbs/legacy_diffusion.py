"""Run pure and alternating motion cases, including fresh-process cuts."""
import csv
import os
from hashlib import sha256
from pathlib import Path
import socket
import subprocess
import sys

root = Path(sys.argv[1])
exe = Path(sys.argv[2])
population = [2, 1] if os.environ.get("SLAB_PAIR_ONLY") == "1" else [63, 62]
cases = (
    ("rust", "rust", 0, 16, "-"),
    ("cpp", "cpp", 0, 16, "-"),
    ("mixed", "mixed", 0, 16, "-"),
    ("to_rust", "cpp", 0, 6, "-"),
    ("from_cpp", "rust", 6, 16, "to_rust"),
    ("to_cpp", "rust", 0, 7, "-"),
    ("from_rust", "cpp", 7, 16, "to_cpp"),
)


def launch(n, label, mode, start, stop, parent, writer):
    dest = root/f"{n}-{label}"
    dest.mkdir()
    args = ["mpiexec", "--host", socket.gethostname()+":8", "--bind-to", "none",
            "--mca", "pml", "ob1", "--mca", "btl", "self,vader", "-np", n, exe, "diffusion",
            mode, start, stop, dest, root/f"{n}-{parent}", ":", "-np", n, root/"diffusion-peer",
            mode, start, stop]
    print(n, label, mode, start, stop)
    with (dest/"launch.log").open("w") as log:
        subprocess.run(list(map(str, args)), stdout=log, stderr=log, check=True, timeout=120)
    base = root/f"{n}-rust"
    for t in range(start, stop+1):
        values = [0]*6
        for rank in range(n):
            tag = f"{t}-{rank}"
            row = (dest/(tag+".tsv")).read_text().split("\t")
            assert list(map(int, row[:3])) == [n, t, rank]
            fields = list(map(int, row[4:]))
            assert len(fields) == 6
            values = [x+y for x, y in zip(values, fields)]
            hashes = []
            for ext in ("primary", "halo", "gsl"):
                name = tag+"."+ext
                payload = (dest/name).read_bytes()
                assert payload == (base/name).read_bytes(), (n, label, name)
                hashes.append(sha256(payload).hexdigest())
            writer.writerow([label, *row, *hashes])
        assert values[:2] == population and values[-1] == 1


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (root/"motion.tsv").open("w") as f:
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(("run slabs step rank writer molecules complexes ghosts arrivals "
                         "dimer_arrival dimer_owner primary halo gsl").split())
        for n in (2, 3, 4):
            for case in cases:
                launch(n, *case, writer)
                f.flush()
