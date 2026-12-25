# Consecutive plane conversions across rank changes

Run domain_assemblies.pbs with REGION_PLANE=1, PLANE_CASCADE=1,
PLANE_EDIT=slow or stop, and solver 25196f3f. The parent model uses
the switch input and the two paths and three label conventions of
9mo. Use seed 123 and a one-rank step with the second catalyst far
away to position that catalyst for a 1.005 or 1.5 nm nominal vertical
gap. Respect the plane when translating the supplied center. Keep both
gaps regardless of outcome. Require at least one second conversion
and one intermediate outcome per path and edit for coverage.

For each of 24 starts run the nine domain_plane layouts. Check all 216
segments and 912 step records. Compare the 1- and 4-rank first step,
the single- and multiple-rank runs to step 3 under the first edit and
the two active runs to step 10. Load one of the edited cuts through
the hybrid executable. Check the step-5 repartition against the full
active history. Compare the eight output streams on equivalent runs.
Verify the initial and intermediate state at steps 0 and 1, floor,
bond occupancy, site copies and cumulative event counts at every step.
A stopped conversion must stay at the intermediate state until resumed.
Keep any discrepancy separate from the serial reference in 9mt.
