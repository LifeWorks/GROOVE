"""Direct and staged rate continuations of landmark rigid checkpoints."""
import csv
import re
import struct
import sys

from domain_assemblies import root, model, run, validate, metrics, digest, table

cases = ("trimer", "mobile", "replay", "shared", "stateful", "sphere")
layouts = (
    ("one", "1x1x1", 1, 0, 1, None, ""),
    ("four", "2x2x1", 1, 0, 1, None, ""),
    ("now", "1x1x2", 2, 1, 1, "four", "hold"),
    ("held", "1x1x1", 1, 1, 4, "one", "hold"),
    ("held_many", "1x1x3", 1, 1, 4, "now", "hold"),
    ("restore", "2x1x2", 1, 1, 1, "now", "hold+fast"),
    ("direct", "1x1x1", 1, 1, 5, "one", "hold+fast"),
    ("staged", "1x2x1", 2, 1, 5, "restore", "hold+fast"),
    ("go", "1x2x1", 2, 4, 4, "held_many", "hold+fast"),
    ("active", "1x1x1", 1, 4, 7, "held", "hold+fast"),
    ("advanced", "2x1x2", 1, 4, 7, "go", "hold+fast"),
    ("pause", "1x3x1", 1, 7, 7, "advanced", "hold+fast+off"),
    ("final", "1x1x1", 1, 7, 10, "active", "hold+fast+off"),
    ("final_many", "2x2x1", 1, 7, 10, "pause", "hold+fast+off"),
    ("tail", "1x1x2", 2, 9, 10, "final_many", "hold+fast+off"),
)
equivalent = dict(four="one", held_many="held", staged="direct", advanced="active", final_many="final")


def setup(name):
    folder, _ = model(name)
    path = folder/"model.inp"
    text = path.read_text()
    for key, value in (("nItr", 11), ("transitionWrite", 1), ("restartWrite", 1)):
        text = re.sub(r"(?i)("+key+r"\s*=\s*)\d+", r"\g<1>"+str(value), text)
    if name in ("trimer", "shared"):
        text = re.sub(r"(?i)(onRate3Dka\s*=\s*)\S+", r"\g<1>1", text)
    path.write_text(text)
    reactions = [line.strip() for line in text.splitlines() if "->" in line and not line.strip().startswith("#")]
    assert len(reactions) == (3 if name in ("stateful", "sphere") else 2 if name == "shared" else 1)
    for change in ("hold", "fast", "off"):
        lines = ["start reactions"]
        for line in reversed(reactions):
            lines.append(line)
            if "<->" not in line:
                lines.append("rate=" + ("1e9" if change == "off" else "0"))
            else:
                on, off = {"hold": ("100", "0"), "fast": ("1e7", "1e9"), "off": ("0", "0")}[change]
                lines += ["onRate3Dka="+on, "offRatekb="+off]
                if name in ("stateful", "sphere"):
                    lines.append("kcat=" + ("1e9" if change == "fast" else "1e-10"))
        (folder/(change+".inp")).write_text("\n".join(lines+["end reactions", ""]))
    return folder


def inspect(dest, t, n, edits, identities):
    folder = dest/f"restart-{t}"
    text = (folder/"manifest").read_text().splitlines()
    header = text[0].split()
    version = 3 if edits else 1 if dest.parent.name in ("trimer", "mobile") else 2
    assert header[0] == "NRAM"+str(version)
    writer, step, seed, particles, ranks, *extra = map(int, header[1:])
    assert identities.setdefault(edits, writer) == writer and len(set(identities.values())) == len(identities)
    assert step == t and seed == 123 and particles in (2, 3) and ranks == n
    assert len(extra) == int(version == 3)
    history = extra[0] if extra else writer
    assert history in identities.values()
    for rank in range(n):
        data = (folder/f"rank-{rank}.bin").read_bytes()
        assert data[:5] == b"NRAS"+bytes([version])
        assert struct.unpack_from("<6Q"+("Q" if extra else ""), data, 5) == (
            writer, t, 123, particles, rank, n, *extra)
    return writer, history


def compare(name, out, file):
    folder = setup(name)
    identities, saved = {}, {}
    for label, shape, threads, start, end, parent, edits in layouts:
        sequence = edits.split("+") if edits else ()
        dest, n = run(folder, start, end, label, shape, threads, parent, sequence)
        totals = metrics(dest, n, start, end)
        result = validate(dest, n, start, end)
        if parent:
            original = saved[parent]
            subset = lambda frame, t: [s for s in frame["domains"] if int(s.split("\t")[0]) == t]
            assert subset(result, start) == subset(original, start)
            assert result["transitions"][0] == original["transitions"][start-int(original["domains"][0].split("\t")[0])]
            if start == end:
                assert not result["changes"] and totals[:7] == [0]*7
        if label in equivalent:
            target = saved[equivalent[label]]
            assert result.keys() == target.keys()
            for key in result:
                assert result[key] == target[key], (name, label, key)
        if label == "tail":
            target = saved["final"]
            assert result["domains"] == [s for s in target["domains"] if int(s.split("\t")[0]) >= start]
            assert result["transitions"] == target["transitions"][-2:]
            assert result["cif"] == target["cif"]
        if label == "held" and name not in ("trimer", "shared"):
            assert totals[2:4] == [0, 0] and totals[-1] == 1, (name, label, totals)
        if label == "active" and name not in ("trimer", "shared"):
            assert totals[3] > 0
        if label == "final":
            assert totals[1] == totals[3] == 0
        saved[label] = result
        for t in range(min(start+1, end), end+1):
            writer, history = inspect(dest, t, n, edits, identities)
            if t > start:
                assert history == writer
        if name in ("trimer", "shared") and label in ("now", "restore"):
            assert history == identities[""] and history != writer, (name, label, writer, history)
        out.writerow([name, label, n, threads, start, end, edits or "-", writer, history, *totals,
                      *(digest(result.get(k, [])) for k in ("domains", "changes", "counts", "histogram",
                                                           "observables", "cif", "transitions"))])
        file.flush()


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) != 2:
        raise SystemExit("use domain_assembly_rates.py PBS_FOLDER with assertions enabled")
    with (root/"rigid_rates.tsv").open("w") as file:
        out = csv.writer(file, delimiter="\t", lineterminator="\n")
        out.writerow(("case run ranks threads start end edits writer history regions associations cross releases "
                      "migrated migrated_linked replays rounds bytes max_bonds poses actions counts histogram "
                      "observables cif transitions").split())
        for name in cases:
            compare(name, out, file)
    rows = table(root/"rigid_rates.tsv")
    assert len(rows) == len(cases)*len(layouts)
    print(len(rows), "matched rigid segments")
