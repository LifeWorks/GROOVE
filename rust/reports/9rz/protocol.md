# Repeat five previously interrupted MPI tests with local session files

Use the [9qa plan](../9qa/plan.tsv) solver and driver, original inputs,
scripts, team sizes and time limits. Set OMPI_MCA_orte_tmpdir_base=/tmp
for an independent run of each of 9on_initial, 9pf_initial, 9pk_dynamic,
9pt_contact and 9pt_birth. The original jobs stay in the regression.
Retain every outcome, including partial output or launcher diagnostics.
Compare complete tables with the fixed controls and the official reruns.
An independent success can demonstrate a usable launch configuration.
Hardware and system load vary. Do not infer the cause of #246 solely
from these results or substitute these probes for complete production
decisions.
