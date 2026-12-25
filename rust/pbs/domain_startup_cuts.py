"""Check initial output probes over a pause and changes of owner grid."""
import csv
from pathlib import Path
import shutil

from domain_startup import digest, modes, stamps
from rank_regions import ROOT, digest as lines_digest, invoke, merged, table
from reaction_scale import numbers
from shared_release import prepare


def deck(name):
    work = ROOT/name
    if name == "pair":
        work.mkdir()
        src = Path("rust/tests/fixtures/pair")
        for filename in ("A.mol", "R.mol"):
            shutil.copy(src/filename, work)
        shutil.copy(src/"distributed.inp", work/"model.inp")
        shutil.copy(src/"distributed.txt", work/"coords")
    else:
        prepare(work, name, 1, "mixed", "both")
    return work


def read(folder, ranks):
    poses = merged("domains", "--ranks", ranks, folder)
    counts = merged("counts", *(folder/f"DATA/copy_numbers_time_{r}.dat" for r in range(ranks)))
    return poses, counts


def probes(out, ranks, start, end, mode):
    expected = set() if mode == "base" else {f"startup-{i}.tsv" for i in range(ranks)}
    assert {p.name for p in out.glob("startup-*")} == expected
    idle = 0
    for r in range(ranks):
        events = table(out/f"events-{r}.tsv")
        assert [int(e["step"]) for e in events] == list(range(start, end+1))
        idle += int(events[0]["particles"]) == 0
        for report in ("traffic", "exchange"):
            numbers(out/f"{report}-{r}.tsv", range(start+1, end+1))
        if mode != "base":
            row, = table(out/f"startup-{r}.tsv")
            assert (int(row["rank"]), int(row["step"]), row["mode"]) == (r, start, mode)
            assert min(int(row[k]) for k in stamps) >= 0
            for k in ("entry_wait_ns", "ready_wait_ns"):
                assert (int(row[k]) > 0) == (mode == "sync")
        assert (out/f"restart-{end}/rank-{r}.bin").is_file()
    assert (out/f"restart-{end}/manifest").is_file()
    return idle


def series(writer, name):
    folder = deck(name)
    initial = ["-s", "123", "-c", "coords"]
    reference = invoke(folder, "reference", initial, 8, 1)
    particles, copies = read(reference, 1)
    assert len(copies) == 10 and len(particles) == 28
    outputs = {}
    for mode in modes:
        previous = None
        for label, start, end, n, threads in (("prefix", 0, 2, 4, 1), ("pause", 2, 2, 2, 2),
                                              ("advance", 2, 5, 1, 2), ("last", 5, 8, 4, 1)):
            args = initial.copy() if previous is None else [
                "-r", previous/f"restart-{start}/manifest"]
            if mode != "base":
                args += ["--profile-startup", mode]
            out = invoke(folder, f"{mode}-{label}", args, end, n, threads, balance=True)
            print(name, mode, label)
            idle = probes(out, n, start, end, mode)
            if n == 4:
                assert idle > 0
            poses, counts = read(out, n)
            expected = [particles[0]] + [p for p in particles[1:]
                                         if start <= int(p.split("\t")[0]) <= end]
            assert poses == expected, (name, mode, label, poses[:4], expected[:4])
            assert counts == [copies[0]] + copies[1+start:2+end], (name, mode, label, counts)
            fingerprint = digest(out)
            assert outputs.setdefault(label, fingerprint) == fingerprint, (name, mode, label)
            writer.writerow([name, mode, label, start, end, n, threads, idle, len(poses)-1,
                             len(counts)-1, lines_digest(poses), lines_digest(counts), fingerprint])
            previous = out


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions")
    with (ROOT/"cuts.tsv").open("w") as report:
        writer = csv.writer(report, delimiter="\t", lineterminator="\n")
        writer.writerow(("case mode stage start end ranks threads initially_empty particle_rows "
                         "frames domains_sha256 counts_sha256 outputs_sha256").split())
        for name in ("pair", "box", "sphere"):
            series(writer, name)
