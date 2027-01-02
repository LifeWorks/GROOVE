# GROOVE 1.2.0 candidate acceptance

**Ready for maintainer review on Linux x86-64.** One completed 1.1.0 study supplied the entire nine-task experiment. All three selected counts can be checked together, exported, moved and read from the saved reports. Review launched zero solver processes. The maintainer controls merging and publication.

[Scope and arithmetic](MULTI_COLUMN_REVIEW_PLAN.md) · [Weighted decisions](MULTI_COLUMN_REVIEW_MATRIX.tsv) · [Tutorial](../docs/experiment-review.md) · [Builds](reports/review12/artifacts.tsv) · [Jobs](reports/review12/jobs.tsv) · [Unreleased notes](releases/v1.2.0.md)

## Identity and scope

| Role | Frozen identity |
|---|---|
| Released Linux tag and producer | `v1.1.0` at `8fa6594fa7b396734d25d8dcae1d98d5477642b5`. Production binary source `ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37`. Only qualification material and guides separate these commits. |
| Simulation | PBS 382242, `4143365cf4542701`. One fixed design, one preselected outcome `A(c)`. [Task and checkpoint register](reports/review12/reference/tasks.csv). |
| Analysis and packages | `4109a8ec2c2420a5204c9c2671dd09a466578719`, Linux x86-64, Rust 1.100.0, LLVM 23.1.5. One combined round. The installed client jobs use this revision even where the report is newer. |
| Delivery | `feature/multi-column-review` from the GROOVE-main repository. [Stage ledger](reports/review12/jobs.tsv) records each tested revision and the exact driver. No GitHub Actions run. No PR, tag, release, PyPI, Conda or replacement of the installed 1.1.0. |

The [baseline check](reports/review12/384464.log.txt) verified 41 manifest entries, five frozen input hashes and all 180 DATA identities per copy across the historical study, independent archive, installed desktop and direct controls. [Historical sources](reports/review12/reference/data-crosscheck.csv) include 382175 and 382232. Compare 382253 for the prior clients, 383646–383647 for the release and 384397/384400 for the retained installation. The external checker in 384415 exited 1 after the old simulations completed. It looked for `until` at the wrong level. Job 384416 verified `request.until` from those outputs, 180 DATA files, nine checkpoints, six stable exports and the original notebook. Neither job is a new simulation in this qualification.

## What changed

[Source inventory](reports/review12/qualification/toolchain/paths.tsv) · [Source acceptance check](pbs/native_sources.sh) · [Pinned paths](pbs/review12.sources)

- `Plan::columns_json` distinguishes planned headings from verified trajectories. The original model, plan ID, single declared primary and stored tasks remain intact. Program version and reader PBS job are separate from the producing revision in the original receipts.
- `Plan::review_columns` and `review_until` use one reader lease and one task snapshot. Selected attempts resolve their own parent chains. The original joiner retains only one common endpoint. The full printed grid is checked before taking a row. The multi-column ensemble callback dispatches by sample and column. Its original accumulation order, sensitivity and baseline rules remain in force.
- The CLI and native Experiments page use this Rust result. The PyO3 method runs in process. The Python reader projects, reorders and flattens already-computed values. It uses no CLI subprocess or additional estimator. File and series selection is literal. The implementation has no special case for this plan, these names or the seeds.
- The optional explicit format `groove-experiment-review/1` stores a shared plan, status, source map and numbered directories with five files each. The final `index.json` identifies the row selection and member identities. The three-column bundle has 19 files. This is a portable report of **exported** values. For another column or row, new analysis of the raw counts, task logs or restart, retain the original study. A legacy seven-file report can only supply its primary outcome and previously exported values. A plan alone has no measured data. Review original paths in receipts before sharing.
- Only tests count execution attempts and chains. Production solver, RNG, checkpoint format, model, scheduling, MPI and graphical backend choices are unchanged. The version advance affects seven release packages and eight lockfiles. [Dependency and guide check](reports/review12/384522.log.txt) verifies unchanged third-party locks. The 1.1-only source checks remain in force for their original range.

