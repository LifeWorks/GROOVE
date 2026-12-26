# P0 secondary input durations

[374504](374504.log.txt) reviewed retained producer 373683 at review
commit `482b013ec37b5104b31187e4a32cadd662221be0` for
[#573](https://github.com/LifeWorks/GROOVE/issues/573). The simulator
remains `7a1c86ea`. The summary at `d401640b` incorrectly described
every successful secondary case as a two-step run. The [raw results](../9aca/selected/secondary.tsv)
were correct. Their SHA-256 is
`ade71ecaaf8040d04b6a66bbb93964a208473953ce651d0a9bd097c32c9111e9`,
identical to the [9va inventory](../9va/tables.tsv).

The [bounded driver](../../examples/secondary.rs) takes at most two
advances. The [cooperative flat input](../../../sample_inputs/clathrin_coat/cooperative_flat_clat.dir/parms.inp)
has an active `nItr = 2`. Serial [last_iteration](../../src/input.rs)
returns one. The original checkpoint is at iteration zero. A single
advance after restoring it reaches the requested end. The five additions
run a base step before entering the checked segment.

| Entries | Segment start | Saved split | End | Advances in checked segment |
|---:|---:|---:|---:|---:|
| 1 | 0 | 0 | 1 | 1 |
| 60 | 0 | 1 | 2 | 2 |
| 5 | 1 | 2 | 3 | 2 |
| 2 blocked | — | — | — | 0 |

The [capture](check.py) compares each per-case log with the combined
producer log and table. It reads the [66 split headers and five base steps](windows.tsv)
and requires both blocked cases to have no split. The checksum column
quotes the native header, without recomputing the payload. The original
driver performed the complete native restore comparison. All 40 files
collected again for 9aca match the existing selected files byte for byte.
Three local negative controls reject an overstated duration, an understated
duration and a swap preserving the aggregate counts. No simulation was repeated.

The [input register](../9va/inputs.tsv) adds the actual segment columns
and explicit loading choices. It retains all 96 input digests and the
original seven fields. For primary entries the split refers to the
two-rank prefix at step 3. The 97-to-200 multi-seed panel is separate.
Replay from a checkout with the full candidate history using

```bash
python3 -B rust/reports/9acd/check.py
python3 -B rust/reports/9va/inputs.py | diff -u rust/reports/9va/inputs.tsv -
git show d401640b:rust/reports/9va/inputs.tsv | diff -u - <(cut -f1-7 rust/reports/9va/inputs.tsv)
```

The [new GitHub readback](github.log.txt) includes #573, with 495 closures and #101 still open as of the check. The previous [571-issue snapshot](../9acc/github.log.txt) predates this correction.

The [PBS arguments](queue.tsv), [accounting](receipts.tsv),
[scheduling](scheduling/decisions.tsv) and [source manifest](source.sha256)
identify the exact capture.
