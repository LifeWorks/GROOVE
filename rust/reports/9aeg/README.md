# Historical validation follow-up

On 2026-12-27 UTC the four validation issues were still open. The [scheduler query](scheduler.tsv) covers the original jobs from the issues, including four examples from the #247 timeout cluster. We checked each ID with `qstat -xf ID.bcm11` and `tracejob -n 7 ID.bcm11`. Each accounting query returned 153 and each trace contained only “Considering job to run” and “Job run”. The timestamps are local to Kodiak. The latter event records scheduling. It cannot prove that the executable started or returned successfully.

| Issue | Original observation | Independent evidence and disposition |
|---|---|---|
| [#246](https://github.com/LifeWorks/GROOVE/issues/246) | 318998 stopped after all 8,192 rotation rows but before interval and source checks. | [319234](../9gc/receipts.tsv) finished normally. Keep the launcher issue open until the intermittent exit has an explanation or verified fix. |
| [#247](https://github.com/LifeWorks/GROOVE/issues/247) | 319027, 319032, 319064 and 318968 timed out inside their allocations. | [319238, 319240, 319241 and 319298](../9gc/attempts/replacements.tsv) finished with exit 0 in the [final accounting](../9gc/receipts.tsv). Successful replacements do not explain the simultaneous slowdown. Preserve command timeouts and avoid deliberately recreating the load. |
| [#403](https://github.com/LifeWorks/GROOVE/issues/403) | [349454](../9qa/attempts/349454.pbs.txt) has status −2 and no solver log. | The [collector check](../9rd/README.md) and [349635](../9qa/receipts.tsv) succeeded. The original startup cause still requires scheduler evidence. |
| [#452](https://github.com/LifeWorks/GROOVE/issues/452) | The optional combined C++ selector diagnostic [364304](../9vx/README.md) returned 19 of 32 rows. | Retain the [unmodified controls](../9vw/README.md) and the two complete isolated panels. The combined result remains partial and excluded from acceptance. |

The first [five archived receipts](../9gc/attempts/receipts.tsv) and [missing-log accounting](../9qa/attempts/receipts.tsv) remain authoritative for the original outcomes. Recheck an exit if it occurs during a normal workload, with the job ID, host, command, timing and logs captured while available. The [open issue ledger](../../ISSUE_RESOLUTION_AUDIT.md#remaining-reviewed-exceptions) has no change in disposition.
