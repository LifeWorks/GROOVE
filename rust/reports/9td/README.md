# Editing one or both contact directions

Solver `d961a139` accepts an on-rate for an existing one-way point
conversion. Keep each arrow's original expression, label and geometry.
Soluble pairs can switch between intrinsic and macroscopic rates.
Planar pairs require intrinsic rates. The negative cases exercise an
extra off-rate, both rate units at once and unrelated fields.

PBS 357576, 357578 and 357584 ran the [predeclared comparison](protocol.md).
Each of 888 changes agreed with an independently recompiled model at
the new rates. Both continuations restored the full old reaction list
and preserved templates at equal times. The 792 Rust starts and 96 stock
starts include 745 edits with a pending encounter. All native and text
snapshots and GSL saves matched at the changed rate, the restored rate
and the end. For 216 cases the only edit was to the backward arrow.
The 96 original starts use completed stock cuts from [9st](../9st/README.md)
and [9su](../9su/README.md).

PBS 357484, 357486 and 357488 passed 69 distributed, 934 serial and
813 release tests. The suites overlap. Recheck rates, case coverage
and receipts from the repository root.

```sh
python3 -B rust/reports/9td/verify.py
```
