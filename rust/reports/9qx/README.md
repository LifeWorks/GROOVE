# Text restarts for free point contacts

[349340 and 349341](receipts.tsv) verified
`af816b35f430dcfda50fc3203a0f28ded2f001aa`. Serial CI passed 916 tests, the
release run passed 797, with overlap. See [serial](349340.log.txt)
and [release](349341.log.txt).

The reader checks the complete declarations, separate free state
species, forward and reverse site references and stored counts.
A declared zero reverse rate keeps its text record. The integrator
omits the inactive channel. The previous substrate can determine
the survival term for the current state. An ambiguous source is
rejected. A conversion contributes to a signed counter without a
bond. The implementation here covers homogeneous soluble contact
rules without population edits, ordinary free changes or prior
rate versions.

The [test](../../tests/gui_pairs.rs) resumes the one-way switch,
both directions, equal rates and a disabled reverse direction
at four steps. It also rejects altered reaction records and labels.
See the [external imports](../9qy/README.md) and
[returns](../9qz/README.md).
