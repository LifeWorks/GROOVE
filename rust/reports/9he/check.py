"""Compare the two site permutations with 9fz and verify both pinned inventories."""
from pathlib import Path
import sys
import measure as m


def check(root):
    here, b = m.here, m.b
    hashes = "".join(b.sha(p)+"  "+p.name+"\n" for p in sorted(here.glob("*.tsv")))
    assert hashes == (here/"tables.sha256").read_text()
    old = {(r["job"],*(r[k] for k in b.identity)):r for r in b.read(m.reports/"9fz/counts.tsv")
           if int(r["job"]) in m.jobs.values()}
    counts = b.read(here/"counts.tsv")
    assert len(counts)==len(old)==256
    for row in counts:
        ref = row["original"]
        assert m.jobs[int(row["job"])] == int(ref)
        assert (row["style"],row["pattern"]) in [("distinct","reverse"),("shared","rotate")]
        before = old.pop((ref,*(row[k] for k in b.identity)))
        assert all(row[k]==v for k,v in before.items() if k not in ("job","restart_sha256"))
        assert len(row["serial_sha256"])==64 and before["restart_sha256"]!=row["restart_sha256"]
    assert not old and sum(int(r["from_cpp"]) for r in counts)==200
    assert sum(int(r["xyz"]) for r in counts)==254
    pins = b.read(here/"inventory.tsv")
    assert [(r["suite"],r["files"],r["cases"]) for r in pins] == [
        ("suite","177","23"), ("secondary","377","68")]
    for r in pins:
        assert r["revision"]==m.rev and len(r["manifest_sha256"])==64
        assert r["results_sha256"]==b.sha(m.reports/"9cr"/(r["suite"]+".tsv"))
    if root is not None:
        assert (here/"counts.tsv").read_text()==m.table(root)
        assert (here/"inventory.tsv").read_text()==m.inventory(root)
    print("256 body site permutations, 200 C++ imports, 56 require RX1, 254 exact XYZ, 554 pinned files")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)>2:
        raise SystemExit("check.py [PBS_ROOT]")
    check(Path(sys.argv[1]).resolve() if len(sys.argv)==2 else None)
