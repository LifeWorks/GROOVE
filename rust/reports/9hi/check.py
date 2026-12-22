"""Verify the complete unary grid offline. An optional PBS root reopens the outputs."""
from collections import Counter
from itertools import product
from pathlib import Path
import re
import sys
import measure as m


def verify(root):
    path = m.here / "rates.tsv"
    assert (m.here / "tables.sha256").read_text() == m.digest(path)+"  rates.tsv\n"
    if root:
        assert m.table(root) == path.read_text()
    rows = m.read(path)
    assert len(rows) == 192
    for group, job in m.jobs.items():
        bulk = group in ("box", "sphere")
        combinations = (("3", "7"), ("0", "1"), ("pulse", "recover", "mix")) if bulk else (
            ("enter", "exit"), ("1", "5"), ("first", "second", "both"))
        keys = set(product(*combinations, ("1", "17", "123", "832")))
        total = Counter()
        data = [r for r in rows if r["group"] == group]
        assert len(data) == len(keys) == 48
        for r in data:
            assert int(r["job"]) == job
            keys.remove(tuple(r[k] for k in ("shape", "variant", "schedule", "seed")))
            for k in ("sha256", "output_sha256", "cut_sha256"):
                assert re.fullmatch("[0-9a-f]{64}", r[k])
            born, lost, switches, mid, end = (int(r[k]) for k in ("births", "losses", "switches", "middle", "final"))
            assert min(born, lost, switches, mid, end) >= 0
            total.update(births=born, losses=lost, active=switches)
            verdict = (r["cpp_counts"], r["cpp_xyz"], r["cpp_rng"], r["stock"], r["stock_return"])
            if bulk:
                assert verdict == ("-",)*5
                assert r["arrival"] == r["states"] == "-"
                assert 2+born-lost == end and switches <= end
                layout = "24" if r["variant"] == "1" else "18"
                if r["schedule"] == "mix":
                    assert r["first"] == "45" and r["edited"] in ("45", layout)
                    assert (switches > 0) == (r["variant"] == "1")
                else:
                    assert r["first"] == r["edited"] == layout and switches == 0
                    if r["schedule"] == "pulse":
                        assert mid == 2+born == lost and mid > 2 and end == 0
                    else:
                        assert mid == 0 and lost == 2 and end == born > 0
            else:
                assert verdict == ("1", "1", "1", str(m.stock[group]), "111")
                assert r["first"] == r["edited"] == "17"
                assert (born, lost, mid, end) == (0, 0, 1, 1)
                assert r["arrival"] in ("-", "1", "2")
                assert (r["states"], switches) == (("00", 0) if r["arrival"] == "-" else ("11", 2))
        assert not keys
        if bulk:
            assert tuple(total[k] for k in ("births", "losses", "active")) == (
                (1332, 342, 26) if group == "box" else (718, 232, 20))
        else:
            assert Counter(r["arrival"] for r in data) == {"1": 9, "2": 6, "-": 33}
    print("192 histories, 384 native and 960 serial import comparisons, 96 stock and 96 diagnostic returns")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) > 2:
        raise SystemExit("check.py [PBS_ROOT]")
    verify(Path(sys.argv[1]).resolve() if len(sys.argv) == 2 else None)
