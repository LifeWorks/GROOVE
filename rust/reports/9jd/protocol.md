# Dissociation during distributed population changes

Use solver `42c7d46` and the scattered rigid restarts from 9iw. Start two
U bodies. Add U bodies with mean 2.5 per step. Remove free P bodies at
1.5e6 per second. The population draw and eligible removals are computed
independently from the step, seed, stable ID and previous bonds. Set
the catalytic action at c or q. Test templates with two, four and seven
sites, in a box and a sphere. The seven-site variant shares its counter.
The other two separate each observation.

Test three schedules at the same total release rate. The ordinary control
uses negligible catalytic probability and no free switches. The catalytic
control has no ordinary or free channel. In the mixed case use 40 percent
ordinary release, 60 percent catalytic release and a 1e6 free rate.
Require each activated endpoint in the catalytic control to be the one
that just lost its c or q bond, and all newborns to be U. Check every
body's state, copy counts, counters and ID order at each step. Compare
one and four ranks and the split at a live bond on step 1. Re-save with
two ranks at step 1. Switch to three ranks and then to two ranks with two
workers. Compare all seven physical outputs and NRAM4 component digests.
Keep 36 complete starts, 216 intervals and all event decisions, including
the trajectories without activation.

Require the initial bond for both schedules without free changes.
Retain the step-1 cut of every mixed case even if a competing free
switch has already precluded binding.
