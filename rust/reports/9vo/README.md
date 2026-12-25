# Replay the track returns from Git

[363480](363480.log.txt) used the archived source cases in `aa961060`
and solver `4f27666d`. All three tables including the 42 import
controls and input digests agree byte for byte with
[9vn](../9vn/README.md). See [variables](queue.tsv) and
[receipt](receipts.tsv).

From the repository root, run `python3 -B rust/reports/9vo/check.py`
to verify cohort membership, receipts, per-layout counts and agreement,
the 96 activation outcomes and the time sequence of the six conflicts.
The independent PBS replay uses the [same driver](../../pbs/resident_track_review.pbs)
with `REPLAY=1`. Only the first capture needs the 9vl working directories.
