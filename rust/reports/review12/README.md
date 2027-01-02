# Multi-column review · Linux evidence

[Decisions](../../MULTI_COLUMN_REVIEW_MATRIX.tsv) · [Methods](../../MULTI_COLUMN_REVIEW_PLAN.md) · [Jobs](jobs.tsv) · [Frozen tables](reference/) · [Old bundle](../experiments11/qualification/review/)

## Inputs and recovery

Use the `feature/multi-column-review` worktree on Kodiak in `~/workspace/BioJazz/GROOVE/target/worktrees/review12`. Paths below are relative to that worktree. The parent repository is `~/workspace/BioJazz/GROOVE-main`. Keep the current installation at `~/Apps/GROOVE/v1.1.0` unchanged. The goal file in `~/workspace/BioJazz/GROOVE-runs/prompts/GROOVE-v1.2.0-GOAL.md` has SHA256 `a8132f5ba56da1de03d5f0d1c11e0211ca8d2ba56e3b5b512a9108cfa21309a3`.

The original experiment is `../experiments11/target/pbs/382242.bcm11/study`. Treat the whole directory as read-only. Its fallback copy is `../../experiments-v1.1.0.mfTtAbek/study`. [Input verifier](../../pbs/review12_inputs.py) checks the archived manifest, the task/control mapping in [data-crosscheck.csv](reference/data-crosscheck.csv), the direct files at 382175 and independent installed Studio results at 382232. The original manifest uses paths relative to the retained `experiments-v1.1.0.mfTtAbek` folder. The six analysis tables, digest inventory and original compare bytes here are independent of the candidate. Use the [original raw controls](../experiments11/controls/direct/) for compact comparisons. Never reconstruct journals from CSV. Obtain the full archived study before attempting live readback.

[384464](384464.log.txt) ran the installed 1.1.0 tools, confirmed product ee2ac44c and CPython 3.12.8 paths, 41 manifest entries, four matching sets of 180 DATA files and byte equality of default stdout and all seven files in a private copy. [Seed 123](seed123.csv) comes from its unmodified histogram. The nine tasks and their IDs, observations and metadata stayed intact. See the [release record](../release-110/) for #743 and the public package history.

## Operating rules

Consult `target/verify12/jobs.tsv`, `target/verify12/sched-*/` and `qstat -u fengs` before any action. Every job has a private `target/pbs/<full-job-id>/`, `job.log`, original exit information and working files. Scheduler output goes to `target/pbs-logs/`. Use the stage in [jobs.tsv](jobs.tsv) only if genuinely missing. From a clean checkout of the indicated revision the driver syntax is `python3 -IB rust/tools/native_submit.py review12 STAGE`. Select among six queues afresh. Check recent launches, graphics and MPI constraints. Never resubmit an active job. On a new host startup failure keep the receipt and allow one alternate dispatch. Archive small evidence here. No hosted CI or changes to other worktrees.

<!-- progress -->
## GROOVE 1.2 · 63/100 verified

R6 passed on the development wheel. PBS 384513 includes both executed notebooks, 45 estimates and the exported bond curve. R5 development X11 passed on 384511. Credit R5 with the installed archive. #753 and #754 closed after targeted verification. Proceed to package guide verification.

Remaining gates — R5, Q1, D1, D2, D3. Combined regression 0/1. No frozen candidate. No Actions, release, tag or merge.
<!-- end progress -->
