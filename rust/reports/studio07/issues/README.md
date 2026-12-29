# Candidate issue review

[All 21 branch resolutions](resolved.tsv) · [Open records](open.tsv) · [Original issue ledger](../../../ISSUE_RESOLUTION_AUDIT.tsv) · [Review notes](../../../ISSUE_RESOLUTION_AUDIT.md) · [Verification job](../jobs/378863.log.txt)

All 21 issues raised during 0.7 development (#686–706) were individually
resolved on `feature/native-studio`. Ten were implementation fixes and
eleven were validation or packaging fixes. Each row gives a pushed fix
commit, a pinned evidence revision, verification details and the actual
English GitHub comment. The [ARM64 fix](../platforms/arm-display/) is
the only hosted infrastructure change after the product freeze. It
reuses the exact candidate source.

[378863](../jobs/378863.log.txt) checked the local ledger at f3dde121
against Git objects. The result was 705 issue records, 627 closed as
completed, 57 closed as not planned, 21 open and zero open delivery
gates. The open list was read independently using `gh issue list`
on 29 December 2026. These 21 records predate this work. They include
five upstream items, five validation or cluster investigations, ten
records retained for evidence and one future enhancement. Their status
and original discussion are unchanged. In particular
[#641](https://github.com/LifeWorks/GROOVE/issues/641) remains relevant
when scheduling MPI jobs. The [submission helper](../../../tools/native_submit.py)
avoids those hosts for MPI workloads.

No action here authorizes a merge, release, registry upload or GUI
default change. The [earlier test exits](../exceptions.md) remain available.
