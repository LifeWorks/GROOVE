# Rust migration plan

## GROOVE 1.2.0 · Linux x86-64 release

[Public downloads](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0) · [Read-only review](../docs/experiment-review.md) · [Release notes](releases/v1.2.0.md) · [Distribution record](reports/release-120/)

The release integrates [the accepted branch](https://github.com/LifeWorks/GROOVE/commit/056060bc397df3fa588d53473718ec58238e0bad) and distributes all eight original products from `4109a8ec2c2420a5204c9c2671dd09a466578719`. [PBS 384544](reports/review12/384544.log.txt) assembled the files and [384545](reports/review12/384545.log.txt) verified the installed distribution. Apple Silicon remains Preview with [#744](https://github.com/LifeWorks/GROOVE/issues/744) open. The [#756 test fixture correction](reports/release-120/#hosted-release-check) passed on the original failing platform. The candidate notes below record the earlier state before release authorization.

<!-- progress -->
## Candidate history · 100/100 verified

[Candidate accepted on Linux x86-64](MULTI_COLUMN_REVIEW_ACCEPTANCE.md). All 24 PBS receipts are final. The 14 jobs on the frozen product passed. The one development failure (384504) was corrected in 9e23ffdf. Issues #753, #754 and #755 are closed. Apple Silicon stays Preview with #744 open. Stop here pending explicit maintainer authorization.

Remaining gates — none. Combined regression 1/1 complete. Frozen build `4109a8ec2c2420a5204c9c2671dd09a466578719`. No Actions, release, tag or merge.

[Scope](MULTI_COLUMN_REVIEW_PLAN.md) · [Matrix](MULTI_COLUMN_REVIEW_MATRIX.tsv) · [Evidence and inputs](reports/review12/) · [Jobs](reports/review12/jobs.tsv)
<!-- end progress -->

## GROOVE 1.1.0 · Linux x86-64 release

[Downloads](https://github.com/LifeWorks/GROOVE/releases/tag/v1.1.0) · [Notes](releases/v1.1.0.md) · [Eight artifacts](reports/experiments11/artifacts.tsv) · [PBS 383646](reports/release-110/)

The release uses the original `ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37` products qualified at `15a8e81b057f944b90cfdd9cdd6815388b1ab0b9`. The release check verified each file, the unpacked tools, the frozen plan and offline Python reader. The independent Apple Silicon integration remains a restricted Preview with no Mac files in this release. [#744](https://github.com/LifeWorks/GROOVE/issues/744) remains open. The default mathematics and checkpoint format are unchanged. Earlier candidate notes below describe the state before the release decision.

<!-- experiments11 -->
## GROOVE 1.1 · Ready for maintainer review

[Scope](EXPERIMENTS_PLAN.md) · [Matrix](EXPERIMENTS_MATRIX.tsv) · [Working records](reports/experiments11/)

**Stop at the unpublished candidate.** [Final report](EXPERIMENTS_ACCEPTANCE.md) · [Installed workflow](reports/experiments11/qualification/) · [44 retained contracts](reports/experiments11/compatibility.tsv) · [43 terminal jobs](reports/experiments11/jobs.tsv) · [Eight files](reports/experiments11/artifacts.tsv) · [SHA256SUMS](reports/experiments11/SHA256SUMS)

The 16 decisions comprise one audit, E1–E6, C1–C3, Q1–Q3 and D1–D3. The only integrated regression ran in PBS 382208 on 2c41dd50205d7f66e973a9295e2f90760b69b0f3. Build ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37 corrected only the guide and preflight after #743. PBS 382231–382237, 382242, 382247 and 382251–382253 qualified the corrected set. Evidence commit 4961ac9c8377aa5c669618a122e82094a41a62d6 precedes this final reporting commit. Resolve the reporting SHA with git log -1 --format=%H -- rust/EXPERIMENTS_ACCEPTANCE.md. No further development, validation or scheduler action is pending. No performance round or new platform build. No GitHub Actions runs on this branch. Issues #735–743 were resolved before merge or release. The separate laptop work stays independent. Await explicit publication and merge authorization.
<!-- end experiments11 -->

<!-- stable10 -->
## GROOVE 1.0.0 · Stable Integrated Scientific Simulation Platform

[Release plan](STABLE_RELEASE_PLAN.md) · [Job ledger](reports/stable10/jobs/index.tsv)

The maintainer approved the fast-forward of `main` from `v0.9.0` through `feature/stable-platform`, the annotated `v1.0.0` tag and the [GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0). [PBS 382045](reports/release-100/) verified the [release instructions](https://github.com/LifeWorks/GROOVE/commit/61627bc4b625f7e94664e3529f1fb02973629fc4), 15 named assets, serial restart, installed desktop, first project in Bash and Fish and the offline Python installation. The [release notes](releases/v1.0.0.md) link to the two manifests. No registry distribution is part of this release.

[Acceptance report](STABLE_RELEASE_ACCEPTANCE.md) · [Installed example](reports/stable10/delivery/) · [Platform limits](reports/stable10/platforms/) · [Six results](reports/stable10/tasks.tsv)

The [qualified revision](https://github.com/LifeWorks/GROOVE/commit/e1dc77c73f99bf0f37f55824c86ce49d2b993fa3) preserves program build `1820bcf9a368aedaa2b65562fa4afd32ddc14c53`. Six scoped gates total 100/100 engineering points. [381950](reports/stable10/jobs/381950.log.txt) reconciled the 44 inherited workflows, 173 historical points, 1,130 passing tests and 63 original ignores. [381813](reports/stable10/jobs/381813.log.txt) matched the 20-million-iteration continuous and upgraded controls, including all 40,001 samples. The [single regression](reports/stable10/regression/) continued after two tooling failures. #726–733 are closed. [381998](reports/stable10/jobs/381998.log.txt) matched 732 GitHub records with no open delivery blocker. No performance study was added.

Linux x86-64 is the full desktop target. [Actions 52889875456](https://github.com/LifeWorks/GROOVE/actions/runs/52889875456/attempts/2) retained three hosted builds. Apple Silicon received no runner on either attempt and the run concluded with a failure. Keep that platform unqualified. Windows and Linux ARM64 remain unsigned previews. [Windows recovery](reports/stable10/windows/) verified the original ZIP and provenance. [382003](reports/stable10/jobs/382003.log.txt) and [382004](reports/stable10/jobs/382004.log.txt) verified 11 primary files and two previews. Preserve both groups separately.
<!-- end stable10 -->

<!-- modeling09 -->
## GROOVE v0.9.0 · Modeling Independence

The maintainer approved the fast-forward of `main` from `v0.8.0` through `feature/modeling-independence` and the [GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0). Resolve the annotated tag `v0.9.0` for the release commit. [PBS 381450](reports/release-090/) checked [the published instructions](https://github.com/LifeWorks/GROOVE/commit/ace5e14fc4a7eb328b3cb237b0e2f11d05a56c05), both inventories and the installed CLI, desktop and Python workflow. The [release notes](releases/v0.9.0.md) link to the two separate checksum files.

[Acceptance report](MODELING_INDEPENDENCE_FINAL_ACCEPTANCE_REPORT.md) · [Six work items](reports/studio09/tasks.tsv) · [Real application walkthrough](reports/studio09/delivery/) · [Platform evidence](reports/studio09/platforms/) · [Job ledger](reports/studio09/jobs/index.tsv).

All six [planned items](MODELING_INDEPENDENCE_PLAN.md) are accounted for (100/100 engineering points). Frozen product `1a198898c21f0072fab608300b949dd09aff6cab`, handoff tools `6d21bca0ceb14db41f8eb983abb8d39ca5bba2cb`. The new Rust model snapshot, CLI, Python view and native editor round-trip the same input. The installed `groove studio` prefers the native application. `groove gui` retains Qt. The original provider is still needed for the full behavior of 12 public names, with read-only System records now available independently.

[379516](reports/studio09/jobs/379516.log.txt) matched 23 files and retained the 0.8.0 restart. [379521](reports/studio09/jobs/379521.log.txt) was the sole combined regression. [379536](reports/studio09/jobs/379536.log.txt) and [379537](reports/studio09/jobs/379537.log.txt) passed installed integration and parallel studies. [379542](reports/studio09/jobs/379542.log.txt) reconciled 1,129 passes, 63 unchanged ignores, 44 inherited contracts and 26 screenshots. [379816](reports/studio09/jobs/379816.log.txt) verified [11 primary files](reports/studio09/delivery/inventory.tsv) and [two separate previews](reports/studio09/delivery/previews.tsv).

Linux x86-64 has interactive desktop acceptance. The four base wheels cover that system, Linux ARM64, Windows x86-64 and Intel macOS. [Actions 52800430286](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286/attempts/2) finished with three successful hosted jobs, one skipped alternative and [no Apple Silicon runner](reports/studio09/platforms/job-163474161123-annotations.json). The aggregate run is marked failed. Neither an Apple Silicon build nor an Apple desktop ZIP is offered. The one allowed recovery attempt is exhausted. Preserve this disposition.

[PBS 379818](reports/studio09/jobs/379818.log.txt) checked the report at [`5b8e5fcf`](https://github.com/LifeWorks/GROOVE/commit/5b8e5fcf5397966be8bb34d4d5b508d564d7f041). All 274 local references resolved. Both inventories matched the original handoff. The product source remained at `1a198898`.

The eleven primary files and two desktop previews retain their tested bytes. No package registry upload or new development cycle is part of this release.
<!-- end modeling09 -->

<!-- native08 -->
## GROOVE v0.8.0 · GitHub release

The maintainer approved the fast-forward of `main` from `v0.7.0` to `feature/native-3d` and the [v0.8.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0). The annotated tag identifies the release commit. The [acceptance record](NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md) covers the six planned tasks. [PBS 379440](reports/release-080/) verified the release files, offline installation and the [3D example](../docs/studio-trajectory.md).

The [seven archives and four wheels](reports/studio08/delivery/inventory.tsv) are unchanged from [PBS 379282](reports/studio08/jobs/379282.log.txt). Program build `82a8ae85d59492c76e10b37d047ba4780408b8bd`. The Python source and installer include [one test correction](reports/studio08/qt/) at `2e5bdaeee8398a691696cd754db54b2b15bbf08f`. The [download manifest](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/SHA256SUMS) matches the [accepted file](reports/studio08/delivery/SHA256SUMS).

Linux x86-64 users can launch `bin/groove-studio` or `groove studio --native`. Qt remains the default for `groove studio` and `groove gui`. Tk, Python, the solver, MPI defaults and optional ioNERDSS integration are preserved. No PyPI upload or next-version work is part of this release.
<!-- end native08 -->

## GROOVE v0.7.0 · GitHub release

The maintainer approved the fast-forward of `main` from `v0.6.0` to
`feature/native-studio` and the [v0.7.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.7.0).
The annotated tag identifies the complete release commit. The
[seven archives and four wheels](reports/studio07/handoff/inventory.tsv)
are unchanged from build `9a1c17c726b7d7aeab192ebf62292dd839124ef9`.
[Release checks](reports/release-070/) include the final
[installation guides](https://github.com/LifeWorks/GROOVE/commit/e55bcb5a41730d268026343eacb51779f18e2822),
[PBS 379215](reports/release-070/379215.log.txt) and the
[manifest](reports/studio07/handoff/SHA256SUMS).

[Decision B](GUI_DEFAULT_DECISION.md) stands. Linux x86-64 users can
launch `bin/groove-studio` or `groove studio --native`. The existing Qt
default, Tk option, Python compatibility layer and MPI defaults remain.
[All 29 operations and 44 retained workflows](NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md)
are accepted. No further development, package registry upload or GUI
default change is scheduled for this release.

## Historical v0.7.0 candidate record

The release decision above supersedes the publication hold below.

Work only on `feature/native-studio` at `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio07`.
Base `v0.6.0` (06935ab1). Last commit before this record `8cc87edcad486fe263786a238f20cba52ba7808e`.
Resolve the current checkpoint with `git rev-parse HEAD`.
Verified engineering weight **100/100** in the
[ledger](NATIVE_STUDIO_REMAINING_WORK.md). Keep the frozen
[plan](NATIVE_STUDIO_PLAN.md), [matrix](NATIVE_STUDIO_FEATURE_MATRIX.tsv)
and [acceptance requirements](NATIVE_STUDIO_DEFINITION_OF_DONE.md).

Candidate [9a1c17c7](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9) passed all [29 operations](NATIVE_STUDIO_FEATURE_MATRIX.tsv), [A–H](NATIVE_STUDIO_WORKFLOW_REPORT.md), [44 earlier workflows](reports/studio07/delivery/contracts.tsv) and the [joint regression](NATIVE_STUDIO_REGRESSION_REPORT.md). [Actual screenshots, actions and files](reports/studio07/delivery/desktop/) cover an installed local study. [Decision B](GUI_DEFAULT_DECISION.md) recommends the native Linux application, preserving the current launchers.

**Stop at the candidate.** [The final report](NATIVE_STUDIO_FINAL_ACCEPTANCE_REPORT.md) and [release checklist](NATIVE_STUDIO_RELEASE_CHECKLIST.md) at [8cc87edcad486fe263786a238f20cba52ba7808e](https://github.com/LifeWorks/GROOVE/commit/8cc87edcad486fe263786a238f20cba52ba7808e) are complete. [PBS 378878](reports/studio07/jobs/378878.log.txt) reconciled all stages, 64 pages with 1,346 references, all 180 timing samples and the eleven staged files. Only this receipt and recovery notes follow the reviewed report. No required work remains. Wait for the maintainer to decide the GUI default, merge and publication separately.

* PBS — [Scheduler records and logs](reports/studio07/jobs.tsv) cover the [Linux jobs](reports/studio07/delivery/). No active 0.7 workload. 378839 and 378842 never started on n050, 378844 and 378845 passed on other hosts. [378876](reports/studio07/jobs/378876.log.txt) verified the [eleven files](reports/studio07/handoff/inventory.tsv) under `target/pbs/378876.bcm11/packages/` and [manifest](reports/studio07/handoff/SHA256SUMS).
* Hosted builds — [Actions 52628302765](reports/studio07/platforms/) completed with a failed aggregate. The three successful hosted wheels qualified. Both Apple Silicon attempts lacked a runner. No further requests. Windows required a newer OpenGL context. Intel Mac displayed a frame. ARM Linux displayed in 52629984455. Originals in target/verify07/platform-final-52628302765/.
* Issues — [All 21 branch issues](reports/studio07/issues/resolved.tsv) #686–706 verified on the feature branch, pushed and closed. [378863](reports/studio07/jobs/378863.log.txt) checked 705 records. All 21 remaining open issues are historical. No delivery blocker.
* Performance — One full comparison of six workloads (limit two), no dedicated optimizations (limit three). [Paired observations](reports/studio07/performance/) 378814 and 378820, plus [the affected chart](reports/studio07/reversals/) 378825 and 378828. Warm-up 378811 retained. Stop here.

Maintain all 44 contracts. Keep Qt default and Tk, Python and the MPI
routes available. Preserve all worktrees and prior jobs. No merge, tag,
publication, default change or next phase beyond this candidate.

<!-- end native07 -->

## GROOVE v0.6.0 · GitHub release

The maintainer approved fast-forwarding `main` from v0.5.0 to the tip of
`feature/studio-independence` and creating the annotated
[v0.6.0 release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.6.0).
[Release checks](reports/release-060/) cover the
[eleven files](reports/studio06/handoff/inventory.tsv) and
[SHA256SUMS](reports/studio06/handoff/SHA256SUMS).
The product build is `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`.
The tag also contains documentation and verification records.
The [accepted scope](STUDIO_FINAL_ACCEPTANCE_REPORT.md) is closed.
Apple Silicon remains unverified. The four other base wheels have
installed tests. M09 and M10 retain their earlier status.

No registry upload, further benchmark, backend change or next-version work is scheduled.

The entries below record earlier checkpoints.

## 0.6.0 · Candidate ready for maintainer review

[Final report](STUDIO_FINAL_ACCEPTANCE_REPORT.md) at `fac228778be434bf5c0164347c99c40c20fd4a9d`. Frozen build `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. All [100 estimated points](STUDIO_REMAINING_WORK.md) and [44 earlier contracts](reports/studio06/delivery/contracts.tsv) have supporting evidence. [The inventory](reports/studio06/handoff/inventory.tsv) has 11 private files verified in PBS 378663.

Stop here. No active development task remains for this candidate. Await the maintainer’s decision about merging and publishing. No additional build, hosted retry, performance trial or next-version development is scheduled.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Verified package inventory

[PBS 378663](reports/studio06/handoff/) verified all 11 candidate files, 128,646,946 bytes, at `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. [Five target decisions](PLATFORM_SUPPORT_MATRIX.md) retain four qualified platforms. No unverified Mac arm64 artifact is included.

S10 brings the validated weight to 94/100. Complete S11 and stop at the decision gate. Do not rebuild the candidate or retry the hosted run.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Installed candidate verified on Kodiak

Product revision `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`, [Linux readback](reports/studio06/delivery/), [44 historical contracts](reports/studio06/delivery/contracts.tsv), [hosted wheel records](reports/studio06/platform-final/) and [live issue review](reports/studio06/issue-check/). The 0.5.0-to-0.6.0 checkpoint and joined count table matched uninterrupted operation.

Finish the current native run, then run [the local collector](pbs/studio_candidates.pbs) once with the frozen product SHA. Keep the candidate private. Finish S10 and S11 after verifying the combined inventory.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Native platform qualification

[S05](PLATFORM_SUPPORT_MATRIX.md) has four installed pilot hosts and one documented service limitation. [Offline viewer](reports/studio06/viewer-package/), [Linux release wheel](reports/studio06/wheel-package/) and [upgrade](reports/studio06/upgrade/) rehearsals passed. Total verified weight is 84/100.

Freeze the product for S10. Build and exercise the archives once. Include only wheels with installed tests at the frozen revision. S11 needs actual candidate records and an issue review.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Paired installations and active guides

[S09](STUDIO_PERFORMANCE_REPORT.md) passes. PBS 378582 retained 112 trials in one comparison. Desktop dependency count fell to 16 and movie to two. Saved tables match the control and directory summary. The work register is 72/100 with S05 remaining in qualification.

S10 and S11 are preparing the same-commit freeze. [378584](reports/studio06/guides/) reproduced #678 in the original 0.5.0 archive. Require verified readback of the actual candidates before closing it.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Desktop choice and diagnostics

S07 and S08 bring accepted work to 66/100. [Desktop evidence](reports/studio06/desktop/), [Rust explorer](reports/studio06/native/) and [doctor](reports/studio06/doctor/) use isolated jobs. #681 and #682 closed after verification on this branch. [Scope](STUDIO_GUI_DECISION.md) retains Qt, Tk and the native results preview. The independent operation count is 27/36.

Complete S05 as native hosts permit, run S09 with the six frozen families and fix #678 before the package freeze. No changes to main or release metadata on the server.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Static migration

S06 passes on [13 tagged notebooks and the paired examples](reports/studio06/migration/). Project conversion writes only new files. The [Windows pilot](reports/studio06/windows/) passed after #681. The accepted weight is 48/100 with S05 in progress.

Continue S07 and the single egui prototype. Keep tracking the two macOS jobs for S05. The Windows-only retry succeeded. The initial run retains a Windows failure. #678 still requires installed archive review.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Independent installations

S04 passes at 32/100. [Installed environments](reports/studio06/profiles/) exercise model edits, explicit replicas, continuation, plots and a real notebook kernel. The compatible full install preserves the 16 original exports. [Package counts](PYTHON_DEPENDENCY_REPORT.md) and [independent operations](STUDIO_INDEPENDENCE_REPORT.md) use separate denominators.

Next, qualify native platforms in S05, then continue the static migration assistant in S06.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Independent movies and exchange

S02 and S03 reached 26/100 including the baseline. [Independent media](reports/studio06/media/) require two and 31 third-party wheels respectively, down from 52 and 64. Four of 16 original names now have independent paths. Twelve require compatibility.

Test S04 and S05, then S06. The native egui feasibility study counts as the fourth project under S07. [#678](https://github.com/LifeWorks/GROOVE/issues/678) remains open.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## 0.6.0 · Dependency freeze

The [release audit](STUDIO_DEPENDENCY_AUDIT.md) and PBS 378506 established 24 independent operations out of 36, two independent public names out of 16 and nine installation profiles. S01 is complete at 8/100 new points.

Next implement S02 and S03 and retain the optional provider identities.

[Fixed scope](STUDIO_INDEPENDENCE_PLAN.md) · [Work register](STUDIO_REMAINING_WORK.md)

## v0.5.0 · GROOVE Studio

The maintainer approved [v0.5.0](releases/v0.5.0.md) for merge into
`main` and publication on GitHub. Keep the six [verified files](reports/io05/delivery/artifacts.tsv)
and the existing public interfaces. [PBS 378503](reports/release-050/)
covered the release instructions. This concludes the milestone. The
entries below are historical. No follow-on development is scheduled.

## 0.5.0 · Acceptance complete

All [44 required workflows](IONERDSS_FEATURE_MATRIX.tsv) passed, including 13 with external providers. [The report](IONERDSS_FINAL_ACCEPTANCE_REPORT.md) identifies the two specialist H rows and one excluded group. Preserve build `0e86fd99` and [its six files](reports/io05/delivery/artifacts.tsv). The fixed comparison ended after two rounds and one adapter change. No integrated rerun, new performance study, default branch change, tag, public upload or next-version work is scheduled. Wait for explicit maintainer authorization. Entries below are prior checkpoints.

## 0.5.0 · Installed candidates

The [installed set](reports/io05/delivery/) at 0e86fd99 passed P04 and P05 with no open blocking issue. Close P08 only after checking the scope, final report, executable examples and ledger. No further benchmark or integrated run is scheduled.

## 0.5.0 · Candidate scope freeze

Freeze the candidate after staging the local readback scripts. Run one integrated regression at this revision. Preserve each build log, read back the six artifacts, check the issue ledger and attach the evidence to P04, P05 and P08. No additional performance rounds, tag, merge or release.

## 0.5.0 · P06 completed

P06 ends with [the two measured rounds](IONERDSS_PERFORMANCE_REPORT.md) and one optimized adapter. Prepare and verify the offline bundles (P04 and P05), user examples and the integrated candidate (P08). Do not run an additional timing round.

## 0.5.0 · Saved directory acceptance

The [complete-directory check](reports/io05/schedules/) restores A09. Preserve both focused tests in the candidate. Finish P06 with two rounds at most, then P04, P05 and P08.

## 0.5.0 · Interactive acceptance

V07 passed in real event loops at 582c639a. Keep the reference controls and corrected labels. P06 will compare identical saved data and shared algorithms. P04 and P05 exercise separate installed artifacts. P08 needs a single integrated candidate run and the final report.

## 0.5.0 · Trajectory playback and exchange

V04–V06 use the installed adapters. Keep [rendered outputs and readback checks](reports/io05/visuals/README.md) with the original failures. Complete the interactive editor, run management, playback and data-bound plots in V07 before the finite timing and distribution gates.

## 0.5.0 · Model files

The [model guide](../docs/modeling.md) identifies the archive reader and explicit unsupported center-only input. M04–M08 remain externally provided. Close V04–V07 with actual outputs before timing, installation and release gates.

## 0.5.0 · Numerical workflows

N01–N03 passed with the pinned scientific package, a native event history and direct analytic checks. Keep their external dependency explicit. Complete M04–M08, including the two system reader discrepancies.

## 0.5.0 · Notebook

P03 verified in a private Jupyter kernel. Complete the three optional numerical checks, including the independent reference failures on the default single and repeat paths and the zero-total case.

## 0.5.0 · CLI and Python boundary

P01, P02 and V02 passed the [dual-shell run](reports/io05/cli/README.md) and
[installed import test](reports/io05/python-api/README.md). The [viewer
environments](reports/io05/viewers/README.md) are ready for separate render
checks. Continue with notebooks and the distinct E contracts.

## 0.5.0 · Independent runs

The [batch and lifecycle checks](reports/io05/batch/README.md) complete the first native integration stage. Next finish command routing and native plotting. Scientific objects, ODE and the optional visual stack still require their own results.

## 0.5.0 · Workspace editing

The [validated editor](reports/io05/workspace/README.md) handles model inspection, scoped edits, states and explicit boundary changes. Follow with the replica and restart checks X03–X07, including a live PBS lifecycle.

## 0.5.0 · Analysis interfaces

The [shared analysis layer](reports/io05/analysis/README.md) covers A08–A11 and V01. Next implement M02 and M03 with the [boundary control](reports/io05/geometry-ref/README.md), then X03–X07. Keep full installation, interactive notebook use and the final candidate distinct from the current wheel tests.

## 0.5.0 · Integration architecture

[Execution and data](ARCHITECTURE.md), [interface contracts](IONERDSS_ARCHITECTURE.md)
and [optional dependencies](DEPENDENCY_STRATEGY.md) are defined. The
[probe](reports/io05/environment/README.md) establishes the build route.
The next implementation exposes the native reader to both user interfaces.

## 0.5.0 · Integrated modeling, simulation and analysis

Follow the [frozen integration plan](IONERDSS_MIGRATION_PLAN.md),
[scope and evidence](IONERDSS_FEATURE_AUDIT.md) and [remaining contracts](IONERDSS_REMAINING_WORK.md).
Use the [release criteria](IONERDSS_DEFINITION_OF_DONE.md). The next
implementation joins analysis with the CLI and Python, then workspace
editing and replica management including [#654](https://github.com/LifeWorks/GROOVE/issues/654).
Keep the independent simulation engine, command aliases and parallel adapters.
Only `feature/ionerdss` is authorized for delivery.

## ioNERDSS numerical analysis

[First milestone](IONERDSS.md) completed on `feature/ionerdss` from
v0.4.1. [Tests and comparisons](reports/ionerdss/README.md) cover native
transition statistics, recorded lifetimes, filtered histogram sizes and
the optional ioNERDSS 2.2.5 launch and analysis path. [#652](https://github.com/LifeWorks/GROOVE/issues/652)
and [#653](https://github.com/LifeWorks/GROOVE/issues/653) are closed.
The [workflow inventory](IONERDSS.md#scope-by-public-entry-point) separates
the remaining upstream capabilities from this milestone. No change to
the solver, Python package, stable executables or MPI defaults is required.

## 0.4.1 release

The [release checks](reports/release-041/README.md) cover the serial,
Open MPI 4, Open MPI 5 and offline source packages, the twelve command
names, and a v0.4.0 to v0.4.1 restart. Use the [release notes](releases/v0.4.1.md)
and compare the published archives with the [manifest](reports/release-041/SHA256SUMS).
The solver, MPI defaults and checkpoint contracts remain unchanged.
Keep any future ioNERDSS migration separate from this release.

## Post-0.4.0 user workflow

Completed on `feature/research-workflow` after the [documentation update](../docs/README.md)
at `c605c742`. The [evidence and exit codes](reports/workflow/README.md)
identify the exact revisions and the test and package corrections.

1. [Command help and version queries](README.md#quick-start) and actionable
   output path errors passed on current and historical names in PBS 377709.
2. The optional [installation and study driver](../docs/studies.md) passed
   against all three published CPU packages in 377713. The development
   Open MPI 5 package from `2a53c27743e3` passed 377715 and 377718.
3. [Separate PBS submissions](../docs/studies.md#submit-separate-pbs-jobs)
   in 377719 and 377720 preserved the inputs and seed. Verification in
   377721 matched both checkpoints and the uninterrupted count table.
4. [Packaged guides](reports/workflow/README.md#packaged-guides) at
   `a969d4aa13df` passed the CPU archive checks in 377735 and 377740.
   377739 verified reading the existing study after the update.

The preview is limited to single-host deterministic studies. The v0.4.0
release, runner defaults, simulation behavior and file formats are unchanged.
The maintainer authorized merging and releasing this increment as 0.4.1.

## 0.4.0 · Released on 28 December 2026

The maintainer selected `groove`, rsmpi and Open MPI 5 as the defaults for new MPI installations. [PBS 377356](reports/9ahb/README.md) verified the [current 9d047caa4739 archives](reports/9aha/README.md), including the Open MPI 4 build, direct fallbacks, old command names and separate serial runner. The [command checks](reports/9agz/README.md), [compatibility review](reports/9ahb/377352.log.txt) and [issue register](ISSUE_RESOLUTION_AUDIT.md) close the added work.

The performance measurements and the original B recommendation stay on record. This [explicit choice](MPI_BACKEND_DECISION.md) leaves provider selection independent. The maintainer approved the merge of `feature/parallel-performance` into `main` and publication of [v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0). See the [release notes](releases/v0.4.0.md) and [final readback](reports/9ahb/README.md). This closes the release scope. No further optimization or MPI retirement is scheduled. Entries below are historical.

## 0.4.0 · First candidate review

[377325](reports/9agy/README.md) reproduced the combined evidence for [8031d65bfe19](https://github.com/LifeWorks/GROOVE/commit/8031d65bfe19c26cb4f5c0113f0c8ca4456de72b). Read the [performance outcome](PERFORMANCE_OPTIMIZATION_REPORT.md), [verified files](reports/9agx/README.md) and [B decision](MPI_BACKEND_DECISION.md). One comparison campaign and one integrated regression are complete. No work remains in this bounded plan. Stop at `feature/parallel-performance`. The maintainer decides on release and merge. The first candidate kept the previous defaults and both MPI adapters. See the [conditional roadmap](MPI_BACKEND_MIGRATION_PLAN.md). The earlier entries below record past checkpoints.

## 0.4.0 · Measurement freeze

The [one comparison](reports/9agv/README.md) completed all 85 layouts. The [strong and weak scaling analysis](PARALLEL_SCALING_REPORT.md) retains the loss of relative efficiency and the slower hybrid layouts. Freeze the build from this point and complete the single [packaging and deployment workflow](reports/9agx/README.md). Run the [combined readback](pbs/perf_receipt.pbs) against the archived measurements and installed binaries. Leave release and merge decisions to the maintainer.

## 0.4.0 · Deployment gates

Keep the four planned archives. Ship optional rsmpi in the offline source with its locked dependencies. Use [fresh prefixes on three MPI installations](RSMPI_INSTALLATION.md), a relocated runner pair, a Bash-to-Fish restart and the [two-host example evidence](reports/9agx/README.md). Compare the build cost for the two executables within each Open MPI job. These checks share the frozen solver and require no new performance sweep.

## 0.4.0 · Frozen solver

[Three independent checks](reports/9agt/README.md) retained each change. The [frozen source and three builds](reports/9agu/README.md) are shared across the remaining performance and parity work. Complete the [single measurement plan](pbs/perf_plan.py), then report the backend decision and scaling data. Verify the release archives, deployment, compatibility and one integrated regression. No more optimization directions are planned.

## 0.4.0 · Parallel performance and MPI backend evaluation

Follow the [bounded plan](PARALLEL_OPTIMIZATION_PLAN.md). The [deployment check](reports/9agr/README.md) records the original UCX warning and the verified per-implementation paths. The separate optional rsmpi evaluation shares the same benchmarks and allocations.

## Open MPI compatibility · 0.3.1 release on main, 2026-12-28 UTC

Work on `feature/openmpi5` started from the [published 0.3.0](releases/v0.3.0.md). The [environment audit](reports/9agl/README.md), [builds and P11 statistics](reports/9agm/README.md), [cross-version checks](reports/9agn/README.md), [measurements](MPI_BENCHMARK_REPORT.md), [maggard diagnostic](reports/9agp/README.md) and [package acceptance](reports/9agq/README.md) are complete. The [release](releases/v0.3.1.md) is built from `87ceb397f9e5754ccc2fbaf519a85d7d76ee469e`. Keep Open MPI 4.1.8 as the Kodiak default with 5.0.8 available. See [the deployment guide](MPI_COMPATIBILITY.md) for the specific host limitation in [#641](https://github.com/LifeWorks/GROOVE/issues/641). The maintainer authorized the fast-forward merge, annotated tag and [publication of the verified archives](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1).

## GROOVE 0.3.0 · Release on main, 2026-12-28 UTC

The owner approved merging the optimized CPU solver and publishing [v0.3.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0). [Build 666a5f32](https://github.com/LifeWorks/GROOVE/commit/666a5f326b9992c4dff231b829eb34122cac1f21) packages the [validated solver](reports/9agi/README.md). All [five release jobs](reports/9agk/README.md) passed. The serial package reproduced the 42 files from the [single-core comparison](reports/9agj/README.md). [Model support](FEATURE_PARITY_AUDIT.md) and the [1.4 profile](UPSTREAM_COMPATIBILITY.md) retain their documented scope. This closes the CPU work. No further optimization is scheduled.

The sections below record previous decisions at the time each version was tested.

## CPU optimization from 8fb33ad5 · closed on rust-rewrite

The [frozen solver 2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1) closes this round. Ten changes passed paired comparisons. [One trial](reports/9afq/README.md) was reverted because the planar case slowed down. The two build failures [#638](reports/9afn/README.md) and [#639](reports/9afr/README.md) have verified fixes. The [issue ledger](ISSUE_RESOLUTION_AUDIT.md) records their closure.

| Objective | Evidence |
|---|---|
| Reduce time spent on catalyst reactions | [Starting profile](reports/9afk/README.md), [intermediate profile](reports/9afu/README.md) and [trial results](reports/9agj/README.md#individual-changes). The four-program comparison measured 6.5510 s at the start and 4.5495 s at the end, a 30.55% reduction. The final median was within 0.86% of optimized C++. |
| Preserve scientific and execution behavior | [Seven PBS jobs](reports/9agi/README.md) passed 1,075 default tests, 63 extended tests, 16 optional search tests, 13 compatibility groups, numerical controls, restart and parallel checks. |
| Compare with the released and upstream builds | [377057](reports/9agj/README.md) rotated four programs on a single core and verified all 630 Rust file comparisons against the 42 original digests. |

Development stops at this measurement. No additional tuning or repeat run is scheduled. The results apply to the three recorded CPU workloads. The default branch and [v0.2.0](releases/v0.2.0.md) are unchanged.

## Contact search and catalyst probability · verified on rust-rewrite

The [frozen revision e77683dd](https://github.com/LifeWorks/GROOVE/commit/e77683dd06d4b61d26679fd2dbddddfe0cada682) completes this follow-up from [d9d617fb](https://github.com/LifeWorks/GROOVE/commit/d9d617fb8c992ce424a3c7ce5719beea11ce0128). The published [v0.2.0](releases/v0.2.0.md) packages and default branch remain unchanged.

| Objective | Evidence |
|---|---|
| Reduce the measured costs of catalyst encounters and spherical motion | [376811](reports/9aew/README.md) identified the main costs. The [seven retained changes](reports/9afj/README.md#retained-changes) preserve all 42 reference outputs. Two indexing experiments, [376814](reports/9aex/README.md) and [376853](reports/9aff/README.md), increased all three elapsed medians and are excluded. |
| Verify numerical behavior, continuation and parallel output together | [376862–376868](reports/9afi/README.md) preserved the 1,058 preceding passes, added nine tests, ran all 63 extended cases and passed 13 compatibility groups. P11 reproduced the original 8,192 rows at each rank count. All 40 rsmpi collective records were verified directly from rank logs. |
| Compare the retained build directly against the starting, released and upstream programs | [376869](reports/9afj/README.md) completed 60 runs with 630 Rust file checks. Compared with the preceding solver, median elapsed times fell 0.73% for planar, 16.19% for sphere and 19.10% for catalyst. The planar ranges overlap. The catalyst took 1.425 times as long as optimized C++ on this host. |

This closes the planned work on the three fixed models. Keep the [offline checks](TESTING.md#development-checks-after-020) and the [remaining limitations](REMAINING_WORK.md) for later changes to these paths.

## Catalyst follow-up · completed on rust-rewrite

[Development solver dcbc1e3f](https://github.com/LifeWorks/GROOVE/commit/dcbc1e3f59550130d8e1c85190c8021e0f190085) completed the performance work started at [734566d3](https://github.com/LifeWorks/GROOVE/commit/734566d319de80daf72be61a80099e79661b5ad7). The published [v0.2.0](releases/v0.2.0.md) and default branch remain unchanged. Earlier measurements below describe their own revisions.

| Objective | Evidence |
|---|---|
| Reduce the largest costs in the [376472 profile](reports/9aem/README.md) | Paired checks covered [site search](reports/9aen/README.md), [probability evaluation](reports/9aeo/README.md), [selection](reports/9aep/README.md), [monomer motion](reports/9aeq/README.md), [dense ordering](reports/9aer/README.md) and [point ordering](reports/9aes/README.md). Every comparison reproduced the same 42 file digests. |
| Verify the retained solver on the existing scope | [376509–376515](reports/9aet/README.md) preserved all previous default passes, added four and passed the 63 extended tests. All 13 compatibility groups, numerical controls, native and imported restarts, parallel output and P11 checks passed. The original combined profile in 376513 was incomplete. [#637](reports/9aev/README.md) was fixed in the PBS driver and verified in 376517 and 376518 with the same solver. |
| Compare the starting, released, optimized and upstream builds directly | [376516](reports/9aeu/README.md) completed 60 runs with 630 Rust file matches. The catalyst median fell 22.97% and the sphere median fell 8.78% from the starting revision. The planar median rose 0.57% with overlapping ranges. Relative to optimized C++ 1.4, the three medians were 1.867×, 1.097× and 0.971× respectively. |

Keep the three fixed workloads and the [offline replay](TESTING.md#development-checks-after-020) for future edits to these paths. The [remaining work](REMAINING_WORK.md) records the performance differences and conditions for reopening historical investigations. No additional model or seed sweep is scheduled.

## After 0.2.0 · CPU and extended test milestone complete

The tested development revision is [c5f7c18a](https://github.com/LifeWorks/GROOVE/commit/c5f7c18af13e46d4746848a86eda50d43c53bbb5) on `rust-rewrite`. It retains the solver from [186746de](reports/9aei/README.md), the wider assembly test filter and the three-program measurement driver. The [rate-cache experiment](reports/9aej/README.md) is excluded. The published [v0.2.0](releases/v0.2.0.md) packages are unchanged.

| Objective | Completion evidence |
|---|---|
| Account for every skipped test in the [released suite](reports/9adx/tests.log.txt) | [376427](reports/9aea/README.md) and [376463](reports/9aek/376463.results.tsv) passed the identical 63 named cases on release and development. [376462](reports/9aek/376462.tests.log.txt) preserved all 1,046 default passes and added eight. |
| Reduce repeated work in contact search, motion and probability calculations without changing outputs | Six changes retained. [376469](reports/9ael/README.md) compared v0.2.0, development and optimized upstream 1.4 on one core. The three elapsed medians fell 44.30%, 22.33% and 28.13% from v0.2.0. All 336 Rust file comparisons passed. |
| Verify the affected numerical, serial and parallel paths on one revision | [Seven PBS jobs](reports/9aek/README.md) passed installation, native continuation, all 13 compatibility groups, independent numerical controls, optional point search, rsmpi and the [P11 rotation protocol](reports/9fb/protocol.md). The [four historical validation records](reports/9aeg/README.md) remain open with their original outcomes intact. |

Keep these finite controls for changes that affect the same paths. No additional model sweep is scheduled. See [remaining work](REMAINING_WORK.md) for the measured catalyst gap and criteria for reopening historical investigations. Use the [recovery guide](MAINTENANCE_RECOVERY.md) to verify the evidence without cluster access.

## 0.2.0 · Release on main, 2026-12-27 UTC

The [finite review](UPSTREAM_TRACKING.tsv) and the checks in “Freeze and
verify” below are complete. [Functional and numerical checks](reports/9adw/README.md),
[installation and three packages](reports/9adx/README.md) and the
[corrected single-core comparison](reports/9adz/README.md) all refer to
the tested solver at `eccdb633`. The [acceptance report](FINAL_ACCEPTANCE_REPORT.md)
records limitations. There are [no open delivery gates](ISSUE_RESOLUTION_AUDIT.md).

Use the [#636 review check](reports/maintenance/register-020.md) to keep closure evidence separate from later runs.
The owner approved the fast-forward of `main` and [release of v0.2.0](releases/v0.2.0.md).
The 0.1.0 draft remains separate. For the next review use the
[manual procedure](UPSTREAM.md) and [recorded tips](UPSTREAM_STATUS.md).
Open a new work item only for a specific change or demonstrated defect.
Rerun affected checks in PBS. Retain old failures, measured limits and
the previous acceptance evidence. Earlier checkpoints follow in reverse order.

## 0.2.0 · Freeze and verify

The [43 review groups](UPSTREAM_TRACKING.tsv) now have decisions. [The table](reports/9adn/README.md) and [area](reports/9ado/README.md) checks passed. [The CPU comparison](reports/9adr/README.md) retained identical outputs on the three named workloads. Freeze one 0.2.0 revision. Require the exported serial test, installation and restart, both binary packages, the offline parallel source rebuild, the candidate's 13 focused checks, both independent planar comparisons and the rotating same-core comparison. Keep the 0.1.0 release draft and main branch unchanged. Revisit only affected checks on a real failure. No scheduled regression.

## 0.2.0 · Planar kernels and candidate

[9adh](reports/9adh/README.md) through [9adl](reports/9adl/README.md) cover gathered MPI, spherical motion, loop admission, cluster deduplication and compartment visits. Compare the upstream 2D accuracy references to the Rust kernels, retain failures and measure the bounded planar and catalyst workloads. Then freeze the candidate and recheck the affected controls including the original spherical trimer.

## 0.2.0 · Rank output and remaining checks

[Transitions](reports/9ade/README.md), [two-leg additions](reports/9adf/README.md) and [deterministic MPI rank tables](reports/9adg/README.md) passed. Inspect original MPI restart streams, the remaining bond and sphere changes and the bounded planar cost comparison. Preserve the original 0.1.0 results. Recheck the affected free equilibrium with the packaged candidate.

## 0.2.0 · Remaining upstream controls

[Implicit order and conversion](reports/9adb/README.md), [stateful selection](reports/9adc/README.md) and [the same input's archive exchange](reports/9add/README.md) passed. Keep the failed attempts. Review the original transition totals (#621), both add-file examples and the remaining source groups in [the register](UPSTREAM_TRACKING.tsv). Finish the bounded cost comparison and check the combined 0.2.0 candidate. Preserve the existing 0.1.0 and legacy references.

## 0.2.0 · Implicit reactions

[Conjugate exchange](reports/9acy/README.md) and [stationary creation](reports/9acz/README.md) passed. [376172](reports/9ada/README.md) isolates the remaining lipid work under #612, #613 and #614. Keep #615 separate from Rust acceptance. Continue the source reviews in the register after these checks.

## 0.2.0 · Bounded solver follow-up

[Archive exchange](reports/9acu/README.md) passed on `74a7e8ae` with the
[import checks](reports/9act/README.md). [The supplied reproducer inventory](reports/9acv/README.md)
split three work items out of the original review groups. It does not add
models outside the upstream regression set. [Placement](reports/9acw/README.md)
and [catalyst equilibrium](reports/9acx/README.md) passed. Check exchange
of conjugate IDs (#609) and crowded creation (#606). Include the centered
catalyst cost signal in the bounded CPU review. Keep the implicit role, restart-add, MPI,
transition, bond, sphere and planar cost checks in
[the register](UPSTREAM_TRACKING.tsv). Repeat only affected controls
and the final bounded candidate. Keep 0.1.0 and its earlier evidence intact.

## 0.2.0 · NERDSS 1.4 compatibility

Start from `375b942d`. Retain the earlier acceptance and draft separately.
The [incremental review](UPSTREAM.md) freezes the [1.4 reference](reports/9acl/README.md).
Use [the register](UPSTREAM_TRACKING.tsv) to finish the scientific, input,
restart, output and parallel changes. Reuse existing evidence for already
implemented behavior. Only adopt optimizations supported by a measured
benefit on the relevant workload. Run focused tests first, then one
candidate verification for the affected workflows. Update [status](UPSTREAM_STATUS.md),
[compatibility](UPSTREAM_COMPATIBILITY.md) and the [issue ledger](ISSUE_RESOLUTION_AUDIT.md)
as each verified increment lands. Keep all development on `rust-rewrite`.
The remainder below describes previous releases and checkpoints.

## Maintenance decision on 27 December 2026 UTC

The [post-merge handoff](POST_REWRITE_REPORT.md) supersedes earlier task
lists below. The original [P0–P11 and #101 scope](FINAL_ACCEPTANCE_REPORT.md)
is closed. The new work used focused checks. No scheduled revalidation,
default backend change or further C++ development is pending.

| Work | Result | Follow-up |
|---|---|---|
| C++ retirement | [Archived engine and offline Rust build](reports/9ace/README.md). Preserve legacy comparisons and inputs. | Use [the tag or the original commit](../docs/legacy-cpp.md) as required by each report. |
| Shared samples | [#529 and #576](reports/9acg/README.md) plus [#577](reports/9ach/template.md) closed. | #530 needs model intent. #459 needs historical evidence. |
| CPU | [Three fixed workloads](reports/9ach/README.md) measured at `21ac3f8e`. | Retain the residual rigid trimer result. Reopen only for a concrete workload. |
| Optional MPI | [#98](reports/9aci/README.md) completed after the Open MPI 4 and MPICH comparisons. | Keep [rsmpi](rsmpi/README.md) optional. |
| GPU | [#102 G0–G2](reports/9acj/README.md) completed. Both reacting cases matched CPU outputs. | Defer G3–G9. Setup removed the large case's warm advantage for a standalone run. |
| Distribution | [Clean installation and three verified archives](reports/9ack/README.md) at `5ee2b402`. | Keep publication pending. The earlier draft targets `1aae781f`. |
| Issue audit | [GitHub readback](reports/maintenance/reconciliation.txt) verified 579 states and 570 reviews. | 17 open. Follow [the maintenance list](REMAINING_WORK.md). |

Use the [recovery guide](MAINTENANCE_RECOVERY.md) for exact commands. The
following sections preserve the sequence of earlier plans and their original
acceptance criteria.

## Rust distribution after archiving the engine

The [standalone checkout](reports/9ace/README.md) and [distribution packages](reports/9acf/README.md)
at `1aae781f` passed their release checks. The issue ledger includes post-merge
maintenance. The [local sample repair and mapped restart](reports/9acg/README.md)
passed after the release cut. The incompatible macro rates in #530 and
unidentified archive versions in #459 remain open. The performance work
uses the existing acceptance cases.

1. Decouple old comparisons and move the C++ simulator, Make, CMake and
   development image definition to [legacy-cpp-final](../docs/legacy-cpp.md).
   Preserve all reports, inputs and small comparison peers. PBS 375854
   matched all five tables and ten generator checkpoints from the two builds.
2. Export a clean tree, check serial installation, downstream tools,
   checkpoint compatibility and parallel packages. Verify the source and
   binary archives for version 0.1.0 before distribution. Keep binary
   requirements explicit. Only fast-forward main after the checks pass.
3. Review the three shared inputs against their recorded provenance. Keep
   model choices with the author. Profile the two slower CPU workloads
   from [the original comparison](reports/9abm/README.md) and check
   behavior before accepting changes. Reuse free motion as a control.
4. Track the portable MPI proposal [#98](https://github.com/LifeWorks/GROOVE/issues/98)
   separately from the existing system transport. Limit the initial
   [GPU assessment](https://github.com/LifeWorks/GROOVE/issues/102) to
   G0–G2 and publish its stop or proceed decision.

Keep the original acceptance fixed. Validate affected functionality on
PBS and monitor new incidents when they occur. The sections below
document the earlier decisions at their original revisions.

## After the merge on 27 December 2026 UTC

Rust is maintained on `main`. Commit [0b2fe8e9](https://github.com/LifeWorks/GROOVE/commit/0b2fe8e9f0bf6c094efadc820ae33c0540df8092)
was merged by fast-forward and tagged [legacy-cpp-final](https://github.com/LifeWorks/GROOVE/tree/legacy-cpp-final).
Both [Rust checks](https://github.com/LifeWorks/GROOVE/actions/runs/52056566123)
and [legacy builds](https://github.com/LifeWorks/GROOVE/actions/runs/52056566178)
passed at that revision. See [C++ status](../docs/legacy-cpp.md) and
[issue dispositions](reports/legacy-cpp/README.md). The 57 maintenance
closures add no technical fixes. The original 17 packages are complete.

The [maintenance priorities](REMAINING_WORK.md) distinguish shared input
issues, cluster reliability and optional performance work. The transport
proposal #98 and CUDA evaluation #102 remain independent. No new backend,
release or source removal is part of this transition. The earlier
branch and acceptance instructions below are historical.

## Original migration scope

Baseline is commit `8159fc9`. The checkout is named GROOVE. Its build targets are NERDSS serial and MPI. The inventory includes 278 C++ translation units and headers under EXEs, include and src, 96 tracked .inp and 185 .mol files (including historical backups). The notebooks are reference material. The existing CI compiles both binaries. The validation README explicitly asks for both fresh and restarted runs.

## Design and release rules

Keep Make/CMake and the original executables usable throughout. Put an independent Cargo package under rust/ and expose it from a root workspace. Keep parsing, model validation, math, mutable simulation state, checkpoint encoding, output and CLI separate. Use f64, integer iteration counters, explicit RNG ownership and stable indices into an immutable model. Avoid a second implicit global simulation. Parse before allocating populations or opening output. Resolve templates beside the input. Fail on unimplemented semantics and spell out behavioral differences. Never silently switch engines. Do not replace production binaries until the corresponding differential and statistical gates pass.

## Delivery scope from December 25, 2026

**Final handoff on December 27, 2026 UTC.** GitHub [confirmed](reports/9abu/close-101.json)
[#101](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)
as completed after all five distributed stages. The [final reconciliation](reports/9abu/README.md)
covers 572 issues with 496 closed, 76 open and no open delivery gate.
The [acceptance report](FINAL_ACCEPTANCE_REPORT.md) covers all 17 work
packages, the [P0–P11 checks](reports/9aca/README.md), performance and
limitations at `7a1c86ea`. The frozen scope is complete. Retain #98
and #102 for later consideration. Leave `rust-rewrite` separate from
the default branch pending a maintainer decision.

### Historical delivery milestones

The dated entries below preserve the status at each checkpoint.
The final handoff above supersedes earlier pending actions.

**P0 duration correction on December 26.** The [373683 secondary
records](reports/9aca/selected/secondary.tsv) have 65 two-step runs,
one single-step return and two blocked cases. The earlier summary
overstated one duration. [374504](reports/9acd/README.md) checked the
retained logs, 66 split headers and five base cuts. [#573](https://github.com/LifeWorks/GROOVE/issues/573#issuecomment-8090106998)
is closed. The [input register](reports/9va/inputs.tsv) now specifies
each checked segment and the explicit loading choices. The solver and
the 594 original producer results are unchanged. [GitHub](reports/9acd/github.log.txt)
confirms 572 records, 495 closed, 77 open, with #101 pending closure.

**Delivery record, December 26, 2026.** All 17 technical work packages
are complete, including [P0–P11](reports/9aca/README.md). The
[functional audit](FEATURE_PARITY_AUDIT.md) counts 52 A, 18 B, 18 C,
zero D, zero pending and four E. The [archive check](reports/9acc/README.md)
confirmed the final solver and production trees on GitHub. [The report](FINAL_ACCEPTANCE_REPORT.md)
retains both strict comparison exits, all original failures, statistical
limits and the performance regressions. GitHub [#101](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)
has all five technical results. Its state remains OPEN pending the
administrative closure. Preserve that comment. No new simulations are
required. Keep #98 and #102 deferred and leave the default branch and
release unchanged.

**Technical results, December 26.** The [candidate report](FINAL_ACCEPTANCE_REPORT.md)
and [GitHub readback](ISSUE_RESOLUTION_AUDIT.md) record all five
[distributed stages](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530).
W15 has met the technical requirements. The issue is still open.
W16 needs the final report archive and the remote hash check. Retain
the original comparisons and all prior review attempts. No further
simulation round is scheduled.

**Candidate evidence on December 26.** [9va](reports/9va/README.md)
accounts for 594 completed slots, 26 planned nonzero results, nine
separate initial failures and 43 changes in 35 slots. The [Git-only
check](reports/9acb/README.md) reproduced each explanation on 374486.
[374483](reports/9aca/README.md) verified P0–P11 at `7a1c86ea`,
including the P7–P11 checklist, kinetics, recovery, two-node timings
and the original statistical exception. Preserve 374480 and the
pre-registered #396 deltas under #572. Record the five stage decisions
in #101 and finish the branch handoff. The entries below are chronological
evidence and do not schedule another common run.

All 594 [9va](reports/9va/plan.tsv) producers at `7a1c86ea` have their registered exit status. Capture 374460 and replay 374461 both exit 1, preserving 43 changed tables in 35 slots. The [P0–P11 index](reports/9va/priorities.tsv) lists 359 assignments. [9abv](reports/9abv/README.md), [9abw](reports/9abw/README.md), [9abx](reports/9abx/README.md) and [9aby](reports/9aby/README.md) isolate PC1 recovery, owner decisions, transition sections and rate histories. Complete the disposition of each changed table and nonzero exit, reconcile the [issue ledger](ISSUE_RESOLUTION_AUDIT.md) against GitHub and verify #101 before release. Keep #98 and #102 deferred. The subsequent paragraphs are historical checkpoints.

The [9va ledger](reports/9va/receipts.tsv) has 468 submissions and 459 completed as of this checkpoint. Keep all 594 original slots. The [slab and GUI driver corrections](reports/9abr/README.md) preserve the actual solver, failed attempts and historical hashes. Reconcile #101 and the remaining issues after the frozen review.

At 01:49 CST on Dec 26, [9va](reports/9va/protocol.md) has 212 of 594 slots submitted, 200 terminal and 12 in flight. Keep the solver at `7a1c86ea`. Retain all [six attempts](reports/9va/attempts/issues.tsv) for #566 and #567. The [11 observer pins](reports/9va/driver_corrections.tsv) at `336c1a86` only change validation of aligned restart directories and strictly ordered GUI sink frames. PBS 373943–373953 passed. Confirm the observer differences at full review against the original hashes. The [Issue ledger](ISSUE_RESOLUTION_AUDIT.md) covers 446 decisions and 391 confirmed closures to date.

W15 and W16 use the single solver and driver `7a1c86ea24b90a72f7442249af3c839e76d18c6e`. [The plan](reports/9va/protocol.md) was committed at `a3a8edb6` before producer submission. It preserves 594 producers, 944 reference tables, 26 expected nonzero statuses and 21 verified test selections. [373255](reports/9abm/README.md) measures the registered real workloads. [373263 and 373265](reports/9abn/README.md) repeat both direct returns. Preserve [the initial observation](reports/9abi/README.md), [the exact optimization comparison](reports/9abk/README.md) and [the independent explanation for #2](reports/9abl/README.md). Complete the issue ledger, same-version P0–P11 and #101 decisions and final documentation before release. No periodic rounds.

W13 is closed. [The entry-point comparison](mpi/LEGACY_ENTRY.md) maps original MPI file names, active calls, clocks and actual recovery. [9abh](reports/9abh/README.md) verifies #563 on both remaining endpoint records. #561 and #562 stay open upstream. W15 and W16 are the two remaining gates. Before freezing the solver, register the three same-node serial workloads, audit the 9ua manifest and update the test inventory. Keep the P0–P11 comparisons, original nonzero results and #101 acceptance conditions. Finish the issue review alongside candidate work.

W12 is closed. [The downstream commands](DOWNSTREAM.md#serial-checkpoint-fragments) cover extraction, both existing deletion entry points, serial restart and a further native split. [9abf](reports/9abf/README.md) and [9abg](reports/9abg/README.md) retain failures and recoveries for #555–#560. W13 now compares the actual MPI entry points, writers and clock propagation to the deterministic runner and distributed recovery. Keep #386, #388 and #389 separate. Do not repeat accepted grids. W15 and W16 remain required.

W11 is closed. [The exchange matrix](SERIAL_EXCHANGE.md) maps original and tagged paths and explains which historical files need a paired model, ordered edits or native state. [9abb](reports/9abb/README.md) covers empty populations, [9abc](reports/9abc/README.md) covers the remaining assembly declarations, [9abd](reports/9abd/README.md) and [9abe](reports/9abe/README.md) cover independent whole-body edits and recoverable identity histories. 215/225 weighted units are accounted for. W12 now checks original fixed-field and restart-editing scripts, followed by W13, the candidate and final delivery. No extra periodic rounds.

W11 closes R09b under C with #164 and the original/diagnostic evidence kept separate. The upstream report remains open. O01c tracks the residual historical exchange review. [9aay](reports/9aay/README.md) covers transition records after deletion, [9aaz](reports/9aaz/README.md) covers observable reconstruction, PC1 and pair population metadata, and [9aba](reports/9aba/README.md) covers symmetric binding, cluster mode and zero-copy declarations. Audit complete for 291 items, including 254 confirmed closed on GitHub. Check empty pair continuations and map the remaining guard conditions before W12.

W02 passed on December 25 (CST). The delivery ledger now has 210/225 units, including [scheduled writes and core decisions](reports/9aau/README.md), [point checks and native v55](reports/9aav/README.md), [compiled inspection](reports/9aaw/README.md) and [fresh input streams](reports/9aax/README.md). Preserve the two stock input diagnostics and independent issues #529 and #530. Continue W11 with the existing tagged and untagged evidence in 9ee, 9jv–9jx and 9yo, then W12, W13, W15 and W16. [The audit](ISSUE_RESOLUTION_AUDIT.md) has verified 255 of 533 tracked tickets and closed 219 on the branch. No new periodic comprehensive runs.

The [W09 source and carrier checks](reports/9aap/README.md) complete R07d, R08d and R11c, retaining #126 as an original count defect. Preserve the 370426 import failure and the successful 370455 and 370456 checks. The next finite gate is W02, covering actual parameter use, parent inputs, non-rigid flags and preflight diagnostics. Follow W11–W13 before the final W15 and W16 freeze.

W09 uses the [369914 traces](reports/9aae/README.md) for #512 and #514. Check the actual state and observable independently of the original #126 count defect. Reuse the passing [surface](reports/9aad/README.md) and [two-carrier](reports/9aag/README.md) replays for #509, #511 and #513.

R11c is complete with [25 surface paths](reports/9zy/README.md) across 9zw, 9zx and 9zy and [991 passing tests](reports/9zz/README.md). The [smaller original networks](reports/9aaa/README.md) exposed #509 and #510. [Single rod attachment](reports/9aab/README.md) passed. Check #509 and identify the actual constraints on multiple carrier channels before closing W09. Continue the issue audit at #324.

W06 passed the [original return paths](reports/9zm/README.md), [axial offset](reports/9zn/README.md) and [rank-change checks](reports/9zp/README.md). The three fixes are on rust-rewrite. Next resolve W09 by following the C++ surface dispatch and comparing demonstrated inputs against Rust. Keep unrelated extra model permutations out of the gate.

The W17 [serial](reports/9zd/README.md), [owner](reports/9zf/README.md) and [module](reports/9zi/README.md) evidence closes #482 and #494–#499 on the branch. W06 has three original [working inputs](reports/9zj/README.md) rejected by Rust. Address #500–#502 from the 54-file archive. Retain actual site distance and the #80 contact criterion. The 29 remaining units include W06 and the full #101 gate.

[W05](reports/9yt/README.md) passes both directions, 30 original pose frames, 27 generator checks and [three MPI segments](reports/9yu/README.md). Reopen R09a under W17 for #482 and #494. [368683](reports/9yw/README.md) runs all three original box inputs that Rust rejected. [368754](reports/9yx/README.md) covers independent free targets. Continue with pair creation and recovery.

[W05 turnover](reports/9yi/README.md) now passes combined RX1 and TX1, [owner changes](reports/9yl/README.md) and [349 coupled tests](reports/9yp/README.md). Keep stable ID order after the [controlled replay](reports/9yo/README.md) and the original source-only error #483. Resolve the remaining general target #482 and [asymmetric passage #492](reports/9yq/README.md) before closing W05. The [issue ledger](ISSUE_RESOLUTION_AUDIT.md) includes 134 individual reviews and 103 confirmed closures.

W03 now passes [conditional additions](reports/9xs/README.md),
[owner changes](reports/9xw/README.md) and the [coupled regression](reports/9xx/README.md).
W05 accepts explicit state selection and TX1 continuation under #478.
Preserve #479 and #480 as [original defects](reports/9xy/README.md).
Track #481 against the original creation and monomer removal loops.
The [issue audit](ISSUE_RESOLUTION_AUDIT.md) has reviewed 115 rows
and verified 88 closures. Continue from #379 and the remaining ledger,
with #101 open until the final candidate passes.

The [resident-only observer](reports/9xm/README.md) and the [independent template controls](reports/9xo/README.md) now pass. W03 retains #473. Confirm how an existing binding gains a new conditional rate at a cut, then check effective surface and compartment additions. Preserve all earlier nonzero results. [Issue triage](ISSUE_RESOLUTION_AUDIT.md) proceeds independently of the candidate regression.

The [stock tests](reports/9xe/README.md) and [two-way returns](reports/9xf/README.md)
conclude I04b. Retain the original species issue #464. The [rigid addition
module](reports/9xi/README.md) passes after the new-label fix. Finish
I05c by checking owner imports and effective surface and compartment
declarations before closing W03.

[Rigid rate priority](reports/9xb/README.md) and [the edited restart](reports/9xd/README.md) pass #460 and #463. Keep W03 open for #461 and #462. A free site's last matching rate supplies its only draw. A grouped serial reaction must retain all its rate rows and one relative ID.

[Reverse event controls](reports/9wy/README.md) and [retained planar and
dual-anchor measurements](reports/9wz/README.md) conclude W08, W07 and W10.
Keep all original exits. Continue W03 with the actual declaration table,
reaction ordering and independent append paths. Continue issue reviews using
the [ledger](ISSUE_RESOLUTION_AUDIT.md) and retain #101 for the candidate.

Accept the free R implementation under [W14](reports/9ww/README.md)
using the archived per-seed reconstruction and independent registered
experiment. Preserve 9fd at 27/28 and 9ff at 21/21. Reconcile both on
the candidate. Continue the active reverse investigation in [9wx](reports/9wx/protocol.md).

W01 is complete for the self-contained entry and historical sample disposition.
Continue W08 and W14 with the [remaining work](REMAINING_WORK.md).
Keep the [issue ledger](ISSUE_RESOLUTION_AUDIT.md) and its TSV aligned
with the feature audit through delivery. Check each original request
against source and direct evidence. Reference the issue in new fix
commits, push to `rust-rewrite` and post an English resolution before
closing a verified fix. Keep confirmed original defects open until the
reported upstream problem is fixed. Retain #101 through all five gates.
The issue count is not a release target.

W01 includes the elapsed-time correction in [9wi](reports/9wi/README.md), [9wj](reports/9wj/README.md) and [9wk](reports/9wk/README.md). Continue the self-contained serial entry in #457.

[W04](reports/9wh/README.md) passed on `68a8b430` in 365772. Keep the earlier failure and the corrected label controls. W01 is next.

Follow the current [parity audit](FEATURE_PARITY_AUDIT.md),
[remaining work](REMAINING_WORK.md) and [release criteria](DEFINITION_OF_DONE.md)
before the historical execution notes below. Source paths and supported
inputs determine coverage. Close only verified exact behavior, bounded
scientific equivalence or independently demonstrated reference defects.
Keep the original reference observations and issue links. Retain correct
Rust behavior for confirmed C++ defects. Unexplained deviations remain open.
All P0–P11 gates and #101 are required. Defer #98 and #102.

The first task is the source and evidence audit. Freeze a finite list
of missing behavior and critical verification before extending models.
Run focused tests for changes, module checks for major work and a
common regression for milestones and the final candidate. The 9ua
ledger stops at 538 submissions. Its remaining 56 entries and a new
clock-based campaign are unscheduled. Keep the dated lists and old
job recipes below as historical evidence.

The first source audit at `a50688d8` defines 16 release work packages.
Resolve W04, W01, W08 and W14 first. Complete the remaining mapped
reachability and compatibility checks before W15 and W16. Keep
[the acceptance report](FINAL_ACCEPTANCE_REPORT.md) provisional until
a single candidate passes. The dated lists below preserve earlier
evidence and do not add more release gates.

## Current execution order

Use [the finite work packages](REMAINING_WORK.md) for current work.

### Historical execution order

**Resumed on December 24, 2026.** The [handoff](MAINTENANCE_RECOVERY.md#停机前交接表)
was verified at `cea171a` on `rust-rewrite`. Preserve the intervening C++
and CI work and keep the default branch unchanged. Use [live progress](STATUS.md)
for new PBS jobs. Keep P0–P11 and [#101](#issue-101-work-list) in scope.
Defer #98 and #102 until after the full rewrite.

The [overnight schedule](MAINTENANCE_RECOVERY.md#维护前回归排期) produced
three pinned regressions. The 04:00 candidate remains frozen as the
reference for later work. Pin new development and tests separately.

| Start in Chicago | Solver | Main results | Evidence |
|---|---|---|---|
| Dec 21, 23:30 | f9b5e3c | 217 terminal receipts, 193 exit 0 | [9ga](reports/9ga/README.md) and [original dependencies](reports/9ga/queue.tsv) |
| Dec 22, 01:30 | e3ef775 | 242 terminal receipts, 228 exit 0 | [9gb](reports/9gb/README.md) and [second audit](reports/9gs/README.md) |
| Dec 22, 04:00 | a830979 | 265 terminal receipts, 253 exit 0, 12 exit 1 | [9gc](reports/9gc/README.md) and [P0–P11 results](FEATURE_MATRIX.md#p0p11-验收) |

The [final candidate](STATUS.md#9gc-维护前最终同版回归) is
`a83097922c79c07b24170c99dc6419d4c9f94691`. Its latest functional
change is `59ecc369003abc0f2a907ec321ad5c788426f3d7`. Commit 05504b5
adds a test-only grid export. The [main manifest](reports/9gc/queue.tsv)
and [seven supplemental jobs](reports/9ga/controls/final_supplement.tsv)
account for 272 comparisons. The [06:00 summary](STATUS.md#0600-维护前结果汇总)
separates successful comparisons, failures and missing reference data.
Keep all 12 original nonzero exits visible.
Even a successful diagnostic can retain differences from the stock program.

- The [pre-launch criteria](reports/9gu/README.md) on b76d8dd fix
  [265 tests](reports/9ga/controls/final_plan.tsv), 376 tables and
  [57 focused comparisons](reports/9ga/controls/final.tsv).
  The [strict comparison](TESTING.md#full-table-comparison) exits 1.
  Of 376 tables, 367 match exactly and six match after the specified
  timing and placement exclusions. The remaining three have eight
  coordinate corrections. [Six runs on adjacent commits](reports/9gc/offset/README.md)
  trace these changes to #237. Preserve both verdicts.
- [#246](https://github.com/LifeWorks/GROOVE/issues/246) covers five
  Open MPI interruptions including 318998 after 8,192 rotation rows.
  [#247](https://github.com/LifeWorks/GROOVE/issues/247) covers 36
  timeouts. [#248](https://github.com/LifeWorks/GROOVE/issues/248)
  covers the absent output of 319217 despite exit 0. Keep the
  [41 interrupted launches](reports/9gc/attempts/README.md) and the
  [missing-output pair](reports/9gc/absent/README.md). These account
  for the difference between 314 submissions and 272 comparisons.
  Repeat interrupted jobs with the same inputs and resource limits,
  record both IDs and [verify the results](TESTING.md#interrupted-regression-jobs).
  Never replace a completed statistical decision.
- 319314 and 319315 reproduced the original results. The
  [clean checkout rehearsal](reports/9gc/recovery/README.md) on 319317
  verified all three rounds and the 9ha–9hr evidence. For a replay use
  [the archived inputs](TESTING.md#final-candidate-replay). For a fresh
  simulation see the [historical input guide](reports/9gt/README.md)
  and [commands](TESTING.md#recovering-inputs-and-commands).
  Check recorded job IDs, limits and dependencies with
  `python3 -B rust/tools/regression_command.py --check-recorded`.

**Work after maintenance.** PBS 330296 resumed the P0 reference for #222 using the
[220 saved rows](TESTING.md#resuming-the-high-rate-reference).
[9hs](reports/9hs/README.md) now verifies all 352 high-rate rows.
335805 added the last 32, and 336381 and 336382 verified the full
chain after #300. The [9jo comparison](reports/9jo/README.md)
reproduced all 16 matched controls and verified all 16 original
parents and imports. [All 16 original returns](reports/9jq/README.md)
now agree on time and species counts, final coordinates and the 112
subsequent generator states. Retain the [first 54 rows](reports/9jq/first/README.md)
and later snapshots including #302, #304, #305 and #317. Keep the
original 16 timeouts. The dynamic reference used C++ quadrature
only for requested indices missing from the initial 708 entries.
Keep the original C++ trajectories and the per-radius calculation as
separate acceptance items. [9ht](reports/9ht/README.md) covers two competing
rigid partners coupled to one state change (#249).
[9hu](reports/9hu/README.md) and [9hw](reports/9hw/README.md) cover
shared point actions, interleaved serial IDs and v47 visits (#250–#253).
Keep the strict 120/192 and the available 156/156 decisions separate.
[9hx](reports/9hx/README.md) tests deterministic handoffs and owner
profiles (#254). [9hv](reports/9hv/README.md) covers partner-specific
distributed decisions and the unchanged 319047 and 319207 controls.
[9hy](reports/9hy/README.md) adds two new partners to a catalytic
point parent across repeated rate edits, including #255. Keep the
384 Rust histories, 256 C++ imports and 246 successful returns separate.
[9hz](reports/9hz/README.md) verifies 896 distributed segments and
[9ia](reports/9ia/README.md) covers 1,664 deterministic segments.
[9ib](reports/9ib/README.md) verifies 48 fixed planar and mixed point
histories across native and serial restarts. [9ic](reports/9ic/README.md)
checks 384 distributed segments with free and catalytic changes.
[9id](reports/9id/README.md) and [9ie](reports/9ie/README.md) cover
the first visit after compaction and 72 serial exchanges. Keep the
stale header result separate. [9if](reports/9if/README.md) extends P11
scaling to 36 two-node reversible reaction launches. The [maintenance
follow-up](reports/9ig/protocol.md) pins 297 comparisons to `5f7fe9a`,
with exact controls and reactive scaling at the same revision.
The [archived results](reports/9ig/README.md) have 281 zero exits,
16 unchanged nonzero exits and 414 matching table comparisons.
Keep the original 185/186 decision and 15 interrupted launches.
[9ih](reports/9ih/README.md) covers fixed bulk rigid contact regions,
repartitioning, shard restart and one-region serial kernel comparisons.
[9ii](reports/9ii/README.md) adds direct MPI and hybrid tests including
competing multi-site partners, linked migration, trajectory and event
merging and transition tables. [9ij](reports/9ij/README.md) repeats
two-node point scaling after #263. [9ik](reports/9ik/README.md)
records the invalid initial poses and [9il](reports/9il/README.md)
checks independent rigid regions on 8,192 paired seeds. All 13
registered intervals pass after separating the starts. Retain dense
region replay, rigid performance and edits as separate acceptance tasks.
[9im](reports/9im/README.md) covers independent reverse changes in
point models, including immediate binding. [9in](reports/9in/README.md)
checks 1,088 segments on distributed owners including reverted
switches (#276) and both endpoints through rate changes. Preserve
both the 9ig data and the corrected tables for the next comparison.
[9io](reports/9io/README.md) checks independent returns across three
changes of rates and [9ip](reports/9ip/README.md) exercises two rigid
region replays with exactly one committed bond per replayed step.
[9iq](reports/9iq/README.md) extends spatial rigid checkpoints through
three changes of rates. Preserve the first-step survival controls and
NRAM1–3. [9iv](reports/9iv/README.md) extends this chain through
two new templates in a box and sphere. Keep the prior rate-only
controls. [9iw](reports/9iw/README.md) covers whole-body production,
state-selective removal and NRAM4 restarts on a different grid.
[9ix](reports/9ix/README.md) verifies consecutive rate edits across
the same population changes and an immediate save after reopening a
contact. [9iy](reports/9iy/README.md) checks whole-body turnover with
a catalytic switch on either binding endpoint. [9iz](reports/9iz/README.md)
fixes two-site RX1 recovery (#287). Preserve the standard and diagnostic
comparisons separately. [9ja](reports/9ja/README.md) verifies
shared catalytic release on conditional rates with two partners.
[9jb](reports/9jb/README.md) switches the auxiliary site during a
bond, then changes the release rate and the spatial grid.
[9jd](reports/9jd/README.md) verifies the single-template turnover
check with both catalytic endpoints on spatial owners.
[9je](reports/9je/README.md) verifies multiple concurrent transfers
and same-side competition in M09. Retain #87 and #167.
[9jf](reports/9jf/README.md) keeps all 120 mixed-fiber comparisons
and classifies 15 rapid-release divergences (#80). Keep the physical
release rule and the 105/120 strict result. [9jg](reports/9jg/README.md)
checks six directions of recapture and three tracks (#288).
[Stateless two-site population edits](reports/9jh/README.md) cover
serial, spatial and exchange modes (#289, #107, #108). Retain 26/40
fresh box matches and the #164 order control. [9ji](reports/9ji/README.md)
verifies turnover on one selected template among three soluble rigid
partners through 144 segments and 48 replays. [9jj](reports/9jj/README.md)
keeps 192 distinct native cuts and [9jk](reports/9jk/README.md)
tracks RX1 across all templates (#295). Keep the original 20/48 box
and 10/12 sphere results. [9jl](reports/9jl/README.md) corrects
the external-site decision during turnover and serial sphere wall
translation (#296–#298). [9jm](reports/9jm/README.md) restores
the three further box joins (#299). All 120 histories match.
[9jn](reports/9jn/README.md) verifies six changed owner histories,
120 corrected continuations and 48 historical ones. Use the new
tables for the amended decision, keeping all original controls.
[9jp](reports/9jp/README.md) covers four rate changes across 216 mixed
segments and 108 continuations after #301. [9jr](reports/9jr/README.md)
adds distinct soluble source and sink templates with 432 segments,
960 saves and 216 continuations across rank counts. [9jt](reports/9jt/README.md)
keeps separate results for 192 native cuts and both box references.
Retain #105, #106, #164 and #232. Compare ordering, printed frames
and trajectories independently under [9ju](reports/9ju/protocol.md)
and [9jv](reports/9jv/protocol.md) for #303.
The [second post-maintenance common revision](reports/9ir/protocol.md)
pins 305 jobs and 424 reference tables at `32fab54`. Retain the old
9ig controls alongside the 11 independently corrected tables.
Preserve 335449 and the isolated [driver correction](reports/9ir/driver_corrections.tsv)
for #277. Accept only the original solver and test revisions in this comparison.
Keep the actual 335448 failure for #278. [9it](reports/9it/README.md)
restored the original contact table and all six addition geometries.
Keep the per-edge restart comparisons for #280 and the tracked sphere
files for #281. [9is](reports/9is/README.md) compares three builds on
one pair of nodes and retains the two #263 interruptions. Investigate
the four-rank communication cost and one-thread strong regression
separately. [9iu](reports/9iu/protocol.md) covers concentrated
populations with conditional cuts. Preserve the marginal and fixed
controls and measure less regular populations and larger components.
The [third common revision](reports/9jc/protocol.md) uses `42c7d46`
for 322 jobs and 453 tables. Keep all earlier results and compare
the corrected contact paths to their original references. The
[preparation](reports/9jc/reviews/335872.log.txt) checks the two
new performance controls. [335873](reports/9jc/reviews/335873.log.txt)
preserves all three previous differences on the same review code.
[336314 and 336315](reports/9jc/README.md) reproduce the registered
322 outcomes and 453 tables, including 16 nonzero controls and #208.
The [fourth common revision](reports/9js/protocol.md) pins 355 jobs
and 506 tables at `57a03f8`. Use 337873 for preparation and 337879
for the 9jc replay. [341593 and 341644](reports/9js/README.md)
verified all tables and outcomes. Retain 16 nonzero controls, the
single failed interval from #208, seven interrupted attempts for #246
and #247, all physical columns and both performance summaries. Retain
[9jv](reports/9jv/README.md) and the [isolated ordering trial](reports/9jw/protocol.md)
for #164. The [tracked order](reports/9jx/README.md) at `c242304`
matches the trial in all 16 comparisons. Keep the original untagged
differences. [9jy](reports/9jy/README.md) and [9jz](reports/9jz/README.md)
add independent rigid sinks, signed observations and ordered schema
validation. Retain both original failures for #306 and #307. Use the
[9ka cuts](reports/9ka/README.md) on different rank grids.
[9kb](reports/9kb/README.md) and [9kc](reports/9kc/README.md)
cover two and three sources and ordered assignments of IDs. Preserve
the first 24 spherical comparisons, then use [9ke](reports/9ke/README.md)
for the verified #308 release correction. Retain the single-source
and implicit controls and [9kd](reports/9kd/README.md) on the next
common revision. [9kf](reports/9kf/README.md) introduces sources and
losses to fixed systems, including the #309 correction. Retain the
[504 distributed segments](reports/9kg/README.md). After births and
losses, keep [the v48 and tagged returns](reports/9kh/README.md) and
[NRAM5](reports/9ki/README.md) on the next common revision. Keep
[9ko](reports/9ko/README.md) and [9kp](reports/9kp/README.md) for
compartment joins, the ordinary sphere and all nine internal cuts.
Retain the original 26 import errors at step 1. Check the pre-transfer
contact survival before expiring it. Preserve three last-place fresh
XYZ differences and 16 on import, plus the earlier #87 and #167 verdicts.
[336508](reports/9jq/README.md) completed the original returns for #222.
The [fifth snapshot](reports/9jq/fifth/README.md) contains the preceding
217 rows unchanged. The [three](reports/9jq/early/README.md) and
[ten](reports/9jq/middle/README.md) completed cases are subsets of the
terminal 16. Pin the terminal Git replay (`COMPLETE=1`) in the next
round. 344940 and 344986 verified all 286 new indices and 1,724 calls.
The [fifth common version](reports/9kq/protocol.md) freezes 385 tests
and 551 tables at `0e94f674`. Retain the failure of 344144 for #319.
[9ks](reports/9ks/README.md) verified the corrected generator in
1,188 continuations with 9ka, 9kd and 9kg. Include the fix in the
next common version. [9kr](reports/9kr/README.md) adds two soluble
partners and two sites on each track. Keep the 163/192 comparison
and two rejected imports. [9kt](reports/9kt/README.md) reproduced
the Rust path over 616 frames from the preceding cuts. Keep all 29
conflicting starts and all 29 already divergent following cuts for #80.
[9ku](reports/9ku/README.md) resolves the additional two-site histories
at #320 against adjacent revisions, independent calculations and both
serial references. Keep 344262 and its original 47 differences. For the
next round use 9ku/after for the 9jn_two component table and preserve
the original interval summaries. Retain #214 and #321. The tests at
`31fb2db3` include 807 serial, 697 functional and 27 turnover checks.
[9kv](reports/9kv/README.md) adds rate-only conditions for two-site
bulk partners. Retain both spellings, 120 distributed intervals and
the #323 correction at `af17b00b` (809 serial, 699 functional).
[9kw](reports/9kw/README.md) keeps the 306 rows from 345376 (#322),
isolates #308 and #309 and verifies the corrected 432 worker rows.
[9kx](reports/9kx/README.md) permits new partners to reference an
existing catalytic state change. Keep the 24 narrow C++ failures and
the 48 intermediate-volume controls, including 33 D/E releases.
[9kz](reports/9kz/README.md) checks 448 MPI snapshots per spelling.
At `38b8db15` expect 811 serial, 701 functional and 22 rate tests.

The [completed fifth regression](reports/9kq/README.md) retains all 20
changed outcomes, 16 changed tables and seven unexpected exits.
[9ky](reports/9ky/README.md) verifies the five #325 archive families
and the new histories for the three fresh runs. In the next common
revision use the exact 9kw, 9ku and 9ky controls. Retain the original
archive comparisons and the queue evidence from #324. Include both
forms of 9kx and 9kz, the worker and population controls from the
release comparison and the terminal 9jq replay. [346811](reports/9ks/fresh/receipts.tsv)
reproduced all 432 and 960 rows of 9ka after correcting the driver. Keep the
historical #208 failure. Continue parallel transport, stateful surface
and rigid additions with controlled restart and statistical checks.
Keep I05, M09, R01, R11, P01,
legacy live ownership and all remaining matrix gaps in scope. Retain
the original serial, Rayon and deterministic MPI controls while expanding
P9 beyond supported point models. Keep the lifetime study independent.

[9la](reports/9la/README.md) and [9lb](reports/9lb/README.md) add
one-way changes on existing rigid sites in separate batches. Retain
both seed 17 retry regressions (#328 and #329), 96 serial histories
and 448 distributed cuts per spelling. [9lc](reports/9lc/README.md)
extends repeated rate edits to three explicit plane layouts. Keep
the original [9ld](reports/9ld/README.md) failures, particularly
the two rejected conversions per schedule. For [9le](reports/9le/README.md)
at `cf5d3f0e` require both 58-row tables, including the recorded
floor adjustments, prior writers, terminal states and all serial
returns. Require 818 serial, 708 functional, 27 mixed rigid, 25
addition and four plane tests at this revision. Preserve the checks
on inputs with missing labels or inconsistent event histories.
Include these controls with the fifth-round follow-ups.

The [sixth common revision](reports/9lf/protocol.md) pins
`ac9582b3aca4bbe04e06b0c8233dbac3249c355c` before the compartment
extension. Keep all 408 entries and 593 tables, preserving the
independent 9kq replay with 20 changed outcomes and every #208
verdict. Use the same reference and the committed drivers throughout.
Retain direct timing profiles and the recorded placement exclusions.

[9lg](reports/9lg/README.md) adds independent spherical passages,
interleaved residents and same-side binding. [9lh](reports/9lh/README.md)
covers variable TX1 counts, template-specific flags and control records.
[9li](reports/9li/README.md) uses the 316507 reference for 24 original
imports and 120 returns. Keep #335 separate from the corrected negative
control and comparison windows. In the next regression require all 60
histories, 12 compartment checks and the 822 serial and 712 functional
tests of `7acc5acb`. Continue the remaining exterior motion and state
comparisons under #87 and #167.

[9lj](reports/9lj/README.md) and [9lk](reports/9lk/README.md)
add regional compartment transfers at `097ec2e8`. Retain their three
focused tests, 51 spatial tests, 14 rigid-region tests, 825 serial
and 714 functional tests along with 33 MPI and hybrid segments.
Use driver `f99b7c39` for #339. Include both tables and the sparse
postprocessing checks. Extend P11 with a separate prespecified
comparison against serial Rust. The 9lf solver stays pinned.

[9ll](reports/9ll/README.md) fixes 8,192 paired seeds at
`a252a9e0`. PBS 347010 on `5fae5c6b` passes all 22 compartment
residence, passage and displacement intervals. Include both the
unchanged per-seed data and the interval table in the next round.
Retain the historical P11 protocols and their decisions independently.

[9lm](reports/9lm/README.md) pairs Rust owners with C++ pose
peers on `a6d5e603`. Retain 80 replies, 12 cross-owner splits
and 12 joins alongside 9bp, 9bu and 9co. Preserve the distinction
between controlled motion with original class methods and a complete
cross-language stochastic simulation.

[9ln](reports/9ln/README.md) supports several explicit plane
catalysts with distinct, shared and omitted labels. [9lo](reports/9lo/README.md)
retains 120 original import failures. At `5604e8a1`, [9lp](reports/9lp/README.md)
passes all 120 and both returns. [9lq](reports/9lq/README.md) preserves
state-change contributions when a bond shares the label. Retain these
and the first [9lr](reports/9lr/README.md) concurrent histories,
including the #343 failure. Keep #340–#344 separate. [9ls](reports/9ls/README.md)
completes both schedules and retains the original successful rows.
Include the full histories in the next common solver run.

[9lt](reports/9lt/README.md) covers deterministic workers for concurrent
plane events and edited multi-channel compartments. Retain both tables.
Check spatial owners and their independent random streams separately
for the explicit membrane, including a change of ranks between edits.

[9lu](reports/9lu/README.md) adds explicit planar points and their
soluble partners to the distributed region solver. Retain the full
upstream inputs in the isolated space suite (#345). Continue with
[9lv](reports/9lv/protocol.md) on real MPI and hybrid owners.

[9lv](reports/9lv/README.md) compares 360 segments and 1,520 step
observations. Retain both rates, including the immediate second edit.
[9lw](reports/9lw/protocol.md) fixes ten paired endpoints before the
localization experiment. Keep the #208 result separate.

[9lw](reports/9lw/README.md) passes all ten intervals on 16,384
paired seeds and retains exact samples across three layouts. Next
extend the explicit plane restart path to newly declared catalysts,
including a parent with a converted site and a pending survival.

[Sixth regression results](reports/9lf/README.md) and
[stage assignments](reports/9lf/priorities.tsv) are complete. Retain
392 zero and 16 nonzero exits, 576 direct and 17 normalized table
matches, and 198/199 statistical intervals. Recheck the archive and
two-node timings with the [replay](TESTING.md#sixth-post-maintenance-regression).
The next candidate must include the 9lg and later controls, including
the explicit membrane and compartment rate histories. Keep the
9gc stage map as the historical December 22 baseline.

[9lx](reports/9lx/README.md) supports repeated plane catalyst additions.
[9ly](reports/9ly/README.md) verifies 120 original imports, 240 returns
and 660 continuations of each format. Retain the first #346 test result.
[9lz](reports/9lz/README.md) records the missing output after the first
spatial insertion under #347. [9ma](reports/9ma/README.md) fixes the
period and verifies both schedules on the same driver with 240 complete
comparisons and 60 suffixes. Include both jobs in round seven.

[9mb](reports/9mb/README.md) adds several implicit surface rods
in one file and fixes #348. Update the sequence and exchange references
only for the three explained seed-832 rows. [9mc](reports/9mc/README.md)
keeps the two #349 diagnostic exits. [9md](reports/9md/README.md)
records #350 and #352. Replay [9me](reports/9me/README.md) on all
available original inputs with the matching reader policy. [9mf](reports/9mf/README.md)
verifies 384 changes of mode and 576 plain C++ returns under #349.
Retain those controls when extending I04 and R07 to multiple terminal
states on an explicit plane.

Round seven [9mg](reports/9mg/protocol.md) fixes
`d42e60319858fe862514b603d11011e2bf38fb80` on December 25.
The 433 jobs and 633 comparisons include the earlier 408 jobs.
Both preflight and the independent 9lf replay passed. Compare
231 intervals including #208, and pin subsequent changes separately.

[9mh](reports/9mh/README.md) and [9mi](reports/9mi/README.md) add a
second terminal state to the explicit plane. Retain both target columns
and shared, silent and mixed bond observations. Include serial and MPI
tables under both edits in the following common regression. The
[joint assignment check](reports/9mj/README.md) covers #354 and the
fixture correction #355. Track #356 with a separate comparison of
[plane-first input](reports/9ml/protocol.md). Keep 9mg pinned.

[9mk](reports/9mk/README.md) accepts a plane-first conversion.
[9ml](reports/9ml/README.md) keeps 240 missing originals under #357
separate from the 48 rejected imports. [9mm](reports/9mm/README.md)
resolves #358 on all 48 inputs. Use the four 9mm/replay records in
the next regression. Continue through intermediate states and preserve
the original single-step controls and both declaration orders.

[9mn](reports/9mn/README.md) through [9mt](reports/9mt/README.md)
cover successive plane conversions. Retain the [original 72 starts](reports/9mp/README.md)
and both incoming cuts. Use the corrected six 9mt/audit tables for
#359 and #360 in the next common regression. Test both paths across
distributed restarts and add the second conversion during a restart.
Keep 9mg pinned to its existing 433 jobs.

[9mu](reports/9mu/README.md) and [9mv](reports/9mv/README.md)
retain the original #361 placement failures. Include the six
[9mw](reports/9mw/README.md) measured MPI tables in the next
common round and the four [9mx](reports/9mx/README.md) branch
addition tables. Keep the original 9ly controls. Test a single
catalyst acting on successive substrates. Distinguish adding a branch
from observing its first conversion.

[9my](reports/9my/README.md) through [9ne](reports/9ne/README.md)
support several substrate states on one catalyst. Keep the 9ne/series
tables, both rates in 9ne/rates and both [9ng measurements](reports/9ng/README.md)
in the next round. Keep all 12 original #369 differences apart from
the diagnostic. Continue with a third conversion after separate
reactivations and distributed transfers of the generating probability.
Keep 9mg unchanged. For the following round use the two updated
[9nf prefix references](reports/9nf/README.md) after #367. Preserve
the two exact 9mg comparison deltas for independent replay.

[9mg](reports/9mg/README.md) completed all 433 producers and the
archive replay. Keep 230/231 intervals and the three changed decisions.
For #370 increase the selected compartment count to 13 if the list
still agrees with [348000](reports/9mg/selection.tsv). Recheck all
other test counts against the candidate. Keep the [review selection
tests](tools/test_round_priorities.py) for #371. Include the four
[9nh](reports/9nh/README.md) and two [9ni](reports/9ni/README.md)
tables in the next round. Pre-register a P11 comparison of successive
site conversions and diffusion across three rank and worker layouts.

[9nj](reports/9nj/README.md) and [9nl](reports/9nl/README.md)
pass the 14 P11 gates on the same regional sample. Record 14 new
endpoints with a second serial comparison, and keep the 4 and 13
rare arrivals visible. Retain the original 127/128 cross-check,
[209 exact controls](reports/9nm/README.md) and [ordered retries](reports/9no/README.md)
for #373. [9nn](reports/9nn/README.md) extends I04 and R07 to separate
adapter products on one explicit membrane site. Keep the corrected
[9nr](reports/9nr/README.md) three-speed set, both [9ns](reports/9ns/README.md)
counter and geometry controls, and the original #376 and #379 deltas.
Continue with release after conversion, changes to each reverse rate
and distributed ownership across those cuts. Keep #101 open.

[9nt](reports/9nt/README.md) and [9nu](reports/9nu/README.md)
verify early and late release as well as the ten unbound controls.
[9nv](reports/9nv/README.md) checks both restart origins. [9nw](reports/9nw/README.md)
verifies the converted pair binds across a face, migrates, then
releases on two hybrid ranks. Keep 9nu/review and both regional tables
per driver in the next common round. Preserve #380–#382 separately.

Round eight [9oa](reports/9oa/protocol.md) pins `8478e0bc92ed63c8eeab7893687a41dbd0fb3c45`
for 468 jobs and 712 table comparisons. PBS 348064 prepared the
review and 348065 replayed all three 9mg changes. Retain the 16
expected nonzero results, #208 and the shared sample distinction
for 259 interval rows. Keep solver and driver changes after this
commit on their own schedules.

Round eight keeps both failed [#383](https://github.com/LifeWorks/GROOVE/issues/383)
observer launches and the [driver correction](reports/9oa/driver_corrections.tsv).
348155 used the same solver and parent 348075. It reproduced all
102 trace records. Include the observer and ledger checks again on
the next common revision.

Following the freeze, [9nx](reports/9nx/README.md) extends I05 and
M09. Keep [9ny](reports/9ny/README.md), [9ob](reports/9ob/README.md)
and the distributed [9nz](reports/9nz/README.md) and [9oc](reports/9oc/README.md)
in the next regression. Exercise actual binding and release of the
new same-side partners separately. Keep #335 on fresh stock starts.

[9of](reports/9of/README.md) covers the new CT and DJ contacts
through 72 returns. [9oh](reports/9oh/README.md) covers 12 actual
bonds, one formed across ranks, with the first observable sample
after the initial restart. Keep #384 and #385 in the next common
suite. Preserve the two failed jobs under 9oe and 9og.

P02 [9oi](reports/9oi/README.md), [9oj](reports/9oj/README.md)
and [9ok](reports/9ok/README.md) add mixed stochastic translations
to the original prescribed slab controls. Retain both the 62-group
and single-dimer cases. Keep rotational propagation, full reaction
history and original process restart files separate.

[9ol](reports/9ol/README.md) and [9om](reports/9om/README.md)
extend I04 and R07 to ordered U, P and Q starts. Carry both edit
schedules and the serial returns forward. Compare deterministic
workers and region histories separately. Histories with multiple
different parent states leading to the same product and cyclic
state graphs remain separate work.

Keep [9on](reports/9on/README.md) with the direct and cut
deterministic paths and [9oo](reports/9oo/README.md) for regional
transfers. Extend the comparisons to each of the six orders of U,
P and Q in the molecule file. Keep the order fixed on each restart.

[9op](reports/9op/README.md) tests intermediate and final products
at index zero. [9oq](reports/9oq/README.md) verifies all six state
declarations at 27 placements under both edits. Keep the label and
named-count comparisons against 9om. Test both single and mixed
slab populations for rigid motion after 9oj and 9ok.

P02 [9or](reports/9or/README.md), [9os](reports/9os/README.md)
and [9ot](reports/9ot/README.md) cover rigid rotations, mass
centers, idle streams and mixed-process restarts of the free step.
Keep the original translation controls. [9ou](reports/9ou/protocol.md)
retains direct single-owner records separately from missing returns
under #388 and the original clock finding #386. Use the [independent
reader](reports/9ov/protocol.md) after #387.

[Round eight](reports/9oa/README.md) at `8478e0bc` finished all 468
jobs. Keep the 16 expected nonzero results, two #383 interruptions
and both strict reviews. Only `9lt_plane_multi` changed. The [adjacent
runs](reports/9ow/README.md) isolate #359. Use the [corrected table](reports/9ow/after.tsv)
for the next revision. Retain 259 intervals including 14 sensitivity
rows, the original #208 miss and all 144 P0–P11 assignments. Add
focused work after 9nw separately, starting with [9ny](reports/9ny/README.md).

[9ov](reports/9ov/README.md) recovers all 22 single-owner origins,
[9ox](reports/9ox/README.md) measures the extra state trials in
#389, and [9oy](reports/9oy/README.md) preserves exact deterministic
continuations across layouts. Include all three in the next common
revision. Keep the #386, #387 and #388 records distinct. Test a new
distributed trajectory from these absolute times with a fresh seed,
then check same- and changed-rank manifest restarts.

[9oz](reports/9oz/README.md) adds serial-to-distributed origins
for independent, fixed populations of single-site points. Carry
the explicit new seed and the original absolute time into P8–P10.
[9pc](reports/9pc/README.md) checks all 22 origins and 66 returns
after #390. A distributed manifest already has its own seed.
Next test retained observable totals, dynamic populations and point
bonds separately. Keep unsupported source histories explicit.

[9pd](reports/9pd/README.md) now accepts converging conversions
where the point's declared origin fixes a unique path. Keep the
same-origin ambiguous case and cycles separate. [9pe](reports/9pe/README.md)
covers 180 stock imports and 360 returns. Continue with the
[deterministic](reports/9pf/protocol.md) and [regional](reports/9pg/protocol.md)
layouts. Preserve the old 9om and 9oq paths.

[9pf](reports/9pf/README.md) checks the shared plane product with
660 identical worker trees and 60 native suffixes. [9pg](reports/9pg/README.md)
adds two sets of 270 regional segments, 1,140 frames and 534 migrations
each. Keep these in the next common round with the original 9on/9oo
single-path controls. Distinguish same-origin branches from disjoint
origins when testing future conversions.

[9ph](reports/9ph/README.md) and [9pk](reports/9pk/README.md) extend
distributed point origins to changing independent populations.
Preserve the next ID after total removal and include prior labels
once per imported frame. Keep the #391 and #392 observer failures
with their evidence. Include the 36 origins in the next regression.
Next handle point bonds and the previous encounter records used in
the following diffusion step.

Run [9pa](reports/9pa/protocol.md) at `c8784b2a` with 495 jobs, 784
table checks and all P0–P11 assignments. The [prepare and prior replay](reports/9pa/reviews/receipts.tsv)
verified the new reference set and the original #359 difference.
Freeze solver, drivers and decisions while independent development
continues.

[9pm](reports/9pm/README.md) admits dynamic dimers and surviving
encounters in serial point origins. Preserve [9pl](reports/9pl/README.md)
and #393. Follow the eight network imports with [9pn](reports/9pn/protocol.md)
and separate contact-state and removal cases.

[9pn](reports/9pn/README.md) checks all 19 stock point checkpoints
and 76 repartitioned or same-size continuations. Include the 266
segments and all three tables in the next common revision. Continue
with signed contact labels, switches to a new kernel and point
bonds across turnover.

Preserve [9po](reports/9po/README.md) for #395. [9pq](reports/9pq/README.md)
and [9pr](reports/9pr/README.md) verify the free-site exclusion and
153 stateful point imports through step ten. [9pr](reports/9pr/bound.tsv)
also identifies a separate set of 218 bound-peer histories in 9po
and 9pr. Follow [9ps](reports/9ps/protocol.md) for #396 and keep
all unaffected encounters, event decisions and trajectory rows.

[9pp](reports/9pp/README.md) records #394. The fourth 9pa partial
review covers 152 finished jobs and 273 tables. Keep the original
13-test expectation and the observed 15 for `9lh_directions` visible.
Before freezing the tenth common revision, verify the selection against
the pinned serial log and include the two new transit names.

[9ps](reports/9ps/README.md) and [9pt](reports/9pt/README.md) resolve
#396 on `ed665a8f`. Include the new state, release and turnover tables
in the next common round with [9pu](reports/9pu/README.md).
[9pv](reports/9pv/README.md) measures the per-rank communication change.
Next extend I04 and R07 to explicit plane states that can return to
their initial substrate, including a rate change at a conversion step.

[9pw](reports/9pw/README.md) admits one isolated conversion cycle.
[9px](reports/9px/README.md), [9py](reports/9py/README.md) and
[9pz](reports/9pz/README.md) cover two stock serial imports, returns,
independent distributed and deterministic workers. Preserve the
unambiguous acyclic cases and these new cycle controls. Next allow
a single starting state to reach one terminal by two routes. Check
step budgets, shared and silent labels and the specific catalyst that
generated an encounter. Keep #101 and P0–P11 on the common rounds.

[9qb](reports/9qb/README.md) and [9qc](reports/9qc/README.md)
support a single split and rejoin of two paths from one initial
plane state. Keep the setup discrepancy in #397. The unmodified
serial model in [9qd](reports/9qd/README.md) and the calibrated
control in [9qe](reports/9qe/README.md) explain why adding even
a zero-rate shortcut changes a contact. [9qf](reports/9qf/README.md)
covers 144 starts with 288 original imports and 288 returns.
Run the same two routes through [9qg](reports/9qg/protocol.md)
and [9qh](reports/9qh/protocol.md).

The tenth partial review of 9pa checks 641 tables for 400 finished
jobs. Keep the interrupted #247 import and its original three rows,
and retain #394 as a different count on the current candidate.
For the next round include both complete paths and the incomplete
second legs without selecting on the endpoint.

[9qg](reports/9qg/README.md) verifies the two histories on 432
spatial segments. Add an independent P11 comparison with both
routes open initially, comparing each route probability and all
five displacements. Predeclare the intervals and keep all failed
seeds and the #208 comparison separate.

[9qh](reports/9qh/README.md) covers 1,296 deterministic segments.
[9qi](reports/9qi/README.md) passes the 17 prespecified P11
intervals across three layouts including a step-five change of
grid. [9qj](reports/9qj/README.md) matches all 128 serial paths
and stock restart checks. Add this family to the next candidate.

The [ninth full round](reports/9pa/README.md) on `c8784b2a` has all
495 expected exit statuses and 784 matching tables. The complete
review and Git replay retain #394 on `9lh_directions`. Check its
15 selected names against the next pinned serial inventory before
submission. Preserve the [184 assignments](reports/9pa/priorities.tsv),
#208 and the seven [log-only intermediate reviews](reports/9pa/reviews/log_only.tsv).
Refresh both production and review receipts at each batch.

[9qk](reports/9qk/README.md) fixes #398 at startup. [9ql](reports/9ql/README.md)
admits rigid serial origins under `--distributed` and [9qm](reports/9qm/README.md)
checks 84 segments from two serial formats. Keep the measured
[9qn coordinate differences](reports/9qn/README.md) separate from
the exact same-format layout results. Next exercise original
explicit plane inputs, turnover with retired IDs, compartment
crossings and rate edits at a spatial restart.

[9qo](reports/9qo/README.md) archives 256 original explicit plane
cuts. [9qp](reports/9qp/README.md) checks the same 24 selected
seeds at steps one and four in 144 segments. Preserve all four
route histories and keep the balanced panel separate from 9qi.
[9qq](reports/9qq/README.md) and [9qr](reports/9qr/README.md)
apply pending rate changes and batches on the new rigid owners.
Keep the original #399 test failures and the 66-test retest.
Continue with retired IDs, signed counters and compartment passages.

[9qs](reports/9qs/README.md) retains 20 population cuts with
native and RX1 handoff, including four empty cuts and the #400
reader failure. [9qt](reports/9qt/README.md) checks TX1 across
two resident transfer channels. Keep these in the next common
revision, including repeated rate changes on the new owners.

The [tenth comparison](reports/9qa/protocol.md) pins `7819e46c`.
[349280 and 349281](reports/9qa/inventory/receipts.tsv) verify all
21 test counts, including 15 in `9lh_directions`. The [prepare job](reports/9qa/reviews/349282.log.txt)
passes and [349283](reports/9qa/reviews/349283.log.txt) reproduces
the unchanged 9pa #394 result. Preserve 16 expected nonzero exits,
#208, two-node profiles and 262 distinct statistical comparisons.
Keep subsequent point changes separate from the 517 pinned launches.

**9qu–9qv.** Keep point imports with earlier rates and pending
members in I05/P01. [Writer selection](reports/9qu/README.md)
and [220 segments](reports/9qv/README.md) include turnover, mixed
state and binding channels and a disabled channel. Preserve the
native and text subsets separately in the next common revision
after 9qa. Carry serial contact text selection forward in I04/R07.

**9qw–9qz.** Keep the [1,600 original and adjusted cuts](reports/9qw/README.md)
and both directions of [exchange](reports/9qx/README.md).
The [strict import](reports/9qy/README.md) exits 1 on three original
box pairs (#402). [Returns](reports/9qz/README.md) preserve all
five C++ readers, including the differences in #126, #130 and #131.
Extend the contact path to multiple rates and mixed declarations.
For the tenth common revision retain [two original profile failures](reports/9qa/driver_corrections.tsv)
and strict raw PMPI differences after #398. [#401](https://github.com/LifeWorks/GROOVE/issues/401)
requires two startup allgathers in place of the two previous broadcasts
for fresh rigid runs, with the old manifest counts unchanged.

**9rb–9re.** Keep the [contact source and stage checks](reports/9rb/README.md),
[4,480 bidirectional records](reports/9re/README.md) and all three #402
rejections. Next compare multiple edits and mixed declarations. In 9qa
[5,571 retired entries](reports/9rc/README.md) explain both changed
addition tables. Reconcile communication and remaining histories
independently. Retain zero-duration PBS failures with their original
scheduler reports under [#403](https://github.com/LifeWorks/GROOVE/issues/403).

**9rd and 9rf–9rl.** Compare the [five profiles](reports/9rd/README.md)
and keep both original PMPI exits. The [rate sweep](reports/9rf/README.md)
resumes 1,150 of 1,152 edits and identifies the two refused reactivations
under #404. Preserve both [original writers](reports/9rg/README.md), the
[initial import verdict](reports/9ri/README.md), [system holds](reports/9rj/README.md)
and [order ablation](reports/9rk/README.md). Keep [320 exact native
continuations](reports/9rl/README.md) for #405 and #408. Complete a
fresh cross-language replay of conversions with binding including
the previous substrate in #406 and the six new #402 cuts. Keep original
and returned labels, event totals and stream comparisons separate.

**9rm–9rn.** Keep [640 exact Rust restarts and 634 original
imports](reports/9rm/README.md). The six #406 encounters have a
distinct conversion and a matching old binding probability. All six
remaining refusals are measured #402 overlaps. Keep the [1,722 stock
reader runs](reports/9rn/README.md) and the two separate comparisons.
For rate edits and additional reaction classes, record cut agreement,
tail agreement and stock behavior separately.

**9ro–9rt.** Retain the [launch directory comparison](reports/9ro/README.md)
and [27 changed checkpoint tables](reports/9rp/README.md). Verify each
changed history and snapshot digest, and keep the strict table verdicts.
[Eight mixed free orders](reports/9rq/README.md) use relative reverse
numbers on the product side. Reproduce the [first failure](reports/9rr/README.md),
[623 accepted cuts](reports/9rs/README.md) and [559 immediate returns](reports/9rt/README.md).
Extend shared observable labels and rate edits across these declarations.

**9ru–9sa.** Keep the tenth round strict against its original tables.
[11 fixed](reports/9ru/README.md) and [18 dynamic](reports/9rv/README.md)
tables reproduce each change in saved histories after #396. Together with
[9rd](reports/9rd/README.md), cross-check all 34 changes against both
review manifests before carrying them forward. [Five session probes](reports/9rz/README.md)
agree with ordinary retries. Retain the launch settings.

Repeated label declarations share one displayed sum. [9rw](reports/9rw/README.md)
fixes the stock reference, [9rx](reports/9rx/README.md) the PS1 free
subtotal and [9ry](reports/9ry/README.md) the opposing directions with
recoverable unmarked counts. Retain the [1,504 stock returns](reports/9sa/README.md),
including the 352 rewrites. Next test rate changes on the mixed
declarations and verify that distributed origins preserve the subtotals.

**Tenth comparison, 9qa.** All [517 jobs](reports/9qa/README.md) have
the planned exits. Both 353625 and 353702 returned 1. Retain 34 changed
tables, 33 changed decisions and all 111 earlier attempts. The physical
and protocol checks reproduce the [9sb manifest](reports/9sb/README.md).
Keep 275/276 intervals and 261/262 distinct results, including #208.

**Eleventh comparison, 9ra.** Use `fb8cc61c` and the [529-job protocol](reports/9ra/protocol.md).
Preflight covers all 21 selections. 353741 passed and 353750 restored
the previous strict result. The first production job was 353799.
Keep the eleven rounds separate. The [9sc order correction](reports/9sc/README.md)
is later than this candidate. Carry the [9sd distributed inputs](reports/9sd/README.md)
and [9sf equal-step checks](reports/9sf/README.md) forward. Validate
transition and lifetime statistics for point reactions across owners,
migration, imported states, output and changing rank counts.

* Retain [9sg](reports/9sg/README.md) for P9 point transition clocks,
  rate edits, owner votes, NRDM7 and 2 to 4 and 2 to 1 rank coverage. After
  [#416](https://github.com/LifeWorks/GROOVE/issues/416) and the
  [#384](https://github.com/LifeWorks/GROOVE/issues/384) observer correction,
  complete [9sj](reports/9sj/protocol.md) on the original 9rq and 9rw
  inputs. Include homodimers, multiple same-step events, template additions
  and variable populations in the next validation.
* Keep the [9sh replay](reports/9sh/README.md) in the next common version.
  Require the eight exact PB1 header changes against 9jo, plus the
  remaining 24 unchanged files, all RNG and trajectory controls and the
  16 original missing-radius outcomes. Retain the 9ra strict failures.

**Point transition clocks and edits, Dec 25.** Keep the single-byte
agreement test in [9si](reports/9si/README.md) and the original observer
and initial-row failures in [9sj](reports/9sj/README.md),
[9sk](reports/9sk/README.md) and [9sm](reports/9sm/README.md).
[9sn](reports/9sn/README.md) passed all ten PBS jobs on `31d8bb82`.
[9sp](reports/9sp/README.md) adds both clock probes to the next
candidate alongside the mixed and competing cases. Keep the original
placement refusal [9so](reports/9so/README.md) separate. Preserve
9ra at `fb8cc61c` with the #415 outcomes. Continue I04 and R07 with
unmarked shared counters and extend P01 to the remaining combinations.

**Shared point observations, Dec 25.** [9sq](reports/9sq/README.md)
reproduces #421 and verifies 24 first-step visits after the correction.
Keep the default 9ry refusals. With independent counts [9sr](reports/9sr/README.md)
restores 623 original cuts and [9ss](reports/9ss/README.md) covers
the 24 step-three origins on MPI. Include the corrected subtotal
probe, both 9sr tables and both 9ss tables at the next freeze.
For I04 and R07 compare planar conversions with the unmodified stock
program on [9st](reports/9st/protocol.md) and [9su](reports/9su/protocol.md).

**Planar point changes, Dec 25.** [9sw](reports/9sw/README.md)
and [9tb](reports/9tb/README.md) preserve separate strict comparisons
for centered membrane and mixed point reactions. [9sx](reports/9sx/README.md)
covers rank changes. Retain [9sz](reports/9sz/README.md) as a control
for #130, along with the original single-declaration results. Keep the
strict #402 and #424 records and the initial #423 and #425 failures.
Next exercise independent edits to explicit arrows, including a
reversible conversion interleaved with an independent free change.
Add those checks and both planar directions to the next frozen suite.

**Eleventh frozen run and new candidate, Dec 25.** The
[9ra review](reports/9ra/README.md) and Git replay retain all seven
changed decisions. See [9sh](reports/9sh/README.md) for parent returns,
[9tj](reports/9tj/README.md) for worker order and [9tg](reports/9tg/README.md)
for the missing mixed reader control. The [9ta plan](reports/9ta/protocol.md)
pins 555 jobs and 879 comparisons on `22a1bed5` including both
independent contact arrows. Keep #208 and #222 open. Investigate
first-step synchronization of the rigid and reactive P11 workloads
with [9tn](reports/9tn/protocol.md), preserving every published timing.

[9tk](reports/9tk/README.md) covers a contact partner on the same
face or in solution next to a mixed rule. [9tm](reports/9tm/README.md)
tests additions with a free state change and 384 rank segments on
that solver with a later comparison script. Include its three output
tables in the next freeze. Continue the remaining I04, I05 and R07
combinations, dynamic ownership, restart interoperability and P11
profiles under #101. Keep #98 and #102 deferred.

**P11 entry and current planar restarts, Dec 25.** [9tn](reports/9tn/README.md)
reproduces all 96 historical timing medians. [9to](reports/9to/README.md),
[9tp](reports/9tp/README.md) and [9tq](reports/9tq/README.md) isolate
setup latency with passive and synchronized probes. Retain ordinary
full 20-step timing and both diagnostic modes. [9ts](reports/9ts/README.md)
removes repeated directory setup, with all non-time fields unchanged.
Include the 9tq cut table on the next common version. Keep the
two-node timings as separate diagnostic evidence.

The [9tr full-cache comparison](reports/9tr/README.md) now confirms
the 16 original and 16 matched returns from current PB1 exporters,
including 224 intermediate and final frames. Preserve the limited
708-value control, corrected count in #432, 9jq terminal replay and
unmodified stock timeouts under #222. Include all four 9tr result
tables in the next common version. Continue joint point dimer classes,
changes of writer and grids, and new additions under I04/I05/R07/P01.

**Dimer classes, Dec 25.** [9tt](reports/9tt/README.md) keeps
the three cumulative association counts in native v52 and the
existing serial text histograms. Preserve #433. [9tw](reports/9tw/README.md)
adds six per-step class fields for such models. Require the 160
[9tx segments](reports/9tx/README.md) on the next common version.
Keep the previous single-class layout and apply the original rate
guards. Compare [9tu](reports/9tu/protocol.md) with the Rust serial
output and all [9tv cuts](reports/9tv/protocol.md). Continue I05 with
a first lower-face batch added during a bulk continuation, a second
lipid and further rate changes.

**Multi-class point exchange and additions, Dec 25.**
[9tu](reports/9tu/README.md) keeps 16 original controls. Require
all 12 [9tv tables](reports/9tv/README.md) in the next common run,
including 160 fresh comparisons, 160 cuts and 720 downstream frames.
[9ty](reports/9ty/README.md) permits the first membrane addition in a
fixed soluble box. Retain [9tz](reports/9tz/README.md) for both
writers, independent edits and 96 rank segments. Next cover contact
conversions alongside release-triggered changes, including the
serial reaction list, rate edits, counters and distributed ownership.
Keep the open geometric, population, interoperability and performance
work under #101 and the independent #208 and #222 criteria.

**Release counts and mixed contact records, Dec 25.**
[9ub](reports/9ub/README.md) fixes #434 after the placement decision
and covers all six event fields after additions. Include its fast
table alongside 9tz and 9tx in the next common version.
[9uc](reports/9uc/README.md) resolves both serialized references
for a binding with a free action on release and a separate point
contact conversion. Keep [9ud](reports/9ud/README.md) as the fixed
original archive and all nine [9ue](reports/9ue/README.md) result
tables. Preserve three strict nonzero exits, #435 heading attempts,
#126, #130, #402 and #436. Include all three original-reader
[9uf](reports/9uf/README.md) returns. Next test multiple edits to
the three channels, signed and shared labels, then redistribute after
each edit. Follow up on reverse index one independently.

**Rate histories and resident passages, Dec 25.** Include all
[9ug](reports/9ug/README.md) paths, the [9uh](reports/9uh/README.md)
held controls and [9ui](reports/9ui/README.md) segments at the next
freeze. These verify the release links, label subtotals and rate
edits through multiple owner grids. [9uj](reports/9uj/README.md)
adds passages for previously declared residents. Include the
[9uk](reports/9uk/README.md) serial paths and [9ul](reports/9ul/README.md)
owner histories. Extend slot 3 coverage with [9um](reports/9um/protocol.md).
Next cover binding between residents added by a reaction-only edit
and independent reverse-index controls. Keep #208, #222, the seven
earlier changed decisions and all P0–P11 work in scope.

**Twelfth frozen run and current changes, Dec 25.**
[9ta](reports/9ta/README.md) completed all 555 planned exits and
879 tables. Preserve both strict failures. [9us](reports/9us/README.md)
and [9ut](reports/9ut/README.md) verify all three worker changes
from the original declaration order. Use these three verified
references for the next round. Keep #208 at 27/28 and maintain
the [full P0–P11 index](reports/9ta/priorities.tsv).

[9um](reports/9um/README.md) covers both original resident slots.
[9un](reports/9un/README.md) through [9up](reports/9up/README.md)
cover reaction-only additions for same-side binding, including
16 cross-owner events. [9uq](reports/9uq/README.md) and
[9ur](reports/9ur/README.md) isolate #436. Preserve 48 sub-radius
stock frames across both reverse indices and template orders.
Include the new resident panels and the 960 frames at the next
freeze. Next extend additions to existing rigid partners outside a
compartment. Continue dynamic ownership, cross-language handoffs,
P11, #101 and #222 with all original limits.

**New rigid products and the next freeze, Dec 25.**
[9uu](reports/9uu/README.md) extends fixed rigid additions in a box
or sphere to new binding products on existing templates. Include
the [9uv](reports/9uv/README.md) serial profiles, [9uw](reports/9uw/README.md)
distributed returns and both [9ux](reports/9ux/README.md) and
[9uy](reports/9uy/README.md) for the contact introduced by the edit.
Preserve all 216 serial paths, 936 distributed segments and the
eighteen cross-owner additions at the initial cut.

The [9ua protocol](reports/9ua/protocol.md) fixes 594 jobs and 944
tables on `0bc23b82`, including 26 planned nonzero exits.
Keep all earlier strict comparisons, #208 and #222. Continue I04,
I05, R07 and P01 with variable populations and additions to existing
products only when their existing encounter identities are preserved.
The remaining #101 work and all P0–P11 decisions stay in scope.

[9uz](reports/9uz/README.md) adds new reversible products on
resident rigid templates during soluble turnover. Keep the two
[serial](reports/9vb/README.md) [orders](reports/9vd/README.md)
and their [distributed](reports/9vc/README.md)
[continuations](reports/9ve/README.md) for the next revision.
Keep the corrected validation for #438 and #439 alongside the first
attempts. Extend resident products to single-site point partners next.

[9vf](reports/9vf/README.md) introduces point products between
resident types. Preserve [mixed and planar binding](reports/9vg/README.md),
the [three-way radius refusals](reports/9vh/README.md) and
[distributed births between additions](reports/9vi/README.md).
Use the [table replay](reports/9vi/check.py) on all three protocols.
Continue R01 with axial activations on existing tracks.

[9vj](reports/9vj/README.md) extends resident declarations to axial
and mixed tracks. Include [suspend and resume](reports/9vm/README.md),
[seven distributed layouts](reports/9vk/README.md) and
[96 serial starts](reports/9vl/README.md). Preserve both nonzero
returns. [9vn](reports/9vn/README.md) locates the first conflicting
free pair under #442 and #443. [9vo](reports/9vo/README.md) replays
the evidence from Git alone. Keep #80 separate. Continue R07 and I04
on combinations of state changes, multiple partners and additions.

[9vp](reports/9vp/README.md) adds point contacts and free changes
on existing types. Keep [multiple owners](reports/9vq/README.md)
and the original [seven-cut comparison](reports/9vr/README.md).
[9vs](reports/9vs/README.md) isolates #448. The [recovery fix](reports/9vt/README.md)
restores all 44 paused frames in [9vu](reports/9vu/README.md)
and preserves [all owner segments](reports/9vv/README.md).
Keep #449's four planar frames, the [stock controls](reports/9vw/README.md)
and [diagnostics](reports/9vx/README.md) distinct. Do not count
the partial combined copy as completed. Continue I05 and P01 on
marked text origins at intermediate edits, including schedules,
and retain the full 9ua outcomes before comparing the next solver.

[9vy](reports/9vy/README.md) selects the PC1 writer before the
point scatter. Retain the [seven cuts](reports/9vz/README.md)
and unmarked controls. Continue P01 and R07 on free recovery
followed by contact within a single owner step. Verify two
committed labels, cancellation and a change of partition.

**Regression coverage to retain.** Use the [first-round record](STATUS.md#9ga-维护前首轮同版回归)
for #224–#227 and the historical checkpoint comparisons.
[9ha](STATUS.md#9ha-球内刚体增减) extends single-template turnover to a
sphere. [9hd](reports/9hd/README.md) covers successive pair-rate edits
during turnover. Keep #234 as a negative control on ambiguous serial
writers. Include the six [9he](reports/9he/README.md) permutations with
the inventory correction for #235, the [9hf](reports/9hf/README.md)
compartment and binding changes and [9hg](reports/9hg/README.md)
worker checks. The TX1 return works after #236. The [9hh](reports/9hh/README.md)
release displacement on 3bb953a restores all 1,272 return frames.
Keep #237 and #238 on their original versions.

Keep the 31 additional second-round comparisons and the [1–64 worker
sweep](reports/9gc/threads/results.tsv), [restart chain](reports/9gc/chains/chain.tsv)
and [hybrid results](reports/9gc/hybrid/summary.tsv). Retain the [9hi
free state, source and sink rate changes](reports/9hi/README.md) and
[9hj workers](reports/9hj/README.md) after #239 and #240. Check free
and bound parent creation and point removal changes on
[serial, Rayon, deterministic MPI and hybrid](reports/9hk/README.md)
and [distributed MPI and hybrid](reports/9hl/README.md). Include the
[serial catalytic edits](reports/9hm/README.md), [interleaved state
changes](reports/9hn/README.md), [worker continuations](reports/9ho/README.md)
and [distributed removal at both endpoints](reports/9hp/README.md).
Use the corrected checks for #241 and #242. Preserve the original
limits on serial exchange and species additions.

The [issue handoff](MAINTENANCE_RECOVERY.md#github-问题与验收范围) distinguishes
unresolved evidence from version-specific corrections and deferred work.
Keep the three planar grids separate from the sampled integral tests
and from #208.
The [direct grid](reports/9hq/README.md) retains #229, #243 and
incomplete original data for #222. Job 318478 returned 220 of 352
values before its four-hour limit. Keep the 132 original omissions
and the [two later continuations](reports/9hs/chain.tsv) separate. The [independent integral](reports/9hr/README.md)
passed at all 1,056 radii. PBS 318937 repeated this check from the original jobs.
After 318478 timed out, [318966](reports/9hq/review/job.log.txt) verified
the 220 available rows, 132 omissions and all independent integrals.
Use the PBS receipt for the original -29 verdict. The driver correction
for #245 passed all six completion checks.
[319284](reports/9hq/recovery/prepare.log.txt) rebuilt both original
objects and restored all 220 saved rows from Git alone. The
[input recovery procedure](TESTING.md#rebuilding-the-plane-inputs)
performs no integration. Do not add its 220 rows to the original count.

[9cv](reports/9cv/README.md) reruns the P7–P11 point controls together
with the P0–P6 regressions on 13921dc. It checks exchange timing and 92 packaged
continuations after the [GUI checks](reports/9ct/README.md) and the
[rollback correction](reports/9cs/README.md). Check [current coverage](FEATURE_MATRIX.md)
and the [resume record](STATUS.md) before extending a model. Retain
the C++ defaults until the production review and release approval.

The agreed route is **Serial → Rayon → Deterministic MPI + Rayon → Distributed MPI + Rayon**. The numbered
migration history below describes work already performed. Use the
priorities here for new work, including any further MPI changes.
Keep the existing MPI runner operational and regression-tested throughout.

Use the [P7–P11 work list](#issue-101-work-list) to resume the distributed
stages of [#101](https://github.com/LifeWorks/GROOVE/issues/101). Keep P0–P6
as regression controls as each distributed stage advances.

| Priority | Deliverable | Verification before advancing |
| --- | --- | --- |
| P0 | Serial correctness and compatibility | Compare fresh runs, native splits and serial exchange against independent C++ controls. Record model-specific scope, exceptions and error bounds. Exercise chains beyond three members, multiple products, surface networks, older formats, original input populations and downstream readers. Resolve or explicitly account for remaining differences before treating a kernel as the reference. |
| P1 | Optional Rayon build | Keep default features serial. Isolate the thread pool from model state. Verify a clean-cache serial build with Cargo offline and locked, optional feature builds, MPI-only builds and archived source rebuilds. |
| P2 | Shared spatial search, distances and independent motion | Call the same numerical routines from serial, threaded and rank-local paths. Match exhaustive contacts, original pair order, coordinates and RNG consumption. |
| P3 | Reproducibility across thread counts | Compare outputs and native states for 1, 2, 4, 8, 16, 32 and 64 workers against pure serial. Change worker count on resume, including both directions between serial and threaded runs. Exercise sparse cells, ties, empty chunks, rejected moves and repeated restarts. |
| P4 | PBS scaling measurements | Test 1–64 threads on appropriately allocated compute nodes. Report serial and single-thread baselines, wall time, speedup, efficiency, memory, work size and output checksums. |
| P5 | Distributed MPI coverage | Extend ownership, migration, ghost exchange and distributed decisions. Test conservation, rank-count changes, legacy MPI modes, empty owners and output reconstruction. |
| P6 | MPI with Rayon per rank | Reuse the P2 computations within ranks. Check process and thread placement, rank × thread budgets per node, output identity, recovery and scaling at fixed total cores. |
| P7 | Extend the existing MPI transport interface | Exercise the same exchange contract with test transports and Open MPI. Recheck deterministic MPI and hybrid results. |
| P8 | Three-dimensional domain decomposition | Verify rank-local motion and search, unique ownership, migration and ghost updates against serial controls. |
| P9 | Distributed reaction execution | Verify local and cross-domain association, dissociation, conflict resolution and migration of changing complexes. |
| P10 | Neighbor communication, dynamic load balancing and distributed I/O | Trace communication, measure imbalance and reconstruct output and checkpoints across rank counts. |
| P11 | Scientific validation and scaling | Pass predefined ensemble comparisons and report strong and weak scaling for distributed MPI and MPI + Rayon. |

For serial, Rayon and deterministic MPI, preserve the serial decision
order and MT19937 draw sequence throughout the rewrite. Initially
prepare random proposals in serial order, compute independent transforms
or distances into indexed slots, then commit in the original order.
Keep variable-length retries and conflict decisions ordered. Avoid
unordered floating-point reductions. Keep thread settings, pool handles
and rank placement out of fingerprints and checkpoints. MPI communication
stays on the initializing thread unless the runtime is verified to support
the required thread level.

An optional dependency can still affect Cargo resolution. Before P1
lands, test a clean offline checkout with an empty Cargo home, including
lockfiles, source archives and their source manifests. Keep the serial
workspace dependency-free if optional dependencies would require
registry access. Never assume the login node's package cache is available
on a compute node.

At each submission compare zeke, maggard, rose, craven, capybara and kevlishvili. Check free capacity on eligible nodes and queue backlogs. Choose the less busy queue that can supply the requested placement. See [queue selection](TESTING.md#queue-selection).

Use PBS for every benchmark, full build, ensemble, MPI job and other
heavy computation. Request sufficient CPU slots for the actual workers.
Keep lightweight checks single-job on the login node. For each stage
update tests, user documentation, TESTING.md and STATUS.md with the
tested revision, PBS IDs, remaining exceptions and exact resume commands.

### Distributed MPI acceptance criteria

P7–P11 are required for rewrite completion. Keep Open MPI as the backend
through P11. Expose distributed execution as an explicit opt-in mode and
retain deterministic MPI for exact comparisons. Document model coverage
and reject unsupported combinations explicitly. Only the distributed mode
may use independent random streams and statistical trajectory comparisons.

**P7.** Extend [`Exchange`](src/distributed.rs) for sparse neighbor
exchange, reusing existing routing and collective operations where suitable.
Define message ordering, empty participation and error handling. Keep MPI
calls in the [Open MPI backend](mpi/src/transport.rs). Run contract tests
with a test transport and with 1, 2 and 4 MPI ranks, including empty owners.
Verify unchanged deterministic outputs, restarts and serial-only builds.

**P8.** Partition space in three dimensions. Each rank retains its owned
particles and complexes plus the ghosts needed for interactions. Perform
translation, rotation and neighbor search locally. Test face, edge and
corner crossings, long complexes, moves spanning several domains and
stale ghost removal. Compare owned IDs and contact pairs to a serial
reference on identical snapshots. Count each physical pair once.

**P9.** Evaluate probabilities and commit local events on the owners.
Coordinate competing cross-domain events among the affected ranks.
Specify how random streams are seeded, migrated and restored. Exercise
a reversible model that binds across a boundary, migrates as a complex,
splits and refreshes ghosts in one continuous run. Check reciprocal bonds,
unique ownership, event accounting and conservation after each transition.
Ordinary steps must work without a complete graph or event arbiter on rank zero.

**P10.** Use neighbor exchanges for routine halo updates and boundary
events. Trace message volume, collective calls and waiting time. Verify
ordinary steps avoid gathering or broadcasting the full population.
Measure load before and after dynamic repartitioning on a clustered case.
Write rank-local output and checkpoint shards with a shared manifest.
Verify merged output and continuation on the same and changed rank counts,
including empty partitions and a restart immediately after migration.

**P11.** Before running ensembles, record observables, seed counts,
equivalence bounds and the statistical decision rule. Compare diffusion,
reaction kinetics and complex-size distributions against validated serial
controls. Repeat with different rank and thread counts and after restart.
Run PBS strong scaling at fixed total work and weak scaling at fixed work
per rank, including multi-node runs. Report hardware, placement, timings,
efficiency, communication cost and load imbalance. Publish the evidence
alongside exact deterministic regressions on the same revision.

### Issue 101 work list

The [same-solver checklist](reports/9aca/README.md) and
[full job index](reports/9va/priorities.tsv) supersede the planning
status below. The table retains the 2026-12-22 baseline and exceptions.

The [GitHub checklist](https://github.com/LifeWorks/GROOVE/issues/101)
tracks five required stages in order. It was open with all five boxes
unchecked on 2026-12-22. Review the [current P0–P11 results](FEATURE_MATRIX.md#p0p11-验收)
and [stage-to-job mapping](PRIORITIES.tsv) before marking any stage complete.
The [second-round audit](reports/9gs/README.md) on e3ef775 and
[final audit](reports/9gc/README.md) on a830979 retain P0–P6 alongside
P7–P11. The [full replay](TESTING.md#final-candidate-replay) on 319315
reproduces the original verdicts using only Git. Keep the following
scope with the [job index](PRIORITIES.tsv).

| Stage | Final evidence on a830979 | Remaining scope |
|---|---|---|
| P7 | 318970 covers 42 neighbor rounds, empty owners and directed edges. | Keep the shared transport contract and account for collective routing. |
| P8 | 318976 covers 93 rank frames, 15 snapshots and 65 unique contacts. | Preserve the distinction between prescribed movement and random trajectories. |
| P9 | 319030 checks 528 frames. All 12 multi-rank runs include binding, migration and release. Further controls include 319237, 319255, 319258, 319047 and 319017. | Retain 9iq, 9iv and 9iw through combined rate and population changes. Preserve the point controls and validate distributions independently. |
| P10 | 319039 verifies 395 rank steps, 105 collective summaries and 79 file pairs. A clustered population splits into 128, 128, 127, 129. | Preserve restart and migration checks. Measure residual skew on correlated inputs. |
| P11 | 319298 covers 36 timed launches across two nodes. Nine protocols reproduce 185/186 intervals. | [#208](https://github.com/LifeWorks/GROOVE/issues/208) remains open. Retain 319003 at 27/28 and independent 319233 at 21/21. Expand measurements beyond free diffusion and migration. |

The following table retains the earlier [9cv](reports/9cv/README.md)
results on `13921dc` for comparison.

| Stage | Evidence on the common revision | What to retain or finish |
| --- | --- | --- |
| [P7 transport](reports/9ch/README.md) | 317017 covers 42 rank rounds at 1, 2 and 4 ranks. 317021, 317064 and 317040 cover offline serial and deterministic restarts. | Keep the [test transport](tests/neighbors.rs) and Open MPI on the same contract. Sparse messages currently use collective routing. |
| [P8 ownership](reports/9ci/README.md) | 317019 covers 93 rank frames, including long groups, rotations, multi-domain motion and empty owners. | Keep the independent [snapshot comparison](tests/common/space_contract.rs) for IDs, ghost removal and unique contacts. These checks use prescribed transforms. |
| [P9 reactions](reports/9cj/README.md) | 317020 covers 16 runs including 12 with cross-domain capture, migration and release. | Preserve owner voting, reciprocal links, event totals and [stream recovery](mpi/README.md#opt-in-distributed-point-runs). The common run covered one reversible rule. [9dj](reports/9dj/README.md) adds competition across distinct rules and radii. |
| [P10 communication and I/O](reports/9cv/EXCHANGE.md) | 317018 covers four continuations after migration, empty partitions, and load redistribution from 512 on one rank to 128, 128, 127, 129. | Keep 395 rank steps, 105 collective summaries and 79 matched file pairs as [timing controls](TESTING.md#exchange-timing-controls). |
| [P11 validation](reports/9cl/protocol.md) | 317028 repeats 4,096 seeds on three layouts with seven passing intervals. 317027 covers [scaling](reports/9cv/scaling.tsv) and [placement](reports/9cv/affinity.tsv). 317022 and 317032 cover functional and thread controls. | Preserve the ten-step scope and count the same seeds only once. Pre-register any new scientific case before sampling. |

**Earlier engineering work.** Retain the [same-revision checks](TESTING.md#candidate-13921dc)
for the supported point models. O04 [GUI reactions](reports/9cw/README.md)
now covers 17 direct runs with native splits and 83 deterministic MPI
segments. [Contact changes](reports/9cx/README.md) add 144 native splits
and 432 deterministic MPI segments on 40a29b6 with explicitly separated
reference effects. [O01 serial exchange](reports/9cy/README.md) covers
independent parent creation, recorded point transitions and identity after
removal on e72f9ea. [Legacy XYZ](reports/9cz/README.md) adds a
model-checked importer for #7 and #8 with 358 trajectory checks.
Retain [serial CI and exact PBS replays](reports/9da/README.md) for #137 and #138.
[Signed contact observables](reports/9db/README.md) cover 80 native
continuations and 240 deterministic parallel segments for I04, I06 and
R07. [Ordered contact continuations](reports/9dc/README.md) cover
136 I05 sequences, including #139–141. [Independent population labels](reports/9dd/README.md)
add 44 I06 controls, 132 exchange splits and 308 parallel segments.
[Dynamic point observations](reports/9de/README.md) cover free and bound
parents, removal at release, stock and extended files and #143–145.
[Free and release-coupled changes](reports/9df/README.md) add 120
controls in both directions, 360 serial splits and 360 MPI segments.
[Mixed independent counters](reports/9dg/README.md) add 128 models and
896 MPI segments, including the original differences in #105 and #106.
[Mixed serial exchange](reports/9dh/README.md) covers 384 splits and
#147. [Terminal XYZ order](reports/9di/README.md) covers #148 and
2,622 imports, including all previous trajectory controls.
[9dj](reports/9dj/README.md) exercises three competing point rules,
repartitioning and changed-rank continuation. Keep the original P11
gate and the [additional four-point protocol](reports/9dk/protocol.md)
on the next candidate. All 13 additional intervals passed in 317264.
Retain the positive A–R occupancy shift when extending coverage.
[9dl](reports/9dl/README.md) adds P10 output from the spatial owners,
including 26 joins after changing grid and worker count. [9dm](reports/9dm/README.md)
retains accepted bond changes on their deciding ranks (#150). [9dn](reports/9dn/README.md)
checks the native stream archives and bonded snapshots (#151–153).
[9do](reports/9do/README.md) checks 96 paired full and sparse trajectories.
[9dp](reports/9dp/README.md) checks 120 independent single-site state runs,
including counters and changed-rank continuation. [9dq](reports/9dq/README.md)
checks 132 equivalent state and type models with fixed site states.
[9dr](reports/9dr/README.md) checks free and release-coupled changes
alongside binding in 192 segments, including reversions and shared labels.
[9ds](reports/9ds/README.md) verifies 270 segments with state changes
on contact, signed counts (#156) and early continuation. Keep the
[P11 contact protocol](reports/9dt/protocol.md) frozen for the next runs.
[9dt](reports/9dt/README.md) passed all 20 intervals in 317324 after
the duration correction (#157). [9du](reports/9du/README.md) verifies independent sources, parents and
sinks on spatial owners (#158), including sparse IDs, coupled counts and
changed-grid continuation. [9dv](reports/9dv/README.md) verifies removals before binding and at release
with 531 rollback cases. [9dw](reports/9dw/README.md) verifies 8,832
births and 5,039 remote encounter entries involving children. Preserve
the [dynamic population protocol](reports/9dx/protocol.md) frozen in
981326f. [9dx](reports/9dx/README.md) verified all 32 paired intervals
and reproduced the 20 contact intervals. [9dy](reports/9dy/README.md)
removed 29,670 messages in the population controls. [9dz](reports/9dz/README.md)
checks schedules and ordered distributed rate edits in 360 segments.
[9ea](reports/9ea/README.md) checks 288 spatial continuations with
multiple additions (#159). [9eb](reports/9eb/README.md) verifies 200
native sequences and 600 deterministic parallel segments (#160).
[9ec](reports/9ec/README.md) extends these to 264 native cases, 792
deterministic segments and 460 spatial segments with reactivation (#161).
[9ed](reports/9ed/README.md) checks 108 cases with up to five auxiliary
conditions per endpoint, including free switches and catalytic release
(#162). [9ee](reports/9ee/README.md) verifies stateful creation and
selective removal. Preserve the missing-ID diagnostics (#163) and
the nine slot-order differences under #164. [9ef](reports/9ef/README.md)
checks 64 compartment cases and 192 continuations (#165–168). Keep
the standard and diagnostic references separate. [9eg](reports/9eg/README.md)
adds mixed-width rigid bodies with switches in two batches (#169).
[9eh](reports/9eh/README.md) verifies 80 conditional rate cases and
eight rejections (#170). [9ei](reports/9ei/README.md) checks surviving
contacts at 120 competing joins and no-join controls (#171, #172).
[9ej](reports/9ej/README.md) verifies repeated rigid-body rate changes
in 196 cases with selective retirement and serial provenance (#173, #174).
[9ek](reports/9ek/README.md) checks 48 interleaved changes with
spectator binding, wall reflection and external exclusion (#175–177).
[9el](reports/9el/README.md) checks 72 sequences of three additions to
a finite implicit surface and 24 fresh serial controls.
[9em](reports/9em/README.md) verifies 216 serial imports, 72 returns,
and the projection correction (#178). Preserve the historical reader
differences under #9. [9en](reports/9en/README.md) covers 64 surface
sequences with three rate edits and two additions. Retain the 14
original differences under #179. [9eo](reports/9eo/README.md) checks
32 pairs of nearby rods and both branches of a rate edit. Keep the
three geometric differences explicit. Both rounding cases pass in 9es.
[9ep](reports/9ep/README.md) verifies 224 v8, v22 and v11 edits before
and after adding species, including earlier releases (#184).
[9eq](reports/9eq/README.md) verifies dense spherical clusters,
the 30-contact threshold and 284 natural pair fallbacks across 34
cases. Retain #32, #185 and #187 separately from the solver changes
for #186, #188, #189 and #190. [9er](reports/9er/README.md) checks
1,438 captures and 1,166 releases, 144 v10 suffixes and 144 new cuts.
The shared spherical carrier and reflected component center fix #192.
All 55 admissible rings agree with the #185 diagnostic. Keep #191 and
#194 separate. [9es](reports/9es/README.md) resolves #193 on the plane,
including all 72 imports and 72 returns at recorded precision. The
contact replay gives 29/32 across all directions, retaining #181 and #183.
[9et](reports/9et/README.md) isolates #179 and #194 with 64 schedules
and 192 edits. The original passes 46/64, keeping the loaded center
passes 48/64, changing the release limit passes 62/64 and both together
pass 64/64. [9eu](reports/9eu/README.md) covers placement, competition for
the last available surface site, release and 314 restart cuts with
four types of rod (#195–201). [9ev](reports/9ev/README.md) reduces the largest
measured coordinate difference across these cuts to 1.121e-14 nm.
[9ew](reports/9ew/README.md) rechecks all 75 rings and 56 unmarked
imports on the same solver. [9ex](reports/9ex/README.md)
checks 272 single-rule histories including 301 native continuations,
releases and both serial directions (#202–204).
[9ey](reports/9ey/README.md) preserves the planar carrier on v43
and verifies all 146 planar and 155 spherical cuts (#205).
[9ez](reports/9ez/README.md) repeats the deterministic worker checks
across 190 segments with 77 merged frames on the dense schedule.
[9fa](reports/9fa/README.md) adds bulk point rotation on distributed
owners with 13,858 retained dimer moves. [9fb](reports/9fb/README.md)
checks 8,192 paired seeds and 17 prespecified intervals including
rotational diffusion and changed-grid restarts.
[9fc](reports/9fc/README.md) verifies 264 flat and mixed point segments
including 810 encounter histories and changed-grid restarts.
[9fd](reports/9fd/README.md) corrects supplied contact and certain
selection (#206 and #207). Preserve the 27/28 statistical outcome.
The mixed free R paired interval crosses the margin under
[#208](https://github.com/LifeWorks/GROOVE/issues/208).
[9fe](reports/9fe/README.md) verifies 304 dense and sparse run pairs.
The [independent diagnostic](reports/9ff/README.md) for #208 passed
21/21 intervals with disjoint seeds. Keep the original 9fd decision.
[9fg](reports/9fg/README.md) verifies 352 axial and axial–bulk segments,
including 32 track changes and 2,678 saved encounter records.
[9fh](reports/9fh/README.md) compares two 32,768-seed axial samples.
All 28 intervals passed with #209 corrected. Keep the independent
replay with the 3D tail correction in #210.
[9fi](reports/9fi/README.md) adds 64 dense and sparse axial run pairs.
Repeat these after #209 on the common candidate.
[9fj](reports/9fj/README.md) checks 352 segments and 80 output pairs
inside a reflecting sphere. [9fk](reports/9fk/README.md) passed 20
near-wall intervals on 16,384 paired seeds with independent replay.
[9fl](reports/9fl/README.md) checks creation and removal over 408
segments, including 5,467 remote encounter histories with offspring.
[9fm](reports/9fm/README.md) covers I05 spherical point additions,
including 128 prefixes, 448 generator state comparisons (#211) and
288 spatial segments. [9fn](reports/9fn/README.md) verifies 432
planar and mixed segments and 16 mixed serial returns (#212 and
#213). [9fo](reports/9fo/README.md) adds 576 axial segments and
48 serial returns (#214–216). [9fq](reports/9fq/README.md) checks
1,872 paired worker segments with repeated edits. [9fr](reports/9fr/README.md)
adds 288 compartment trajectories, including transmission as the
only reaction and reordered serial IDs (#217). [9fs](reports/9fs/README.md)
checks 240 small-template transfers and 720 continuations (#218 and
#219). [9ft](reports/9ft/README.md) covers 160 interleaved transfer
and switch imports plus 96 free and catalytic comparisons (#220).
[9fu](reports/9fu/README.md) checks 768 observed rigid switches
and 2,304 continuations. [9fv](reports/9fv/README.md) verifies
counters through five rigid edits in 144 cases with both immediate
and deferred additions. [9fw](reports/9fw/README.md) verifies
1,062 rigid-body worker segments against the serial path across
102 inputs. [9fx](reports/9fx/README.md) compares 192 observed
transfer cases on the #167 diagnostic copy. Keep the ordinary
22/32 comparison. [9fy](reports/9fy/README.md) verifies 480
observed whole-body population runs and both native and RX1
continuations. [9fz](reports/9fz/README.md) covers 128 stateless rigid
histories under three label schemes, including independent sources and
multiple anchors. Track the three coordinate differences and 84 RX1
requirements. [9fp](reports/9fp/README.md) verifies 16 moderate-rate
planar controls. [9hb](reports/9hb/README.md) repeats all 32 planar histories and
compares 24 available imports and 16 archived returns. The 16 original-rate
C++ timeouts remain open under #222. [9ha](reports/9ha/README.md) checks
480 spherical turnover histories including 960 native and RX1 splits each.
[9hc](reports/9hc/README.md) tests 288 source permutations. Preserve
declaration order for draws and identify enabled sources by their products.
Retain the earlier rotating-owner checks for deterministic MPI.
Track remaining inputs in the [feature matrix](FEATURE_MATRIX.md).
Run relevant tests per change and a targeted regression per major
module. Reserve common-revision controls for substantive milestones
and the release candidate. Pin one commit and check the required
[9cv coverage](TESTING.md#candidate-13921dc) with its affected successors.
Keep the December 22 04:00 CST regression as a historical result. After
maintenance, pin the next solver revision separately and reuse completed
jobs only if the revisions, parameters and input dependencies match.

**Handoff.** Record the tested commit, PBS IDs, result links, limitations
and next unfinished task in [STATUS.md](STATUS.md). Keep tests, the
[MPI guide](mpi/README.md) and [TESTING.md](TESTING.md) in sync. Track
individual bugs separately. Link each stage's evidence in #101 when
published and close it only after all five criteria have supporting
evidence. Production cutover remains a separate decision.

**After the rewrite.** Track the optional `rsmpi` backend in
[#98](https://github.com/LifeWorks/GROOVE/issues/98). Implement it behind
the same interface, repeat the contract, scientific and scaling tests,
then compare portability, maintenance cost and performance before choosing
a default backend.

### P0 serial reference

The [serial control](reports/862475ae9e0a/README.md) adds two-site
growth up to six members. The 79 high-rate weight differences remain
visible in the report. Use this revision to check execution-mode changes
on the covered models. Further model coverage and long-run validation
remain P0 work before any production change. Keep comparing new
execution modes against serial at the same source revision.

The [typed checkpoint tests](TESTING.md#typed-two-site-restarts)
extend P0 to three products and per-type transition tables. Preserve
the original ordering within each product, including cases where the
first reactant has the larger slot number. The
[conditional extension](reports/43bc84b50f71/README.md) checks
ordered association rates, the previous encounter after a join,
and restoration in five execution modes. Keep a single partner per
reactive site and one release rate and loop factor per product for
this test. The [shared-site controls](reports/724e084b52be/README.md)
allow competing partners and check the chosen product against both ends
of each link and its sampling list. Repeat the seed 17 and 123
collision checks when changing association or motion. Repeat the
[fixed implicit dimer checks](reports/4e1605fdfe04/README.md) for
v10, including both empty and labeled observable tables. Repeat the
slow step-1 planar restart when changing short-arm capture geometry. For v14
repeat the [indirect and axial checks](TESTING.md#indirect-and-axial-restarts)
including product-specific sampling order and all 60 event bins. Handle multiple anchors in v15 separately. For
each extension distinguish uninterrupted trajectories from paired
C++ continuations and keep longer population controls. Track
[the sampled trajectory results](reports/9b2425ae5ec2/README.md)
independently of same-step checkpoint readability. Verify every new
change against both continuous and resumed Rust runs.

### Serial checkpoint tests for v14

Use `surface_network.pbs` with reference `311340.bcm11`. The retained
stock data are under `target/pbs/312062.bcm11`. The axial controls use `axial_surface.pbs` and
`target/pbs/312072.bcm11`. Keep both sets as regression targets for
[the v14 exchange code](reports/823eb50c694f/README.md).

1. In `carry` compare updates 5 and 6. Both have one `ef` bond and
   slot 2 in that product's sampling list. The second adds one `fp`
   capture. Free capacity goes from 6000 to 5999. The indirect `e`
   member shares the component motion but consumes no carrier.
   Check one anchor, component members 2 and 1, in-plane diffusion
   0.48, and a new entry in the second mixed bin. Keep all 20 columns
   of each dimension in v14.
2. Preserve each auxiliary condition in declaration order. Product
   `tt` on `e(eh)` and `e(ee)` has rate 100 with `cc` occupied and
   the reciprocal site free on both ends, then an unconditional zero
   fallback. Absolute species IDs for `cc`, `eh` and `ee` are 5, 6 and
   9. Derive them from template widths. Check the order against the serial records
   even when the occupancy masks agree.
3. Check `chain` update 3. Its four links produce three joins and
   one loop. `ee` and `tt` each count two links. Their ordered sampling
   lists contain `2 4` and `2 5` respectively. Reject a wrong product
   even when the total number of links is correct. Check that the
   loop leaves the join count unchanged.
4. Confirm the next GSL file, event rows, observable counts and XYZ,
   then repeat after native and serial export. Run full stock reloads
   and cross-mode tests through PBS as for the v10 cases above.

### Conditional adapter checkpoint tests

The [adapter archive](reports/09c49ae179c4/README.md) covers the
37 three-type `ap2cla` inputs from 312097. Keep the three targets,
six leg products, inactive center exclusion and shared `leg` label
separate. In `arm1held_2` the adapter captures at step 1 and binds
at step 2. The `ap2Mem` and `leg` values stay at 1 and 0. The gated
case keeps all 10,000 carriers free at both steps. The break case
loses the explicit link at step 3. Check the disabled table width
and the output headers even when no data rows are present.

### Five-type and six-site checkpoint tests

The [five-type exchange](reports/ccdd768ba5fc/README.md) is in
the shared solver at `ccdd768`. Preserve the native v14 format and
the distinction between the first sampled rate and the intrinsic
release rate serialized for each conditional row. Use the 350 imports,
105 three-way C++ reloads, 175 mode comparisons and six 100-step
controls as regression tests.

The [six-site exchange](reports/093438f6446d/README.md) at `093438f`
preserves the carrier-first order of the original reaction. Keep the
19 two-body controls, four populations and the [C++ diagnostic](TESTING.md#six-site-serial-restarts)
separate. In the 200-body runs only the first nine steps are valid
original restart inputs. The original grid skips cells 164 and 365 as
a pair. Preserve the final Rust exclusion check, the rejection of the
original overlapping state and the two pinned trajectory hashes.

### Single-body multi-anchor checkpoints

The [v15 exchange tests](reports/14afba39b3c8/README.md) cover 22
existing and 90 additional controls with cluster checks off. The writer
preserves every occupied site in order and the unbound removal pool.
The release calculation now removes one carrier's drag from the stored
rounded complex mobility. Keep the native format and the three seeded
last-link decision tests when extending the supported scope.

### Cluster and population checkpoints

The [cluster matrix](reports/e5cf4c2768ad/README.md) at `e5cf4c2`
adds all 23 fixed cases and growth from 312144. Model and checkpoint
cluster flags must agree. C++ retains the initial template declaration
and `numComplexs` even when live counts and unit totals grow. Rust
keeps the next unused ID through compaction and empty populations.
Use native v15 after any retirement. The serial writer refuses to
lose that history.

At an intrinsic rate of 10 million, the four high-rate seeds agree
with both refined C++ tolerances. Three differ from stock C++.
Preserve the [quadrature controls](TESTING.md#cluster-growth-and-high-rates)
alongside the stock reader checks.

The [v16 and cluster checks](reports/6120304655de/README.md) at
`6120304` cover 380 explicit plane imports, 342 three-way continuations,
68 physical redraws and 131,072 native updates with concurrent turnover.
Archive exchange still excludes retired IDs. Keep the saved event pairs
as regression cases for multi-anchor bond orientation. Use the
[reproduction commands](TESTING.md#cluster-retries-turnover-and-v16-exchange)
when changing placement, eligibility or stream order.

### Next serial checkpoint tests

[Stage 9ax](reports/a8ac1ce55014/README.md) localizes six mismatches,
adds real trimer retry fixtures, extends follow-up to 240 ms per seed
and checks long v16, the closed exterior wall and two-host MPI.
Use the [PBS recipes](TESTING.md#long-follow-up-and-two-host-validation).

[Stage 9ay](reports/482cb62c75ac/README.md) fixes #37–39, covers
six ring openings and forced crossings, and tests distributed switches
on two hosts. Preserve the exact regression cases and use the
[9ay PBS recipes](TESTING.md#serial-and-distributed-follow-up).

[Stage 9az](reports/16a045d51067/README.md) retains the historical
comparison while validating all eleven cases against the corrected C++
driver. It adds fused rings, simultaneous compartment events, 32 more
independent seeds and opt-in distributed motion diagnostics. See the
[PBS recipes](TESTING.md#cluster-guard-and-motion-profile).

[Stage 9ba](reports/ea5cc6e5f4f2/README.md) adds 32 independent seeds,
dense rollback and natural trimer and ring witnesses, longer v16 probes,
distributed motion blocks, isolated contacts and the
[archive audit](ARCHIVE_AUDIT_2026-12-19.md).

[Stage 9bb](reports/9df5cf2ce0dd/README.md) covers seeds 97–128,
repeated cycle openings and closures, serial exchange for selected v7,
v9, v14 and pre-association v18 files, heterogeneous motion blocks and
two-host measurements on a reversible reaction model.

[Stage 9bc](reports/567d38852001/README.md) extends seeds 129–160 to
100,000 steps each, verifies exports for all 78 standalone inputs and
checks 36 v18 splits. It batches independent bulk probabilities and
shares one ordered population sample in resident block mode.
See the [PBS recipes](TESTING.md#extended-follow-up-and-serial-exchange).

[Stage 9bd](reports/e2e89a33e784/README.md) adds the 150,000-step
cohort, late exchange probes, empty v18 turnover and per-rank timing.
Use the [feature matrix](FEATURE_MATRIX.md) to find implementation and
evidence for each reference file, including the remaining partial paths.

[Stage 9be](reports/67a6b14986fb/README.md) covers same-axis point
models, competing contacts, simultaneous releases and C++ exchange.
[Stage 9bf](reports/37a2b3eaa688/README.md) adds one mixed bulk/axial
pair in either order and pins statistical runs to a source revision.

### Acceptance review and next work

**Handoff for the next run.** Read the [current work list](#issue-101-work-list)
and [STATUS.md](STATUS.md). Maintain P0–P6 while reviewing
[P7–P11](#distributed-mpi-acceptance-criteria) in order. Track completion
and link each stage's evidence in [enhancement #101](https://github.com/LifeWorks/GROOVE/issues/101).
Record the next unfinished task in STATUS.md. Keep #98 and #102 for
after the rewrite. The historical review below covers only the earlier scope.

The review of `dbaf181` recommends treating 14 groups as accepted within
their tested scope, 14 as implemented with targeted verification left,
seven as requiring development and one as excluded. The 28 of 35 figure
counts groups of unequal size. Do not use it to estimate effort or promote
individual [matrix](FEATURE_MATRIX.md) entries without evidence.

1. R01. [9bh](reports/dbaf1815b0f3/README.md) covers 288 exchanges without
   release. At rapid release 105 of 120 traces match. All 15 first divergent
   C++ frames have overlapping compatible free points (316456). Preserve
   the Rust exclusion rule and keep the differences visible under #80.
   [9bi](reports/9bi/README.md) adds 72 competing traces and 112 exchanges.
   [9bk](reports/9bk/README.md) verifies independent parallel lines. [9bs](reports/9bs/README.md) covers explicitly independent nearby lines. [9bz](reports/9bz/README.md) verifies release to bulk and recapture on another line. Preserve the #80 exceptions.
2. I05. [9bj](TESTING.md#ordered-restart-changes) covers ordered rate changes,
   pending survival and schedules around a surface addition. [9br](reports/9br/README.md) covers
   repeated bulk point additions, parent identity and serial exchange. [9bw](reports/9bw/README.md) includes
   existing births and removals. [9cb](reports/9cb/README.md) covers repeated additions to fixed two-site
   assemblies in a box. [9cd](reports/9cd/README.md) adds spheres. [9eg](reports/9eg/README.md) covers mixed widths in both geometries.
   [9ej](reports/9ej/README.md) verifies native v39 and serial BR1 across two rate changes.
   [9el](reports/9el/README.md) and [9em](reports/9em/README.md) cover
   three surface additions, v11 and serial SA1. [9eo](reports/9eo/README.md)
   and [9ep](reports/9ep/README.md) verify surface rate changes on both
   sides of the first addition, including a pre-existing anchor.
   [9et](reports/9et/README.md) verifies a three-edit pause, release and
   recapture cycle, including unmarked serial files. [9cm](reports/9cm/README.md) verifies ordered macro and intrinsic rate replacements.
3. I04 and R07. [9bl](reports/9bl/README.md) covers conditional independent
   switches. [9bt](reports/9bt/README.md) covers state-dependent product
   numbering, free changes and catalytic release at either site. [9ca](reports/9ca/README.md)
   verifies competing stateful partners and immediate capture after switching in
   boxes and spheres. [9cn](reports/9cn/README.md) tests population changes and native v24. [9cp](reports/9cp/README.md) exchanges these models at steps 1 and 3. Keep the two missing-ID refusals. [9cq](reports/9cq/README.md) adds independent state labels and native v25.
4. M09 and R11. [9bn](reports/9bn/README.md) covers exterior bonds. [9bq](reports/9bq/README.md) covers binding after transfer and documents the #87 wall difference. [9bv](reports/9bv/README.md) covers two competitors on each side. [9cc](reports/9cc/README.md) covers concurrent transfer and competition in distinct groups. [9ef](reports/9ef/README.md) follows spectator states through entry and exit, including a switch on the next step. [9bm](reports/9bm/README.md)
   covers explicit membrane and spherical cluster sweeps. [9bx](reports/9bx/README.md) covers dense
   explicit clusters and controlled fallback. [9ce](reports/9ce/README.md) adds nine natural fallback traces.
   [9eq](reports/9eq/README.md) covers 75 spherical rod clusters.
   Preserve 20 reference conflicts and one further wall-related MT
   difference. All 55 physically separated cases agree on counts,
   random streams and retry totals with reflected partners.
5. P01. [9bo](reports/9bo/README.md) batches competing point candidates.
   [9by](reports/9by/README.md) distributes birth and removal decisions.
   [9cd](reports/9cd/README.md) resolves competing draws on workers. [9cg](reports/9cg/README.md) measures compact population replies.
   P02 offline merge is covered by 316455 (four tests and 320 messages).
   [9bp](reports/9bp/README.md) verifies ownership and migration on live Rust ranks with captured records. [9bu](reports/9bu/README.md) adds 12 cross-rank splits and 12 joins. [9co](reports/9co/README.md) adds 24 direct exchanges with live C++ test peers.
6. [9ce](reports/9ce/README.md) records a 19-job same-version regression.
   [9ch](reports/9ch/README.md), [9ci](reports/9ci/README.md), [9cj](reports/9cj/README.md),
   [9ck](reports/9ck/README.md) and [9cl](reports/9cl/README.md) cover P7–P11
   through a 28-job regression on the supported point models. [9cr](reports/9cr/README.md), [9cs](reports/9cs/README.md), [9ct](reports/9ct/README.md) and [9cu](reports/9cu/README.md) repeat these checks through 5a6f546. Use 9cu for free GUI exports, multi-anchor rollback and PSF titles. Reuse P1–P4, cycle and collision, native v23, downstream
   stitching and input evidence. Of the 13 input exceptions, five are backups,
   six need explicit arguments and two have documented blockers. Preserve
   open-edge history on exchange or require a native file.

Keep the [long-lifetime cohort](reports/37a2b3eaa688/README.md#低解离率统计)
as an independent study. Keep unobserved lifetimes censored and verify
completed lifetimes by checkpoint replay.

Track each newly confirmed bug immediately in a separate LifeWorks/GROOVE
issue. Check existing issues first. Include reproducer, expected and observed
results, cause, proposed changes and acceptance tests. Record uncertainty
and update the issue as soon as the cause or test results are known.

### Parallel validation checkpoints

Keep the isolated [Rayon](rayon/README.md), [MPI](mpi/README.md) and
[hybrid](hybrid/README.md) workspaces independently buildable.
The [PBS checks](TESTING.md#optional-rayon-runner) cover cross-mode
restarts and compare output directories. The distributed motion paths
share the same transform and the distributed grid uses the same probe.
Further P5 work includes reducing replicated RNG sampling and central
reaction decisions while retaining exact event order. Treat hybrid
placement and performance as separate checks from numerical agreement.

## Original ordered work and acceptance criteria

1. **Reference and build.** Record the baseline, commands and scheduler contract. Build the serial reference in an isolated PBS directory. Keep example directories read-only. Add an offline Rust build, format, lint, unit, integration and documentation checks. Preserve logs by job ID. Compare a small seeded case to the reference.
2. **Input.** Port EXEs flag handling, src/parser and the Parameters, MolTemplate and BNGL classes in layers. First check blocks, numbers, vectors, coordinates, bonds, states and reaction declarations. Separate syntax inspection from executable model validation. Test CRLF, comments, case, invalid ranges, missing files and bad references. Record per-fixture coverage and expand it with each new feature. Later resolve observables, conditional rates, add files and explicit coordinates.
3. **Numerics and free motion.** Port src/math and the independent-particle portions of system_setup, trajectory_functions and boundary_conditions. Check the RNG against GSL, Euler rotations against known vectors, reversibility of rigid transforms, reflection for multiple wall crossings, frozen axes and mean squared displacement. Check coordinate units and time labels independently.
4. **Serial slice.** Port EXEs/nerdss.cpp control flow for independent particles, zero-order sources, first-order removal and internal state changes. Keep computed probabilities separate from event application. Check conservation, zero and large rates, analytic distributions and the create_destroy and unimolecular_reverse examples. Test single-step and segmented execution.
5. **Persistence.** Port copy-number and trajectory writers first. Make native restart versioned, validate model identity, counters, particle coordinates, states and random stream. Publish checkpoints atomically after flushing outputs. Compare continuous and resumed final states byte for byte. Then port legacy read_restart/write_restart, RNG files, add/coordinate handling, histograms, events, PDB, PSF, JSON and other output schemas. Test truncation and incompatible formats.
6. **Interacting systems.** Introduce molecule/complex IDs with reciprocal bond and membership invariants. Port neighbor lists and overlap checks against a brute-force test oracle. Port numerical kernels with independent scalar reference tests before connecting event selection. Exercise rollback of failed moves, association, dissociation, cycles, population accounting and reweighting. Require conservation and statistical comparison of independent seeded repeats for each supported reaction class.
7. **Other geometries.** Separate box, sphere, surface and compartment boundary policies. Test geometric invariants, limiting cases, overlap retries and dimensional units. Port remaining implicit-surface and transmission paths only with matching validation cases.
8. **MPI.** After serial parity, port src/mpi, src/io_mpi and EXEs/nerdss_mpi.cpp. Define versioned wire records. Test round trips, rank-local ownership, ghost removal, boundary exchange, restart and merged output on 1, 2 and 4 ranks in PBS. Compare counts and distributions with serial runs. Keep MPI dependencies optional.
9. **Cutover.** Inventory downstream consumers in helper_scripts, python_scripts, MATLAB_functions, GUI and notebooks. Preserve formats and test readers, document intentional changes, migrate maintained tools and packaging, regenerate API docs, benchmark time and memory on matched nodes. Keep the reference available until release approval. Exclude generated Doxygen files, caches and third-party sources from manual translation.

## Verification and interruption

Run quick tests with one job on the login node. Use OpenPBS qsub for full C++ builds, release builds, large runs, repeated statistics, MPI and benchmarks. Query jobs with qstat and available nodes with pbsnodes. Never move a queued workload onto the login node. Use separate directories per job and per run. Record tool versions, revision, seed, input, resources, flags and outcomes. Inspect warnings even when a process exits successfully. Compare exact identifiers, schemas and deterministic state first. For stochastic tests specify sample sizes and error bounds before running, and distinguish algorithmic distribution checks from bitwise parity.

At each checkpoint update STATUS.md with completed scope, test evidence, outstanding differences and the next reproducible command. After interruption inspect git status, read STATUS.md, check any recorded PBS jobs and rerun the quick suite before editing. Preserve uncommitted changes. A green subset is insufficient for cutover.

## Stage 6 implementation order

1. Separate monotonic particle IDs from physical vector slots. Preserve the original dense update order. Add v2 snapshots with an allocation cursor and a canonical list of edges, and test old snapshots produced by the v1 executable.
2. Add reciprocal links between site endpoints and compute connected components. Use the smallest live member ID as a deterministic component key. Validate a complete candidate graph before replacing the current one. Include chains, cycles, parallel edges, stale IDs, duplicate sites and failed edits in tests.
3. Move fixed components as rigid bodies in the existing reflecting box. Compare diffusion coefficients with the scalar expressions in Complex::update_properties and verify distance preservation, wall rejection, topology output and exact restart. Keep dynamic reaction rules separate. Preserve existing reference output bytes when no links exist.
4. Add a sparse spatial index for inter-component site pairs. Compare its complete pair set to exhaustive search including signed cell boundaries, coincident points, exact cutoffs and reordered storage. Rebuild from live coordinates so restarting requires no grid state.
5. Run the existing release/ensemble suite in PBS. Only add stochastic binding once reaction-specific kernels, geometry and reweighting have their own reference tests. Track remaining gaps in STATUS.md.

## Stage 6b verification order

1. Save the previously verified state on branch rust-rewrite. Work from the C++ scalar functions at 8159fc9. Generate a compact reference table with ordinary, far-field, near-contact, high-rate and zero-rate cases. Use independent series and limiting-value tests in cancellation regimes. Target relative error 5e-11 on well-conditioned positive scalar results, with absolute tolerance 1e-14 near zero.
2. Port the 3D point-pair calculation and the previous-survival correction. Check finite inputs, valid probabilities, monotonicity, scaling, the absolute density tolerance, and histories that drop out of range. Preserve deterministic iteration over stable IDs.
3. Validate pair geometry, rejected moves and reversible two-particle state changes before enabling a restricted serial path. Keep unsupported rate conventions, orientations and mixtures explicit. Require conservation, checkpoint equivalence and reference comparisons in addition to unit tests. Retain the existing output/trajectory fixtures for independent particles.
4. Submit release validation and any large comparisons through PBS. Document the exact scope and deviations and make a local Git checkpoint after verification.

## Stage 6c verification order

1. Freeze small serial C++ traces for multiple competing endpoints, a rejected free move near a wall and a release blocked by a third particle. Record the first divergent event, particle IDs and RNG cursor. Compare C++ region traversal with the current stable ID order.
2. Test the collision retry limit, rollback and dissociation selection under competition. Keep the simplified point-pair solver experimental until the differences are understood. Add independent count conservation and split-run checks with simultaneous bound and surviving free pairs.
3. Audit rate conventions and supported options against the local parser. Require numeric conversion tests and a corresponding sample before admitting a new convention. Preserve the rejection cases for unsupported combinations.
4. Use PBS for repeated seeds, matched C++ and Rust timing, and longer runs. Record input hashes, observed distributions, uncertainty and memory use. Recheck earlier fixtures and all three restart versions before extending to multi-site models.

### Stage 6c comparison protocol

Use eight ten-step traces with fixed seed and centered starting coordinates. Require exact counts, complete XYZ frame hashes and MT19937 cursors from the serial reference. Also exercise a forced retry-limit fallback and a release that would expose an overlap. Reject mixed rate conventions and macro rates at or above the diffusion limit.

For a longer PBS comparison use 24 paired seeds, 32 points of each type, 500 steps and 10-step count intervals. Check free A + bound = free R + bound = 32 throughout. Record first differences and the final bound-count difference per seed, mean, paired standard error, elapsed time and peak RSS. Flag a difference above six paired standard errors for investigation. Treat the aggregate comparison as exploratory. C++ uses the existing unoptimized reference build and Rust uses release mode, so no performance ranking follows from these timings.


## Stage 6d verification order

1. Check the actual 2,000-point rev_3D run against a shortened C++ reference with identical output cadence and seed. Include crowded starts that force replacement during initialization. Compare IDs, coordinates, the MT19937 cursor and the first difference before changing placement logic.
2. Isolate remaining differences for very thin boxes, high populations with large binomial means, and overlapping stationary releases. Preserve explicit rollback behavior and document any intentional deviation.
3. Audit symmetric point-pair support separately. Require a distinct numerical reference for the rate factor, an independent population invariant, competition traces and split-run verification before enabling new syntax. Keep the existing distinct-type semantics unchanged.
4. Keep the 24 matched runs as a PBS regression. Check earlier checkpoint readers, all existing golden outputs and the supported-input inventory after each change.

### Stage 6d comparison protocol

Reuse a verified serial C++ build with the PBS population job. Seed 123, 25 steps, record all 26 frames including step zero and the GSL cursor at each step after initialization. Keep reference data independent of Rust results. Check the original 2,000-particle population, a 10 nm cube with 32 points and a short time step, a 5 nm thin box, and 40 isolated pairs with an approximately 50% release probability. Record first differences before changing ordering. Preserve free-site separation and explicit errors for impossible placements. Promote matching cases to regression tests only after checking the reference logs.

## Stage 6e verification order

1. Inventory the 20 remaining validation inputs with their first unsupported options, rule shapes and geometry. Track parse-only acceptance separately from executable coverage. Add a repeatable inventory check so broadening the parser cannot silently enable unsupported dynamics.
2. Audit the restrictions on a single dynamic pair rule, multiple site types and additional nonreactive particles. Identify where particle slots, site IDs and rule identity enter candidate lookup, encounter history, output and restart. Select the smallest independently verifiable extension from the inventory.
3. Before enabling an extension, freeze small serial reference cases, including invalid configurations and competing sites. Require separate geometry and accounting tests, unchanged v1/v2/v3 readers, exact split-run results and explicit rejection of ambiguous rules. Introduce a new checkpoint version if the old representation loses information.
4. Repeat the population, multi-seed and release regressions through PBS. Keep the thin-box difference visible. Record any new differences, test evidence and remaining support gaps in STATUS.md before advancing to more complex geometries or MPI.

### Stage 6e state-dependent pair protocol

The single-site particle ID is the slot. One pair rule and one endpoint per particle make the rule and site implicit in each v3 encounter. State values already occur in every particle row. Preserve the v3 encoding while these invariants hold. Validate bound and surviving pairs against both state and type, keep states during relocation, and restore all affected attributes on release rollback. Counts must omit the bound state from the free columns.

First compare the original 117-point rectangular example over a short interval and controlled one- and four-pair cases. Freeze C++ output before implementing the extension. Check both release outcomes, the ineligible product, random draw order, mixed initial states, conservation, malformed labels, and continuation across free, bound and converted states. Reject unsupported independent changes and ambiguous coupling. Run the statistical checks and release regression in PBS. Further work on multiple sites or fluctuating populations must remove the identity assumptions first.

## Stage 6f verification order

1. Compare isolated and competing point rules, reverse declaration order, unequal radii, inert spectators, and concurrent releases with the same serial executable. Include a pair in the encounter zone of two different rules. Capture the actual output column order.
2. Build an unambiguous lookup by unordered type and site state. Use the maximum radius and cutoff only for neighbor discovery. Select the exact kernel for placement, sweep, event selection, encounter restoration and geometry checks. Reject duplicate or ambiguous rules before initialization. Preserve release order per rule.
3. Keep v3 while site zero and immutable kind/state at each bound or surviving encounter uniquely select a rule. Validate each restored key before indexing. Confirm exact restart after simultaneous events and distinguish every product in the count output. Test the earlier single-rule cases again.
4. Once verified, separate stable IDs from dynamic simulation slots before adding births and removals to the pair engine. Preserve the original serial order where possible. Check full release tests in PBS at each checkpoint.

## Stage 6g verification order

1. Compare the unmodified clock_model over a bounded interval with a matching C++ input shortened only for output cadence and duration. Use the same templates for small tests of parent-dependent creation, bound parents, free removals and release with a labeled removal. Capture counts, ordered coordinates, selected frame sizes and cursors before changing the solver.
2. Keep persistent IDs monotone, resolve IDs to storage positions in all pair operations, and retain survivor order on compaction. A removed ID must disappear from links and histories. Validate continuation before and after empty populations, noncontiguous IDs and simultaneous births and releases. Persist any new state needed for deterministic replay.
3. Separate removal, parent selection, creation, dissociation and motion. Keep newborns and participating parents stationary for the event step. Reject ambiguous parent patterns and interactions with invalid labels. Bound sampling, enforce box limits, and stage population edits so an error leaves the original random stream and population intact.
4. Compare shortened deterministic traces, independent invariants and ensembles. Document discrepancies from legacy storage reuse. Do not treat a short trace as validation of a full-duration run.

## Stage 6h verification order

1. Audit the remaining text output for supported serial models. Compare the bound-pair and event counter tables at initialization, after association and release, and across restarts. Determine column order independently from the reaction count table.
2. Record cumulative counts transactionally and persist them in a versioned checkpoint. Preserve earlier readers and disclose whether the counter origin is known on older files. Require exactly the same sampled rows after continuation and rejection of malformed counters.
3. Retest through PBS and keep a local checkpoint. Inventory the next geometric extensions with explicit numerical and distribution checks before opening new input forms.

## Stage 7a verification order

1. Start with the planar reflecting-box subset, two explicit point types with x/y diffusion and zero rotation. Compare initial coordinates, diffusion, formation and release traces and the dimension-specific event counters against the serial reference. Keep mixed-dimensional and implicit surfaces separate.
2. Verify the two-dimensional radial Green function, contact probability and survival correction against independent serial integration. Require mass balance, a refinement check, finite values at contact and explicit errors outside the tested numerical range.
3. Check the original 1,600 particle population in PBS. Use short deterministic traces to test the planar position constraint and split-run checkpoints. Keep the 3D suite unchanged and check malformed mixed-dimensional inputs.

## Stage 7b verification order

1. Isolate explicit mixed 3D and 2D encounters with one point in solution and one confined to the lower face. Record the original population and controlled normal, oblique, weak and reversible contact traces in PBS. Inspect event labels and bound mobility separately.
2. Check the relative diffusivity, half-space rate convention, axis-specific displacement and surface anchoring on association and release. Reject unsupported combinations before initialization. Keep distinct event classes recoverable in snapshots.
3. Compare exact trajectories, counts and RNG positions, retry and restore from each frame. Run full-population validation and independent statistical checks under PBS before adding a model to the inventory.

## Stage 7c verification order

1. Isolate the original serial theta, omega and phi rotations from association, with the sites already at their target distance. Sample unequal rotational mobilities, equal mobilities, the translational fallback, an unconstrained angle and collinear target legs. Save all centers, sites and intermediate positions from a PBS C++ probe before implementing the Rust projection.
2. Recover world normals from two independent body-frame sites. Compare every stage with the reference, verify rigid distances and angle signs independently and reject ambiguous frames or invalid inputs. Test transformations of the entire system. Check center-of-mass correction separately.
3. Keep oriented dynamics disabled at the CLI until multi-site candidate keys, geometric acceptance, release, loop closure, observables, count tables and a matching checkpoint schema have independent regression tests.

## Stage 7d verification order

1. Freeze multi-site C++ traces for the two-site homoTrimer and hexamer inputs. Probe initialization and free rotation with two molecules, then use the recorded orientations to set one specific site pair just outside contact. Compare simple binding, release, counts and cursor position with fixed seeds. Include original populations in PBS only.
2. Introduce endpoint-indexed reactions, independent site occupancy, effective diffusion about the component center, and loop rates. Verify the geometry and the encounter set separately before adding stochastic updates. Keep the current point engine and its v4 format intact.
3. Account for conflicting reactions, movement of entire components, rollback, free-site overlap, per-product dissociation and constrained cycles. Include linked-state and free-site conservation and explicit errors for unimplemented combinations. Record both endpoints of encounters and their previous kernel data in a new checkpoint format. Require exact round trips, corruption tests and continuation with the original RNG.
4. Distinguish unsupported inputs from short-run evidence. Inventory transition tables and output consumers. Use independent ensemble bounds and PBS population comparisons to document deviations prior to enabling any additional validation model.

## Stage 7e verification order

1. Characterize two-site assemblies containing several types. Capture short trajectories and transition tables for the three distinct-type validation inputs with independent copies of the original .mol files. Check product ordering, mixed macro-on and intrinsic-off units, conditional occupancy and any differences between C++ input intent and output.
2. Separate matching by particle type, site and required neighbor occupancy from kinetics. Test distinct products, partner-specific occurrence counts and a single release draw per product. Check ambiguity and rate conversion before using the generalized rules in production.
3. Compare transition and lifetime files with deterministic merges and splits. Preserve clocks, order and accumulated values in restart state. Check model identity, duplicate counters and out-of-range matrix indices. Keep the single-species v5 reader working.
4. Expand the input inventory after standalone and resumed executions, population tests and release regressions on PBS. Retain any failed comparisons with explicit reproduction steps.

## Stage 7f verification order

1. Capture the three clathrin inputs with the original serial executable in PBS. Include probes with two bodies, the nominal 100-body boxes and deliberately positioned symmetric and distinct site encounters. Check what the parser does with the zero-rate center rule, implicit parameter defaults and shared observable labels.
2. Generalize assembly indexing to an unordered pair of typed sites, including equal sites. Keep the two-site occupancy constraints separate. Check rigid frames with spectator sites, free-site order after release, zero-rate exclusion, symmetric rates, encounter limits and rollback. Preserve v5 and v6.
3. Validate copy numbers, the shared observable, counts, event tables, rotation and the random cursor at every step. Check checkpoint corruption and continuation around release. Run the larger cases on PBS and update the inventory only for verified models.
4. Then address explicit surface sites and membrane localization, implicit surface populations, spherical geometry and remaining serial behavior. Keep output compatibility, long-run statistics, performance, MPI and supporting programs tracked separately from the input count.

## Stage 7g verification order

1. Separate the bulk-to-implicit-surface and spherical compartment kernels from particle updates. Call the production C++ functions from an isolated PBS reference job. Cover zero, ordinary and high association rates, contact, tails, both sides of a sphere, dissociation and the planar density multiplier.
2. Evaluate without exponent overflow. Compare ordinary cases within 1e-10 absolute error. Document any differences in the C++ asymptotic branch. Check nonnegative probabilities, limiting cases and independent integration of the bulk pair probability over a plane.
3. Identify how the serial program represents the shared surface, free counts, time counters, reflected positions and trajectories. Capture a short box model separately from the spherical and mixed surface examples. Keep input validation closed until initialization, events, release and restart actually work together.
4. Integrate the box case first. Test depletion, movement after attachment, release, reflection at the effective surface, conservation and exact resume before expanding to other surfaces. Re-run the full suite on PBS.

## Stage 7h verification order

1. Capture spherical trajectories in PBS with a free interior particle, one near the wall, reversible surface binding, repeated release and all 500 soluble particles. Check orientation, position, copy numbers, the shared surface count and the serial cursor.
2. Factor a spherical boundary policy with rejection sampling of initial bodies, rotation, radial reflection of the furthest point and surface translation. Verify the north and south poles, vanishing translation, exact contact, large jumps and initial coordinates. Use geometry checks in every checkpoint reader.
3. Use the implicit surface binding kernel from 7g with the appropriate area and site gap. Keep spherical compartment transmission separate. Require explicit particle and free-site conservation, resume and bounded radial errors in addition to direct trajectory comparisons. Report numerical differences and unsupported shapes.
4. Continue with the membrane localization family, starting with its explicitly represented surface and the unbound and bound 3D, mixed and planar cases before combining them.

## Stage 7i verification order

1. Capture original-population and reduced C++ traces for the five membrane localization inputs. Use the observed free orientations to probe a soluble pair and an attachment. Keep explicit and implicit membrane counts distinct. Measure the impact of rate units, dimensionality and any reference failures separately.
2. Introduce shared rules for two freely translating rods and a surface type with one site. Require correct free-site and complex counts for every partition of a component, including singly and doubly anchored pairs. Separate 3D motion from surface motion, derive the correct kernel and effective diffusivity for each encounter and check conversion of macroscopic rates.
3. Validate unbound motion, pair association, attachment and release in isolation. Then combine events. Check failed pose rollback, survivor history, finite reservoirs, reciprocal partners, connected components, counts and restart with the correct dimensionality. Use a new snapshot version for combinations not representable in v4 to v8.
4. Require seeded small traces, structural and physical invariants and statistical comparisons on PBS. Record limitations or reference discrepancies. Re-run the complete regression before expanding the supported model list. Remaining work after input coverage still includes general rules and geometry, outputs and legacy state, long-run behavior, MPI and tools.

## Stage 7j verification order

1. Separate a named finite reservoir from the two explicit particle types. Preserve input order, skip the carrier in particle IDs, account for its initialization and first displacement and validate the area and effective reflecting offset. Check intrinsic and converted rates.
2. Integrate capture and escape with the competing soluble pair, including movement of a linked pair and one or two attachments. Keep surface occupancy and explicit graph topology independent. Check three copy-number balances, dimensional event classes and resumable encounter history.
3. Compare the two original populations and small cases to the C++ traces. Use a denser, high-rate probe to exercise attachment and escape. Document the scope of planar rebinding and any failures. Re-run validation on PBS.
4. Reinventory executable coverage outside VALIDATE_SUITE. Prioritize missing serial workflows, legacy files and MPI according to the release rules. Keep the small validation suite distinct from repository-wide feature parity.

## Stage 7k verification order

1. Track the remaining repository input files separately from the 23 validation models and five notebook backups. Cover all 68 other inputs, including five add files. Classify structural errors, missing templates, unsupported settings and model acceptance. Run a repeatable test against the real input tree in the isolated PBS snapshot. Do not relax validation to increase the totals.
2. Use the two remaining propagation cases in run_code_tests as a separate release gate. Generate seeded serial traces for both flat and spherical single-site particles with equal translational mobilities and isotropic rotation. Include near-wall and dense contact probes as well as the original ten particles. Derive attachment geometry and the rotation stream from the serial behavior. Require a v8 round trip at every frame, occupancy conservation and explicit rejection of invalid cases.
3. After the propagation checks, review the unsupported settings by frequency and the restart/add workflow. Prioritize serial features for which a small direct C++ reference can be established. Track remaining format work, independent long-run statistical checks, MPI and downstream tools separately.

## Stage 7l verification order

1. Exercise testAdd/box in isolated serial PBS directories. Save the pre-add run and RNG state separately, then add one or 100 rods and two reactions. Check the iteration at the boundary, random stream, positions, product column order, remaining capacity and retained attachments. Record reference failures without editing the original inputs.
2. Support the mixed macroscopic association and dissociation pair in the two-type implicit box using the same half-space conversion as the three-type model. Check the unmodified base inputs and small deterministic contacts.
3. Add native `-r SNAPSHOT -a FILE` for the box extension. Validate the base and additions before creating output. Require distinct type names and the existing reaction topology. Preserve previous IDs, occupancy, iteration and event counts. Define the new fingerprint from both input files and all templates. Test a second restart against uninterrupted post-add execution and guard against duplicate additions, wrong files and stale snapshots.
4. Review changing nItr without adding particles, the legacy random-state reader, general reaction additions and sphere support separately. Address defaults and conditional rules found in the second inventory. Keep explicit checks on unsupported cluster sweeps.

## Stage 7m verification order

1. Use isolated serial reference jobs with RNGwrite enabled. Save same-iteration checkpoints and MT19937 states at an interior step, plus an uninterrupted final endpoint. Verify the binary word layout, block index and padding on the reference platform. Reproduce a trajectory without reseeding.
2. Add a native reader for the serial GSL state and expose it alongside the existing explicit reseed option for legacy imports. Reject truncated, invalid and incompatible records and ambiguous combinations before creating output. Keep the original particle import restrictions. Test a native continuation across the next RNG block boundary.
3. Emit optional compatible word blocks with RNGwrite on supported models and verify all state words and cursor against the reference. Preserve Rust checkpoints as self-contained restart files. Distinguish native files from a complete legacy restart bundle.
4. Revisit serial geometry, compartment policies and the remaining add models, then general rules, output consumers, long statistics and MPI. Keep the secondary inventory and the production acceptance criteria distinct.

## Stage 7n verification order

1. Port serial text restart output for independent single-site point models with internal state changes. Preserve input rates, state labels, diffusion, geometry and copy order. Build named sections from the current model and state. Reject unsupported kinetics, empty slots and linked components before creating output.
2. Exercise both directions of restart interoperability. Read an exported file in Rust with its matching GSL state, then run the original serial reader under PBS and compare final coordinates, states and stream. Keep native continuation as the default and record any unused legacy fields and precision constraints.
3. Cover errors and incompatible inputs in the CLI. Extend legacy support only with matching reference evidence. Next revisit the remaining box and sphere rules, general geometry, statistics, MPI and tools.

## Stage 7o verification order

1. Probe the sphere and sphere/1 testAdd inputs with one soluble two-site rod and with the original population. Track both sites, the effective reflection radius and angular displacement. Use a dense contact and rapid release probe to distinguish the two-site alignment from the earlier radial single-site case.
2. Preserve the v8 single-particle-type surface model. Validate both offsets and bound direction after projection and transport. Test center, poles, long displacements, occupancy, event counts and restart. Do not silently substitute a box policy for movement inside a sphere.
3. Study restart with an added type separately. Check the reference's initialization, occupancy migration, joint soluble motion, surface binding of a pair and any discrepancies in the C++ path. Maintain a separate regression gate for this more general model.

## Stage 7p verification order

1. Use the existing serial two-site spherical traces as pre-add inputs. Restart the serial solver with a second template in an isolated directory on PBS. Check the restored geometry, added positions, surface occupancy, count tables and random state before choosing any compatibility policy.
2. Evaluate whether the existing two-type machinery can support spherical groups, including groups attached through either or both members. Keep unsupported transitions explicit until movement, binding, release, persistence and replay are covered.

## Stage 7q verification order

1. Test the remaining explicit localization case under membrane_rev_localization. Both mobile species and the planar partner have the same in-plane diffusivity. Probe free movement, persistent and reversible encounters, and the full population on PBS. Check the explicit drag calculation independently of the implicit inference path.
2. Check default fields in the serial parser for rigid assemblies. Cover omitted loop cooperation, invalid values and explicit unity with the same template. Re-run the inventory and classify newly accepted inputs before extending the release gate.

## Stage 7r verification order

1. Extend bulk rigid-site reactions with paired macroscopic rates and the symmetric conversion used by the serial parser. Use synthetic short variants of the existing same-site and distinct-site contact probes. Read converted rates from the original solver and compare the resulting trajectories. Preserve existing mixed and intrinsic behavior.
2. Carry an explicit positive length3Dto2D through site compilation, merging, disk flux, implicit release and planar encounters. The omitted value is twice sigma. Test invalid values and ensure purely bulk motion is independent of this length.
3. Recheck the secondary inventory. Restrict the supported torsion and topology to cases already handled by the projection solver. Reassess complex mixed assemblies and multiple conditioning sites separately.

## Stage 7s verification order

1. Probe parameter-only restart extensions in the original serial reader. Compare the old and new stopping iterations, absolute sampling intervals, state rows, coordinates and GSL streams to one uninterrupted run. Use the original input bytes to check the native model identity.
2. Parse parameter-only files separately from full model validation. Allow a new nItr and selected output intervals on native restart without changing timeStep, dynamics, particle state or counters. Reject mixed parameter and reaction edits outside the supported two-type extensions. Preserve version and identity across successive schedule changes.
3. Test a second extension beyond the first deadline and invalid endpoints before writing. Include an interacting case and PBS run examples.

## Stage 7t verification order

1. During optional C++ export, preserve numbered restart and GSL pairs at absolute checkPoint iterations. Use the normal default period if omitted. Skip the starting checkpoint on continuation. Publish the uniquely numbered stream before making its text restart visible. Preserve the rolling native checkpoint and keep the default output footprint unchanged.
2. Exercise interrupted and zero-step segments, import all numbered pairs, and verify the original serial reader on PBS against an uninterrupted run. Add explicit PBS run support for exporting these pairs and for importing a matched C++ checkpoint and state.
3. Assess remaining parser, geometry, output and MPI gaps and identify independent regression cases for the next features.

## Stage 7u verification order

1. Stress the two-site spherical motion and repeated release path over 1,000 steps and multiple random seeds on PBS. Track both radii, containment of all sites, rigid lengths, occupancy, repeated transitions and native restart identity. Include a persistent capture control. Record coordinate deviations separately from state and stream differences.
2. Keep the serial executable independent. Freeze source and inputs for both sides and record failures without deleting partial results. Investigate any replay failure or systematic bias before broadening the solver. Keep small deterministic regressions in Cargo and run population and multi-seed workloads only on PBS.

## Stage 7v verification order

1. Decouple reflecting spheres from implicit surface chemistry for independent particles. Keep radial rejection sampling for initial coordinates and births. Use the physical volume for source intensities. Test supplied coordinates and native restarts at the boundary, beyond it and in corners of the visualization cube.
2. Establish serial PBS controls for seeded free motion, rapid state changes, near-wall reflection and changing populations. Check the sequence of counts, coordinates and RNG consumption. Keep unsupported pair and planar models out of this path. Check fixed groups and legacy formats explicitly before enabling them.
3. Run the quick suite and strict checks. Run release and statistical tests on PBS. Document the validated input subset, remaining limitations and the commands to regenerate reference data.

## Stage 7w verification order

1. Generate independent serial controls on PBS using the guarded no-surface spherical reference from stage 7v. Cover two freely moving points, encounter histories, capture, release cycles, dimers at the wall and several potential partners. Keep placement, child creation and post-release shifts inside the sphere.
2. Reuse the bulk encounter kernel only for soluble point particles. Validate separation, containment of free and linked centers, association totals, RNG cursors and restart equivalence. Keep planar and rigid association rules out of this path.
3. Check geometry near a pole and with a chord parallel to the wall. Exercise malformed checkpoints. Submit the full regression suite through PBS before documenting this stage.

## Stage 7x verification order

1. Check independent point sources and sinks with zero source intensity, several simultaneous removals, immediate reuse and compaction. Generate short box trajectories on PBS with a persistent tracer, including repeated selections of the same index. Compare actual live rows, counters and the entire random stream independently of any stale XYZ header.
2. Reproduce the serial sampling order and vacant-slot updates. Preserve stable external IDs and fixed links. Record any extra state needed for exact native continuation and verify earlier snapshots still load. Check all-empty cases without invoking the reference on an empty final population.
3. Run regression and statistical gates. Document source intensity limits and differences in unsupported legacy restarts.

## Stage 7y verification order

1. Port the optional bondedComplexWrite interval, including schedule overrides, disabled output, absolute iterations on restart and final-segment JSON. Generate independent C++ fixtures for point pairs and oriented groups and inspect the downstream reader conventions before choosing tolerances.
2. Write JSON without introducing a network or runtime dependency. Use deterministic member indexing, one row per physical bond, the original bond labels and parameters, translated coordinates and normalized quaternions. Validate coordinates by reconstructing every template site. Specify the ambiguous rotations for points and collinear templates and any limitations of the serial output.
3. Verify output cadence, negative cases, exact native restart independence and JSON decoding. Run the full release suite on PBS.

## Stage 7z verification order

1. Exercise the cooperative three-site example on the unmodified serial reference. Record its 45 declarations, merged product count, shared observable and single-step output. Run short two-body traces with defined contacts as a separate check.
2. Compile auxiliary-site conditions by site index for stateless bulk assemblies. Check symmetry when the endpoints are interchangeable, reversed products, overlapping rates, repeated sites, omitted sites and the highest supported index. Permit rate-only variants to reuse a previous matching product's geometry. Preserve the restrictions on membrane rules and on distinct off rates.
3. Confirm the reference traces, exhaustive free/bound assignments, event counts and v7 restart. Regenerate the secondary inventory and review each change. Re-run the release suite on PBS.

## Stage 7aa verification order

1. Reuse the no-surface guarded serial build from 7w for two- and seven-site bulk assemblies inside a reflecting sphere. Keep the guards and all reference changes out of the tracked C++ sources. Compare seeded free motion, capture, release and a wall encounter with the same templates as the box tests.
2. Audit placement, staged association, rotation, reflection, release shifts, overlap retries, supplied coordinates and native checkpoint validation. Treat a wall-crossing association as an atomic failure. Keep planar and implicit models on their existing paths.
3. Exercise both native v5 and v7 restore, validate each reconstructed site against the sphere, run longer confinement and restart tests under PBS, and document any serial numerical or ordering differences.

## Stage 7ab verification order

1. Port assocDissocWrite using C++ BOND and BREAK records from fixed-seed point pairs, two- and seven-site assemblies and explicit and implicit surfaces. Inspect serial molecule indices and local site order for both events, including coupled release and simultaneous changes.
2. Record accepted changes in simulation order. Discard events when moves or releases roll back, leave checkpoints and draws untouched and emit no synthetic changes at segment boundaries. Test schedule toggles, invalid values and legacy parameter spelling.
3. Compare the event logs and replay both sides of a native split, including empty segments and sparse output intervals. Reserve full builds and longer regressions for PBS.

## Stage 7ac verification order

1. Restore per-type monomer order from serial independent-particle checkpoints. At step 3 of the 7x reuse trace, the current importer skips this list. Compare the resumed step 7 coordinates to continuous execution even if the final RNG bytes match.
2. Validate list lengths, kind membership, unique live slots, completeness for removable types and zero entries for inactive populations where appropriate. Merge orders into the existing native v12 permutation without changing versions for ordinary runs. Document re-numbered identities on C++ import.
3. Verify the remaining trajectory and RNG states at multiple splits with independent C++ files and check a second native continuation. Keep malformed inputs out of output directories. Repeat the full release suite on PBS.

## Stage 7ad verification order

1. Extend scheduled C++ export to stateless independent points with creation and destruction in a box. Preserve input reaction order, original rates and creation radii, live counts, per-type monomer permutation, null state bytes and the matching GSL stream. Retain existing state-change exports and reject incompatible models before writing output.
2. Use the serial reader on the compute node with the original and Rust-written checkpoint at each split. Compare live trajectory rows, counts and RNG with the uninterrupted serial run. Separate incorrect XYZ row counts in the serial program from physical coordinates.
3. Round-trip the Rust exports via the native importer and verify further sampling with v12. Document any differences, run release tests and keep the reference job reproducible.

## Stage 7ae verification order

1. Inspect stateless reversible point-pair checkpoints from the serial network controls. Identify the stored geometry, bond population order, previous encounter records and accumulated counters. Limit the first import to model combinations whose state can be checked completely.
2. Decode unbound and bound records, check reciprocal endpoints, complex memberships and bond types, then rebuild encounter weights and run the native graph validator. Keep source/sink, coupled, planar and rigid models on their own paths.
3. Compare imported snapshots and continuations against serial traces and uninterrupted Rust runs, with targeted corruptions that preserve the text layout. Re-run the prior independent checkpoint readers and the complete PBS suite.

## Stage 7af verification order

1. Run the original serial reader on its own reversible point-pair output. Identify differences against the continuous controls before adding a second writer.
2. Encode the supported serial box reactions, ordered bond lists, live histories, components and counter histograms. Reject incomplete counters and unsupported model classes before creating output. Reimport numbered and final files, including splits with nontrivial sampling order.
3. Under PBS, compare unmodified serial continuations from both writers against the original traces for every model. Document any independent restart differences and keep native checkpoints authoritative.

## Stage 7ag verification order

1. Apply the serial box point-pair checks to the six existing soluble sphere controls. Verify the reader against its own files under PBS, using the same two private C++ guards required for the original sphere run.
2. Require the exact sphere flag and radius during import, and test a point outside the sphere but inside its enclosing cube. Cover both native search and the explicit serial neighbor mode.
3. Compare history, RNG, event tables and trajectories after export and after reading serial files. Preserve the distinction between a guarded reference result and an unmodified serial result.

## Stage 7ah verification order

1. Audit serial parse_input_array and the independent Rust parsers for box dimensions, diffusion vectors, normals and association angles. Use one checked parser for matched square brackets or parentheses and fixed element counts.
2. Accept the serial case-insensitive pi and M_PI constants. Keep NaN restricted to unconstrained angle entries and retain existing Rust compatibility for negative M_PI angles. Avoid accepting malformed tokens or unmatched delimiters.
3. Compare deterministic trajectories on equivalent spellings for free, point, rigid and implicit cases. Update the input inventory only after inspecting the new diagnostics. Re-run full PBS validation including sphere checkpoints.

## Stage 7ai verification order

1. Check the serial template default for checkOverlap. Isolate partner-center and third-party-center rejection using the existing two- and three-particle geometry controls. Test both enabled, one disabled, both disabled, an unrelated flag and an omitted flag under PBS.
2. Apply the per-template mask only to center checks on attempted joins. Preserve initial site exclusion, rigid displacement limits, free site retries, geometry validation and rollback. Keep clusterOverlapCheck separate.
3. Test a masked spectator and an unmasked one, native restart, malformed booleans, changes to the secondary inventory and all older geometry controls. Record any residual differences in rejection outputs.

## Stage 7aj verification order

1. Compare the serial bulk sweep with clusterOverlapCheck enabled and disabled on a soluble mixed-width assembly. Keep the cluster sweep unavailable when any component can reach an implicit or explicit membrane.
2. Resolve each endpoint against its own template for frame validation, candidate cells, conditional rules and checkpoint geometry. Check both type orders. Preserve the two-site checkpoint format for all-two-site models and switch to v7 if any template has more sites.
3. Compare mixed two- and seven-site motion, contact, repeated release, neighbor modes and short original-population controls with PBS. Test malformed endpoints, heterogeneous diffusion, membership, history and restart. Record exact limits on parity.

## Mixed rigid-body validation beyond the first seed

1. The 664-particle ten-step control has no successful joins. Supplement it with independent two-body initial orientations. Recompute the offset-site separation from each seed's free frame and check the two centers before interpreting the result.
2. Use PBS to compare serial and Rust first-contact and alternating-release cases over several seeds. Keep full outputs per seed to distinguish angle, draw ordering and output formatting differences.
3. Keep any mismatch in the status record even if the standard seed passes. Do not treat ten-step agreement as a production-scale or statistical guarantee.

## Bound-site volume exclusion in bulk

1. Compare serial two-site dimers with the exclusion flag omitted, disabled and enabled. Check the number of zero-probability visits per occupied endpoint even within one rigid component. Add a third particle to exercise occupied to free contacts.
2. Separate contacts eligible for reactions from volume checks. Restrict the additional checks to the marked product's two template and site pairs. Never use the zero-probability visits for association, loop closure or encounter history.
3. Verify cross-component separation during moves and checkpoint validation. Test invalid flags, disabled controls and restoration before enabling additional inventory rows. Retain the surface restriction until it has independent evidence.

### Spherical cross-check for occupied sites

Keep the particle templates, coordinates and step counts of the box controls. Substitute the 100 nm sphere and use the existing sphere comparison executable with its two documented guards. Require that the individual RNG states, complete trajectories and tables agree for the same six controls. Report this evidence separately from comparisons with the unmodified serial program.

## Initial count groups

1. Check how the serial reader handles adjacent and comma-separated counts, a trailing default count and lowercase initial state letters. Use a nine-particle ten-step control to distinguish state order from total count.
2. Keep commas within parentheses as assignment separators. Permit a single comma between completed groups and a following count. Reject leading, doubled and trailing separators, duplicate assignments and unknown states. Preserve an exact label match before applying any single-letter fallback.
3. Compare frame digests, counts, stream cursors and restarts from the equivalent input forms. Check the larger sample inventory independently of these short trajectories.

### Distinguishing state patterns on one point type

Compare the serial behavior of two states on one type in both particle orders. Verify the factor used for unlike states, bond release state selection and the ordering of independent transitions. A labeled change may have a nonzero free rate. Preserve the release probability separately and test that each eligible free site is visited once per step. Keep refusing ambiguous endpoint selections.

## Generalizing the implicit surface

1. Preserve the current two-rod v10 behavior first. In site_rules.rs and reservoir.rs identify each explicit template’s surface product, anchor site and release parameters from the compiled endpoints. Remove assumptions that the contact is always at offset 1 and that product index equals template index. Reject ambiguous contacts and keep existing spherical constraints until tested.
2. Verify that permuting the input product declarations preserves physical observables after remapping columns. For each accepted mapping, exercise release, capture and restart with the original v10 fixtures. Check event logging, counting and angle projection for any additional hard-coded endpoint indices.
3. Add a single explicit rigid template with one anchor and spectator sites. Collect independent serial controls for both a free and an attached body. Compute surface drag from the actual members. Check the geometry of all spectator coordinates on restore and after rotation. Only widen the parser after the runtime checks pass.
4. Extend the secondary inventory one supported combination at a time. The initial 22 implicit-template failures cover several different model shapes. Multiple anchors, surface clusters, stateful templates and compartment geometry each need separate validation.

### One rigid body type with a single planar anchor

Start with the implicit plane, isotropic translation, no rotation during free motion and one downward-facing site. Keep the other points rigid while projecting the body, moving along the plane, reflecting at box walls and releasing. Use an asymmetric noncoplanar test shape to expose changes to any coordinate and to detect reflections in checkpoint validation. Measure changes to the rotation stream before enabling rotational diffusion. Check activation and release with the anchor at more than one site index.

### Single explicit type with a planar anchor and a soluble pair

Use the two equivalent ffl inputs as short serial references. Check the original population first. Use a far-separated baseline for rotated site offsets, then reproduce a controlled contact, a repeated release, and plane capture. Map products from endpoints, account for the carrier in translational and rotational drag, and preserve count and observable labels. Keep both v8 and v10 contracts for the existing model families. Support only geometries with a validated orientation path. Compare actual state transitions in addition to free diffusion.

### Checks for the rotating surface pair

Keep separate controls for a pair of independent surface captures, a rejection on a crowded surface, a solution encounter near the plane and an encounter after both bodies have attached. A successful join must preserve both downward directions, all spectator sites and the explicit link length. Check all six orders of the three events. Under PBS sample 4,096 one-step proposals per occupancy and compare the translational and rotational second moments to the corresponding drag coefficients. Corrupt one pose while preserving the bond length to verify the checkpoint reader independently of the file checksum.

### Rate changes on restart

The secondary inventory includes a reactions-only add file. Recognize this as an overlay and report its structure separately from complete inputs. Check the C++ handling of conditional rates before accepting a rate change. Start with exact matches on reversible, stateless pairs using intrinsic rates. Preserve geometry, time, IDs, occupancy and the RNG. Reject changes to model structure, ambiguous matches and unrecognized fields. Derive a new fingerprint and distinguish loading the original checkpoint from continuing a checkpoint already written with new rates. Recompute any derived kernels and address surviving encounter weights explicitly. Validate a rate change while an edge is occupied and once more during an unbound encounter. A parsed overlay alone cannot establish that its original C++ restart is importable.

### Multiple rigid types sharing a plane

The two fel inputs differ at a spectator coordinate by 0.0001 nm. Both require a second mobile type with no direct anchor. First check mobility and event streams for free motion with distinct templates, including particles which have no eligible surface contact. Validate auxiliary occupancy and rate-only exclusions in the bulk, then check motion of anchored complexes with indirect members. Extend the graph and event-size validation before accepting components larger than dimers. Test every product with a controlled encounter, retain the full-population control, and compare restart continuations after different binding orders.

### An axial third partner

Extend the mixed plane only after testing the collinear three-site template separately. Validate its signed axial positions, including sites on opposite sides of the center. An axial normal can be reconstructed without a roll angle. Reject an unobservable transverse normal. Check direct capture of either template, transfer of planar mobility to an indirectly linked member, and depletion of the same free carrier count. Retain all earlier mixed controls. Cross-check the 100-body population and small fixed-coordinate controls in PBS. Test the limits of the pose reconstruction at the poles and after checkpoint edits.

### Older cooperative input files

Two cooperative examples declare a single name without a count and use historical onRate and offRate names. The example directory explicitly documents the missing counts and intrinsic rate units. Avoid inferring a population from a neighboring file. Provide an opt-in path for supplying a named count, require unambiguous fields and keep ordinary input validation strict. Bind the chosen count to the checkpoint. Build independent C++ fixtures by writing a temporary modern equivalent with an explicit population and intrinsic rate keys, then shorten its schedule for reference runs. Verify both variants, different copy counts, conflicting keys, malformed or unused options and restart identity. Report these models separately from directly runnable inputs.

### Six-site assembly in a thin reflecting box

Four additional models share a six-site body with four mobile binding sites, a zero-rate exclusion and a reversed implicit-plane rule. First collect free, wall, original population, forced join and release controls. Keep the original off rates separate. Establish how C++ projects the sideways capture arm near a wall and preserves planar drag. Check the single-site exclusion and ensure every positive product can join. Verify transitions on a small matrix as well as the 500-bin original. Compare iteration, site order, occupancy, clocks, event tables and RNG through restart. Keep any numerical or surface discrepancies explicit.

### Anchored adapters and conditional partners

Next exercise the three-type implicit-plane models with one adapter and a seven-site partner. Check occupancy conditions on the implicit site separately from explicit links. Establish serial ordering for the zero-rate fallback, symmetric conditions, asymmetric partner reversal, inactive center exclusion and surface immobilization. Preserve model identity on replay. Compare supplied coordinates and generated populations on PBS before extending to the larger five-type files. Continue to reject unsupported carrier geometries and ambiguous rate combinations.

### Combined five-type surface network

Compare the two parmscross inputs against their own template directories. Check site names before assuming equivalent models. Reuse the axial carrier and adapter tests for the three additional indirect target rules. Establish how the reference combines macroscopic rate variants and selects reverse rates. Keep a missing site diagnostic for inconsistent data. Verify the 500-bin transition matrix, release, occupancy of both carrier types, all observables and full RNG records with the original 292 explicit particles on PBS. Retain the separate surface cluster sweep milestone.

### Surface cluster sweep in a box

Trace the actual dispatch in EXEs/nerdss.cpp and src/classes/class_Cluster.cpp. Cover the ordered connected component of candidate pairs, site-level duplicate suppression, xy distance when both groups are anchored, the prefix redraw after a conflict, immobile particles, the retry bound and the ten shortened moves above thirty pairs. Preserve the final three-dimensional exclusion invariant. Use forced conflicts and same-seed controls with the cluster flag disabled. Check the two-site adapter separately from the noncollinear variant. Keep other geometries disabled until their propagation rules have their own controls.

### Networks with two noncollinear binders

Unify adapter validation across carrier slots and support the three ap2clafcho input families with one or four target choices on an optional axial body. Validate signed positions on both x and z axes and preserve rotations of noncollinear bodies. Include paired carrier occupancy, soluble joins and releases, free and attached orientations, adapter gates, a zero-rate center, the three original populations and restart at each output. Do not infer active sites from the order of template declarations.

### Several carrier sites on one rigid body

The three single-body inputs under pucadyil, #pucadyil# and clathrin_invitro_invivo/invitro allow the same body to occupy several carriers. Compare random, separated and near-wall starts before extending storage. A per-body boolean cannot distinguish which site was occupied. Check site selection order, additional captures on a plane, release with one anchor remaining, motion with several drag contributions, free-site accounting, output columns and restart identity against serial traces. All three files also have whole-body creation and removal. Support population changes with stable IDs, eligibility checks for complete free bodies and a separate comparison for changing XYZ frame widths. Check removal through zero even if the reference fails. Continue to test binding between growing assemblies separately.

### Explicit surface with two soluble rigid types

Inspect both flat_clat-ap2-pip2.dir inputs with the original template files. The larger system contains half a million explicit planar points. Use reduced controls in PBS first. Check the mixed association angles, rotation of the two-site adapter, planar versus bulk displacement, contact exclusion, release and a combined attachment. Check neighbor cost before any full population run. Keep input validation separate from full-scale performance acceptance.

### Spherical compartment in a reflecting box

Trace the compartment input separately from confinement in a sphere. Check the initial center rejection before drawing an orientation, the site used for crossing, direction-specific rates, reflection of the outer box and the inner sphere, changes of template and preservation of accounting on restart. Include both sides, a free monomer close to the interface, a linked pair and the 100-body input. The supplied COM format has four name columns. Use a short unambiguous name in a reference copy when testing the longer inside type. Confirm the requested center appears in frame zero.

### Missing template names and bulk population changes

Keep the default name lookup strict. Four inventory entries lack a template at the expected path. Add an explicit file mapping for the missing name. Check the internal template name and include the file content in checkpoint identity. Reject unused names and ambiguous choices. Test a renamed file inside the input directory and a user-selected file outside it. Keep missing sources visible in the unmodified inventory. Check the actual model after resolving a missing path since further errors can remain.

For single-type bulk assembly, check complete-body sources and sinks independently. Reuse stable IDs and ordered removal of free bodies. Test zero initial count, linked survivors, source rejection, snapshot restoration after holes in the ID sequence and repeated removal of the last monomer. Use PBS for serial controls and statistical checks. Preserve all previous checkpoint formats for fixed populations.

### Conditional fallback geometry and remaining models

The parent clathrin_pioneer macro input has three active conditional rules with different angles from the zero-rate defaults. Use an explicit template mapping in a scratch copy. Verify which geometry the reference uses when the condition is active and how it handles the inactive rule. Preserve conflict detection for two active rules. The separate parent cross input references a missing site and should continue to fail until its intended template is available.

Then address the mixed-state plane, the remaining spherical rigid-body geometry and the two-type plane with changing populations. Keep model loading, short trajectory comparisons, long statistical checks and restart compatibility separate. Confirm the provenance of any rate-only continuation before attempting a restart. Serial feature work, MPI and downstream cutover remain open.

### Two independent rigid sources

The next box has an implicit plane with zero association rates, two soluble types, independent creation rows and no removal. Verify per-type counts, insertion order and ID continuity through growth and restart. Keep zero-rate products in the output. Check whether a near-wall visit consumes random draws. Compare the two sources separately and together, plus binding of separate types. Reject active capture until its geometry has its own reference tests. Continue with the remaining spherical motion and restart work.

### Rotating bodies in spheres

The two-source tests now cover growth, wall visits, two cross-type contacts and v20 continuation. For the remaining fresh geometry, establish the serial behavior of the historical boundary flag, free rotation and wall placement separately. Test center and site containment, surface capture, motion of attached bodies, release and joined components. Limit accepted geometries to those with tested propagation and restart. Record any reference defects separately from solver coverage.

### Serial compatibility after the fresh-model inventory

The secondary inventory now has 55 directly loadable fresh models, five additions, two historical inputs with explicit counts and three models with explicit file mappings. Remaining entries are an incompatible rate family after a missing template is supplied, a missing site and a continuation without a complete fresh model. Keep malformed references as negative tests. Track restart compatibility separately from fresh-model validation.

Revisit repeated two-site spherical capture at both radii. Separate the initial contact, angular stages, temporary carrier alignment, placement and propagation. Require short controls and native restart checks to stay valid, compare the same 32 long histories under PBS and report the maximum drift per group. Keep the original C++ binary and reference fixtures unchanged. Continue with serial gaps, statistical validation, MPI and downstream checks before cutover.

### Optional MPI development track

Serial validation now covers all 23 VALIDATE_SUITE inputs. The remaining trajectory differences still block general serial parity and cutover. Start MPI on the independently validated free-motion path. Keep serial Rust independent of MPI and keep interacting models gated until each kernel has distributed checks. Do not substitute the serial executable for unsupported parallel work.

1. Implement the existing x-axis cell partition with the remainder assigned to the first ranks and one layer of halo cells. Test cell boundaries, ownership, empty partitions and rank-local indexing. Use versioned little-endian messages with iteration, model, source rank, stable IDs, lengths and a checksum. Reject missing, duplicate, truncated, misrouted and stale records before changing the live state.
2. For independent particles, each rank replays population changes and advances the seeded stream in serial order. Only the owner applies each rigid transform. Exchange complete owned updates, validate and restore serial slot order, and recompute ownership on the next step. Replicating the population is acceptable for correctness testing. Record the memory and communication cost. Keep rank zero as the only output and checkpoint writer. Verify empty ranks, redistribution and continuous versus segmented execution, including a change in rank count.
3. Place the Open MPI binding and executable in a separate Cargo package. Isolate MPI calls from the safe solver. Exercise initialization, collective length checks, complete record exchange and coordinated failure. Run real one-, two- and four-rank jobs only in PBS, compare merged outputs byte for byte with native serial runs, and include a serial continuation from a parallel restart.
4. Extend to rigid components, boundary exchanges and removal of stale ghosts. Check unique ownership of a cross-boundary pair and preservation of reciprocal links before enabling any interacting model. Test distributed and serial histograms, counts and event distributions. Compare against the original MPI executable separately. Finish remaining serial gaps, downstream readers and packaging before any production switch.

### Parallel contact discovery

Keep the same serial event order while distributing the spatial search. Rebuild local sites and halos from current state before each search. Choose an owner by the site position, including for long rigid arms that extend outside the center's slab. Assign each contact to one owner, gather records and sort by the existing stable keys before any selection draws. Test exact cutoffs, a halo wider than a slab, stale records, free and occupied sites and cross-boundary contacts. Compare serial and parallel trajectories after state changes and changes to the set of live IDs. Continue to distinguish replicated state from fully rank-local memory.

### Distributed surface motion

Assign isolated particles to the slab containing the center at step start. Repeat release and capture decisions and finite capacity accounting in serial order. Preserve every random draw on every rank, including first-step and curved-surface draws. Exchange coordinates before publishing the new state. Test free, attached and released motions in both geometries and verify a change of rank count across a native restart.

### Shared serial and MPI command line

Use a common parser, model loader and restart checks. Compare argument lists before any mode-specific collective and require rank zero to be the only writer. Include structural inspection, external templates, historical counts, a schedule change, comparison-only flags and the restricted serial C++ checkpoint bridge. Verify that mismatched flags and unsupported exports fail promptly without creating output. Preserve serial help and diagnostics.

### Original MPI comparison

Build the unmodified 8159fc9 MPI target in a PBS job. Run the 108-particle state-only input with the same seed, model and 40 updates on one, two and four ranks. Check initial coordinates, rank totals, merged counts and histograms at each sampled time. Require invariant population and deterministic rank counts in Rust. Record disagreements with the original binary separately. Repeat with a controlled ensemble and additional models before claiming MPI parity.

### Worker memory during independent motion

Add an opt-in MPI mode for unlinked independent particles. Keep population changes, the RNG stream, checkpoints and serial output on rank zero. After verifying the starting snapshot, release the full population on workers. Use MPI_Alltoallv to distribute only owned transforms and return only the resulting geometry to the writer. Check packet sizes, receiver, model, iteration, particle identity, ownership and finite values. Preserve the safe library API and default replicated execution until the new path has tests for vacant slots, changes of rank count, boxes, spheres, empty ranks and errors. Measure worker and writer memory separately. The writer and initial setup still hold the full population.

### Loading independent state on the writer

The first worker-memory measurement includes initialization of a full population on each process. Restrict initial coordinates, links, checkpoints and RNG initialization to the writer in local motion mode. Validate model identity across all ranks and distribute the verified iteration interval before motion. Reject a disagreement before opening the output. Re-run the previous workload with the same size, seed and step count. Check both ordinary and native restart inputs. Keep the replicated path available for differential testing.

### Multiple seeds and MPI output consumers

Repeat the fixed-size state-only case with seeds 201 through 216 and the short state regression rates. Compare each serial Rust tree to Rust MPI on one, two and four ranks. Compare both count and histogram conservation to original MPI, recording each seed separately. Summarize means and standard errors without assuming equivalence.

Add optional rank files for consumers of per-rank copy counts, complex histograms and coordinates. Assign each component to its lowest-ID member's slab to prevent double counts. Charge the unoccupied shared surface pool to rank zero only. Preserve standard serial files, check the sum of every column and histogram against merged results, and check each coordinate frame for duplicate and missing IDs. Compare one-rank initial CIF output with the original executable and document any format or ownership differences.

### Downstream compatibility before cutover

These checks can proceed while the outstanding numerical and MPI differences stay open. Keep the C++ executables and existing scripts available.

1. Inventory file consumers and preserve the default simulator command. Add a separate offline Rust reader for the time-series operations used by the Python scripts. Take input paths explicitly, stream tables in lockstep, require consistent times and headers and reject overflow. Verify all columns against the merged output, including zeros from empty ranks. Allow a named column to be selected for plotting.
2. Read histogram compositions by exact name and copy count, independent of type order. Support selecting a composition, summary of cluster counts and largest cluster by type, and combining rank files at identical time steps. Cover missing rows, duplicate records, truncated timestamps and multi-type groups. Use generated output and the independent Python checks as test oracles.
3. Read centered XYZ trajectories and MPI CIF coordinates. Check molecule identifiers, frame counts and dimensions. Preserve atom ordering, variable populations and the shift between centered and positive box coordinates. Produce plot-ready series and document restrictions on older scripts.
4. Check notebook assumptions without executing external installation or mutating examples. Inventory input generators and the C++ restart editing helpers separately. Preserve the original reference until approved cutover. Keep the unresolved solver and MPI cases listed in STATUS.md.

### Independent points on a plane

Compare three independent flat-surface controls to an unmodified serial executable under PBS. Use a single point type, no rotation, identical diffusion in x and y, a fixed lower face and zero site offset. Check free motion, state changes and wall reflection at every frame. Require native restart after every step and exact RNG position. Reject off-plane coordinates, altered checkpoint geometry, incompatible rotations and unvalidated C++ imports or exports. Keep the existing pair and implicit surface validation unchanged.

### Independent planar checkpoint bridge

Inspect the original explicit plane template flag, planar geometry, particle and complex fields. Validate the count, lower face, mobility and singleton membership when importing. Emit a serial pair of checkpoint and random state only for the stateful point model covered by the bridge. Compare the midpoint import to the native state. Resume the Rust export in the original C++ program under PBS and compare the remaining coordinates, counts and final RNG state.

### Repeated spherical attachment

The first substantial coordinate difference for seed 123 on the large sphere appears at the third attachment. Compare the positions of the carrier and its site, the pose just before attachment and the frame after restoring the normal. Determine which numerical decision amplifies the deviation. A change must improve the long tests on both seed groups and preserve prior controls, including state, random streams and native continuation.

### Preserving a short spherical carrier between attachments

1. Trace both solvers on isolated PBS copies, comparing the initial pose, contact shift, both bend angles, twist, normal restoration and release. Check which quantities persist when the reference discards temporary coordinates.
2. Keep absolute coordinates through rotation for the two-site implicit spherical model. Match the reference quaternion normalization, projected twist, radial shifts and reflection. Keep the carrier length in simulation state. A restart must restore that length and reject malformed values. Continue reading earlier v8 snapshots with their earlier calculation.
3. Preserve event ordering on all MPI ranks. Keep the original controls for flat, single-site, rigid and added models. Compare per-frame results for all short controls and run both long PBS groups with the original native split at step 333. Tighten tolerances only after both groups, release tests and the distributed restart cases pass.

### Joining restart output for downstream analysis

Port the sequential table operation separately from rank summation. Accept ordered count files, histogram files or native XYZ files. Require a matching shared frame at each boundary and keep all other observations, including timestamps that round to the same decimal string. Reject changed schemas, truncated records and inconsistent overlaps. Check native split runs with an output at every step against the original unsplit files. Document the additional boundary observation when a split occurs between periodic output steps.

### Offline distribution rehearsal

Retain both reference builds. Produce a local, versioned archive with the Rust binaries, matching rebuild sources, license, example, toolchain metadata, checksums and generated API documentation. Take the build source from a recorded commit. Build with a locked offline toolchain in a private PBS directory and test the extracted copy from a different path. Check a segmented run, the data reader and an optional Open MPI continuation. Include neither simulation outputs nor local machine configuration in the archive. Do not install globally, publish or change the default engine.

### Serial benchmark with optimized builds

Build C++ at baseline 8159fc9 with -O3 and Rust at a recorded commit in release mode on one PBS node. Use two CPUs only while building and run one solver at a time. Reuse the alternating 24-seed point-pair comparison, including conservation and its paired six-standard-error check. Also use seeds 1 through 6 for 50,000 independent points over 80 steps. Compare counts, initial and final positions and terminal RNG for each seed. Report differences separately from elapsed time and peak resident memory. Record compiler versions, node, archive revisions, hashes, inputs, raw measurements and output scope. These are local measurements, not a speed requirement.

### Routing contact searches to workers

Keep the default replicated algorithm as an oracle. Add an opt-in MPI mode for interacting point pairs and assemblies. The writer maintains the graph, event order, checkpoints and random stream. Each worker receives only this step's site positions in its slab and inclusive halo. Search by storage order, return stable endpoints once and recheck them on the writer before evaluating rules. Account for empty tasks, population changes, reordered IDs, occupied sites, static assemblies, and restarts with a different worker count. Reject incompatible CLI modes, malformed payloads, stale steps, bad checksums and misrouted sites. Compare every output file with serial Rust, including rank tables. This step bounds worker state while leaving the full population on the writer.

### Short point-pair performance

Use the optimized comparison in TESTING.md as the baseline. Investigate the cost of allocating and hashing 27 neighboring cells per point for sparse, small populations. Compare a bounded direct search with the existing grid. Require exact inclusive contacts, component exclusion, deterministic sorting, identical seeded output, native restart, and the full MPI and release suites. Reuse the original optimized C++ binary under PBS and report both timings and memory. Retain the grid for larger searches.

### Explicit template directory

Support selecting one complete template directory from the CLI and library. The historical parent and test copies of `parmscross.inp` are identical, but two templates differ. Keep default sibling lookup and the existing missing-file option unchanged. Require a complete selected directory and validate every template. Compare the result to the colocated control including restart identity. Test errors, conflicting options, and partial directories. Record this as an explicit user choice and preserve the default inventory.

### Fixed components on local motion workers

Extend local MPI motion to rigid bodies with persistent links. Keep the existing message for unlinked populations. Sample free particles in slot order then components in stable member order. Route each complete component and a single translation and rotation to the slab containing its lowest ID. Use the serial transform for reflection and rotation. Validate owners, counts, IDs, lengths and finite draws before commit. Cover mixed free and linked particles, rings, migration, restarts, rank output, corrupt requests and rollback with the serial and replicated controls.

### Local motion for the single implicit surface

Share proposal generation and coordinate transforms across serial, replicated and local MPI. Retain release, capture, capacity, event logging and carrier position on rank zero. Only distribute free and bound movement, preserving draw order, legacy checkpoint behavior and the first-step carrier proposal. Compare plane and sphere controls including a two-site rod, idle owners and restarts. Keep dynamic assembly contacts on the existing local search path.

### Merged coordinate files for downstream analysis

Port the rank-coordinate merge used by the Python tools to the current CIF dialect. Add a data-reader command for one iteration, preserve centers and all sites, regenerate atom serials and retain stable entity IDs. Share the validation path with the center reader. Require exactly one file per rank, consistent cells and one center per entity. Do not emit partial data on validation errors. Verify merged frames against the original shards and read them back as one rank.

### End-to-end validation inventory

Add one reproducible PBS job to exercise all 23 unmodified validation inputs at original population sizes. Bound the segment at ten steps. Check a fresh local-worker MPI run against every serial output file, then change rank count at a replicated prefix and compare the local-worker continuation to the serial suffix. Compare the final native checkpoint against the uninterrupted run. Record failures per input, preserve command logs, and include the exact inputs and source manifest. This measures executable and restart coverage independently of parse coverage and statistical parity.

### Explicit plane checkpoint bridge for point pairs

Check the original serial restart records for all-planar and mixed-dimensional pairs against the existing bulk bridge. Cover membrane counts, per-type and per-particle flags, surface membership of complexes, mobility, surface length, history and observation counters. Test the original C++ checkpoint reader in both directions with free and bound states. Require geometry validation, reject conflicting records and keep existing unsupported combinations explicit.

### Offline package integration

Verify the serial and MPI distributions from a committed snapshot after the checkpoint and reader updates. Include one explicit plane example with a reference state and its matching RNG. Test imports and re-exports against native restarts, explicit template resolution, local MPI contact searches and rank-frame merging in the extracted directory. Keep the ordinary serial example and plain MPI continuation as controls. Recheck archive hashes and record the source revision and build IDs. Do not install or publish artifacts.

### Secondary inventory restart coverage

Exercise every directly loadable secondary model and every explicit historical choice from the inventory. For the two legacy cases record the chosen copy count in each result. For each add file first run the original model for one step and load the addition at the checkpoint. Bound all cases to two updates of the chosen model, with original input sizes. Compare the complete second snapshot against a continuation from the first. Use one PBS CPU, a timeout for each case, an isolated directory and a source manifest. Verify that the two incomplete entries still give the expected diagnostics. Report each result separately so an unsupported original population or a timeout cannot be counted as a pass.

### Particle ownership between MPI output frames

Add a separate optional MPI mode for fixed populations of independent unlinked particles. Preserve serial slot order, internal changes, skip flags and random draws. Route starting coordinates to the current owner, transfer particles directly to their new owners after each move and materialize global poses only for scheduled output. Keep metadata needed for reproducibility compact and quantify replication. Validate order, ownership, packet structure, checksums and the exact set of returned IDs. Test multi-slab crossings, state switches, sparse output intervals, empty ranks, multiple types, restart and bad inputs. Compare the complete output with serial and measure time and memory under PBS. Keep the existing local and replicated modes available.

### Resident motion for fixed links

Extend the fixed population protocol to stable connected components. Share ordered membership and constant diffusion coefficients. Preserve free draws followed by component draws across all ranks. Move only on the lowest ID's owner and transfer all members together. Reject partial transfers and wrong destinations. Test mixed populations of linked and free particles, rings, spherical reflection, cross-slab migrations, sparse output and rank changes at restart.

### Direct migration with population changes

Extend resident motion to independent sources and sinks. Share the serial implementation of selection, staged placement, label changes, slot reuse, tail compaction and removal order. Replicate only the population information required to replay events. Keep coordinates on spatial owners and preserve monotonic IDs, state labels and the serial RNG. Reconstruct native slot order for output, check empty populations and simultaneous removal and birth, and resume after changing the rank count. Retain explicit restrictions on unsupported combinations. Verify full output including checkpoints against serial and repeat all release tests under PBS.

### Serial diagnostic options

Audit the three C++ diagnostic switches against the serial execution
sites. Start with the optional system report. Share one writer across
serial and MPI modes and limit it to synchronized frames. Include
particle poses, labels, reciprocal links and component membership with
physical properties. Document indexing and output cadence, handle
empty populations and restarts, and verify enabling diagnostics leaves
all other files unchanged. Evaluate the force-event switches separately
since they can change the simulation itself.

### Forced diagnostic events

Keep the serial loop's ordinary candidate draws, then apply its forced
choice of the first contact only when its probability is positive. Cover
explicit points, rigid sites, implicit anchors and competing visits.
Check the actual dissociation path used by EXEs/nerdss.cpp. Keep the
population-based explicit release sampler unchanged. Separate diagnostic
checkpoints from ordinary simulations and reject non-simulation uses.
Test zero and positive probabilities, competing contacts, capture,
release, native continuation, MPI consistency and selected C++ runs.

### Independent point restart coverage

Extend C++ checkpoint exchange to unlinked fixed populations with no
reactions and to multiple types with independent state changes. Audit
absolute species numbering across template boundaries and test labels
and transition tables against the serial reader. Test fresh and imported
execution, C++ reloading an exported file, every numbered random state,
malformed inputs and mixed template order. Keep unsupported mobility and
topology combinations explicit. Complete the serial argument audit for
verbosity flags, which the baseline parser stores without further use.

### Spherical checkpoints with variable populations

Test stateless point births and removal against the guarded sphere
reference. Preserve the ordered pool and RNG. Compare fresh random
states, resume external checkpoints in Rust and test Rust exports with
the guarded C++ reader. Compare both C++ restart sources separately
from continuity with a fresh run, including empty populations and
endpoints after compaction. Report any serial placement or reader
limitations. Keep the native checkpoint authoritative.

### Reviewable release evidence

Publish a short compatibility index linking the major user workflows to
their evidence, limits and repeatable checks. Include it and a multitype
point example in both local archives. Test the installed executables with
system reports, direct migration, changing population size and C++ imports
as well as the existing pair and reader checks. Rebuild from a committed
revision in PBS and verify extracted source and binary checksums. Keep the
C++ defaults while the remaining compatibility and statistical checks are
open.

### State-resolved point pair checkpoints

Audit state numbering and dissociation order in serial reference files.
Begin with a fixed pair population, distinct endpoint labels and no
coupling. Check the state-specific site and reaction indices, bound
particle records and free encounter history before enabling exchange.
Keep coupled rules and population changes separate until both import
and export have reference coverage. Include malformed label, index
and checkpoint tests and explicit unsupported-case diagnostics.

### Rate changes with labeled point pairs

Exercise the existing restart rate overlay on uncoupled labeled points.
Verify the full expression including both labels and product order,
reject changes to unsupported coupling or geometry, and keep the native
fingerprint and old survival history checks. Compare the bound and
unbound paths from native and C++ snapshots with a serial reference.
Test changing just one rule in a multiple-product model.

### Point pair checkpoints with a coupled state change

Retain original state change rates and reaction labels in the immutable
model. Audit serial absolute, relative and product IDs and the sampling
order for reversible binding followed by another labeled transition.
Write and validate both directions, preserving free transition draws
and release probabilities. Cover one and multiple products, asymmetric
endpoints, no-op, certain and intermediate changes, and a population
run. Reject unsupported coupled removals and avoid reinterpreting a
coupled change as a simple rate replacement. Test native and C++ readers
and restart consistency with the original version in PBS.

### Unlinked rigid particles in serial restart files

Start with independent fixed stateless bodies and one or more offset
sites. Confirm the per-site absolute and relative numbering, template
bonds, radii, group motion and global coordinates in C++ records.
Restore body offsets from world coordinates and validate the shape,
orientation, boundaries and singleton ownership before accepting a
snapshot. Compare an unmodified box and guarded sphere, resume in both
directions and test malformed offsets, flipped frames, wrong counts
and links. Keep native snapshots as the lossless representation.

### Independent rigid bodies with state changes

Compare serial files for a multi-site template with state labels on
the first site, the second site and both. Distinguish template-local
site IDs, per-site state IDs, and global species indices. Check another
type after the first to exercise prefix sums. Include inert labels,
one-way transitions, two directions, and malformed labels and indices.
Check the two engines on both sides of a restart with PBS. Keep
population changes, planar constraints and interactions out of this
independent-body path until separately validated.

### Release candidate evidence

Package a raw labeled rigid checkpoint and matching stream with the
portable examples. Compare extracted serial and MPI continuation,
including the reader and a restart from an intermediate step. Re-run
the primary and secondary inventories, the full release and MPI tests
and the serial exchange checks. Tie the results to source manifests,
check log completion and inventories, and provide a repeatable way to
check the reports after an interruption. Keep unsupported cases visible.

### Longer restart comparisons across the primary inventory

Use the extracted serial release binary and the primary inventory from
the same commit. Exercise every entry at its original population size
with four fixed seeds (1, 17, 123, 4096). Compare an uninterrupted 200
updates with a split at step 97, including a second validation by reading
the last checkpoint. Require byte-identical native snapshots and final
coordinates. Compare every scheduled time row after the split, accounting
for the extra split endpoint. Run one worker per seed on a four-core PBS
allocation. Retain an input manifest, job log, timings, exit codes and
checkpoint digests, and preserve failures for diagnosis. This checks
continuation under changing state, not agreement with C++ distributions.

### Long-lived planar encounters

Job 313147 found an out-of-range weighted encounter before update 100
for the original planar point input at seed 1. Compare the raw C++
choice, number of draws, trajectories, counts and stream at 10-update
intervals against this case, with only the output schedule and endpoint
changed. Distinguish live selection thresholds from valid persistent
survivors. Reject nonfinite or negative weights and impossible saved
histories. Preserve bulk, multi-site pose rejection and native rollback
behavior. Repeat the interrupted path and the full continuation matrix.

### Serial restart at the contact step

Collect the actual serial arrays before, at and after the seed 1 event.
C++ saves pre-selection history for bound pairs. Check the signed
survival against the reconstructed threshold and require reciprocal
endpoints before discarding a consumed contact. Never store a negative
survival in a live history. Verify damaged signs, weights, distances,
inconsistent survival and a free pair in a minimal two-slot fixture.
Resume from serial records at 90, 95 and 100 and compare the step 200
coordinates and stream. Track the hashes and any differences for the
latest release separately from the pre-fix packages.

### Converting trajectory frames for desktop viewers

Port the XYZ conversion task from helper_scripts to nerdss-data.
Use the model to recover each particle's site names and multiplicity.
Stream native XYZ, select an iteration, reuse the simulator's PDB columns
and half-box shift, and leave unknown component membership blank.
Reject unknown types, ambiguous four-character labels, partial particles
and invalid coordinates. Test a mixed-size body frame, a population
change and matching scheduled solver output. Document where the historical
script assumes a fixed number of sites or adds placeholder records.

### Complete original source and sink schedule

Run the extracted release on the complete create_destroy input with
seed 123 through iteration 59,999. Compare a second run split at 30,000
on a second PBS core. Check the full native snapshot and terminal
coordinates, all count rows joined across the shared endpoint and the
constant tracer count. Sample eight prespecified times at steps 2, 50,
500, 5,000, 10,000, 20,000, 30,000 and 59,999. For the population started
at zero compare to the Poisson mean 3.011 times the geometric sum
with survival exp(-0.0005), within six standard deviations plus six.
These correlated samples are a trajectory sanity check. Retain the
separate ensemble distribution test. Compare the first 500 updates
with unmodified serial C++ using a short private output schedule.
Record resources and failures under the job ID.

### Multiple independent planar point types

Extend independent planar simulation with multiple centered, fixed
types on the same lower face, with or without one-way state changes.
Keep mixed free geometries and sources outside this path. Check each
type's declared copies on native and serial import. Resolve singleton
mobility using the member ID, including unequal diffusivities and
reordered types. Test the original C++ serial executable, both
checkpoint directions, resident MPI continuation and damaged counts.

### Independent points in solution and on the lower face

Use a three-type model with two mobile planar types and one free bulk
point type. Vary declaration order and state labels. Check whether the
serial geometry flag describes the entire simulation or each group.
Keep fixed template counts, centered sites and no links. Validate
lower-face constraints only on planar members and check both kinds of
singleton on import. Compare RNG order, checkpoint exchange, particle
z coordinates and rank-local continuation. Keep existing mixed binding
and implicit surface paths separate from independent motion.

### Final checks for independent bulk and plane motion

Build the source archive and both local packages from the new commit.
Repeat the 92 long controls and dual-mode full source and removal runs
including a guarded comparison. Run the full evidence checker on that
revision. Record the exact candidate ID, archive paths, reproducible
checks and known limits. Recheck inventory failures against the source
files before deciding whether any further port can resolve them.

### Cross-version checkpoint acceptance

For revisions intended to preserve native behavior, compare two four-seed
continuation sweeps. Load every older step 97 file with the new package.
Require both step 200 snapshot digests and all counts and final coordinates
to agree. Preserve the results and exact input order under rust/reports.
See the [first report](reports/2c5403a6df37/README.md).

### Outstanding production work

1. Completed in 581e1d1. Structural surface dispatch and validation of
   interleaved, missing and duplicate declarations are covered by tests.
2. Extend legacy restart validation to currently unsupported assemblies,
   implicit surfaces and rank files. Preserve failure on ambiguous input.
   Keep the two documented inventory exceptions visible.
3. Extend local MPI ownership to ordered interactions and verify load,
   conservation and restart across ranks on the target machines.
4. Validate longer distributions and downstream consumers for each new
   class. Keep the C++ default and reference available during review.

### Structural dispatch and full-duration verification

The surface parser now classifies declarations by the carrier position,
template flags, participating types and contact geometry. Keep counts
as completeness checks inside the model validators. The separate
population list preserves its own order. Check the committed revision
against 2c5403a for all 92 native continuations.

For the original 108-particle two-state validation model, run 19,999,999
updates in PBS with seed 123. Compare uninterrupted and split runs at
10,000,000. Require all 40,001 time samples to conserve 108 particles.
Check the second-state count at 500, 5,000, 50,000, 100,000, 500,000,
1,000,000, 5,000,000, 10,000,000 and 19,999,999 against the discrete
two-state law in TESTING.md. Use an absolute tolerance of six binomial
standard deviations plus one particle. Independently compare the first
100,000 updates to the optimized unmodified C++ executable. Record
checksums, runtime and peak memory. Keep this separate from tests with
artificially accelerated transitions.

### Single-rule implicit surface interchange

The baseline MPI writer disables periodic rank restarts in
`src/io_mpi/write_output.cpp`. Fresh 1, 2 and 4 rank controls in 312261
have no rank restart files. Do not infer a global checkpoint from CIF
frames, which omit state and RNG records.

For serial files start with the single reversible rule and a shared
carrier. Retain C++ slot zero only as a surface, map the other slots
to zero-based native IDs, validate the exact template and reaction
records, and require free capacity plus occupied sites to equal the
original capacity. Validate compound membership, contact history
shape, counters, geometry and the native restart invariants. Compare
every step of the ten box and sphere controls in 311620 and 311622
to matching GSL checkpoints and uninterrupted trajectories. Test
truncation, incorrect counters, swapped IDs, occupancy, changed rules,
inconsistent site lists, active capture and release. Before enabling
export, compare paired C++ reloads with both serial writers on PBS.

### Full-duration implicit surface checks

Run the unmodified box and sphere validation schedules in PBS with
seeds 123, 1 and 2. Compare a native split at half duration to the full
seed 123 run byte for byte. Test continuation from the final scheduled
serial exchange file at 90% of the run for all three seeds. Compare
recorded counts and the final RNG stream and coordinates. Absolute
site coordinates in the serial format can lose precision.
For all samples check that free plus occupied equals both the template
capacity and the soluble population in their respective columns. Require
nondecreasing cumulative captures, nondecreasing cumulative releases,
nonnegative free counts and agreement between pair and copy tables.
Report each seed separately. These are restart and conservation checks,
with no distribution estimate from just three samples.

For a differential control at the original surface population sizes,
use the same three seeds in both languages for 5,000 updates. Preserve
the physical model and record counts every 10 steps and coordinates
and RNG every 500. Check the C++ duplicate final count before dropping
it. Report the first disagreement in counts, positions or RNG for each
seed. Keep any failed comparison separate from Rust replay results.

### Serial two-site assembly restart

Start with one fixed species carrying two different sites, one
unconditional reversible product in a reflecting box, and only
monomers and dimers in the checkpoint. Reject wider interaction
networks, historical larger complex events, transition matrices,
variable populations and unsupported reaction overlays. Rebuild a
reciprocal graph using the serial product list to recover sampling
order. Independently verify group membership and physical properties,
free-list permutations and the survivor probability for each live
pair. Discard pre-capture contacts for partners frozen by a bond.
Compare every saved update of the eight 311598 controls on PBS,
including the 1,000-body populations. Add local capture, release,
pose corruption, bond order and history tests. Keep serial export
disabled until a paired restart is verified with the C++ executable.

### Extended two-site histories

Use the original three-particle bound volume test (311830) with the
serial exclusion flag both enabled and disabled. Check each saved
update, including surviving encounters on an earlier dimer. Use a
separate PBS control to find any real non-dimer assemblies. Keep
association parameters and geometry unchanged. Distinguish growth
from closure by comparing event bins, loops and graph structure before
broadening serial support.

### Downstream replay across the primary inventory

Verify the packaged reader on the archived two-segment runs for all
23 inputs and four seeds. Reconstruct each table and trajectory with
the Rust join command. Independently segment the raw outputs and check
the extra observation at step 97 and all continuous observations.
Convert each final XYZ frame to PDB and check every row against the
raw frame with the half-cell shift and the PDB rounding precision.
Retain job provenance and a summary that can be checked offline.

### Encounters shared by two dimers

The 1,000-particle C++ controls exposed four additional weight differences
at step 200 for seed 123. They occur between two dimers. Reconstruct the
candidate relative mobility when either or both ends belonged to a
monomer before the latest join. Test each ordering and compare every
retained contact against the unmodified reference with an absolute
weight tolerance of 1e-12. Keep the earlier results as a diagnostic.
Repeat package, upgrade, release and MPI validation on the corrected code.

### Original-population two-site trajectories

Increase the observation window for the two 1,000-body examples to
1,000 updates at three seeds. Run stock C++ and the packaged Rust solver
under PBS with the original physics. Every 100 steps check the full
serial random state, the association counters, component sizes and
weights of the retained encounters. Identify the first divergent
checkpoint for each run. Check a native split at step 500 separately.
Keep the 1e-12 weight threshold and preserve failing observations.
