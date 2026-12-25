# Count the routes to a common product in the serial programs

[349113 and 349114](receipts.tsv) used solver `7f318bd4`, driver
`40ee4e2c` and stock 316507. The [recount](summary.tsv) derives
conversions from successive occupancies before checking labels
on 1,440 frames. The 72 direct starts reached the product on step
one. Among 72 detours, all 24 for seed 123 reached the product on
step two. The other 48 stayed in the intermediate through step ten.
The floor required a lift in each of these 48 cases. Recorded
positions and outcomes are in [stop](stop.tsv) and [slow](slow.tsv).

All 576 native and 576 serial cuts matched, as did 288 imports
from stock at steps one and two, and 288 returns to stock at
steps one and four. The extra step-two native continuation
matched the direct final save on every input. The stage changes
the rate twice at the same step. With no motion between edits,
both edits gave the same final output digests. These cases exercise
a single split and rejoin in an acyclic graph.

```bash
python3 -B rust/reports/9qf/check.py | diff -u rust/reports/9qf/summary.tsv -
```
