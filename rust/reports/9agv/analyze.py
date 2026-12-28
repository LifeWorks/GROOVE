"""Rebuild the joint comparison from recorded samples. Never launch GROOVE."""
import argparse
import csv
import io
import sys
from collections import defaultdict
from pathlib import Path
from statistics import mean, median

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "pbs"))
from perf_plan import layouts, schedule  # noqa: E402

SUITES = {"377231": "A", "377233": "B", "377234": "C", "377230": "fabric", "377257": "joint"}
VERSION = {"v031": "9916c3515182ccf35b734e7fdd049a3ef34dfb15",
           "new": "8b817a1d23339aba301298cb9468bb51ce942ab7"}
COLLECTIVES = {"scatter", "gather", "alltoall", "allgather", "broadcast"}
FIELDS = "model particles steps build engine path hosts ranks workers".split()
NS = 1_000_000_000


def records(job, kind):
    with (HERE / f"{job}.{kind}.tsv").open() as stream:
        yield from csv.DictReader(stream, delimiter="\t")


def by_run(job, kind, allowed):
    out = defaultdict(list)
    for row in records(job, kind):
        assert row["id"] in allowed
        out[row["id"]].append(row)
    return out


def summarize(values):
    return {key: median(row[key] for row in values) for key in values[0]}


def profile(sample, ranks, detail, traffic, resident):
    """Derive per-run quantities before taking any sample medians."""
    n, steps = len(ranks), int(sample["steps"])
    wall = int(sample["wall_ns"]) / NS
    cpus = n * int(sample["workers"])
    mpi = sample["path"] != "local"
    new = sample["build"] == "new"
    data = {"wall_s": wall, "core_h": wall * cpus / 3600, "steps_s": steps / wall}
    data["updates_s"] = int(sample["particles"]) * steps / wall
    data["updates_s_core"] = data["updates_s"] / cpus
    if mpi or new:
        solve = [int(r["solve_ns"]) for r in ranks]
        data["solve_s"] = max(solve) / NS
        data["solver_steps_s"] = steps / data["solve_s"]
        data["solver_updates_s"] = int(sample["particles"]) * data["solver_steps_s"]
    sections = defaultdict(lambda: [0] * n)
    calls = defaultdict(int)
    for row in detail:
        op = row["name"]
        assert (op in COLLECTIVES) == (row["type"] == "collective_profile")
        calls[op] += int(row["count"])
        sections[op][int(row["rank"])] += int(row["ns"])
    if mpi:
        assert {k for k in sections if k in COLLECTIVES} == COLLECTIVES
        for i, r in enumerate(ranks):
            assert sum(sections[k][i] for k in COLLECTIVES) == int(r["collective_ns"])
        collect = sum(int(r["collective_ns"]) for r in ranks)
        data.update(launcher_s=int(ranks[0]["launcher_ns"]) / NS,
                    init_s=max(int(r["init_ns"]) for r in ranks) / NS,
                    collective_s=collect / n / NS, collective_pct=100 * collect / sum(solve),
                    calls_rank_step=sum(calls[k] for k in COLLECTIVES) / (n * steps))
        if new:
            data["finalize_s"] = max(int(r["finalize_ns"]) for r in ranks) / NS
            data["logical_B_step"] = sum(int(r["payload"]) + int(r["headers"]) for r in ranks) / steps
    if sample["model"] == "A" and mpi:
        assert sorted(int(r["rank"]) for r in resident) == list(range(n))
        for p in ("select", "masks", "motion", "migration", "frame"):
            for r in resident:
                sections["resident_" + p][int(r["rank"])] = int(r[p + "_ns"])
    if sample["model"] == "D":
        assert [int(r["rank"]) for r in traffic] == list(range(n))
        load = [int(r["load_sum"]) for r in traffic]
        assert sum(load) == steps * int(sample["particles"])
        local = [int(r["step_ns"]) - int(r["communication_ns"]) for r in traffic]
        data.update(load_max_mean=max(load) / mean(load), local_time_max_mean=max(local) / mean(local))
        for p in ("bytes", "messages"):
            data["remote_" + ("B" if p == "bytes" else p) + "_step"] = sum(int(r[p]) for r in traffic) / steps
        for p in ("rounds", "flags"):
            data[p + "_rank_step"] = mean(int(r[p]) for r in traffic) / steps
        for p in ("step", "communication", "pack", "post", "wait", "unpack"):
            data[p + "_s"] = mean(int(r[p + "_ns"]) for r in traffic) / NS
        for p in ("communication", "wait"):
            data[p + "_pct"] = 100 * data[p + "_s"] / data["step_s"]
    phases = {}
    for op, amounts in sections.items():
        row = dict(rank_mean_s=mean(amounts) / NS, rank0_s=amounts[0] / NS,
                   rank_max_s=max(amounts) / NS, solve_pct=100 * sum(amounts) / sum(solve))
        if op in calls:
            row["calls_rank"] = calls[op] / n
        phases[op] = row
    return data, phases