## One observation and its context

Use the [installed command record](reports/review12/qualification/cli/guide-returns.jsonl) from the **parent** of an archived `study/`. On Kodiak use the [read-only PBS example](../docs/examples/review.pbs). Run the nine-task tutorial only to create a missing study, never to review a completed one.

```bash
groove experiment columns study
groove experiment compare study --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)' --row 2 > row2.json
groove experiment compare study --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)' --last > last.json
groove experiment export study --column 'A(c)' --column 'A(q)' --column 'A(c!1).A(q!1)' --out review-multi > review.json
```

[Headings](reports/review12/qualification/cli/columns.json) · [Row 2](reports/review12/qualification/cli/row2.json) · [Last](reports/review12/qualification/cli/last.json) · [Export](reports/review12/qualification/cli/review-multi/) · [One-row export](reports/review12/qualification/cli/row2/)

Open **Experiments → Design → Open → Compare**. Choose **All** and step back from row 5 to row 2. The header keeps the declared endpoint separate from the other two. Select the bond tab, then **Show**. The first low replica has one bond. The source map identifies `c001-r001`, seed and effective seed 123, selected attempt 1, `tasks/c001-r001/attempt-1/1/DATA/copy_numbers_time.dat`, data row 2 at `3e-07` seconds. Select **All saved rows** to export the entire series even after viewing the last row.

[Planned c sites](reports/review12/qualification/desktop/screens/site.png) · [Post hoc q sites](reports/review12/qualification/desktop/screens/other-site.png) · [Bond and sources](reports/review12/qualification/desktop/screens/bond-sources.png) · [Last row](reports/review12/qualification/desktop/screens/last.png) · [Full export](reports/review12/qualification/desktop/screens/all-rows.png) · [Missing input](reports/review12/qualification/desktop/screens/failed.png) · [Reopened](reports/review12/qualification/desktop/screens/reopened.png) · [Real XTest events](reports/review12/qualification/desktop/interaction.txt)

Copy `review-multi/` to another directory. Use the candidate wheel there with the [executed notebook](reports/review12/qualification/readers/executed-review.ipynb) or the following excerpt from the verified example.

```python
import groove

saved = groove.Experiment("review-multi")
view = saved.review(row=2)
assert view["times_s"] == ["3e-07"]
bond = view["columns"][2]
print(bond["role"], bond["groups"][0]["observations"][0])
assert bond["groups"][0]["observations"][0]["counts"] == [1]
assert len(saved.review_summary(saved.review())) == 45
```

### Numerical result

Rows 2 and 4 at `3e-07` and `9e-07` s have the same values. Each line below uses **three** independent tasks. Counts, SD, SEM and Δ are in copies. The contrasts use the mean of the matching baseline cell.

| offRatekb (s⁻¹) | Seeds | Each free-site field | Mean, SD, SEM | Δ, percent | Current c–q bonds | Mean, SD, SEM | Δ, percent |
|---|---|---|---|---|---|---|---|
| Low 5 × 10⁸ | 123–125 | 2, 3, 3 | 8/3, 1/√3, 1/3 | −1/3, −100/9% | 1, 0, 0 | 1/3, 1/√3, 1/3 | +1/3, undefined |
| Baseline 10⁹ | 126–128 | 3, 3, 3 | 3, 0, 0 | 0, 0% | 0, 0, 0 | 0, 0, 0 | 0, undefined |
| High 1.5 × 10⁹ | 129–131 | 3, 3, 3 | 3, 0, 0 | 0, 0% | 0, 0, 0 | 0, 0, 0 | 0, undefined |

