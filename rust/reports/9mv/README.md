# MPI measurements before local calibration

[347747 and 347748](receipts.tsv) used solver `25196f3f` with driver
`12c418a8`. Lowering only the second catalyst's diffusion and increasing
the remote gap produces both outcomes on both paths and edits. The
[24 measured gaps](summary.tsv) still miss the predeclared limit by
more than 0.32 nm. Keep the failed placement decision under #361.

All 216 segments and 912 frame records pass the independent layout and
state checks. The second conversion occurs after activation in the
12 closer cases. The remaining 12 controls keep the intermediate state.
[check.py](check.py) reproduces these decisions. Continue with
[the locally calibrated starts](../9mw/README.md).
