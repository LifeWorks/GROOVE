# Deterministic execution across edited reaction networks

[347217 and 347219](receipts.tsv) use solver `709e4551` and
[driver](../../pbs/multi_workers.py) `1afaad16`. Both completed the
[planned comparisons](protocol.md).

* [Plane](plane.tsv) covers 24 starts, 432 segments and 264 comparisons
  against serial output.
* [Compartment](passages.tsv) covers 12 starts, 240 segments and 144
  comparisons. Include a simulated interval between edits.
* Each of 36 starts has equal direct and split native restart digests.
  For each return from the serial format, the PBS driver also checks
  the RNG, last frame, trajectory, copy counts and observables against
  the direct run.

[Offline check](check.py) reproduces the [totals](summary.tsv) from
the recorded tree digests, cut points, edit counts and worker layouts.
The separate five-file check runs on the PBS workers, before comparing
the returned serial and hybrid trees. These are deterministic workers.
Spatial decomposition has a separate trajectory and comparison rule.

[Replay commands](../../TESTING.md#concurrent-worker-comparisons).
