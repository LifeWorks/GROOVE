"""Build the independent ring measurements from the pinned PBS archives."""
from pathlib import Path
import os
import sys

from measure import measure

root = Path(sys.argv[1])
data = measure(root)
with (root/os.environ["PBS_JOBID"]/"geometry.tsv").open("xb") as f:
    f.write(data)
print(len(data.splitlines())-1,"paired ring measurements")
