# Pending axial encounters across immediate rate edits

Recovered from PBS 316460 and 316461 during the [Issue audit](../../ISSUE_RESOLUTION_AUDIT.md). Both original [job logs](logs.zip) identify solver `a470cf66014e8fa14304a43c15ed3e4d85b96953` and exit 0. The release run includes the [immediate edit test](../../tests/rate_restart.rs) for [#83](https://github.com/LifeWorks/GROOVE/issues/83) and passed 427 integration tests plus one documentation test. A direct and reloaded encounter reproduce weight 0.8136811778352725 within 1e-12 after the next step. The ordered changes retain the kernel that generated the pending survival probability. [Candidate job 373251](../9va/inventory/373251.log.txt) passed the same named test.

The [parallel results](results.tsv) cover 32 splits and the second log confirms eight returns to serial. See the [original commands](../../TESTING.md#ordered-restart-changes). For a new run use the five-queue resource policy in the [plan](../../PLAN.md).
