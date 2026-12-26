# Rate edit and physical restart equivalence

[366849](receipts.tsv) passed [30/30 rigid rate tests](module.txt) at
[c353af61](queue.tsv). The [specific rate test](../../tests/rigid_rates.rs)
requires exact equality with `(center + offset) - center` at the cut,
at most 1e−14 nm difference on reconstructed offsets through both steps
and identical centers, state, histories and MT fields. The same-format
native reloads must reproduce their respective snapshots exactly.
Counts, trajectory, final XYZ and generator files are compared byte for
byte on both continuations. The edited path releases the original dimer
and stays unbound. The unedited path has a bond at step three. A duplicate
condition remains invalid.

[366749](../9xa/README.md), [366783 and 366786](../9xb/README.md) and
[366801](../9xc/README.md) preserve the original behavior and both strict
test failures. This fixes the #463 validation defect and completes the
#460 rigid selection checks. Unimolecular rates have their own
last-match convention (#461 and #462).
