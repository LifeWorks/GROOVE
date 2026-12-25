# Compartment passages in spatial MPI

Use the 9li I B C O D A model and seed 123. I and O never change type.
Each transfer exchanges A/B or C/D on the same particle. At every dense
sample require the center to be on its declared side of the 24 nm sphere
and every observed identity change to agree with exactly one leader event.
Check the full series including steps with no reported transfer.

* Begin with separate centers at the interface, two contact pairs, and
  two contacts straddling the initial Y split. Compare one and four ranks
  at step 1. Require two cross-owner bonds in the last case.
* Disable both transfer pairs at step 1 with no advance, hold to step 3,
  then reactivate both and enable fast release with a second zero-step save.
  Compare MPI and hybrid runs to step 10. Also repartition the step 6 save
  onto three ranks and require the same final state and intermediate poses.
* Re-run the fresh case through step 10 with sparse samples. Compare all
  transfers and the retained samples to a dense control. Replay both
  domains and changes with the native postprocessor.
* Compare canonical poses, reciprocal links, observables, counts, histogram,
  CIF, changes, transition reports and complex JSON. Check manifest and
  shard identities, transfer direction flags and conservation per rank set.
  Record traffic and rebalancing separately from physical equality.

These deterministic spatial histories exercise independent partitionings.
They do not test ensemble equivalence with the original serial sampler.
