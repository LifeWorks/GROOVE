# Upgrade rehearsal

[Readout](378587.log.txt) · [Job](jobs.tsv) · [Receipt](receipts.tsv) · [Exact script](probe.pbs)

PBS 378587 used the [optimized Linux pilot wheel](../wheel-package/) and
the command build from [378574](../doctor/). The [migration commands](../../../../docs/migration-tool.md)
gave identical Bash and Fish output copies and JSON. The input trees
remained byte-identical. The [report](report.json) is from the sample
folder. These static checks do not execute the example scripts.

A separate fresh environment used the published 0.5.0 wheel, performed
an offline in-place upgrade to 0.6.0 and passed installed discovery,
model copy, analysis and error checks. The job also checked 140 historic
source and evidence references for all 44 frozen contracts. This inventory
check complements the installed activity. The new candidate has its own
same-revision readback.
