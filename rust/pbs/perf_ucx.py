"""Read UCX runtime and actual inter-node transport from a verbose MPI launch."""
from pathlib import Path
import re
import sys


def endpoint(log):
    versions = set(re.findall(r"UCX\s+INFO\s+Version ([\d.]+) \(loaded from ([^)]+)\)", log))
    routes = set(re.findall(r"inter-node cfg#\d+ tag\(([^)]+)\)", log))
    if "API version is incompatible" in log or "UCX  ERROR" in log:
        raise ValueError("incompatible UCX runtime")
    if len(versions) != 1 or not routes or not all("mlx5" in path for path in routes):
        raise ValueError(f"missing unique runtime or InfiniBand path: {versions} {routes}")
    return (*next(iter(versions)), ",".join(sorted(routes)))


if __name__ == "__main__":
    for name in sys.argv[1:]:
        print(name, *endpoint(Path(name).read_text(errors="replace")), sep="\t")
