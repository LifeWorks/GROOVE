# December 24 common-revision regression

Use `5f7fe9a48d26a48aa7ce828c2216320185ae749b` for all solver and driver
variables, with outputs from the same round where the [plan](plan.tsv)
references another row. Use the original external reference jobs.
The [generator](plan.py) fixes the following before launch.

* 265 original main comparisons, with 376 tables against the actual
  [9gc archive](../9gc/raw.zip). Retain its 12 nonzero outcomes. Preserve
  the six existing timing and host exclusions by exact column name
  in [9gu](../9gu/compare.py). The #237 changes are already in 9gc.
  Check serial and functional totals against 751 and 648 at e61ad45.
  Keep the historical nine protocols and 185/186 verdict including #208.
* Seven thread and hybrid jobs cover the 1–64 thread controls, a
  continuation chain, multiple nodes and hybrid performance.
* 25 additional jobs cover the [shared rigid action](../9ht/README.md),
  [distributed partners](../9hv/README.md), [shared point actions](../9hw/README.md),
  [deterministic transfers](../9hx/README.md), [serial additions](../9hy/README.md),
  [distributed additions](../9hz/README.md), [worker additions](../9ia/README.md),
  [planar changes](../9ib/README.md), [distributed planar changes](../9ic/README.md),
  [joint removal](../9ie/README.md) and [reactive scaling](../9if/protocol.md).
  The first 24 retain their respective case keys and numerical tables.
  The last repeats the registered timing design with new placement and timings.
  Compare the reactive event and frame hashes at each N. Preserve three
  nonzero exits for incomplete C++ additions and one for #7 at 9ie.

`comparison_exit` records the previous decision. It does not turn a
failure into a pass. Check the two original 9hz removal grids with the
repaired verifier. All three 9hy grid names are now explicit. Keep
failed launches and missing artifacts separately. On interruption,
repeat the unchanged job with the same requested resources. Do not
replace a completed scientific outcome. Retain the unmodified original
job logs, numerical evidence, runtime and queue decisions. Continue
#222 separately from these reference controls.

Before each submission check the enabled queues, current backlog,
eligible nodes, free CPU fraction and available processor count.
Use the live order in [check_scheduling.py](../../tools/check_scheduling.py).
Do not launch dependent jobs until the parent has completed and
its outputs exist. Put each new PBS ID in `queue.tsv` and update
`receipts.tsv` while accounting history is available.

From the repository root, verify the frozen manifest and refresh
accounting records with the following commands. For the first query
omit `--previous`. Save a new receipt file before replacing the old one.

```bash
python3 -B rust/reports/9ig/plan.py --check
p=rust/reports/9ig
python3 -B rust/tools/pbs_receipts.py "$p/queue.tsv" --previous "$p/receipts.tsv" > "$p/receipts.next" && mv "$p/receipts.next" "$p/receipts.tsv"
```

## Observed changes

The [first interim review](reviews/queue.tsv) read 86 terminal receipts
and matched all 163 available tables under the registered rules. The
frozen `edits` test count was four. Job 331366 ran all four and the extra
deletion-order test added by `f1e1da5` ([#264](https://github.com/LifeWorks/GROOVE/issues/264)).
The replay keeps both counts, requires the complete set of five named
successes and records this as a reviewed difference. Other changes
still require inspection.

Job 334287 on `d68e709` read the next snapshot with 168 terminal
producers and 281 tables. It found no new verdict differences. The
nonzero exit in this subset remains #208. The interrupted runs have
42 retained artifacts including 13 partial tables. Job 333592 supplies
the reactive profile with 420 collective samples. Record subsequent
receipts and interruptions separately until the final archive.
