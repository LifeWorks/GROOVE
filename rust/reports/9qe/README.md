# Retain the uncorrected control and calibrate the active graph

[349095](349095.log.txt) passed 52 plane tests on `7f318bd4`.
[349097](349097.log.txt) passed 909 serial tests and
[349099](349099.log.txt) passed 790 release tests with overlapping
coverage. [9qc](../9qc/README.md) remains the failed expectation
for [#397](https://github.com/LifeWorks/GROOVE/issues/397).

The [fixture change](../../tests/coupled/plane_rates.rs) preserves
the original step-two intermediate from [9qd](../9qd/README.md).
A second placement uses one first-step probe with all three reactions
declared. It reaches the same endpoint through the intermediate as
the direct controls, with distinct label counts for each history.
Both declaration orders and the shared label cases resume from
native and serial checkpoints. The solver is unchanged from `1a701dc0`.
