"""MPI rigid regions. Compare poses, named products, bonds and continuation."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import re
import shutil
import socket
import subprocess
import sys

from shared_release import prepare

root = Path(sys.argv[1])
exe = root / "cargo/debug"
data = exe / "nerdss-data"
fixtures = Path("rust/tests/fixtures")
templates = Path("sample_inputs/VALIDATE_SUITE")
cases = {
    "trimer": ("homoTrimer", "sites/homoTrimer-cycle"),
    "mobile": ("homoTrimer", "sites/homoTrimer-cycle"),
    "hex": ("hexamer", "sites/hexamer-cycle"),
    "arms": ("clathrin", "branches/1-cycle"),
    "shared": ("hetTrimer", "trimers/shared-cycle"),
    "stateful": ("hetTrimer", "trimers/shared-cycle"),
    "sphere": ("hetTrimer", "trimers/shared-cycle"),
}


def model(name):
    folder = root / name
    if name == "replay":
        shutil.copytree(fixtures / "sites/replay", folder)
        shutil.copy(folder / "coords.txt", folder / "coords")
        return folder, 4
    source, base = cases[name]
    if name in ("stateful", "sphere"):
        prepare(folder, "sphere" if name == "sphere" else "box", 1, "mixed", "both")
    else:
        folder.mkdir()
        for f in (templates / source).glob("*.mol"):
            shutil.copy(f, folder)
        shutil.copy(fixtures / (base + ".inp"), folder / "model.inp")
        coords = "trimers/shared-both" if name == "shared" else base
        shutil.copy(fixtures / (coords + ".txt"), folder / "coords")
    path = folder / "model.inp"
    source = path.read_text()
    source = source.replace("start parameters",
                            "start parameters\n    assocDissocWrite = true\n    bondedComplexWrite = 2")
    source = re.sub(r"(?i)(pdbwrite\s*=\s*)\d+", r"\g<1>1", source)
    if "pdbwrite" not in source.lower():
        source = source.replace("start parameters", "start parameters\n    pdbWrite = 1")
    if name == "mobile":
        source = source.replace("nItr = 11", "nItr = 65").replace("1000000000.0", "150000")
    source = re.sub(r"(?i)(checkpoint\s*=\s*)\d+", r"\g<1>20", source)
    path.write_text(source)
    return folder, int(re.search(r"nItr\s*=\s*(\d+)", source, re.I)[1]) - 1


def run(folder, start, stop, label, shape, threads, resume=None, edits=(), hierarchical=False, seed=123,
        origin=None):
    n = int(shape[0]) * int(shape[2]) * int(shape[4])
    dest = folder / label
    program = exe / ("nerdss-rs-mpi" if threads == 1 else "nerdss-rs-hybrid")
    command = ["mpiexec", "--host", socket.gethostname() + ":4", "--bind-to", "none",
               "--mca", "pml", "ob1", "--mca", "btl", "self," + os.environ.get("GROOVE_OMPI_SHM", "vader"), "-np", str(n),
               "-x", "RAYON_NUM_THREADS", program, "-f", folder / "model.inp",
               "--rank-output", "--profile-exchange", "--distributed", shape,
               "--until", str(stop), "--out", dest]
    if origin:
        assert not resume
        command.extend(["-s", str(seed), *origin])
    elif resume:
        command.extend(["-r", folder / resume / f"restart-{start}" / "manifest"])
    else:
        assert not edits
        command.extend(["-s", str(seed), "-c", folder / "coords"])
    for edit in edits:
        command.extend(["-a", folder / (edit+".inp")])
    if hierarchical:
        command.extend(["--rebalance-hierarchical", "2"])
    elif label in ("split", "rest", "four", "held_many", "advanced", "final_many"):
        command.extend(["--rebalance", "2"])
    print(folder.name, label, shape, threads, start, stop)
    with (folder / (label + ".log")).open("w") as log:
        subprocess.run(command, check=True, timeout=120, stdout=log, stderr=log,
                       env=dict(os.environ, RAYON_NUM_THREADS=str(threads)))
    return dest, n


def merge(*args):
    return subprocess.check_output([data, *map(str, args)], timeout=60).decode().splitlines()


def table(file):
    with file.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def digest(rows):
    return sha256("".join(line + "\n" for line in rows).encode()).hexdigest()


def canonical_cif(lines, expected=None):
    """Rank order can change. Keep all site fields in their original entity order (#268)."""
    header = []
    entities = {}
    current = None
    count = 0
    assert lines[-1] == "#"
    for line in lines[:-1]:
        if not line.startswith("ATOM "):
            assert not count
            header.append(line)
            continue
        fields = line.split()
        count += 1
        assert len(fields) == 12 and int(fields[1]) == count
        entity = int(fields[5])
        if fields[3] == "COM":
            assert entity not in entities
            entities[entity] = []
            current = entity
        assert current == entity
        entities[entity].append(" ".join(fields[2:]))
    if expected is None:
        expected = list(range(len(entities)))
    assert sorted(entities) == expected
    return header + [row for entity in sorted(entities) for row in entities[entity]] + ["#"]


def transition_samples(dest, start, stop, kinds=None):
    text = (dest.parent / "model.inp").read_text()
    dt = float(re.search(r"(?i)timestep\s*=\s*(\S+)", text)[1]) * 1e-6
    period = re.search(r"(?i)transitionwrite\s*=\s*(\d+)", text)
    period = int(period[1]) if period else max(1, int(re.search(r"(?i)nitr\s*=\s*(\d+)", text)[1]) // 10)
    steps = [t for t in range(start, stop + 1) if t in (start, stop) or t % period == 0]
    if kinds is None:
        kinds = {"shared": "ABC", "stateful": "ABC", "sphere": "ABC", "replay": "A"}.get(dest.parent.name, "")
    tables = (dest / "transition_matrix_time.dat").read_text().split("time: ")
    assert tables[0] == "" and len(tables) == len(steps) + 1
    for t, record in zip(steps, tables[1:]):
        lines = iter(record.splitlines())
        assert abs(float(next(lines)) / dt - t) < 1e-3
        assert next(lines).strip() == "transition matrix for each mol type:"
        for kind in kinds:
            assert next(lines) == kind
            for _ in range(20):
                row = list(map(int, next(lines).split()))
                assert len(row) == 20 and min(row) >= 0
                if not t:
                    assert not any(row)
        assert next(lines).strip() == "lifetime for each mol type:"
        for kind in kinds:
            assert next(lines) == kind
            for size in range(1, 21):
                assert next(lines) == f"size of the cluster:{size}"
                samples = [float(x) / dt for x in next(lines).split()]
                assert all(0 <= round(x) <= t and abs(x - round(x)) < 1e-3 for x in samples)
                assert samples == sorted(samples)
        assert next(lines, None) is None
    return tables[1:]


def validate(dest, n, start, stop, kinds=None, live=None):
    merged = {}
    for mode in ("domains", "changes"):
        values = merge(mode, "--ranks", n, dest)
        merged[mode] = values[1:] if mode == "domains" else values
    for mode, file in (("counts", "copy_numbers"), ("histogram", "histogram_complexes"),
                       ("observables", "observables")):
        files = [dest / f"DATA/{file}_time_{r}.dat" for r in range(n)]
        if not files[0].is_file():
            assert mode == "observables"
            continue
        merged[mode] = merge(mode, *files)
    merged["cif"] = canonical_cif(merge("merge-cif", "--ranks", n, "--step", stop, dest / "PDB"),
                                  live[stop] if live is not None else None)
    merged["transitions"] = transition_samples(dest, start, stop, kinds)
    # The samples are in physical ID order after merging. Check the
    # reciprocal partner on each endpoint independently of the output merger.
    expected = list(range(start, stop + 1)) if live is None else list(live)
    poses = {} if live is None else {t: {} for t in live}
    for row in merged["domains"]:
        t, idx, kind, x, y, z, owner, sites = row.split("\t")
        poses.setdefault(int(t), {})[int(idx)] = (kind, owner, sites)
        for site in sites.split("|"):
            dx, dy, dz, state, partner, index = site.split(",")
            if partner != "-":
                assert int(partner) != int(idx) and int(index) >= 0
    assert list(poses) == expected
    for t, frame in poses.items():
        assert list(frame) == (list(range(len(frame))) if live is None else live[t])
        for i, (_, owner, sites) in frame.items():
            for j, site in enumerate(sites.split("|")):
                peer, target = site.split(",")[-2:]
                if peer != "-":
                    _, root_id, other = frame[int(peer)]
                    assert root_id == owner
                    assert other.split("|")[int(target)].split(",")[-2:] == [str(i), str(j)]
    return merged


def metrics(dest, n, start, stop, population=None):
    counters = {key: 0 for key in ("regions", "associations", "cross", "releases",
                                   "migrated", "migrated_linked", "replays")}
    counts = [0] * (stop - start + 1)
    bonded = [0] * len(counts)
    formed = [0] * len(counts)
    broken = [0] * len(counts)
    loops = bytes_sent = 0
    for r in range(n):
        rows = table(dest / f"events-{r}.tsv")
        assert [int(row["step"]) for row in rows] == list(range(start, stop + 1))
        for i, row in enumerate(rows):
            for key in counters:
                counters[key] += int(row[key])
            counts[i] += int(row["particles"])
            bonded[i] += int(row["bonds"])
            formed[i] += int(row["associations"])
            broken[i] += int(row["releases"])
        traffic, profile = [table(dest / f"{name}-{r}.tsv") for name in ("traffic", "exchange")]
        assert len(traffic) == len(profile) == stop - start
        for t, (flow, cost) in enumerate(zip(traffic, profile), start + 1):
            assert int(flow["step"]) == int(cost["step"]) == t
            assert int(cost["allgather_calls"]) == 2 * int(flow["flags"])
            assert int(cost["alltoall_calls"]) == 2 * int(flow["rounds"])
            loops += int(flow["rounds"])
            bytes_sent += int(flow["bytes"])
        assert (dest / f"restart-{stop}/rank-{r}.bin").is_file()
    if isinstance(population,dict):
        assert counts == [len(population[t]) for t in range(start,stop+1)]
    else:
        assert len(set(counts)) == 1 and set(counts) <= ({2, 3} if population is None else {population})
    for i in range(1, len(counts)):
        assert bonded[i-1] + formed[i] == bonded[i] + broken[i]
    if dest.parent.name == "replay" and start == 0:
        # The third body joins during the trial. Every rank repeats
        # the phase, while the single leader publishes one bond.
        first = [table(dest / f"events-{r}.tsv")[1] for r in range(n)]
        assert all(int(row["replays"]) == 1 for row in first), first
        assert sum(int(row["regions"]) for row in first) == 1
        assert (formed[1], broken[1], bonded[1]) == (1, 0, 1)
        if n == 4:
            assert sum(int(row["cross"]) for row in first) == 1
    assert n != 1 or bytes_sent == 0
    return [*counters.values(), loops, bytes_sent, max(bonded)]


def groups(dest, n, t):
    rows = []
    for rank in range(n):
        path = dest / "COMPLEXES" / f"{rank}_{t}.json"
        rows.extend(json.dumps(item, sort_keys=True) for item in json.loads(path.read_text()))
    return sorted(rows)


def compare_case(name, out, stream):
    folder, last = model(name)
    cut = last // 2
    work = [("one", "1x1x1", 1, 0, last, None),
            ("four", "2x2x1", 1, 0, last, None),
            ("split", "1x2x1", 2, 0, cut, None),
            ("rest", "2x1x2", 1, cut, last, "split"),
            ("back", "1x1x1", 1, cut, last, "split")]
    full, segments = {}, {}
    for label, shape, threads, start, stop, parent in work:
        dest, n = run(folder, start, stop, label, shape, threads, parent)
        measures = metrics(dest, n, start, stop)
        merged = validate(dest, n, start, stop)
        if label == "one":
            full = merged
        elif label == "four":
            assert full.keys() == merged.keys()
            for key in full:
                assert merged[key] == full[key], (name, label, key)
        else:
            expected = [line for line in full["domains"] if start <= int(line.split("\t")[0]) <= stop]
            assert merged["domains"] == expected, (name, label, "trajectory")
            expected = [line for line in full["changes"] if start < int(line.split(",")[0][4:]) <= stop]
            assert merged["changes"] == expected, (name, label, "changes")
            if label == "rest":
                segments = merged
            if label == "back":
                assert segments == merged
            if stop == last:
                assert merged["cif"] == full["cif"]
                assert merged["transitions"][-1] == full["transitions"][-1]
                assert merged["transitions"][0] == split_last
            else:
                split_last = merged["transitions"][-1]
            # Edges may introduce an extra snapshot at the cut.
            samples = {record.splitlines()[0]: record for record in full["transitions"]}
            for record in merged["transitions"]:
                time = record.splitlines()[0]
                if time in samples:
                    assert samples[time] == record
        for step in range(start + 1, stop + 1):
            if step % 2 == 0 or step == stop:
                if step % 2 == 0 or step == last:
                    assert groups(dest, n, step) == groups(folder / "one", 1, step), (name, label, step)
        out.writerow([name, label, n, threads, start, stop, *measures,
                      *(digest(merged.get(k, [])) for k in ("domains", "changes", "counts",
                                                            "histogram", "observables", "cif", "transitions"))])
        stream.flush()


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    selected = ("replay",) if os.environ.get("REGION_REPLAY") == "1" else cases
    with (root / "assemblies.tsv").open("w") as f:
        output = csv.writer(f, delimiter="\t", lineterminator="\n")
        output.writerow(("case run ranks threads start end regions associations cross releases migrated "
                         "migrated_linked replays rounds bytes max_bonds poses actions counts histogram "
                         "observables cif transitions").split())
        for variant in selected:
            compare_case(variant, output, f)
    rows = table(root / "assemblies.tsv")
    assert len(rows) == 5 * len(selected)
    assert any(int(row["cross"]) > 0 for row in rows)
    assert any(int(row["releases"]) > 0 for row in rows)
    print(len(rows), "matched segments")
