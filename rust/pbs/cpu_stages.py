"""Collect inclusive phase times only in an exported serial build."""
import csv
from pathlib import Path
import os
import re
import subprocess
import sys
import time

import acceptance_speed as bench

# Keep the three acceptance inputs exactly as published. This one extra
# case is for the surface profile requested in the CUDA evaluation.
bench.cases["surface"] = ("implicit_lipid/parms.inp", 2000, 0.2, None)
src = Path("source/rust/src")
names = []


def timed(path, method, label, stages=()):
    """Insert one function clock and optional non-overlapping subintervals."""
    text = (src / path).read_text()
    start = text.index(f"fn {method}(")
    begin = text.index("{\n", start) + 2
    line = text[text.rfind("\n", 0, start) + 1:start]
    indent = re.match(r"[ \t]*", line)[0]
    end = text.index("\n" + indent + "}", begin)
    body = text[begin:end]
    offset = len(names)
    names.append(label)
    lines = f"        let _total = crate::cpu_clock::watch({offset});\n"
    at = 0
    for index, (marker, phase) in enumerate(stages):
        if marker:
            marker = indent + "    " + marker
            assert body.count(marker) == 1, (method, marker)
        stop = body.index(marker, at) if marker else 0
        lines += body[at:stop]
        if index:
            lines += "        drop(_phase);\n"
        lines += f"        let _phase = crate::cpu_clock::watch({len(names)});\n"
        names.append(label + "." + phase)
        at = stop
    (src / path).write_text(text[:begin] + lines + body[at:] + text[end:])


def prepare():
    bench.prepare_inputs()
    instrument()


def instrument():
    """Add phase clocks to a PBS snapshot, independently of its inputs."""
    # Put clocks around batches, never inside the per-contact loops.
    if "fn reweight_contacts<T>(" in (src / "pair.rs").read_text():
        timed("pair.rs", "reweight_contacts<T>", "bulk", [
            ("", "prepare"),
            ("scaled_batch(", "scaled"),
            ("let mut values = values.into_iter();", "save")])
    compact = (src / "spatial/compact.rs").is_file()
    if compact:
        timed("spatial/compact.rs", "contacts", "compact", [
            ("", "locations"),
            ("let mut start = 0;", "index"),
            ("let span =", "intersections")])
    spatial = (src / "spatial.rs").read_text()
    prepared = "fn collect_prepared<" in spatial
    query = "collect_prepared" if prepared else "collect_matching"
    method = query + "<F: Fn(usize) -> u64 + Sync>"
    if f"fn {method}(" in spatial:
        timed("spatial.rs", method, "grid", [
            ("", "points"),
            *([] if prepared else [("let (role, disjoint) = prepare(&points);", "roles")]),
            *([("if disjoint && workers.is_none()", "dispatch")] if compact else []),
            ("let cells = CellList::new(", "index"),
            ("let scan = |begin:", "probe")])
    timed("simulation.rs", "step", "step")
    timed("binding.rs", "move_pairs", "pair", [
        ("", "stage"),
        ("let candidates = trial.candidates(", "candidates"),
        ("let mut switched = Vec::new();", "selection_motion"),
        ("trial.complexes = Complexes::build(", "components"),
        ("trial.sweep(self,", "sweep"),
        ("let tables = self.model.point_transitions();", "finish")])
    timed("assembly.rs", "propagate_sites", "assembly", [
        ("", "stage"),
        ("let mut lists = trial.find_candidates(", "candidates"),
        ("let bulk = self.model.fixed_bulk_assembly();", "probabilities"),
        ("let mut moves = Vec::new();", "selection_motion"),
        ("let mut history = std::mem::take(", "history_commit"),
        ("if self.model.cluster_overlap && self.model.serial_neighbors", "sweep")])
    timed("implicit.rs", "advance_implicit_by", "implicit", [
        ("", "release"),
        ("let (mut available, mut products) = if let Some(c)", "capture_motion")])
    timed("spatial.rs", "point_region", "pair_search")
    timed("spatial.rs", "assembly_query" if "fn assembly_query(" in spatial else "assembly_region",
          "assembly_search")
    timed("binding.rs", "conflicts", "pair_conflicts")
    timed("assembly.rs", "resolve_overlaps", "assembly_resolve")
    timed("assembly.rs", "overlap_except", "assembly_final_search")
    timed("binding.rs", "candidates", "pair_candidates")
    timed("assembly.rs", "find_candidates", "assembly_candidates", [
        ("", "mobility"),
        ("let mut contacts = search(self, cutoff)?;", "contacts"),
        ("let cell = self.assembly_cell_width(rule);", "order"),
        ("// Each molecule pair is scanned for free sites", "visits")])
    with (src / "lib.rs").open("a") as lib:
        lib.write(r'''
mod cpu_clock {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    use std::time::Instant;
    const N: usize = NUM;
    static LABELS: [&str; N] = LABEL_LIST;
    static TOTAL: [AtomicU64; N] = [const {AtomicU64::new(0)}; N];
    static COUNT: [AtomicU64; N] = [const {AtomicU64::new(0)}; N];
    pub struct Clock(usize, Instant);
    pub fn watch(index: usize) -> Clock { Clock(index, Instant::now()) }
    impl Drop for Clock {
        fn drop(&mut self) {
            TOTAL[self.0].fetch_add(self.1.elapsed().as_nanos() as u64, Relaxed);
            COUNT[self.0].fetch_add(1, Relaxed);
        }
    }
    pub fn report() {
        for i in 0..N {
            if COUNT[i].load(Relaxed) != 0 {
                eprintln!("PHASE {} {} {}", LABELS[i], COUNT[i].load(Relaxed), TOTAL[i].load(Relaxed));
            }
        }
    }
}
'''.replace("NUM", str(len(names))).replace("LABEL_LIST", str(names).replace("'", '"')))
    path = src / "output.rs"
    text = path.read_text()
    mark = "            let edge = i == start || i == end;"
    assert text.count(mark) == 1
    path.write_text(text.replace(mark, "            if i == end {crate::cpu_clock::report();}\n"+mark))


def run():
    cpu = min(os.sched_getaffinity(0))
    os.sched_setaffinity(0, {cpu})
    with Path("profile.tsv").open("w") as stream:
        rows = csv.writer(stream, delimiter="\t", lineterminator="\n")
        rows.writerow(["case", "cpu", "phase", "calls", "nanoseconds", "fraction_of_step"])
        for case, (_, n, _, _) in bench.cases.items():
            start = time.monotonic_ns()
            with Path(f"{case}.log").open("w") as log:
                subprocess.run([bench.bins["rust"], "-f", f"inputs/{case}/model.inp",
                                "-s", bench.seed, "--out", f"out-{case}"], check=True,
                               timeout=300, stdout=log, stderr=log)
            wall = time.monotonic_ns() - start
            stats = {key: (int(count), int(ns)) for key, count, ns in re.findall(
                r"^PHASE (\S+) (\d+) (\d+)$", Path(f"{case}.log").read_text(), re.M)}
            calls, total = stats["step"]
            assert calls == n-1
            assert 0 < total < wall
            for label, (count, ns) in sorted(stats.items()):
                rows.writerow([case, cpu, label, count, ns, f"{ns/total:.6f}"])
            rows.writerow([case, cpu, "process", 1, wall, "-"])
            stream.flush()


if __name__ == "__main__":
    {"prepare": prepare, "run": run}[sys.argv[1]]()
