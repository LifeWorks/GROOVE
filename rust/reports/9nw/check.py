"""Verify both endpoints in raw rank files during and after the handoff."""
from collections import Counter
from pathlib import Path
from runpy import run_path

root = Path(__file__).resolve().parent
checks = run_path(str(root.parent/"9nv/check.py"))
read = checks["read"]


def verify(order, part, n, start, end):
    folder = root/"trace"/(order+"-moving")/part
    frames = {t: {} for t in range(start, end+1)}
    events = {t: Counter() for t in frames}
    for rank in range(n):
        for row in read(folder/f"particles-{rank}.tsv"):
            frame = frames[int(row["step"])]
            idx = int(row["id"])
            assert idx not in frame and int(row["kind"]) == idx
            frame[idx] = (rank, row)
        for row in read(folder/f"events-{rank}.tsv"):
            events[int(row["step"])].update({k: int(v) for k, v in row.items() if k != "step"})
    for t, frame in frames.items():
        assert set(frame) == set(range(4))
        counts = events[t]
        assert counts["particles"] == 4 and counts["bonds"] == int(t in (2, 3))
        assert counts["cross"] == counts["associations"] == int(t == 2)
        assert counts["migrated_linked"] == int(t == 3 and part == "travel")
        assert counts["releases"] == int(t == 4)
        for i in (0, 1):
            rank, row = frame[i]
            site = row["sites"].split("|")[0].split(",")
            if not i:
                assert int(site[3]) == int(t > 0)
            if t in (2, 3):
                assert site[4:] == [str(1-i), "0"]
                assert frame[1-i][0] == rank and frame[1-i][1]["complex"] == row["complex"]
            else:
                assert site[4:] == ["-", "-"]
    if part == "travel":
        assert frames[1][0][0] != frames[1][1][0]
        assert [frames[t][0][0] for t in (2, 3)] == [2, 3]
    return [frames[3][i][1] for i in range(4)]


if __name__ == "__main__":
    for order in ("UP", "PU"):
        incoming = verify(order, "travel", 4, 0, 3)
        outgoing = verify(order, "release", 2, 3, 10)
        assert incoming == outgoing
    checks["summarize"](root, ("moving",), True)
