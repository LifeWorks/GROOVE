"""Check measured payloads against the recorded edits and packet layouts."""
import csv
from pathlib import Path

def table(path):
    with (Path(__file__).parent / path).open() as f:
        return list(csv.reader(f, delimiter="\t"))[1:]

rows = table("bytes.tsv")
assert len(rows) == 162
requests = replies = previous = 0
edits = table("../9by/edits.tsv")
assert len(edits) == len(rows)
for row, edit in zip(rows, edits):
    assert row[:5] == edit[:5]
    request, reply = map(int, row[5:])
    births = int(edit[6])
    before = reply - 38 - 48 * births
    assert before >= 0 and request - 2549 - 48 * before in range(0, 16 * (before // 2 + 1), 16)
    requests += request
    replies += reply
    previous += 37 + 2496 + before + 80 * births
assert (requests, replies) == (455242, 14396)
print(f"162 edits, {requests} request bytes, {replies} reply bytes, v1 would send {previous} reply bytes")
