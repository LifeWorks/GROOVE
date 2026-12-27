# Compiled model inspection and implicit boundaries

[371023](371023.log.txt) ran the serial integration module at `7184711a`.
38 tests passed and one remained ignored. The two new CLI tests inspect
state IDs and rates, reversible contacts and parent creation, a compartment
transfer, the ap2Mem observable and an occupied auxiliary site in the
existing clathrin macro subdirectory model. The summary reads the resolved
schedule after an addition. It produces no DATA directory and excludes
run-only flags. This verifies the information used to inspect a model,
without promising byte-for-byte replication of the old console messages.

[371052](371052.log.txt) at `18bda2f6` compared both spellings of
`implicitLipid` in the existing planar and spherical cycles. The count
tables, trajectories, final coordinates and final GSL records are identical
in each pair. A soluble first template is rejected with the affirmative
flag. The [follow-up](../9aax/README.md) retains the explicit false
rotating-sphere control. See [receipts](receipts.tsv).

## Parent sample diagnosis

The [secondary inventory](../9gc/secondary.tsv) in 319085 has 66 successful
runs and two expected diagnostics. Keep the following distinctions.

* The two cooperative clathrin counts, two R50/R65 aliases, one pip2
  template override and one complete parmscross directory mapping are
  six explicit choices. The five `testAdd` entries in the same table
  are active incremental inputs. They are not standalone models. The
  list excludes backup files.
* Both parent inputs declare pip2 but lack a local `pip2.mol` (#529).
  The intrinsic parent runs when explicitly choosing `macro/pip2.mol`.
  The child input is a separate file with its own reaction declarations.
* In the [macro parent](../../../sample_inputs/clathrin_pioneer/parmsMacroRate.inp)
  the cd1–cd2 channel at lines 100 and 184 uses 0.167 and 18.18 with
  a common macroscopic off rate of 10. [The clat template](../../../sample_inputs/clathrin_pioneer/clat.mol)
  gives a summed diffusion of 26. With declared radius 5 on the first
  row and [parser default](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/include/classes/class_Rxns.hpp) 1
  on the second, [the 3D conversion](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/parser/parse_reaction.cpp)
  gives `10 * 0.602214706 / k / (0.602214076 / k - 1 / (4 * pi * r * 26))`.
  These are 10.001708261418417 and 11.018049633069186 per second.
  The difference relative to the first is 10.16168%. The
  [stock population loop](https://github.com/LifeWorks/GROOVE/blob/0b2fe8e9f0bf6c094efadc820ae33c0540df8092/src/reactions/check_for_unimolecular_reactions_population.cpp)
  exits once the product is present and the difference exceeds 1%.
  [Product::merge](../../src/site_rules.rs) checks the same criterion
  on load (#530). An unoccupied product in a shortened run would not
  test that condition. No rate, default, or reference was changed.
* The second diagnostic is a nine-reaction addition without a suitable
  current-format base next to it. See [#459](https://github.com/LifeWorks/GROOVE/issues/459)
  and the [original header evidence](../9wm/README.md).
