# P10 correlated rigid populations

Use the same association, dissociation, diffusion, orientation and clock
as [9is](../9is/protocol.md) with seed 123. Simulate 512 particles in
a 1920 × 1920 × 960 nm box. Sixteen rows have x = y from -840 to -120
in increments of 48 nm. At each of the 16 z centers from -360 through
360, put a pair 5 nm apart along x. A uniform 2 × 2 × 1 grid starts
with all particles on rank zero. Marginal cuts can put both diagonal
quadrants near the median and leave other owners nearly empty.

Run twelve steps. Use one rank as the reference. Compare fixed cells,
the existing marginal method, and hierarchical cuts every two steps
using four ranks. Also test two workers per rank and a 2 × 2 × 2 grid.
Keep the x-fastest numbering and exact total rank count for every grid.
The benchmark measures the distribution of particles and work across
ranks. Use the ratio of peak to mean owned population. Compare first
repartition and all six redistributions. Record elapsed step, exchange,
wait and repartition times separately. A timing change is descriptive,
not a scientific decision.

Write every checkpoint. Resume from the first even step before the end
where the 2 × 2 × 1 hierarchical layout puts an intact bonded component
on another owner compared to fixed cells. Require both same-rank and
changed-rank continuations. Compare every pose and endpoint, merged
bond and release events, counts, size histograms, observables and final
CIF against matching steps of the single-owner run. Require zero
missing or duplicate particles, reciprocal bonds and conserved event
totals. Check the exchange profile against the per-step traffic.
Distinguish repartition calls from ordinary simulation, setup and
publication. Ordinary steps may use convergence flags only for global
decisions. An improvement requires lower peak load than both fixed
and marginal layouts at the first redistribution and on average.
Report residual imbalance, including cases where additional ranks
increase communication costs.
