"""Extract only MPI collective timers from the population profile run."""
import csv
from pathlib import Path
import sys

run=Path(sys.argv[1])
print("mode rep nodes ranks threads rank operation calls ns".replace(" ","\t"))
with (run/"results.tsv").open() as src:
    for row in csv.DictReader(src,delimiter="\t"):
        if row["version"] == "serial":
            continue
        key = [row[k] for k in ("version","rep","nodes","ranks","threads")]
        paths=sorted((run/("-".join(key)+"-logs")).glob("*/rank.*/stderr"))
        assert len(paths)==int(row["ranks"])
        for p in paths:
            for line in p.read_text().splitlines():
                if line.startswith("collective_profile "):
                    _,rank,kind,n,ns=line.split()
                    assert int(rank)==int(p.parent.name.split(".")[1])
                    print(*key,rank,kind,n,ns,sep="\t")