def read_suite(job, mode, references):
    """Verify the complete schedule, placement, identities and physical outputs."""
    assert (HERE / f"{job}.log.txt").read_text().splitlines()[-2:] == [
        "All launched programs, reference digests, placements and inputs verified", "exit=0"]
    topo = list(records(job, "topology"))
    assert len({r["cpu_model"] for r in topo}) == 1
    assert len({r["host"] for r in topo}) == len(topo)
    builds = {(r["name"], r["backend"]): r["revision"] for r in records(job, "builds")}
    assert all(rev == VERSION[name] for (name, _), rev in builds.items())
    routes = {(r["backend"], r["path"]): r["route"] for r in records(job, "transports")}
    plan = list(records(job, "plan"))
    expected = [tuple(map(str, s)) for s in schedule(layouts(mode, "ucx", "ompi5", len(topo)))]
    assert [tuple(row.values()) for row in plan] == expected
    runs = list(records(job, "runs"))
    assert len(plan) == len(runs)
    ids = {r["id"] for r in runs}
    assert len(ids) == len(runs)
    rank_data = by_run(job, "ranks", ids)
    detail = by_run(job, "detail", ids)
    traffic = by_run(job, "traffic", ids)
    events = by_run(job, "events", ids)
    resident = by_run(job, "resident", ids) if mode == "A" else defaultdict(list)
    samples = defaultdict(list)
    for row, planned in zip(runs, plan):
        rid = row["id"]
        assert all(row[k] == v for k, v in planned.items()) and rid == "-".join(planned.values())
        nodes, ranks, workers = [int(row[k]) for k in ("hosts", "ranks", "workers")]
        assert ranks % nodes == 0 and len(rank_data[rid]) == ranks
        ppn = ranks // nodes
        for i, rank in enumerate(rank_data[rid]):
            host = topo[i // ppn]
            pos = (i % ppn) * workers
            mask = host["cpus"].split(",")[pos:pos + workers]
            assert (int(rank["rank"]), rank["host"], rank["cpus"].split(",")) == (i, host["host"], mask)
            assert workers == len(mask)
        path = row["path"]
        stack = row["engine"].replace("rsmpi", "ompi") if path != "local" else "ompi4"
        assert (row["build"], stack) in builds
        if path != "local":
            route = routes[stack, path]
            assert route.startswith("rc_mlx5/") if path == "ucx" else route.startswith("tcp/")
        if row["model"] == "D":
            [event] = events[rid]
            assert row["final"] == event["sha256"]
            assert int(event["associations"]) - int(event["releases"]) == int(event["dimers"])
        if row["engine"] != "cpp":
            key = tuple(row[k] for k in FIELDS[:3])
            signature = (row["digest"], row["final"])
            assert signature == references.setdefault(key, signature), rid
        samples[rid.rsplit("-", 1)[0]].append(
            (row, *profile(row, rank_data[rid], detail[rid], traffic[rid], resident[rid])))
    for label, series in samples.items():
        assert [x[0]["rep"] for x in series] == list("0123")
        warm = series[0][1]
        rows, data, phases = zip(*series[1:])
        assert all(x.keys() == data[0].keys() for x in data)
        config = {"job": job, "layout": label, **{k: rows[0][k] for k in FIELDS}}
        config["cores"] = int(config["ranks"]) * int(config["workers"])
        config["nodes"] = ",".join(r["host"] for r in topo[:int(config["hosts"])])
        totals = summarize(data)
        totals["warmup_s"] = warm["wall_s"]
        for clock in ("wall", "solve"):
            if clock + "_s" in totals:
                values = [x[clock + "_s"] for x in data]
                totals.update({f"{clock}_{i}_s": val for i, val in enumerate(values, 1)})
                totals.update({clock + "_min_s": min(values), clock + "_max_s": max(values)})
        # Do not silently lose a phase that occurred in just one timed sample.
        assert all(p.keys() == phases[0].keys() for p in phases)
        breakdown = [dict(job=job, layout=label, phase=op, **summarize([p[op] for p in phases]))
                     for op in sorted(phases[0])]
        yield {**config, **totals}, breakdown


def pairs(rows):
    """Keep every comparison inside one allocation. The test minus control sign is elapsed time."""
    def key(row):
        return tuple(row[k] for k in ["job"] + FIELDS)

    index = {key(row): row for row in rows}
    assert len(index) == len(rows)
    for end in rows:
        def compare(kind, **changes):
            base = index.get(key({**end, **changes}))
            if base is None:
                return
            assert base["nodes"] == end["nodes"]
            if kind != "rayon":
                assert base["cores"] == end["cores"]
            delta = dict(job=end["job"], change=kind, control=base["layout"], test=end["layout"])
            for clock in ("wall", "solve"):
                k = clock + "_s"
                if k not in base or k not in end:
                    continue
                before, after = base[k], end[k]
                delta[clock + "_control_s"] = before
                delta[clock + "_test_s"] = after
                delta[clock + "_x"] = before / after
                delta[clock + "_delta_pct"] = 100 * (after / before - 1)
                delta[clock + "_overlap"] = int(max(r[clock + "_min_s"] for r in (end, base))
                                               <= min(r[clock + "_max_s"] for r in (end, base)))
                for i in range(1, 4):
                    field = f"{clock}_{i}_s"
                    delta[f"{clock}_{i}_pct"] = 100 * (end[field] / base[field] - 1)
            yield delta

        engine = end["engine"]
        if end["build"] != "new":
            continue
        yield from compare("release", build="v031")
        if engine.startswith("rsmpi"):
            yield from compare("adapter", engine=engine.replace("rsmpi", "ompi"))
        if engine.endswith("5"):
            yield from compare("stack", engine=engine[:-1] + "4")
        if end["path"] == "ucx":
            yield from compare("fabric", path="ob1")
        if engine == "serial":
            yield from compare("cpp", build="v031", engine="cpp")
        elif engine == "rayon":
            yield from compare("rayon", engine="serial", workers="1")
        elif end["workers"] != "1":
            yield from compare("workers", ranks=str(end["cores"]), workers="1")


def scaling(rows):
    src = [r for r in rows if SUITES[r["job"]] == "joint"]
    groups = defaultdict(list)
    for r in src:
        n, hosts, count = map(int, [r["ranks"], r["hosts"], r["particles"]])
        spec = (r["build"], r["engine"])
        if n == r["cores"] and count == 32768 and hosts == max(1, n // 32):
            groups[("strong", *spec)].append(r)
        if n == r["cores"] == hosts * 8 and count == n * 1024:
            groups[("weak", *spec)].append(r)
        if r["cores"] == 32 and count == 32768:
            groups[("fixed32", *spec)].append(r)
    for (family, build, engine), items in groups.items():
        items.sort(key=lambda r: (r["cores"], int(r["hosts"]), int(r["workers"])))
        ref = items[0]
        assert ref["cores"] == {"strong": 1, "weak": 8, "fixed32": 32}[family]
        assert ref["hosts"] == ref["workers"] == "1"
        for r in items:
            info = {"series": family, "control": ref["layout"]}
            for k in ("layout", "build", "engine", "particles", "hosts", "cores", "ranks",
                      "workers", "core_h", "updates_s_core", "communication_pct", "wait_pct",
                      "load_max_mean", "local_time_max_mean"):
                info[k] = r[k]
            for clock in ("wall", "solve"):
                k = clock + "_s"
                ratio = ref[k] / r[k]
                info[k] = r[k]
                # Weak scaling changes work. Speedup uses throughput, efficiency uses the time ratio.
                speedup = ratio * int(r["particles"]) / int(ref["particles"])
                info[clock + "_x"] = speedup
                info[clock + "_eff_pct"] = 100 * speedup * ref["cores"] / r["cores"]
            yield info


def tsv(rows):
    columns = list(dict.fromkeys(k for row in rows for k in row))
    stream = io.StringIO()
    writer = csv.DictWriter(stream, columns, delimiter="\t", lineterminator="\n", restval="-")
    writer.writeheader()
    for row in rows:
        writer.writerow({k: f"{v:.8f}" if isinstance(v, float) else v for k, v in row.items()})
    return stream.getvalue()


def verify_controls():
    from hashlib import sha256
    with (HERE.parent / "9agj/377057.agreement.tsv").open() as stream:
        reference = {r["path"]: r["sha256"] for r in csv.DictReader(stream, delimiter="\t")
                     if (r["case"], r["engine"], r["block"]) == ("catalyst", "rust", "0")}
    assert len(reference) == 14
    expected = sha256(repr(dict(sorted(reference.items()))).encode()).hexdigest()
    controls = {r["id"]: r for job in ("377233", "377234") for r in records(job, "runs")}
    with (HERE / "controls.tsv").open() as stream:
        for check in csv.DictReader(stream, delimiter="\t"):
            run = controls.pop(check["id"])
            scope, job = check["scope"], check["job"]
            assert (scope == "cpp") == (run["engine"] == "cpp")
            assert run["digest"] == check["files_digest"]
            assert sha256((HERE / f"{job}.{scope}.counts.csv").read_bytes()).hexdigest() == check["counts_sha256"]
            if run["model"] == "C" and scope == "rust":
                assert run["digest"] == expected
    assert not controls
    cpp, rust = [(HERE / f"377233.{s}.counts.csv").read_bytes().splitlines() for s in ("cpp", "rust")]
    assert cpp == rust + rust[-1:]


def main():
    from plots import adapter_plot, charts
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="replace derived tables and charts only")
    args = parser.parse_args()
    if not __debug__:
        raise RuntimeError("Run without Python -O so the evidence checks are enabled")
    verify_controls()
    references, rows, phases = {}, [], []
    for job, mode in SUITES.items():
        for sample, details in read_suite(job, mode, references):
            rows.append(sample)
            phases.extend(details)
    assert len(rows) == 85 and len(references) == 6
    deltas = list(pairs(rows))
    series = list(scaling(rows))
    assert len([r for r in series if r["series"] == "strong"]) == 17
    assert len([r for r in series if r["series"] == "weak"]) == 9
    derived = {"medians.tsv": tsv(rows), "phases.tsv": tsv(phases), "comparisons.tsv": tsv(deltas),
               "scaling.tsv": tsv(series), "adapters.svg": adapter_plot(deltas), **charts(series)}
    for name, data in derived.items():
        file = HERE / name
        if args.write:
            file.write_text(data)
        else:
            assert file.read_text() == data, file
    print(f"PASS {4*len(rows)} launches, {len(rows)} medians, {len(deltas)} matched contrasts, "
          f"{len(references)} Rust reference outputs and {len(derived)} derived files")


if __name__ == "__main__":
    main()
