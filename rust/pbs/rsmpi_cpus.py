"""Record distinct cores from the PBS-integrated, unbound reference launch."""
import os
import sys
from pathlib import Path
host = os.uname().nodename.split(".")[0]
allowed = sorted(os.sched_getaffinity(0))
seen = set()
chosen = []
for cpu in allowed:
    topology = Path("/sys/devices/system/cpu/cpu%d/topology" % cpu)
    core = (topology / "thread_siblings_list").read_text().strip()
    if core not in seen:
        seen.add(core)
        chosen.append(cpu)
p = Path(sys.argv[1]) / ("%s-%s" % (host, os.getpid()))
p.write_text(" ".join(map(str, chosen)))
