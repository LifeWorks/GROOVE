"""Shared checks for short assembly traces and duplicate C++ endpoints."""


def extract_case(run, root, out, template, case):
    source = run / case
    directory = template if root is None else root / "sample_inputs/VALIDATE_SUITE" / template
    assert directory.is_dir()
    for mol in directory.glob("*.mol"):
        assert mol.read_bytes() == (source / mol.name).read_bytes()
    assert len((source / "cpp.trace").read_text().splitlines()) == 12
    for path in ["cpp.trace", "short.inp", "start.txt"]:
        file = source / path
        if file.exists():
            (out / (case + file.suffix)).write_bytes(file.read_bytes())
    return extract_tables(source, out, case)


def extract_tables(source, out, case):
    data = source / "DATA"
    pairs = (data / "bound_pair_time.dat").read_text().splitlines(keepends=True)
    assert len(pairs) == 13 and pairs[-1] == pairs[-2]
    events = []
    for line in (data / "event_counters_time.dat").read_text().splitlines(keepends=True):
        if line.startswith("time (s): "):
            events.append([])
        events[-1].append(line)
    assert len(events) == 12 and events[-1] == events[-2]
    (out / (case + "-pairs.txt")).write_text("".join(pairs[:-1]))
    (out / (case + "-events.txt")).write_text("".join(sum(events[:-1], [])))
    return data
