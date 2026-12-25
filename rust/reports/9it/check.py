"""Replay #278 at its first canceled proposal and at the failed output."""
import csv
from hashlib import sha256
import math
from pathlib import Path
import re
import sys

if not __debug__:
    raise SystemExit("enable assertions")
root = Path(__file__).resolve().parent
reports = root.parent
sys.path.insert(0, str(reports.parent/"pbs"))
from domain_contact import frames, replay, verify_stop


def table(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def verify():
    saved = {}
    for job in ("331959", "335448", "335535"):
        run = root/job
        poses, digest = frames(run, None, 1, 0, 24)
        trace = replay(poses, "blocked", 17)
        assert trace[2][0]["reverted"] == 1 and trace[3][0]["reverted"] == 2
        assert poses[1] == poses[2] == poses[3]
        saved[job] = digest
        for step, ranks in [(2, 4), (8, 1)]:
            history = trace[step][1]
            assert set(history) == {(0, 1)}
            weight = history[0, 1][1]
            if step == 8:
                assert math.isclose(weight, 0.301716443853224, rel_tol=1e-12)
            try:
                stats = verify_stop(run, step, ranks, "AB", poses[step], history, [0])
            except AssertionError as failure:
                assert job == "335448"
                if step == 8:
                    (edge, oracle, actual), = failure.args
                    assert edge == (0, 1) and oracle == weight
                    assert math.isclose(actual, 1.095909539896592, rel_tol=1e-12)
                else:
                    assert not failure.args
            else:
                assert job != "335448" and stats["history"] == 1 and stats["shards"] == ranks
    assert len(set(saved.values())) == 1
    for step in (2, 8):
        for path in (root/"331959"/f"restart-{step}").iterdir():
            assert path.read_bytes() == (root/"335535"/path.relative_to(root/"331959")).read_bytes()
    assert "ab lost the reactant history at step 2" in (root/"335531.log.txt").read_text()
    case = "canceled_contact_keeps_the_original_survival_on_either_endpoint"
    assert case + " ... ok" in (root/"335537.log.txt").read_text()


def compare():
    rows = table(root/"receipts.tsv")
    assert len(rows) == 10 and all(r["state"] == "F" for r in rows)
    jobs = {r["test"]: r["job"] for r in rows}
    assert len(jobs) == 10
    for r in rows:
        assert r["exit"] == ("101" if r["test"] == "before" else "0")
    for test, count in [("serial_ci", 766), ("functional", 660)]:
        text = (root/(jobs[test]+".log.txt")).read_text()
        assert sum(map(int, re.findall(r"test result: ok\. (\d+) passed", text))) == count
    prior = {(r["test"], r["file"]): r for r in table(reports/"9ig/tables.tsv")}
    print("job\ttest\tfile\trows\tsha256")
    for case, label, filename, size in [
            ("contact", "domain_coupled_contact", "contact.tsv", 270),
            ("rates", "domain_coupled_resume1", "rates.tsv", 460),
            ("additions", "domain_coupled_resume2", "additions.tsv", 288)]:
        data = (root/filename).read_bytes()
        digest = sha256(data).hexdigest()
        assert digest == prior[label, filename]["sha256"]
        assert len(table(root/filename)) == size
        print(jobs[case], case, filename, size, digest, sep="\t")
    for test in ("coupled", "planar_a", "planar_b", "planar_ab"):
        for filename in (["coupled.tsv"] if test == "coupled" else ["catalytic.tsv", "plane.tsv"]):
            current = root/filename if test == "coupled" else root/test/filename
            data = current.read_bytes()
            assert data == (reports/"9in"/("corrected_"+test)/filename).read_bytes()
            print(jobs[test], test, filename, len(table(current)), sha256(data).hexdigest(), sep="\t")


if __name__ == "__main__":
    verify()
    compare()
