# Recover the exact two-sink rate documents

In the [fifth regression](../9kq/protocol.md),
[344144](original/344144.log.txt) reproduced [the summary](original/summary.tsv)
and then stopped at the first input comparison. In
[A_empty_box/hold.inp](original/hold.inp) and
[restore.inp](original/restore.inp), the first loss was divided by
one, printing 0.0 where [9ka](../9ka/README.md) stored 0. The other
loss had always been halved. The original input check caught the
difference before starting a continuation.

[Driver 95195e71](../../pbs/domain_many_sinks.py) restores the
original primary value only for the old two-sink mode
([#319](https://github.com/LifeWorks/GROOVE/issues/319)). It leaves
multiple sources unchanged. All runs use the fifth solver. The
registered outcome for 344144 remains a failure.

| Run | Controls | Continuations | Components | Outputs |
|---|---|---:|---:|---:|
| [344281](344281.log.txt) | [Two losses](sinks.tsv) | 216 | 504 | 1,512 |
| [344283](344283.log.txt) | [Several sources](sources.tsv) | 324 | 756 | 2,268 |
| [344287](344287.log.txt) | [Added sources](added.tsv) | 648 | 1,584 | 4,536 |

Use `python3 -B rust/reports/9ks/check.py` to verify the two original
differences and the three tracked summaries. For a fresh replay,
choose the current queue for each [command](queue.tsv) and use
`qsub -q "$QUEUE" -v "$variables" "$script"`. See
[the receipts](receipts.tsv) and [placement data](scheduling/decisions.tsv).

## Fresh cases on the frozen solver

The original 346563 changed the writer and history fields in 384
of 432 segments and the writer in 912 of 960 component records.
[346811](fresh/receipts.tsv) uses the same solver with driver
`95195e71`. Its [432 segments](fresh/combined.tsv) and
[960 component records](fresh/combined_components.tsv) match 9ka
byte for byte. From the repository root run

```bash
cmp rust/reports/9ks/fresh/combined.tsv rust/reports/9ka/combined.tsv
cmp rust/reports/9ks/fresh/combined_components.tsv rust/reports/9ka/combined_components.tsv
```
