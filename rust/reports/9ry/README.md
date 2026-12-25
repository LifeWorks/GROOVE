# Inferring opposing free and contact counts

Use the [9rx protocol](../9rx/protocol.md) and unchanged input archive.
On `c51f70f9`, 352193 passed 924 serial checks and 352198 passed 804
release checks (overlapping). PBS 352191 reproduced [all 640 Rust
counter rows](shared.tsv) and exact native results. The strict exchange
still exited 1, with the following outcomes on 640 original cuts.

* At 392 cuts, subtract live bonds and the initial free contribution
  from the shared total. The remaining increment is the sum of the net
  contact count and free events. The change in the free reaction's
  source population is their difference. Halving the difference between
  these two measurements fixes the free count. All 392 imports, immediate
  rewrites, native continuations and returns through text agreed.
* 8 more cuts in those five orders had [original overlaps](../9rs/refused.tsv)
  (#402). The other 240 cuts have no unique split under this rule.
  Those include the remaining 9 overlaps. Each cut is counted once.
* Relative to fresh C++ trajectories the 1,740 subsequent frames agreed
  on state in 1,568, pose in 1,050, labels in 1,562, associations in
  1,716 and GSL in 1,058. Keep this comparison separate from restart
  reproducibility (#126, #130, #131).

```bash
python3 -B rust/reports/9rx/check.py 9ry | diff -u rust/reports/9ry/summary.tsv -
```

[queue.tsv](queue.tsv) retains the commands. The return test uses the
352 accepted nonterminal cuts in [9sa](../9sa/protocol.md).
