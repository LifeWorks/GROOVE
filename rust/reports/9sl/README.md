# Replaying simultaneous point events from reciprocal bonds

[355107](355107.log.txt) tracked both templates and [355116](355116.log.txt)
tracked R alone at `b722da6c`, using driver `2c7c1c3a`. Each
[full](AR.tsv) or [partial](R.tsv) selection includes an untracked
trajectory, a single rank, four balanced ranks and a two-rank hybrid
through step eight followed by a four-rank resume. The [reference
calculation](../../pbs/rank_sizes.py) reconstructs every matrix and
lifetime bin from IDs and partners at each frame. Poses and counts
agree across the three tracking choices. R is the first reactant
in the mixed channel although every A has a lower particle ID.

The four balanced trajectories contain 85 joins, 75 releases, 44
cross-owner associations and 89 migrations of bound groups. They
include 102 homodimer and 58 mixed events, 50 steps with multiple
events and 23 with both directions. Both selections replay those
same events. The [next validation](../9sn/protocol.md) includes
the initial population row correction.
