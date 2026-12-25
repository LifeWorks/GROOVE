# Tracked serial order after a tagged retirement

In `c242304`, a tagged rigid simulation defers vacant slot reuse
until the end of the step. Appending births preserves the order of
surviving members during this step, before ID compaction. The
independent point path retains its old replacement order. Untagged
starts retain their historical differences in [#164](../9ee/README.md).

The [directed](338709.log.txt), [shared](338713.log.txt) and
[single-template](338721.log.txt) builds used the tracked code
without the isolated change. Their twelve serial and cut tables are
byte-identical to [9jw](../9jw/README.md). Across these families
168 of 336 standard continuations and 336 of 336 diagnostic
continuations agree with Rust. The comparisons share the underlying
Rust histories. Keep #105 and #106 separate.

[338900](338900.log.txt) reproduced all 480 comparisons, 4,032 frame
decisions and 2,112 numbered structures from the isolated trial,
including 48/48 tagged diagnostic histories at step zero. [338910](check/338910.log.txt)
reproduced the 40 stateless starts and 80 cut comparisons. The
[16 digests](matches.sha256) also apply to the corresponding files in
9jw.

```sh
(cd rust/reports/9jx && sha256sum --check matches.sha256)
(cd rust/reports/9jw && sha256sum --check ../9jx/matches.sha256)
python3 -B rust/reports/9jw/check.py | diff -u rust/reports/9jw/summary.tsv -
```

Use the recorded [build and frame arguments](queue.tsv) and
[stateless arguments](check/queue.tsv). Supply the new directed job ID
for both dependent jobs. Use `MATCH_ORDER=9jw` only for tracked
builds. The historical [9js](../9js/protocol.md) campaign is pinned
before this change.
