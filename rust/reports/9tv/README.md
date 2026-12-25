# Dimer histories and every continuation from the stock files

On `2abb4b84`, PBS 359488, 359671, 359805 and 359814 read the
[9tu archives](../9tu/README.md). The [driver revisions](queue.tsv)
pick up groups as their reference files became available. Each run
verified its member index. Reproduce all groups using driver cb895366.
See the [criteria](protocol.md) and [summary](summary.tsv).

- All 160 fresh frames match the original state, coordinates within
  1e-10, labels, total and per-class counters and generator state.
  The cumulative counts reconstructed from partners total 15 bulk,
  41 mixed and 43 planar formations across the final frames.
- All 160 native and own-text returns reach the fresh Rust final
  bytes. Separately, every imported cut retains the same final bytes
  across direct, native and text continuations from that cut. All
  160 initial comparisons and 720 later frame comparisons pass.
  The largest absolute coordinate difference is 7.105427357601002e-15.
- All 80 fresh output comparisons agree line for line. The driver
  removes a repeated terminal record or block only after verifying
  equality. See `normalize` in
  [the comparison](../../pbs/point_classes_exchange.py).

Reconcile the saved tables without a solver launch.

```sh
python3 -B rust/reports/9tv/check.py | diff -u rust/reports/9tv/summary.tsv -
```

The six-particle controls use three spatially separated partners.
Competition for a common site and additions are separate cases.
