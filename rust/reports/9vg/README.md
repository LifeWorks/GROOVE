# Three classes of resident point dimers

On `c329a30b`, driver `3c0ed9d9` exercised ten points present from
the start. [362689](normal.tsv) and [362699](fast.tsv) passed the
[protocol](protocol.md) on eight seeds each. All 80 serial prefix
comparisons and 16 complete model comparisons passed. The 160
distributed segments include zero-step changes of writer, native
and serial origins, one, two and four ranks and hybrid continuations.

Count only the `one` and `direct` intervals to avoid counting the
same trajectory on several layouts.

| Run | AB formed | AC formed | CD formed | AB released | AC released | CD released |
|---|---:|---:|---:|---:|---:|---:|
| Through step 10 | 1 | 4 | 26 | 1 | 0 | 0 |
| Fast release through step 20 | 1 | 13 | 174 | 1 | 12 | 165 |

See [launches](queue.tsv) and [receipts](receipts.tsv).
