# MPI communication cost of #396

Compare the three [9pr](../9pr) jobs with the corresponding 9pt
runs using the original outputs of [rank_state](../../pbs/rank_state.py)
on PBS. Read every step of every rank's event, traffic and exchange
tables. Require equal events, ownership counts and convergence flags.
A model with contact changes previously sent a separate retirement
notification per step, even with no successful vote. Expect one fewer
neighbor round per simulated step on each rank and two fewer all-to-all
calls in these cases. Expect the same number of rounds in all other
models. A selection now costs nine bytes per remote pre-move neighbor.
It can share a packet with a regular site. Migration can also carry
fewer previous encounters. Report the actual changes in messages and
bytes, including per-mode totals and separate direct four-rank totals.
Keep timing separate. These runs use different nodes, include short
segments and do not demonstrate a change in wall-clock scaling.
