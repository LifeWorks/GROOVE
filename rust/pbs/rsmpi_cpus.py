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

if len(sys.argv) > 2:
    # An allocation can contain different CPUs even within a single queue.
    # Record the topology of the exact cores used by the adapters.
    cores = chosen[:int(sys.argv[2])]
    model = next(line.split(":", 1)[1].strip() for line in Path("/proc/cpuinfo").read_text().splitlines()
                 if line.startswith("model name"))
    files = [Path("/sys/devices/system/cpu") / f"cpu{cpu}" for cpu in cores]
    sockets = [(path / "topology/physical_package_id").read_text().strip() for path in files]
    numa = [next((n.name for n in path.glob("node[0-9]*")), "-") for path in files]
    ib = []
    for port in sorted(Path("/sys/class/infiniband").glob("*/ports/*")):
        if (port / "state").is_file():
            state = (port / "state").read_text().strip()
            rate = (port / "rate").read_text().strip() if "ACTIVE" in state else "-"
            ib.append(f"{port.parents[1].name}:{port.name} {state} {rate}")
    row = (host, model, ",".join(map(str,cores)), ",".join(sockets), ",".join(numa), ", ".join(ib) or "-")
    (p.parent / (host+".topology")).write_text("\t".join(row)+"\n")
