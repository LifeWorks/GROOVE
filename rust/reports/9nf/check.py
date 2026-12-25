"""Localize both prefix deltas and test the saved carrier against the parent."""
import argparse
import csv
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo

ROOT = Path(__file__).resolve().parent
TABLE = "surface_prefix.tsv"
CUTS = "parent p1 p2 p3 p4 wait released reopen p5 p6 p7 cut direct later".split()
FILES = "initial_crds.xyz copy_numbers_time.dat final_coords.xyz rng_state".split()
CASES = ["box-held-1-"+seed for seed in ("17", "1", "23", "99")]
CASES += ["sphere-held-1-"+seed for seed in ("123", "832", "99")]
STOCK = (347216, 347830)
CORRECTED = (347220, 347833)
ADJACENT = (347927, 347929)


def collect(directory, target):
    with ZipFile(target, "w") as z:
        for job in (*STOCK, *CORRECTED, *ADJACENT):
            source = directory/f"{job}.bcm11"
            exit_code = int(job in STOCK)
            assert (source/"job.log").read_text().rstrip().endswith(f"exit={exit_code}")
            names = [TABLE]
            if job in STOCK:
                for case in CASES:
                    names += [f"{case}/{cut}/restart.rsdat" for cut in CUTS]
                    names += [f"{case}/{cut}/{file}" for cut in ("direct", "later") for file in FILES]
            for file in names:
                z.writestr(ZipInfo(f"{job}/{file}"), (source/file).read_bytes(), ZIP_DEFLATED)


def rows(data):
    return list(csv.DictReader(data.decode().splitlines(), delimiter="\t"))


def name(row):
    return "-".join(row[k] for k in ("boundary", "case", "copies", "seed"))


def carrier(lines):
    if lines[0].split()[1] != b"42":
        return lines[-2:]
    n = next(i for i in range(1, 5) if lines[-i-1] == str(i).encode())
    return lines[-n-3:-n-1]


def verify(z):
    tables = {j: z.read(f"{j}/{TABLE}") for j in (*STOCK, *CORRECTED, *ADJACENT)}
    baseline = {int(r["job"]): r["observed"] for r in rows((ROOT.parent/"9lf/comparison.tsv").read_bytes())
                if r["file"] == TABLE}
    changed = set()
    for i in (0, 1):
        assert tables[CORRECTED[i]] == tables[ADJACENT[i]] == (ROOT/("after.tsv" if i else "before.tsv")).read_bytes()
    for left, right in (STOCK, CORRECTED):
        assert sha256(tables[left]).hexdigest() == baseline[left]
        prior, new = map(lambda j: rows(tables[j]), (left, right))
        assert len(prior) == len(new) == 32
        delta = {(name(a), k) for a, b in zip(prior, new) for k in a if a[k] != b[k]}
        assert len(delta) == 8 and {c for c, k in delta} == set(CASES)
        assert {k for c, k in delta} == {"direct_sha", "later_sha"}
        if changed:
            assert changed == delta
        changed = delta
    print("case\tcut\tchanged\told_carrier\tnew_carrier\told_cursor\tnew_cursor\told_layout\tnew_layout"
          "\told_A_equals_new_A\tinitial_xyz\tcounts\tfinal_xyz\trng")
    for case in CASES:
        def read(j, cut, file="restart.rsdat"):
            return z.read(f"{j}/{case}/{cut}/{file}")

        parent = read(STOCK[0], "parent").splitlines()
        assert parent == read(STOCK[1], "parent").splitlines()
        for cut in CUTS:
            old, new = (read(j, cut) for j in STOCK)
            pair = (old.splitlines(), new.splitlines())
            layouts = [data[0].split()[1].decode() for data in pair]
            cursors = [data[1].split()[3+int(v in ("41", "42"))].decode() for data, v in zip(pair, layouts)]
            kept = [int(carrier(data) == carrier(parent)) for data in pair]
            if cut in CUTS[:8]:
                assert old == new
            if cut in ("p5", "p6", "p7"):
                assert pair[0][3] == pair[1][3] == parent[3]
            assert kept[1] == 1
            values = ["-"]*len(FILES)
            if cut in ("direct", "later"):
                assert (old != new) == ((case, cut+"_sha") in changed)
                for j, raw in zip(STOCK, (old, new)):
                    row = next(r for r in rows(tables[j]) if name(r) == case)
                    assert sha256(raw).hexdigest() == row[cut+"_sha"]
                values = [int(read(STOCK[0], cut, f) == read(STOCK[1], cut, f)) for f in FILES]
            print(case, cut, int(old != new), *kept, *cursors, *layouts, int(pair[0][3] == pair[1][3]),
                  *values, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    parser = argparse.ArgumentParser()
    parser.add_argument("--collect", type=Path)
    parser.add_argument("--archive", type=Path, default=ROOT/"audit/changes.zip")
    args = parser.parse_args()
    if args.collect:
        collect(args.collect, args.archive)
    with ZipFile(args.archive) as z:
        verify(z)
        if args.collect:
            (args.archive.parent/"stock.tsv").write_bytes(z.read(f"{STOCK[1]}/{TABLE}"))
