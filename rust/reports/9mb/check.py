"""Explain all changed sequence and exchange cells after fixing issue 348."""
import argparse
import csv
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

ROOT = Path(__file__).resolve().parent
JOBS = {347080: ("sequence", "fresh"), 347082: ("exchange",),
        347389: ("sequence", "fresh"), 347390: ("exchange",)}
CUTS = ("parent", "p1", "p2", "p3", "direct", "late")


def rows(raw):
    return list(csv.DictReader(raw.decode().splitlines(), delimiter="\t"))


def capture(source, archive):
    with ZipFile(archive, "w") as z:
        for job, files in JOBS.items():
            folder = source / f"{job}.bcm11"
            log = (folder/"job.log").read_text()
            assert log.rstrip().endswith("exit=0")
            names = [f"surface_{name}.tsv" for name in files]
            for mode in (("-cells", "-reuse") if "sequence" in files else ("",)):
                names.extend(f"sphere-held-1-832{mode}/{cut}/restart.rsdat" for cut in CUTS)
            for name in names:
                z.writestr(ZipInfo(f"{job}/{name}"), (folder/name).read_bytes(), ZIP_DEFLATED)


def check(z):
    baseline = {r["file"]: r for r in rows((ROOT.parent/"9lf/comparison.tsv").read_bytes())
                if r["job"] in ("347080", "347082")}
    changes = []
    for before, after in ((347080, 347389), (347082, 347390)):
        for name in JOBS[before]:
            file = "surface_"+name+".tsv"
            old, new = [z.read(f"{j}/{file}") for j in (before, after)]
            assert sha256(old).hexdigest() == baseline[file]["observed"]
            assert new == (ROOT/"review"/file).read_bytes()
            expected = 72 if name == "sequence" else 24
            assert len(rows(old)) == len(rows(new)) == expected
            for a, b in zip(rows(old), rows(new)):
                if a == b:
                    continue
                assert name != "fresh"
                assert [a[k] for k in ("boundary", "case", "copies", "seed")] == ["sphere", "held", "1", "832"]
                assert {k for k in a if a[k] != b[k]} == {"direct_sha", "late_sha"}
                mode = a.get("mode", "exchange")
                changes.append(mode)
                suffix = "" if name == "exchange" else "-"+mode
                def read(job, part):
                    return z.read(f"{job}/sphere-held-1-832{suffix}/{part}/restart.rsdat")
                parent = read(before, "parent")
                assert parent == read(after, "parent")
                assert parent.startswith(b"NERDSS-RS 22 ")
                carrier = parent.splitlines()[-2:]
                for job, entry in ((before, a), (after, b)):
                    for cut in CUTS[1:]:
                        state = read(job, cut)
                        lines = state.splitlines()
                        centered = mode == "reuse" and cut == "direct"
                        version = b"42" if centered else b"41"
                        assert lines[0].split()[1] == version
                        if centered:
                            assert lines[-2] == b"1" and lines[-1].split()[0] == b"0"
                        point = len(lines)-(4 if centered else 2)
                        if cut in ("direct", "late"):
                            assert sha256(state).hexdigest() == entry[cut+"_sha"]
                        else:
                            assert state.splitlines()[3] == parent.splitlines()[3]
                        kept = lines[point:point+2] == carrier
                        moves = mode == "reuse" and cut in ("direct", "late")
                        assert kept == (job == after and not moves)
                        if mode == "reuse":
                            other = read(before, cut).splitlines()
                            assert lines[1:point] == other[1:point] and lines[point+2:] == other[point+2:]
                        cursor = state.splitlines()[1].split()[4].decode()
                        print(name, mode, job, cut, int(kept), cursor, sha256(state).hexdigest(), sep="\t")
    assert sorted(changes) == ["cells", "exchange", "reuse"]


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    parser = argparse.ArgumentParser()
    parser.add_argument("--collect", type=Path)
    parser.add_argument("--archive", type=Path, default=ROOT/"replay/changes.zip")
    args = parser.parse_args()
    if args.collect:
        capture(args.collect, args.archive)
    print("suite\tmode\tjob\tcut\tcarrier_kept\tcursor\tsha256")
    with ZipFile(args.archive) as z:
        check(z)