For both free-site fields the local slope is +1/(3 × 10⁹), and for the bonds it is −1/(3 × 10⁹), in `copies / (s^-1)`. At `0`, `6e-07` and `1.2e-06` s, every free-site value is 3 and every bond value is 0. Both dispersions, Δ and all three slopes are then zero. The percentage for bonds remains undefined at every sample because the reference mean is zero. The last row alone misses both changes.

Seed 123 gives free c and q counts of 3, 2, 3, 2, 3 and a bond count of 0, 1, 0, 1, 0. The [independent histogram](reports/review12/seed123.csv) gives 3, 1, 3, 1, 3 monomers and 0, 1, 0, 1, 0 dimers. In this model, monomers plus twice the dimers equals 3. Free c sites plus current c–q bonds also equals 3. Two cumulative associations coexist with zero final dimers. These example identities do not define a general column interpretation.

[Raw controls](reports/review12/reference/measurements.csv) · [Frozen estimates](reports/review12/reference/groups.csv) · [Bond plot](reports/review12/qualification/cli/review-multi/columns/0003/comparison.svg) · [Source map](reports/review12/qualification/cli/review-multi/sources.csv)

All 135 integer cells match both the count files and the independent table. The 45 group cells agree with the per-condition ensemble and the frozen group file at binary64 precision. Independent arithmetic uses the [predeclared bounds](MULTI_COLUMN_REVIEW_PLAN.md#frozen-numerical-oracle) for these small triples. All 15 centered slopes, units, signs, missing values and the plotted means and ±1 SEM are checked. The three fields share the same nine trajectories. Rows 2 and 4 are observations of those same trajectories. SEM measures uncertainty of the mean. Three repeats per condition cannot establish a parameter effect, statistical significance, causal interpretation or long-term equivalence.

## Evidence by decision

The [weighted register](MULTI_COLUMN_REVIEW_MATRIX.tsv) records the accepted 5 + 7 + 15 + 13 + 13 + 12 + 10 + 10 + 5 + 8 + 2 = **100/100** points. These are fixed engineering weights. Check the [job ledger](reports/review12/jobs.tsv) for the exact Git revision for each job. The installed checks cover the final product. The earlier focused checks establish the inputs, failure cases and independent oracle.

| Check | Observation and concrete evidence |
|---|---|
| A0, R1 | [384464](reports/review12/384464.log.txt), [384470](reports/review12/384470.log.txt) and [384546](reports/review12/384546.log.txt). A plan identifies headings without verified tasks. The saved study has nine verified tasks and ordered, literal roles. |
| R2, B4–B5 | [384478](reports/review12/384478.log.txt) and [384530](reports/review12/384530.log.txt) run [the instrumented reader](src/experiment/controls.rs). In one three-column review, 9 chains, 0 joins, 3 ensemble calls, 0 launches for the original 9 attempts. With 13 attempts from 382175, 9 chains, 1 join, 3 calls and 0 launches. Status was identical before and after. A replay did not replace attempt 2. A successful retry counted once. In the [continuation map](reports/review12/qualification/cli/continued-sources.csv), row 3 belongs to attempt 1 raw row 3. Attempt 2 row 1 is marked unretained. Joined row 4 uses attempt 2 raw row 2. An absent original revision stays absent. |
| R3 | [Independent checks](pbs/review12_numbers.py), [guide corrections](reports/review12/384491.log.txt), [installed CLI](reports/review12/384546.log.txt), [desktop](reports/review12/384532.log.txt) and [wheel](reports/review12/384548.log.txt). Every client uses the same estimator or its serialized output. No display values serve as comparison thresholds. |
| R4 | [384488](reports/review12/384488.log.txt), [384530](reports/review12/384530.log.txt), [384546](reports/review12/384546.log.txt). [Fifteen successful calls and 23 expected refusals](reports/review12/qualification/cli/cli-returns.jsonl). The original 346-entry inventory survived unchanged. Original compare and export stdout and all seven files match exactly, including line breaks. See [byte inventory](reports/review12/qualification/legacy.tsv). |
| R5 | [384507](reports/review12/384507.log.txt) checked cancellation. [384511](reports/review12/384511.log.txt) is the development display. [384532](reports/review12/384532.log.txt) is the Linux installation, Xvfb, X11, real XTest input and a new external Unicode path. The application had an empty executable search path. The external driver and checkers ran outside it. Each of the two 19-file exports matched its same-job CLI bytes. Reopening produced the original primary report. |
| R6 | [384513](reports/review12/384513.log.txt) was the development wheel. [384548](reports/review12/384548.log.txt) installed the actual candidate into two new offline environments. [Base](reports/review12/qualification/readers/base-packages.txt) contains the distribution and pip. Check [Python commands](reports/review12/qualification/readers/python-commands.tsv), [original notebook](reports/review12/qualification/readers/executed-experiments.ipynb) and [portable notebook](reports/review12/qualification/readers/executed-review.ipynb). The named study was moved away before portable readback. |
| Q1 | [Client identities](reports/review12/qualification/clients.tsv) and [member hashes](reports/review12/qualification/members.tsv) cover eight full and four single-row export copies across the client checks, isolated runs and scripts. The CLI created the wheel input. Python reads only. All 18 payload members per request agree byte for byte. Within a job the index also agrees. Across jobs only `analysis.job_id` and derived `index_id` differ. No source receipt or result was edited. |
| D1 | [384522](reports/review12/384522.log.txt), [384532](reports/review12/384532.log.txt), [384546](reports/review12/384546.log.txt), [384548](reports/review12/384548.log.txt) and [384549](reports/review12/384549.log.txt). Shell, X11, Python and PBS commands ran from the candidate or its matching guide. Selectors, versioned names and both full and desktop guide inventories were checked before packaging and after extraction, including the earlier [#743](https://github.com/LifeWorks/GROOVE/issues/743) failure path. |
| D2, D3 | [Manifest](reports/review12/SHA256SUMS), [artifact provenance](reports/review12/artifacts.tsv), [44 retained contracts](reports/review12/compatibility.tsv), [issue audit](ISSUE_RESOLUTION_AUDIT.tsv) and [handover](MAINTENANCE_RECOVERY.md). The eight files share one full product revision. |

### Negative and boundary checks

| Gate | What was tested | Direct proof |
|---|---|---|
| B1 | Implicit primary, explicit singleton, post hoc only, planned field last, order, distinct values and rejection of duplicate requests. | [CLI controls](pbs/review12_cli.py), [literal-column test](src/experiment/compare.rs), 384530, 384546 |
| B2 | Missing, blank, time, unknown and ambiguous headings. Conflicting selectors and repeated options fail. | [Name controls](src/experiment/review.rs), [rejection text](reports/review12/qualification/cli/rejections.txt), 384530, 384546 |
| B3 | Duplicate printed seconds require row selection. Changes to spelling, earlier samples, units, order and header are checked before the requested slice. Row 6 is rejected for a five-sample series. | [Grid controls](src/experiment/compare.rs), [Rust results](reports/review12/qualification/regression/tests.txt), 384530, 384533, 384546 |
| B4 | One real join with both endpoint records, a non-boundary repeated time, mismatched endpoint and a missing parent. | [Retained and duplicate rows](reports/review12/qualification/cli/continued-sources.csv), 384530, 384546 |
| B5 | Failed, cancelled, replayed and retried tasks, reusing one source, altered or missing data, receipt mismatch, active lease. A damaged source also fails under partial or last-row selection. | [Receipt controls](src/experiment/controls.rs), [CLI cases](pbs/review12_cli.py), 384530, 384546 |
| B6 | Partial groups of sizes 1, 2 and 0, an empty grid, incomplete data and attempts to export. The one-sample mean has no SD or SEM. No invented rows, contrasts or slopes. | [CLI receipts](reports/review12/qualification/cli/cli-returns.jsonl), [Python controls](python/tests/review.py), 384546, 384548 |
| B7 | Null percentages with a zero baseline, preserved differences, ordered and reversed spacing, sample minimum, unknown units and multiple edits. | [Slope controls](src/experiment/compare.rs), [bond CSV](reports/review12/qualification/cli/review-multi/columns/0003/summary.csv), 384533, 384546 |
| B8 | Legacy unavailable columns, one-row and post-hoc-only packages, missing index or member, wrong version, plan, directory, time and swapped file. Interrupted generation leaves no index. Existing and inside-study targets are rejected. | [Reader tests](python/tests/review.py), [interrupted output test](src/experiment/controls.rs), 384530, 384546, 384548 |
| B9 | Detached cancellation is exercised by the [reader test](studio/src/experiments/columns.rs). XTest covers rapid selection, changing studies, rejecting a broken input, refusal to write stale results and reopening. | [Event sequence](reports/review12/qualification/desktop/interaction.txt), 384507, 384532 |

## Regression, installation and limitations

One planned Linux qualification covered the frozen product, including the dedicated receipt tests at the same commit in 384530. The [44-row ledger](reports/review12/compatibility.tsv) carries forward the old evidence, conditions and criteria, with a source-impact decision and supporting jobs for each workflow. The inherited 173 points are separate from the 100-point review matrix. M09 and M10 retain their previous optional, unverified status. No new historical model matrix or performance study was run.

| PBS | Purpose and result |
|---|---|
| [384533](reports/review12/384533.log.txt) | Clean exported source, source verification, 44/44 contract register, PBS output guard, MPI selection, fmt, Clippy, documentation and offline installation. [Default suite](reports/review12/qualification/regression/tests.txt) 1,137 passed, 0 failed, 64 ignored. The 63 previous opt-in tests remain separate. The new opt-in private-study test passed explicitly in 384530. [Anchor control](reports/review12/qualification/regression/anchor.txt), two selector tests and six study tests passed. Exact continuous vs 17→39 checkpoint comparison. |
| [384532](reports/review12/384532.log.txt) | Vendored desktop source built in a fresh directory. Native bundle installation under `/tmp`, real display, model edit, simulation controls, replay, 3D, examples, offline guide and upgrade. Desktop unit suite 12 passed, 2 opt-in trajectory fixtures ignored. Interactive review uses the stored 382242 study. External application and results are preserved under `installed/`. The host XKB compose table reported unrecognized `dead_hamza` entries. They did not prevent the tested interactions. |
| [384537](reports/review12/384537.log.txt), [384534](reports/review12/384534.log.txt), [384535](reports/review12/384535.log.txt), [384536](reports/review12/384536.log.txt), [384547](reports/review12/384547.log.txt) | Serial with no MPI, Open MPI 4.1.8 and 5.0.8 with default rsmpi, explicit native and hybrid alternatives. Replay, two ranks to one, counts, histogram and CIF merge. Locked offline parallel source. Independent study installations checked Serial, Rayon with two workers, MPI 4 with two ranks and MPI 5 with two ranks × two workers against a continuous run. |
| [384539](reports/review12/384539.log.txt) | Offline Python source and installer, GPL text, wheel metadata, bare and full profiles, clean kernel. The same `cp310-abi3-manylinux_2_34_x86_64` wheel passed [five interpreter checks](reports/review12/qualification/toolchain/interpreters.jsonl) on standard CPython 3.10.4, 3.11.13, 3.12.8, 3.13.0 and 3.14.6. Scientific profiles require their own dependencies. |
| [384544](reports/review12/384544.log.txt), [384545](reports/review12/384545.log.txt) | Collected only successful same-revision builders and verified all eight digests. Separate extraction, restart with 1.1.0, local Python upgrade, data and modeling, offline installation, guides and [12 successful adapter cases](reports/review12/qualification/regression/compatibility-cases.tsv), including Qt, Tk, OVITO and PyMOL. Digest verification repeated after use. |
| [384546](reports/review12/384546.log.txt), [384548](reports/review12/384548.log.txt), [384549](reports/review12/384549.log.txt) | Real [serial prefix](reports/review12/qualification/cli/doctor.json), cleared PATH, both readers, task receipts, original and new reporting, independent kernels and the actual tutorial PBS job. The old installation is still a separate control. |

The existing solver, study, packaging, desktop and binding smoke tests use their own established short fixtures. Those jobs include actual simulations outside review. They supply **no** replacement observations for the archived experiment. The GUI controller, X server, packaging tools and reference checkers are validation tools. The installed serial reviewer needs no Python, Qt, MPI or GUI. The native desktop requires a working display and system graphics libraries.

### Dispositions

Across the [24 jobs](reports/review12/jobs.tsv), 23 exited 0. Job [384504](reports/review12/384504.log.txt) exited 101 during development. All 14 jobs at the frozen revision, including the focused 384530 control, the combined regression and the builders, concluded successfully. The separate [expected rejections](reports/review12/qualification/cli/rejections.txt) and deliberate malformed copies were kept. No second combined run was requested.

| Issue | Correction and qualification | State |
|---|---|---|
| [#753](https://github.com/LifeWorks/GROOVE/issues/753) | `838d60da` separates free sites from monomers. Jobs 384464 and 384491 check both conservation relations. | Closed on the development branch |
| [#754](https://github.com/LifeWorks/GROOVE/issues/754) | After the build failure in 384504, `9e23ffdf` resolves the saved row before arranging the export. Verified by 384507, 384511 and then the final archive in 384532. | Closed on the development branch |
| [#755](https://github.com/LifeWorks/GROOVE/issues/755) | `833b38d9` validates the destination in both writers. In 384530 the previous CLI exited 0 after creating a nested directory on a disposable copy. The fixed commands refused that location with exit 1. See also 384546. | Closed on the development branch |
| [#744](https://github.com/LifeWorks/GROOVE/issues/744) | Existing Apple Silicon numerical issue, outside the Linux review scope. No change to the default math path, reference platform or Preview policy. | Open |

### Handover

The eight local files are in `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/review12/target/pbs/384544.bcm11/packages/`. The SHA256 of [SHA256SUMS](reports/review12/SHA256SUMS) is `9082fe18716a2c079c93efc88af17a8aaeab875383a25ebbd02fceac04b5c7c0`. See the [artifact table](reports/review12/artifacts.tsv) for the exact byte counts, licenses, paths, toolchains, installation and job for every file. These are unuploaded candidates. The existing Linux installation remains unchanged.

Product `4109a8ec` is followed only by qualification reports, issue dispositions and recovery records. [The delivery inventory](reports/review12/delivery.tsv) lists the exact changed paths including its own entry. Resolve the sign-off SHA without inserting a commit's own hash into its contents. On the review branch use the commands below. The second diff must print nothing.

```bash
build=4109a8ec2c2420a5204c9c2671dd09a466578719
report=$(git log -1 --format=%H -- rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md)
printf '%s\n' "$report"
git diff --name-status "$build" "$report"
git diff --exit-code "$build" "$report" -- . ':!rust/reports/review12' \
  ':!rust/MULTI_COLUMN_REVIEW_*.md' ':!rust/MULTI_COLUMN_REVIEW_MATRIX.tsv' \
  ':!rust/PLAN.md' ':!rust/STATUS.md' ':!rust/MAINTENANCE_RECOVERY.md' \
  ':!rust/ISSUE_RESOLUTION_AUDIT.md' ':!rust/ISSUE_RESOLUTION_AUDIT.tsv'
```

There are no unresolved blockers to Linux delivery within the approved scope. Stop at this candidate. Merge, tag, release and installation changes require separate authorization.
