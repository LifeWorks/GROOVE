# Multi-column review · Linux evidence

[Decisions](../../MULTI_COLUMN_REVIEW_MATRIX.tsv) · [Methods](../../MULTI_COLUMN_REVIEW_PLAN.md) · [Jobs](jobs.tsv) · [Frozen tables](reference/) · [Old bundle](../experiments11/qualification/review/)

## Inputs and recovery

Use the `feature/multi-column-review` worktree on Kodiak in `~/workspace/BioJazz/GROOVE/target/worktrees/review12`. Paths below are relative to that worktree. The parent repository is `~/workspace/BioJazz/GROOVE-main`. Keep the current installation at `~/Apps/GROOVE/v1.1.0` unchanged. The goal file in `~/workspace/BioJazz/GROOVE-runs/prompts/GROOVE-v1.2.0-GOAL.md` has SHA256 `a8132f5ba56da1de03d5f0d1c11e0211ca8d2ba56e3b5b512a9108cfa21309a3`.

The original experiment is `../experiments11/target/pbs/382242.bcm11/study`. Treat the whole directory as read-only. Its fallback copy is `../../experiments-v1.1.0.mfTtAbek/study`. [Input verifier](../../pbs/review12_inputs.py) checks the archived manifest, the task/control mapping in [data-crosscheck.csv](reference/data-crosscheck.csv), the direct files at 382175 and independent installed Studio results at 382232. The original manifest uses paths relative to the retained `experiments-v1.1.0.mfTtAbek` folder. The six analysis tables, digest inventory and original compare bytes here are independent of the candidate. Use the [original raw controls](../experiments11/controls/direct/) for compact comparisons. Never reconstruct journals from CSV. Obtain the full archived study before attempting live readback.

[384464](384464.log.txt) ran the installed 1.1.0 tools, confirmed product ee2ac44c and CPython 3.12.8 paths, 41 manifest entries, four matching sets of 180 DATA files and byte equality of default stdout and all seven files in a private copy. [Seed 123](seed123.csv) comes from its unmodified histogram. The nine tasks and their IDs, observations and metadata stayed intact. See the [release record](../release-110/) for #743 and the public package history.

## Operating rules

Consult `target/verify12/jobs.tsv`, `target/verify12/sched-*/` and `qstat -u fengs` before any action. Every job has a private `target/pbs/<full-job-id>/`, `job.log`, original exit information and working files. Scheduler output goes to `target/pbs-logs/`. Use the stage in [jobs.tsv](jobs.tsv) only if genuinely missing. From a clean checkout of the indicated revision the driver syntax is `python3 -IB rust/tools/native_submit.py review12 STAGE`. Select among six queues afresh. Check recent launches, graphics and MPI constraints. Never resubmit an active job. On a new host startup failure keep the receipt and allow one alternate dispatch. Archive small evidence here. No hosted CI or changes to other worktrees.

<!-- progress -->
## GROOVE 1.2 · 100/100 verified

[Candidate accepted on Linux x86-64](../../MULTI_COLUMN_REVIEW_ACCEPTANCE.md). All 24 PBS receipts are final. The 14 jobs on the frozen product passed. The one development failure (384504) was corrected in 9e23ffdf. Issues #753, #754 and #755 are closed. Apple Silicon stays Preview with #744 open. Stop here pending explicit maintainer authorization.

Remaining gates — none. Combined regression 1/1 complete. Frozen build `4109a8ec2c2420a5204c9c2671dd09a466578719`. No Actions, release, tag or merge.
<!-- end progress -->

## Final package checks

[Acceptance report](../../MULTI_COLUMN_REVIEW_ACCEPTANCE.md) · [Linux inventory](artifacts.tsv) · [Local manifest](SHA256SUMS) · [Inherited contracts](compatibility.tsv) · [Changes after program freeze](delivery.tsv)

The local delivery directory is `target/pbs/384544.bcm11/packages`. The eight local files are identified by [SHA256SUMS](SHA256SUMS). The binaries and source archives themselves remain in the private delivery directory. Build, additional verification jobs, exact sizes, host requirements, extraction paths, retained copies, licenses and build identities appear in the inventory. The original Studio test prefix was on the compute node. Its preserved copy lives in `target/pbs/384532.bcm11/installed/GROOVE Studio β`. Use that copy for inspection after the temporary filesystem is gone.

### Read the evidence without submitting another job

- [Scheduler and Git object inventory](qualification/receipts.tsv) pairs the raw job log, SHA256, command and exact driver blob with each row in [jobs.tsv](jobs.tsv). Scheduler JSON is per job. The snapshot directory in each row contains all six queue readings, candidate nodes, previous starts, excluded hosts, submission and command. `target/pbs-logs/` holds scheduler output when retained. A `.log.txt` transcript trims trailing whitespace. Large successful logs reproduce selected lines and cap long lines. The original unedited `job.log` files, subcommand logs, screenshots, builds, and deliberate failures remain under the job IDs. The [branch receipts](qualification/branch.tsv) run through the evidence commit immediately preceding sign-off. Use the Git commands below for the sign-off itself.
- [Installed CLI](qualification/cli/) has [calls and exits](qualification/cli/cli-returns.jsonl), [negative cases](qualification/cli/rejections.txt), [Bash and Fish](qualification/cli/guide-returns.jsonl), [all rows](qualification/cli/review-multi/) and [one row](qualification/cli/row2/). [Retained sources](qualification/cli/continued-sources.csv) use 382175 for a historical continuation. The [legacy comparison](qualification/legacy.tsv) includes original stdout. [Clients](qualification/clients.tsv) records actual analysis job identities. [Payload digests](qualification/members.tsv) use the same relative names in both reports.
- [Native installation](qualification/desktop/) contains [recorded actions](qualification/desktop/interaction.txt), [seven actual screens](qualification/desktop/screens/) and the exported indexes from 384532. Development screenshots in [screens](screens/) are those used in the bundled guide. The installed results were checked against the installed CLI, including data and labels. CLI and Studio also ran in separate allocations for the independent comparison.
- [Installed wheel](qualification/readers/) contains both executed notebooks, the review indexes, base and notebook package lists and exercise commands from 384548. The live copy was moved before the independent kernel opened the report. For a new offline reader, place the entire archived `qualification/cli/review-multi/` next to a copy of [the notebook](../../../docs/examples/experiment-review.ipynb). The development records in [readers](readers/) are separate.
- [Regression](qualification/regression/) contains default test results, anchor evidence and installed-case receipts. The [build details](qualification/toolchain/) include selectors, five interpreter records and a focused file inventory. For the precise post-build path list use [delivery.tsv](delivery.tsv), including the inventory itself. The release candidate has no GitHub release URL.

Use this read-only handover from the review worktree. The only permitted post-build changes are the listed tracking documents, issue dispositions and this evidence tree.

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/review12
git status -sb
git log -1 --format='%H %s' -- rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md
git ls-remote origin refs/heads/main refs/heads/feature/multi-column-review
git diff --name-status 4109a8ec2c2420a5204c9c2671dd09a466578719 HEAD
cat rust/reports/review12/jobs.tsv
cat rust/reports/review12/artifacts.tsv
cmp rust/reports/review12/SHA256SUMS target/pbs/384544.bcm11/packages/SHA256SUMS
qstat -u fengs
```

PBS 384544 and 384545 already verified the package contents using `sha256sum --check --strict SHA256SUMS` from the package directory. Do not launch another qualification on recovery. Read the current acceptance report, verify the branch and wait for the maintainer.
