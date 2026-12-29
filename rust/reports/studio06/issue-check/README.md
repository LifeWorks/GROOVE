# Installed host evidence in the issue audit

[Issue #685](https://github.com/LifeWorks/GROOVE/issues/685) · [PBS 378609](378609.log.txt) · [Receipt](receipts.tsv) · [Inputs](jobs.tsv) · [Driver](probe.pbs)

The [original rejection](original.log.txt) at 37fca4e5 occurred when
the checker reached [#681](../windows/). No Kodiak job could prove that
a Windows console fix worked on Windows. The [real hosted job](../../maintenance/hosted/681.json)
and both installation probes are available. The issue still has an empty
PBS field. Its evidence paths point to the original build, digest and
two tested interpreters at f488ce13.

At [2bfc5e37](https://github.com/LifeWorks/GROOVE/commit/2bfc5e371993e811705e5323ce863e3d964639b5)
the [checker](../../../tools/issue_resolution.py) requires a successful
native wheel job for the matching fix, a supported non-Kodiak platform,
the recorded run and job link, the same wheel digest and two successful
installed readbacks. Ordinary cluster records retain the PBS condition.
All 17 [tests](../../../tools/test_issue_resolution.py) passed, including
negative checks for absent evidence, unrelated corrections, incorrect
hosts, a cancelled job, mismatched commit or digest and a failed probe.

The 683-record count in the PBS log belongs to the snapshot before the
review of the checker itself. Keep that comparison separate from the
subsequent live reconciliation. The saved driver omits unused local paths.
