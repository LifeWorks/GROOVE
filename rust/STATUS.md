# 断点恢复记录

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

- [379261](reports/studio08/delivery/) exercised the installed product, compared original and resumed runs and checked all 65,536 coordinate rows at step 30 of a 32,768-molecule run.
- [379266](reports/studio08/jobs/379266.log.txt) completed the single general regression. [379274](reports/studio08/jobs/379274.log.txt) completed the installed comparisons after #719. [379279](reports/studio08/jobs/379279.log.txt) matched every previous named test and 34 images. All [44 inherited workflows](reports/studio08/delivery/contracts.tsv) retain their evidence.
- [379280](reports/studio08/jobs/379280.log.txt) reconciled the 14 [branch issues](reports/studio08/issues.tsv), all closed. The 21 open issues do not block delivery. The [45 PBS records](reports/studio08/jobs/index.tsv) include six [retained diagnostic failures](reports/studio08/#retained-failures). No solver benchmark or optimization round.
- [Actions 52693609714](https://github.com/LifeWorks/GROOVE/actions/runs/52693609714) finished. Three hosted wheel jobs passed. Both Apple Silicon attempts failed to acquire a runner. No more retries. The Windows first-frame probe lacked an OpenGL 2.0 context. Only Linux x86-64 has a desktop package. See also the [prior CI trigger correction](reports/studio08/scheduling/).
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

PBS 378685 verified the release installation after 378683 never started.
The new guide, serial restart and offline wheel installation passed.
[All eight Studio issues](reports/studio06/issue-check/studio-issues.tsv)
are closed. The earlier Linux and hosted checks remain attached to
the exact files that passed.

The entries below record earlier checkpoints.

## 0.6.0 · Candidate ready for maintainer review

[Final report](STUDIO_FINAL_ACCEPTANCE_REPORT.md) at `fac228778be434bf5c0164347c99c40c20fd4a9d`. Frozen build `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. All [100 estimated points](STUDIO_REMAINING_WORK.md) and [44 earlier contracts](reports/studio06/delivery/contracts.tsv) have supporting evidence. [The inventory](reports/studio06/handoff/inventory.tsv) has 11 private files verified in PBS 378663.

Stop here. No active development task remains for this candidate. Await the maintainer’s decision about merging and publishing. No additional build, hosted retry, performance trial or next-version development is scheduled.

Four Rust directions, one GUI prototype and four UI alternatives evaluated. One performance round on six workload families and one unified regression. Additional experiments are out of scope.

## 0.6.0 · Verified package inventory

[PBS 378663](reports/studio06/handoff/) verified all 11 candidate files, 128,646,946 bytes, at `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. [Five target decisions](PLATFORM_SUPPORT_MATRIX.md) retain four qualified platforms. No unverified Mac arm64 artifact is included.

S10 brings the validated weight to 94/100. Complete S11 and stop at the decision gate. Do not rebuild the candidate or retry the hosted run.

One integrated regression. One paired comparison. Four native directions and one prototype. No pending experiment.

## 0.6.0 · Installed candidate verified on Kodiak

Product revision `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`, [Linux readback](reports/studio06/delivery/), [44 historical contracts](reports/studio06/delivery/contracts.tsv), [hosted wheel records](reports/studio06/platform-final/) and [live issue review](reports/studio06/issue-check/). The 0.5.0-to-0.6.0 checkpoint and joined count table matched uninterrupted operation.

Finish the current native run, then run [the local collector](pbs/studio_candidates.pbs) once with the frozen product SHA. Keep the candidate private. Finish S10 and S11 after verifying the combined inventory.

Four native directions and one GUI prototype. One performance round and one complete candidate regression. Preserve all results and perform no additional suite or benchmark.

## 0.6.0 · Native platform qualification

[S05](PLATFORM_SUPPORT_MATRIX.md) has four installed pilot hosts and one documented service limitation. [Offline viewer](reports/studio06/viewer-package/), [Linux release wheel](reports/studio06/wheel-package/) and [upgrade](reports/studio06/upgrade/) rehearsals passed. Total verified weight is 84/100.

Freeze the product for S10. Build and exercise the archives once. Include only wheels with installed tests at the frozen revision. S11 needs actual candidate records and an issue review.

Four native directions. One viewer prototype. One performance comparison. Integrated regression 0/1.

## 0.6.0 · Paired installations and active guides

[S09](STUDIO_PERFORMANCE_REPORT.md) passes. PBS 378582 retained 112 trials in one comparison. Desktop dependency count fell to 16 and movie to two. Saved tables match the control and directory summary. The work register is 72/100 with S05 remaining in qualification.

S10 and S11 are preparing the same-commit freeze. [378584](reports/studio06/guides/) reproduced #678 in the original 0.5.0 archive. Require verified readback of the actual candidates before closing it.

Native scope 4/4. One viewer prototype. One complete paired run of two allowed. Integrated regression 0/1.

## 0.6.0 · Desktop choice and diagnostics

S07 and S08 bring accepted work to 66/100. [Desktop evidence](reports/studio06/desktop/), [Rust explorer](reports/studio06/native/) and [doctor](reports/studio06/doctor/) use isolated jobs. #681 and #682 closed after verification on this branch. [Scope](STUDIO_GUI_DECISION.md) retains Qt, Tk and the native results preview. The independent operation count is 27/36.

Complete S05 as native hosts permit, run S09 with the six frozen families and fix #678 before the package freeze. No changes to main or release metadata on the server.

Four native directions used. R1 and R3 each have one correction, R2 and R4 one implementation each. One GUI prototype. Timing 0/2, integrated candidate 0/1.

## 0.6.0 · Static migration

S06 passes on [13 tagged notebooks and the paired examples](reports/studio06/migration/). Project conversion writes only new files. The [Windows pilot](reports/studio06/windows/) passed after #681. The accepted weight is 48/100 with S05 in progress.

Continue S07 and the single egui prototype. Keep tracking the two macOS jobs for S05. The Windows-only retry succeeded. The initial run retains a Windows failure. #678 still requires installed archive review.

R1 one and one correction, R2 one, R3/R4 pending. Timing 0/2, integrated candidate 0/1.

## 0.6.0 · Independent installations

S04 passes at 32/100. [Installed environments](reports/studio06/profiles/) exercise model edits, explicit replicas, continuation, plots and a real notebook kernel. The compatible full install preserves the 16 original exports. [Package counts](PYTHON_DEPENDENCY_REPORT.md) and [independent operations](STUDIO_INDEPENDENCE_REPORT.md) use separate denominators.

Next, qualify native platforms in S05, then continue the static migration assistant in S06.

R1 one implementation and one label correction. R2 one. R3 and R4 pending. Timing 0/2, integrated candidate 0/1.

## 0.6.0 · Independent movies and exchange

S02 and S03 reached 26/100 including the baseline. [Independent media](reports/studio06/media/) require two and 31 third-party wheels respectively, down from 52 and 64. Four of 16 original names now have independent paths. Twelve require compatibility.

Test S04 and S05, then S06. The native egui feasibility study counts as the fourth project under S07. [#678](https://github.com/LifeWorks/GROOVE/issues/678) remains open.

R1 one implementation plus the glyph correction, R2 one implementation, R3 and R4 pending. No timing rounds or final regression yet.

## 0.6.0 · Dependency freeze

The [release audit](STUDIO_DEPENDENCY_AUDIT.md) and PBS 378506 established 24 independent operations out of 36, two independent public names out of 16 and nine installation profiles. S01 is complete at 8/100 new points.

Next implement S02 and S03 and retain the optional provider identities.

Native projects 0/3 planned, GUI prototypes 0, performance rounds 0/2, integrated candidate checks 0/1.

## 2026-12-29 · GROOVE v0.5.0 正式发布

用户已授权合并、打标签并正式发布 [GROOVE v0.5.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.5.0)。[GROOVE Studio](../docs/README.md#groove-studio) 为建模、分析和可视化工具的名称。统一命令和 Python 导入名均为 `groove`。上游依赖、引用和实际包名保留。发布构建为 `0e86fd99`，验收点为 `e0d93f05`，安装指南在 `3ab96e18` 经 [PBS 378503](reports/release-050/) 验证。六个发行文件沿用原始校验值。下方是此前各阶段的记录。

## 2026-12-29 · v0.5.0 Acceptance complete

冻结的必选范围通过 44/44，173/173 分。A 23，B 4，C 4，E 13。E 仍使用已验证的外部接口。M09、M10 为未验证的 H，F01 无验收分。不能据此声称已纯 Rust 复刻全部源码。候选构建 0e86fd99，完整证据 1dbdfa96，[验收报告](IONERDSS_FINAL_ACCEPTANCE_REPORT.md) 177d3163。全部 88 条 PBS 记录可追溯，70 次退出为零，18 次非零或未启动均有说明。676 条 Issue 状态已核对，21 条仍开放，交付阻塞为 0。目录分析 2.769×，转移矩阵 4.008×，Simularium 0.996×。当前停止，等待用户决定合并与正式发布。下文按时间倒序保留各阶段历史。

## 2026-12-29 · v0.5.0 Installed candidates

修复 #677 并关闭后，0e86fd99 的 6 个候选文件已通过独立安装。P04 和 P05 完成，43/44，168/173。378445 保存候选包，378446 验证纯串行、旧版续跑、真实示例及 12 组 Python 与图形检查，378447 完成四种 study 续跑。下一项为 P08 证据与报告核对。

## 2026-12-29 · v0.5.0 Candidate scope freeze

PBS 378420 发现可选依赖声明不完整，#676 已修复推送，378422 四种环境及无上游包的内核通过，378423 验证离线安装，378424 源码包重建，378425、378426 核验示例，378427 检查新旧包文档。当前仍为 41/44、159/173。P04、P05、P08 必须用同一个冻结候选的正式检查收尾。

## 2026-12-29 · v0.5.0 P06 completed

PBS 378413、378415 和 378419 完成两轮六类对照，378417、378418 通过列类型检查。只优化了计数表转换，35.022 ms 降至 17.133 ms。第二轮转移矩阵 4.008×，整目录 2.769×，转换 0.996×。41/44，159/173。

## 2026-12-29 · v0.5.0 Saved directory acceptance

PBS 378405、378407 暴露有效空调度和整型时间列的问题，已通过 378406、378408、378409、378411、378412 核对。A09 恢复验收，40/44，156/173。检查了原始样本与全部 1,944 个目录，保留 #673、#674 的失败和修复证据。

## 2026-12-29 · v0.5.0 Interactive acceptance

40/44 项通过，156/173 加权点。[桌面验收](reports/io05/desktop/README.md)涵盖 Tk 文件、Qt 启动、独立种子、可取消任务、复合物和时间图、CSV 及播放。PBS 378392 保存原始差异，378397、378398、378400、378403 通过。GitHub 已关闭 #669、#671、#672。剩余 P04、P05、P06、P08。

## 2026-12-29 · v0.5.0 Trajectory playback and exchange

已验收 39/44 项，共 150/173 点。PBS 378388 实跑 PyMOL 和 OVITO，378391 读回 GIF、MP4 和两种 Simularium 文件。[对照图和日志](reports/io05/visuals/README.md)保留 #666–#668 的原始异常。PBS 378393 恢复旧命令帮助格式并通过原断言（#670）。图形界面仍需完整交互验证，#669 跟踪播放时间。

## 2026-12-29 · v0.5.0 Model files

[378379、378381、378382、378383](reports/io05/objects/README.md) 逐项核对 M04–M08，#663–665 在 GROOVE 侧已关闭。36/44，139/173（80.3%）。文件导入和导出仍需可选上游对象。378384 保留 OVITO 首次失败及 PyMOL 标签 #666，378385 用 Xvfb 成功。

## 2026-12-29 · v0.5.0 Numerical workflows

[PBS 378375、378376、378378](reports/io05/numerical/README.md) 支持 N01–N03 验收。默认调用和终态问题 #660–662 在 GROOVE 侧已关闭。31/44，115/173（66.5%）。378379 暴露模型文件 #663、#664。

## 2026-12-29 · v0.5.0 Notebook

PBS 378373 的 [Notebook 验证](reports/io05/notebook/README.md) 通过。28/44，103/173（59.5%）。数值模块原版控制作业 378375 和 378376 暴露 #660、#661、#662。

## 2026-12-29 · v0.5.0 CLI and Python boundary

27/44，100/173（57.8%）。[命令行专项](reports/io05/cli/README.md) 378367 的帮助测试问题 #659 已在 378370 复测并关闭。Bash 和 Fish 跑通相同示例，CSV、SVG、续跑及旧命令一致。[378372](reports/io05/python-api/README.md) 验证 16 个公开名称、无可选依赖安装和进程内读取。仍有 17 项必需工作。

## 2026-12-29 · v0.5.0 Independent runs

[运行管理证据](reports/io05/batch/README.md)覆盖 X03–X07，累计 24/44 项、86/173 权重点。#654 与 #658 已关闭。378361–378366 包括旧版随机状态遗漏复现、两次续跑、失败记录和两段 PBS 运行。工作量并未因问题台账无已知阻塞而归零。

## 2026-12-29 · v0.5.0 Workspace editing

[模型文件验收](reports/io05/workspace/README.md)通过 M02 和 M03，累计 19/44 项、65/173 权重点。#655 和 #657 已按开发分支验证结果关闭，外部包未改。当前的批量运行工作跟踪 #654。

## 2026-12-29 · v0.5.0 Analysis interfaces

[分析验收](reports/io05/analysis/README.md)完成 A08–A11、V01。现有 17/44 项必要工作通过，按权重为 57/173。378349 和 378350 通过 62 和 65 项测试。378351 验证独立扩展，378352 保留时间表断言问题，[#656](https://github.com/LifeWorks/GROOVE/issues/656) 经 378354 验证后关闭。重复实验 #654 与[球形边界编辑 #655](reports/io05/geometry-ref/README.md)仍开放。

## 2026-12-29 · v0.5.0 接口架构

5525893a 冻结验收范围。[隔离依赖检查](reports/io05/environment/README.md)通过 378345 和 378346。选用独立 PyO3 工作区，Python 分析复用原生计算，模拟通过已有进程运行。候选 wheel 和 GUI 的实际验收仍在清单中。

## 2026-12-29 · v0.5.0 功能对等性审计

[审计清单](IONERDSS_FEATURE_AUDIT.md)已冻结。397ca98d 保留 378337 和 378339 的源码、接口和重复实验对照。起点为 44 项必要工作中的 12 项通过，按权重为 36/173。[实时剩余任务](IONERDSS_REMAINING_WORK.md)由矩阵生成。[#654](https://github.com/LifeWorks/GROOVE/issues/654) 阻止批量重复实验验收。当前正式版仍为 v0.4.1。

## 2026-12-28 · ioNERDSS 2.2.5 数值分析

[v0.4.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.1) 于 18:42 UTC 正式发布。`main` 与标签均指向 [ad7fbb33](https://github.com/LifeWorks/GROOVE/commit/ad7fbb332f5481da308f79bd25c9ea7147220a04)。[主分支 CI](https://github.com/LifeWorks/GROOVE/actions/runs/52360256144) 和[标签 CI](https://github.com/LifeWorks/GROOVE/actions/runs/52360256515) 均通过。377788 复核公开下载和跨版本续跑，377789 复核 Bash、Fish 与历史研究，377790 的两次存档和计数表与 377699 一致。

[新分支范围](IONERDSS.md)限定在现有输出的数值分析。[377787](reports/ionerdss/377787.log.txt) 在独立环境加载上游分析器。[377792](reports/ionerdss/377792.log.txt) 保存单类型基线与双类型差异，[#652](https://github.com/LifeWorks/GROOVE/issues/652) 跟踪分类型读取。

`feature/ionerdss` 上的 [三个新命令](IONERDSS.md#use-the-rust-commands)可由 Rust 独立运行。[377795 和 377796](reports/ionerdss/driver.tsv) 分别保留首次导出问题与修复结果。[377798](reports/ionerdss/377798.log.txt) 通过 54 项读取器测试、3 项命令行测试和 [17 组表格对照](reports/ionerdss/comparison.tsv)。其中 15 组直接核对 Python，2 组按原文件的类型标签核对，有限数值的最大绝对差均为 0。[377799](reports/ionerdss/377799.log.txt) 验证 `Simulation` 调用已发布的 `groove` 并用 `Analyzer` 和 Rust 分析同一结果。启动器不传种子，独立重复实验应显式指定不同种子。

[#652](https://github.com/LifeWorks/GROOVE/issues/652#issuecomment-8161021171) 和 [#653](https://github.com/LifeWorks/GROOVE/issues/653#issuecomment-8160914706) 已解决并关闭。[最新台账](reports/maintenance/ionerdss-653.txt) 有 652 条记录，21 条开放，0 条交付阻断。上游 Python 包未改动。新命令未合并或发布，`v0.4.1` 包不含这些入口。

## 0.4.1 · 科研工作流发布（2026-12-28 UTC）

维护者已授权将 `feature/research-workflow` 快进合入 `main`，并发布 [v0.4.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.1)。正式提交可用 `git rev-parse 'v0.4.1^{commit}'` 查询。[构建提交](https://github.com/LifeWorks/GROOVE/commit/d6493a2a1a0cb7f150a77594b10125b3aa224341)与标签之间的改动只涉及说明和验证记录。发行内容见[版本说明](releases/v0.4.1.md)。

[377753–377758、377760、377767](reports/release-041/README.md) 全部通过。四个发行包、12 个命令、离线构建及独立安装均已验证。串行测试 1,082 项通过、0 失败、原有 63 项忽略。`groove-study` 的 6 项测试通过，四种运行布局的最终存档和计数表与连续运行一致。升级示例从 v0.4.0 第 3 步存档续跑至第 10 步，结果逐字节匹配。

[科研工作流](../docs/studies.md)需要 Linux 和 Python 3.9 或更高版本，支持单机确定性研究。多节点与分布式模拟仍由原运行器执行。默认后端、求解算法与存档格式保持不变。此前的开发预览和旧版记录保留在下方。

## 2026-12-28 · 科研工作流开发预览

[文档导航](../docs/README.md)与[上手示例](../docs/getting-started.md)位于 `docs/getting-started` 的 `c605c742`。`feature/research-workflow` 包含这些改动和[科研工作流](../docs/studies.md)。首个开发包的源码提交为 [2a53c27743e3](https://github.com/LifeWorks/GROOVE/commit/2a53c27743e35695a2223ca44bb1d718ad787984)。正式版仍是 v0.4.0，原有程序和默认后端保持不变。

[验证记录](reports/workflow/README.md)覆盖命令帮助、版本查询、可选安装工具、输入快照、失败保留和续跑。377708 的测试假设已由 [#650](https://github.com/LifeWorks/GROOVE/issues/650) 跟踪，377709 通过并关闭该问题。377713 的六项测试及串行、Rayon、Open MPI 4 和 Open MPI 5 混合续跑均通过。377715 和 377718 验证开发包和离线 Rayon。377719、377720 分别运行至第 3、10 步，377721 核对两个存档和[合并后的计数表](reports/workflow/377721.counts.csv)。[开发包源码的 CI](https://github.com/LifeWorks/GROOVE/actions/runs/52352982304) 通过。

[#651](https://github.com/LifeWorks/GROOVE/issues/651#issuecomment-8159777460) 对应的文档缺页问题已修复并关闭。当前预览包使用 [a969d4aa13df](https://github.com/LifeWorks/GROOVE/commit/a969d4aa13df0a98b8b34d9e2d35fcd0ba2ad94f)。[377735 和 377740](reports/workflow/README.md#packaged-guides) 验证了串行及 Open MPI 5 包中的 5 个页面、2 个模板、97 个本地链接。377736 在调度阶段未能启动，保留了回执。377739 验证新工具能读回原研究，原程序路径仍然保留。

`groove-study` 需要 Linux 和 Python 3.9 或更新版本，当前覆盖单机确定性运行。多节点、分布式及 C++ 存档导入继续使用原有命令。[恢复步骤](MAINTENANCE_RECOVERY.md)区分正式版与预览版。

## 0.4.0 · 2026-12-28 合并并发布

维护者已授权将 `feature/parallel-performance` 合入 `main` 并正式发布 [v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0)。四个压缩包和 [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.4.0/SHA256SUMS) 沿用已验收的版本。[发行说明](releases/v0.4.0.md)列出了安装示例、命令兼容性与已知限制。用 `git rev-parse 'v0.4.0^{commit}'` 取得正式版本提交。

在 `feature/parallel-performance` 上，新命令为 `groove` 和 `groove-rayon`。默认 MPI 命令 `groove-mpi`、`groove-hybrid` 使用 rsmpi，Kodiak 空白环境选择 Open MPI 5.0.8。已预选的 Open MPI 4、MPICH 独立构建和两个 `-native` 程序继续可用。旧命令保留各自的后端。详见[名称对照](MPI_COMPATIBILITY.md#command-names)和[默认值决策](MPI_BACKEND_DECISION.md)。首轮测量支持保留双后端，维护者选择提前使用 rsmpi。现有数据未证明 Open MPI 5 普遍更快。

[377336](reports/9agz/README.md)、[377341–377351](reports/9aha/README.md)、[377352 和 377356](reports/9ahb/README.md) 共 14 项 PBS 作业全部通过。串行安装测试 1,079 项通过、0 失败、原有 63 项忽略。新旧命令的 12 个入口、固定的 42 份结果文件、跨版本和跨后端续跑、双节点示例、三套离线安装以及 4 个候选包均有回执。求解器与通信路径沿用[首次综合验收](reports/9agy/README.md)。未重复计时。

当前构建为 [9d047caa4739](https://github.com/LifeWorks/GROOVE/commit/9d047caa4739c48b9f0135a1fbdb0d12a25dfd23)，[最终回执](https://github.com/LifeWorks/GROOVE/commit/ac96c0bf57715d02dadfe682c0d1fa4980e4877a)和后续审计提交单独保存。[#647、#648、#649](ISSUE_RESOLUTION_AUDIT.md) 已关闭。详见[恢复说明](MAINTENANCE_RECOVERY.md)。本轮结束，保留原生后端，不启动下一轮研究。以下首轮默认配置与旧包记录仅供追溯。

## 0.4.0 · 首轮候选验收记录

[377325](reports/9agy/README.md) 从已推送的 [06ccdacaa52f](https://github.com/LifeWorks/GROOVE/commit/06ccdacaa52f1a488a30b2c34c72473dc9ff2496) 复核了[候选源码 8031d65bfe19](https://github.com/LifeWorks/GROOVE/commit/8031d65bfe19c26cb4f5c0113f0c8ca4456de72b)、性能统计、正确性证据和四个本地包。计时使用的 [8b817a1d2333](https://github.com/LifeWorks/GROOVE/commit/8b817a1d23339aba301298cb9468bb51ce942ab7) 与候选版的生产代码、依赖版本一致。38 项 PBS 作业均已结束，[4 项非零退出](reports/9agy/README.md#accounting-and-stop-point)保留原记录及处理结果。安装测试 1,078 项通过，63 项沿用原有默认跳过设置。

[性能报告](PERFORMANCE_OPTIMIZATION_REPORT.md)保留两个未达目标。空间分解 D 的多节点绝对耗时降低，但相对扩展效率下降。混合布局中 16×2 最快，仍慢于等核纯 MPI。[rsmpi 评估](RSMPI_EVALUATION_REPORT.md)选择[方案 B](MPI_BACKEND_DECISION.md)。三套独立离线安装全部通过。当时采用原生 MPI，随后按维护者决定改用 rsmpi。[Issue 台账](reports/maintenance/performance-646.txt)与远端 21 项开放问题一致，没有开放的交付阻塞项。

本轮工作到此停止。[恢复说明](MAINTENANCE_RECOVERY.md)和[分发清单](reports/9agx/README.md)列出位置与复核指令。未合并、打标签或发布 0.4.0。以下各节按时间倒序保留历史工作状态。

## 0.4.0 · 性能矩阵完成，冻结候选

[377257](reports/9agv/377257.runs.tsv) 已通过，四台同型号主机、42 个布局、168 次运行。五个性能作业共 340 次启动，生成 [85 组中位数](reports/9agv/medians.tsv)、[83 组匹配对照](reports/9agv/comparisons.tsv)和[扩展曲线](PARALLEL_SCALING_REPORT.md)。空间分解 D 在单节点 32 进程下由 9.683 s 降至 2.715 s，双节点 64 进程和四节点 128 进程分别为 4.026 s、5.951 s。原生与 rsmpi 在相同实现下的 25 个对照有一组墙钟中位数增加 6.65%，保留全部样本。停止性能实验，转入候选包与部署验收。

## 0.4.0 · 长程对照通过，四节点计时中

[377231](reports/9agv/377231.runs.tsv) 结束，16 种布局、64 次启动的输出摘要相同。65,536 个粒子、6,000 步，串行 69.92 s，双节点 8 个原生 Open MPI 5 进程 38.60 s，同样核数的 4×2 混合 47.89 s。新旧版本的独立运动耗时变化为 −1.05% 至 +2.44%，[报告](PARALLEL_SCALING_REPORT.md) 保留所有退化。[377257](reports/9agv/queue.tsv) 已在 4 台 EPYC 7662 上运行并核实 UCX 实际路径。其余三组与本组共完成 43 种布局。候选包等待四节点数据写入配置指南。

## 0.4.0 · 离线分发与启动示例

[377268](reports/9agx/README.md) 在 n045 和 n046 上执行指南中的 Bash 作业。Open MPI 4 的 8×1 与 Open MPI 5 的 4×2 均成功，33 个时点的事件汇总一致。保留导出失败的 377266。修复和验证已推送，[#646](https://github.com/LifeWorks/GROOVE/issues/646) 已关闭。[GitHub 回读](reports/maintenance/performance-646.txt) 核对 645 个状态，21 项开放，无交付阻塞。离线源码新增可选 rsmpi 的依赖和[独立安装驱动](pbs/rsmpi_deploy.pbs)，实际安装验收应以候选包为准。

## 0.4.0 · 后端生产功能验收

[9agw](reports/9agw/README.md) 记录 377239 的 43 次正常启动、两种方向的跨后端续跑、分层负载分配和五组动态种群验证，保留最后异常测试的非零退出。377243 单独重跑 15 个异常路径，全通过。[#645](https://github.com/LifeWorks/GROOVE/issues/645) 已关闭并完成 [GitHub 核对](reports/maintenance/performance-645.txt)。377241 原生和 rsmpi 混合实现完整复现 P11 的 8,192 组试验和 17 个区间。[功能矩阵](MPI_BACKEND_FEATURE_MATRIX.md) 没有待验证的必要功能差异。性能与安装决策仍需剩余实测。

## 0.4.0 · 三项优化完成，联合对照运行中

[377213、377217、377222](reports/9agt/README.md) 分别减少已占用位点传输、减少分布式搜索、缩小冲突重试时的临时邻域。短程端到端中位耗时依次减少 41.8%、13.7%、12.2%，逐项比较，不能相加。固定求解器 [8b817a1d](reports/9agu/README.md)。[377225](reports/9agu/377225.held.txt) 在 n097 由 PBS 挂起，撤下后 377229 同版构建通过。三个 MPI 构建已验证。首次综合对照按[计划](pbs/perf_plan.py)拆分为 377230、377231、377233、377234 和待筛选的扩展部分。保持原生 MPI 默认。

## 0.4.0 · 性能审计与基准冻结

[377197 和 377201](reports/9ags/README.md) 完成。原生与 rsmpi 共用计时，17 个试跑全部通过。按[源码和实测](PERFORMANCE_AUDIT.md)优先处理确定性接触传输与分布式搜索。已[冻结四类负载](PERFORMANCE_BASELINE.md)。[#643、#644 已验证并关闭](ISSUE_RESOLUTION_AUDIT.md)。

## 2026-12-28 UTC · 0.4.0 性能与后端联合审计

已核对 [v0.3.1 正式发布文件](reports/9agr/v0.3.1.txt)。从标签创建 `feature/parallel-performance`，沿用原生默认后端。PBS [377190、377192](reports/9agr/README.md) 确认网络路径，保留 #643 的版本错配记录。正在按[本轮范围](PARALLEL_OPTIMIZATION_PLAN.md)复核已有运行时间、MPI 和 rsmpi 实现。

## 2026-12-28 UTC · GROOVE 0.3.1 正式发布

维护者已授权将 `feature/openmpi5` 快进合入 `main`，以 [v0.3.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1) 发布[构建 87ceb397](reports/9agq/README.md) 的四个包和 SHA256SUMS。[验收提交 0a5cf462](https://github.com/LifeWorks/GROOVE/commit/0a5cf4627b3040053171a5ff3844f8ece8d81d99) 之后仅更新发布说明。恢复步骤见 [MAINTENANCE_RECOVERY](MAINTENANCE_RECOVERY.md)。

| 范围 | 已核实证据 |
|---|---|
| 环境与构建 | [377088](reports/9agl/README.md) 双节点模块核查。[377095、377097、377098](reports/9agm/README.md) 验证 Open MPI 4.1.8、5.0.8、MPICH 4.1.1 以及相应的混合与可选后端。 |
| 确定性与统计 | 377099 和 377100 的 6 份、每份 8,192 行记录与历史结果完全一致，原 17 项判据均通过。[377116](reports/9agn/README.md) 完成 38 次启动、134 条绑定和 36 项分析检查，包括原生与分布式跨版本变进程数续跑。 |
| 性能 | [377122](MPI_BENCHMARK_REPORT.md) 共 216 次运行。相同工作量下 18 组总耗时中位数，5.0.8 高出 6.47% 至 48.85%，保留 4.1.8 为默认。 |
| 发布候选 | [377143、377147–377152](reports/9agq/README.md) 全部成功。默认测试 1,075 通过、0 失败、原有 63 项单列。串行包复现 42 个原始输出，两个 MPI 包拒绝错配，离线源码包在两种环境中生成相同的 SHA256。 |
| 问题 | [#640](https://github.com/LifeWorks/GROOVE/issues/640) 和 [#642](https://github.com/LifeWorks/GROOVE/issues/642) 已关闭。[#641](reports/9agp/README.md) 保留 n100 与 n097 原生启动超时这一部署限制。备用启动在原节点通过，n048 与 n049 原生启动通过。[审计](ISSUE_RESOLUTION_AUDIT.md) 641 条，21 条开放，无未解决的交付阻断。 |

模拟源码、输入、物理、随机数、续跑及科学输出沿用已发布版本。性能结论只适用于所测机器、模型和步数。

## 2026-12-28 UTC · GROOVE Rust 0.3.0

[正式分发](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0)使用 `main` 的 `v0.3.0` 标签。求解器为 `2d0def16`，版本和打包提交为 `666a5f32`，[验收材料](https://github.com/LifeWorks/GROOVE/commit/2eb0e27808c6dcd52a7c8593ef2466eee571b7d7)为 `2eb0e278`。变更以快进方式从 `rust-rewrite` 合入。原有独立改动没有纳入发布。

[377070–377074](reports/9agk/README.md) 退出码均为 0。包括安装、1,075 项默认测试、两个二进制包、离线并行重建和可选 rsmpi 验证。发布程序按既有三例复现全部 42 份输出。详见[验收报告](FINAL_ACCEPTANCE_REPORT.md)、[原版功能范围](FEATURE_PARITY_AUDIT.md)和[恢复指南](MAINTENANCE_RECOVERY.md)。下方“未发布”等状态保留为当时记录。

## 2026-12-28 UTC · 本轮 CPU 优化已收尾

从 `8fb33ad5` 到 [2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1) 共保留十项改动，集中在接触搜索、历史记录、反应筛选和自由单体运动。[377014](reports/9afq/README.md) 的通用三轴采样令平面模型慢 3.48%，已撤回。未启动下一轮优化。

[377057](reports/9agj/README.md) 在 n046 的 0 号核轮换运行四个程序。表格使用四次正式运行的中位耗时，单位为秒。负数表示用时减少。原始区间和每次运行见[计时记录](reports/9agj/377057.cpu.tsv)。

| 模型 | 优化版 C++ | Rust v0.2.0 | 本轮起点 | 本轮最终 | 较起点 | 较 C++ |
|---|---:|---:|---:|---:|---:|---:|
| 平面 | 1.1362 | 1.9653 | 1.1036 | 1.0686 | −3.17% | −5.95% |
| 球面 | 0.8350 | 1.3102 | 0.8038 | 0.7263 | −9.64% | −13.02% |
| 催化 | 4.5891 | 14.4810 | 6.5510 | 4.5495 | −30.55% | −0.86% |

本轮催化耗时较起点减少 30.55%，较发布版减少 68.58%。与同机优化版 C++ 相比，Rust 在起点多用 42.75% 的时间，最终少用 0.86%，两者已基本持平。该结论限于上述单核负载。

[功能验证](reports/9agi/README.md)覆盖 1,075 项默认测试、63 项扩展测试、16 项可选搜索测试和 13 组兼容性检查。续跑、33 项导入、17 项交换、独立数值检查、串行、Rayon、MPI 和 P11 均通过。60 次计时运行含 12 次预热。Rust 三版本在各次运行中共 630 项文件比对全部一致，C++ 对照自身基准。不同语言的随机轨迹可以不同。

本轮 23 个 PBS 作业均已结束，21 个退出码为 0。376994 与 377023 在计时前失败，[#638](https://github.com/LifeWorks/GROOVE/issues/638) 和 [#639](https://github.com/LifeWorks/GROOVE/issues/639) 的修复已分别在 376996 与 377027 验证并关闭。最终八个作业全部通过。仅更新 `rust-rewrite`，未合并、未发布。

## 2026-12-28 UTC · 位点搜索和催化反应第二轮优化已验证

`rust-rewrite` 使用 [e77683dd](https://github.com/LifeWorks/GROOVE/commit/e77683dd06d4b61d26679fd2dbddddfe0cada682) 作为本轮验证版本。18 个 PBS 作业均已完成，退出码均为 0。默认分支和 `v0.2.0` 保持不变。

- [376811](reports/9aew/README.md) 定位了位点搜索、催化概率和运动的耗时。九项改动逐一计时，保留七项。两项索引试验 [376814](reports/9aex/README.md) 和 [376853](reports/9aff/README.md) 在三组模型上均未缩短中位耗时，已撤回。保留两次接触顺序验证。
- [376862–376868](reports/9afi/README.md) 通过默认 1,067 项和扩展 63 项。另有 15 项可选 CPU 测试、13 组兼容性检查、33 项导入、17 项交换、2,712 个平面数值和 14 个环形对照通过。P11 三种进程数逐行一致。两种 rsmpi 程序的 8 份独立进程日志包含全部 40 条记录。
- [376869](reports/9afj/README.md) 使用同一核心比较四个优化版本。相对本轮起点，平面、球面、催化中位耗时分别下降 0.73%、16.19%、19.10%。平面用时范围有重叠。与 C++ 的耗时比分别为 0.970、0.958、1.425。630 次 Rust 文件对照全部一致。
- 见[复核命令](TESTING.md#development-checks-after-020)、[恢复记录](MAINTENANCE_RECOVERY.md)及[已知限制](REMAINING_WORK.md)。下方记录保留各自版本当时的数据。

## 2026-12-27 UTC · 催化反应与接触排序优化已验证

`rust-rewrite` 的求解器版本为 [dcbc1e3f](https://github.com/LifeWorks/GROOVE/commit/dcbc1e3f59550130d8e1c85190c8021e0f190085)。本轮 17 个 PBS 作业已结束。正式版仍为 `v0.2.0`。下方各批数据对应当时的版本。

- [376472 分段计时](reports/9aem/README.md)用于定位成本。六次成对验证覆盖[位点筛选](reports/9aen/README.md)、[连续遭遇概率](reports/9aeo/README.md)、[反应选择](reports/9aep/README.md)、[单粒子运动](reports/9aeq/README.md)、[密集接触排序](reports/9aer/README.md)和[单个位点排序](reports/9aes/README.md)。每次均复现三个模型的 42 个文件摘要。
- [376509–376515 回归](reports/9aet/README.md)通过 1,058 项默认测试和 63 项扩展测试。安装、17 步后续跑至第 39 步、13 组兼容性、33 次导入、17 次交换和 367 条记录均已复核。2,712 个平面值和 14 项积分保留 [#631 独立证据](reports/9adn/README.md)。P11 在 1、2、4 个进程上均复现 8,192 行，17 项统计判据全部通过。
- 376513 的模拟输出正确，但合并日志仅保留 5/8 条完整的 all-gather 记录。[#637](https://github.com/LifeWorks/GROOVE/issues/637) 已在 [44de20b2](https://github.com/LifeWorks/GROOVE/commit/44de20b23b9d5e96f473b5e842466612dea64e83) 修复并关闭。[376517、376518](reports/9aev/README.md) 在 Open MPI 和 MPICH 上逐进程验证全部 80 条记录。原日志保留。
- [376516 同机计时](reports/9aeu/README.md)完成 630 次文件比对。与本轮起点 `734566d3` 相比，催化中位耗时从 7.9885 秒降至 6.1536 秒，减少 22.97%。球面减少 8.78%，平面增加 0.57%。三例相对正式版分别减少 44.42%、28.53%、44.38%。催化例仍需优化版 C++ 1.4 的 1.867 倍时间。

复核步骤见[恢复指南](MAINTENANCE_RECOVERY.md)。历史验证问题继续按[原触发条件](REMAINING_WORK.md)处理。

## 2026-12-27 UTC · 发布后测试与 CPU 优化已完成

开发分支 `rust-rewrite` 使用求解器 [c5f7c18a](https://github.com/LifeWorks/GROOVE/commit/c5f7c18af13e46d4746848a86eda50d43c53bbb5)。本轮作业全部结束，正式版仍是 `v0.2.0`。下方发布记录中的速度和测试数量对应当时的版本。

- [测试清单](reports/9aek/README.md)共 1,117 项通过。376462 保留原有 1,046 项并新增 8 项。376463 单独运行默认跳过的 63 项，与[正式版 376427](reports/9aea/README.md)逐项一致。安装后从第 17 步续跑到第 39 步，最终存档与连续运行完全一致。
- 376461 通过全部 13 组检查，包括 33 次导入和 17 次交换。串行、Rayon、确定性 MPI 和混合运行的 14 个输出文件完全一致。376467 验证 2,712 个平面值和 14 项积分。保留 [#631 的原始差异和独立对照](reports/9adn/README.md)。
- 376464 在 1、2、4 个进程下均复现 [P11 原始数据](reports/9fb/metrics.tsv)的 8,192 行，17 项统计判据全部通过。376466 的 rsmpi 适配器和 376468 的可选 CPU 搜索接口均通过。四个[历史验证问题](reports/9aeg/README.md)仍缺原始故障原因。
- [同机比较 376469](reports/9ael/README.md)的 336 次 Rust 文件比对全部一致。相对 0.2.0，平面、球面、催化三例中位耗时分别下降 44.30%、22.33%、28.13%。相对优化版 C++ 1.4，三例耗时分别为 0.969、1.197、2.419 倍。

保留六项改进，分别涉及[组分扩散和排序](reports/9aeb/README.md)、[居中位移和遭遇记录](reports/9aec/README.md)、[互补反应位点](reports/9aed/README.md)、[自由位点网格](reports/9aee/README.md)、[成对概率计算](reports/9aef/README.md)、[粒子记录复用和点二聚体平移](reports/9aei/README.md)。[376459 额外速率缓存](reports/9aej/README.md)让平面例变慢，已移除。复核命令见[恢复指南](MAINTENANCE_RECOVERY.md)。

## 2026-12-27 UTC · GROOVE Rust [v0.2.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.2.0)

[验收报告](FINAL_ACCEPTANCE_REPORT.md)记录了 `rust-rewrite` 分支的求解器 `eccdb633`。上游 `nerdss-optimized-1.4` 截至 `64827a11` 的 [43 组变更](UPSTREAM_TRACKING.tsv)均已判定。默认配置保持原样。采用新配置时，首次运行和每次原生续跑均传入 `--nerdss-1.4`。

- [376267 与 376269](reports/9adw/README.md) 通过 13/13 组检查及两项独立数值对照。首次候选的两处失败 #633 和 #634 已修复并复验。
- [376268、376270–376273](reports/9adx/README.md) 默认测试 1,046 项通过、63 项忽略。安装、续跑、串行包、MPI 包、离线并行源码包及可选 rsmpi 通过。
- [376277](reports/9adz/README.md) 用原程序完成 44 次进程测量，含预热。#635 已关闭。三例耗时分别为上游优化版的 1.64、1.57 和 3.15 倍。以这一批数据为准。
- [#636 修正](reports/maintenance/register-020.md)后，31 个已验证组均与原始关闭证据一致。[GitHub 回读](reports/maintenance/upstream-020-final.txt)核对 635 条，20 条开放，交付阻因 0 项。三项新增的上游问题保持开放。所有本轮 PBS 作业均已结束。

正式版本使用 `main` 上的 `v0.2.0` 标签。三个[分发包](releases/v0.2.0.md)沿用验收源码 `eccdb633`，合并前的审计记录到 `81d036d9`。保留早先的 0.1.0 草稿和历史归档。[恢复指南](MAINTENANCE_RECOVERY.md)给出证据复核方法和下次跟进起点。下方是历史进度，早期排期已执行完毕。

## 0.2.0 · 9adv

[Candidate corrections](reports/9adv/README.md) resolved both failures from 376255. 376263 passed 33 imports and 36 focused tests. 376264 passed both export formats on both schedules. Freeze eccdb633 for replacement checks.

## 0.2.0 · 9adr

[Measured CPU changes](reports/9adr/README.md) passed 108 targeted tests and all 42 file comparisons on 376254. Median elapsed times fell 24.81% on the planar model and 5.91% on the catalyst. The 43 source groups now have dispositions. Freeze the 0.2.0 build and verify the scoped candidate.

## 0.2.0 · 9adp

[CPU pilot](reports/9adp/README.md) passed all eight processes on 376250 after the endpoint check in #632. Keep 376243 and profile the same three workloads before deciding on optimizations.

## 0.2.0 · 9ado

[Implicit disk endpoints](reports/9ado/README.md) passed on 376238. Both integrals and the precise selected areas passed at 1e-8 on all 14 keys. Preserve the upstream release exception #631. Measure the three named CPU workloads before freezing the release candidate.

## 0.2.0 · 9adn

[Planar density tables](reports/9adn/README.md) passed all 2,712 samples on 376237. Retain 376234. The independent release calculation separates upstream #631 from the unresolved area bounds in #630.

## 0.2.0 · 9adl

[Compartment contact removal](reports/9adl/README.md) passed PBS 376227 with exact stream, snapshot and resume agreement. Retain 376226. Review the planar integrals and bounded CPU comparison before the candidate checks.

## 0.2.0 · 9adk

[Cluster partner sites](reports/9adk/README.md) passed the multi-arm trimer threshold, site identities and prior controls in 376220. Retain 376219. Verify the independent transmission path under #628.

## 0.2.0 · 9adj

[Current loop distance](reports/9adj/README.md) failed on 376216 and passed on 376217 with 34 focused tests. Continue the multi-arm contact review in #627.

## 0.2.0 · 9adi

[Spherical transport](reports/9adi/README.md) passed the unchanged 8,000-step control and 11 focused checks in PBS 376215. The follow-up review found a stale loop candidate in #626. Keep PBS 376216 and repeat the control after fixing the bond path.

## 0.2.0 · 9adh

[MPI checkpoint streams](reports/9adh/README.md) passed on PBS 376214. Both upstream ranks recovered their tagged streams. The Rust serial and deterministic MPI replays agreed on the final archive, coordinates and state. Continue the sphere and bond review.

## 0.2.0 · 9adg

[Deterministic MPI rank tables](reports/9adg/README.md) passed PBS 376213 on the two-rank saturated state cycle and the original trimer with a step-500 cut. Preserve the Python interruption in 376212. Check the original rank streams separately.

## 0.2.0 · 9adf

[Optimized restart additions](reports/9adf/README.md) passed on both geometries. PBS 376201 verified each two-leg repeat. 376204 checked the same upstream cut. 376209 explained the observed first-step differences via the two Gaussian samplers. Continue MPI, bond, sphere and CPU reviews.

## 0.2.0 · 9ade

[Transition accounting](reports/9ade/README.md) passed the upstream 20,000-step run on PBS 376200. Keep 376199 for #622. Both final R totals match the exact clock identity. Continue add-file and parallel checks.

## 0.2.0 · 9add

[Multi-state lipid exchange](reports/9add/README.md) passed both JSON directions and the controlled bound-state cut on PBS 376196 and 376198. This is one additional exchange entry for the same upstream input. Continue with the transition and add-file controls.

## 0.2.0 · 9adc

[Multi-state lipid lookup](reports/9adc/README.md) passed the original embedded input, active partner selection and native v56 continuation on PBS 376191. Retain 376188 for #618. Review exchange of this model separately.

## 0.2.0 · 9adb

[Single-surface lipid changes](reports/9adb/README.md) passed the two geometries, two orders, two reaction types and both JSON modes on PBS 376183. Keep #615 as an upstream-only observation. Continue #614.

## 0.2.0 · 9ada

[Implicit lipid review](reports/9ada/README.md) identified three distinct tasks (#612–#614) and one peer startup failure (#615) on PBS 376172. See the report for the acceptance checks.

## 0.2.0 · 9acz

[Stationary births](reports/9acz/README.md) passed PBS 376170 with the same 36234 accepted births, 1000 fixed A and no A–B overlap in either solver. Both initial and final XYZ files and copy counts matched byte-for-byte. All four original model-routing issues have direct evidence. Continue the implicit-lipid source review.

## 0.2.0 · 9acy

[Conjugate checkpoint exchange](reports/9acy/README.md) passed on PBS 376169 after the retained 376168 failure. The final streams and states agree exactly for both continuations. Next #606 and the remaining source reviews.

## 0.2.0 · 9acx

[Catalyst equilibrium](reports/9acx/README.md) passed both full inputs in PBS 376161 with initial native splits in 376160. Preserve the runtime difference for the bounded performance comparison. Next #609 and #606.

## 0.2.0 · 9acw

[Optimized placement](reports/9acw/README.md) passed on PBS 376159 for displaced contacts, matching rules and movement. The direction review captured all 18 PDBs, including two impossible centers (#608). Continue #603 and #606.

## 0.2.0 · 9acv

[The initial input inventory](reports/9acv/README.md) recorded all ten reference runs and nine Rust model rejections. Follow #603–#606 in the [register](UPSTREAM_TRACKING.tsv).

## 0.2.0 · 9acu

[JSON and positional exchange](reports/9acu/README.md) passed on `74a7e8ae`. PBS 376138 verified 17 cases including upstream continuation. PBS 376140 verified all [33 import paths](reports/9act/README.md) and exact next-step results across three native cuts. Earlier failures remain attached to both reports. Only the tested serial and gathered formats are covered. Continue with the official optimized solver reproducers and the nine remaining source reviews.

## 0.2.0 · 9acq

[Whole-box bonded snapshots](reports/9acq/README.md) passed on PBS 376110 at `049c9183`. Preserve both the shard contract and the new whole-box output. Next handle JSON restart transfer under #582 and complete the pending source reviews.

## 0.2.0 · 9acp

[Numerical settings](reports/9acp/README.md) passed on PBS 376108 and 376109 at `f43138fc` and its driver-only successor. Two earlier compilation attempts are preserved. #590 and #582 remain open, along with source reviews.

## 0.2.0 · 9aco

[Placement orientations and ring opening](reports/9aco/README.md) passed at `6864e536` on PBS 376099. The initial frames match both upstream builds. Ring opening, a bridge control and native continuation passed. Continue with #587, #590, #582 and the remaining source reviews.

## 2026-12-27 UTC · 1.4 输出和可逆状态

[9acn](reports/9acn/README.md) 记录 #583、#586、#593、#594、#595。376092 发现相遇半径和上游多位点输入两个缺口，376093 发现脚本依赖。376094–376096 已通过原条件复验、分片汇总、可逆方向、完整上游平衡测试及隐式膜计数。随机取向变更后须在候选版本复验受影响部分。

## 2026-12-27 UTC · 1.4 输入与步数

[376086](reports/9acm/README.md) 通过 7 项测试、34 次命令检查和 23 项文件比对。#581、#584 和 #585 的范围、实现及证据均已登记。#591 与 #592 分别修正 376078 的参数问题和 376079 的 MPI 文件名问题。后续以[增量清单](UPSTREAM_TRACKING.tsv)为准。

## 2026-12-27 UTC · 0.2.0 上游审计开始

已配置只抓取分支的 `upstream`，未合并上游。原基线 `8159fc90` 到 `64827a11` 的 [415 个提交](reports/9acl/commits.tsv)均已登记。75 个 PR 和直接提交映射到[功能清单](UPSTREAM_TRACKING.tsv)。[十条新增记录](reports/9acl/issues.tsv)为 #581–#590 的初始状态。376070、376071、376072 分别完成普通串行、MPI、旧流串行编译。[当前状态](UPSTREAM_STATUS.md)和[方法](UPSTREAM.md)优先于以下原版记录。

## 2026-12-27 UTC · 合并后维护计划已执行

[当前交接](POST_REWRITE_REPORT.md)和[待办](REMAINING_WORK.md)优先于以下历史记录。[34 个维护作业](reports/maintenance/jobs.tsv)均已结束，6 次非零退出全部保留并有对应的成功复验。[GitHub 核对](reports/maintenance/reconciliation.txt)覆盖 579 条 Issue、570 组已审查标签和评论。505 条完成，57 条按停止维护关闭，17 条仍开放，已知 Rust 交付阻因 0。

- [#98](reports/9aci/README.md) 已关闭。375894、375895、375902、375905 验证 Open MPI 4.1.8 与 MPICH 4.1.1，单、双节点共 159 次启动，支持跨实现 4→2 进程续跑。#578、#579、#580 已关闭，默认 MPI 入口保持原样。
- [#102](reports/9acj/README.md) 的 G0–G2 由 375898、375906、375912、375913 完成。[结果已回写](https://github.com/LifeWorks/GROOVE/issues/102#issuecomment-8116671897)。10 万粒子预热后 GPU 比 32 线程少用 14.1% 时间，计入初始化后单次没有明确优势。保持原有 CPU 默认，G3–G9 暂缓。
- [新候选](reports/9ack/README.md) `5ee2b402` 的三份分发包与干净安装由 375914–375917 验证。1,020 项通过，59 项按原配置跳过。分发证据提交 `3117c93c`，GPU 报告提交 `a46b9ad3`。GitHub 草稿 499321569 仍指向早期 `1aae781f`，尚未发布。#530、#459 等待原始信息。

## 2026-12-27 UTC · CPU 对照与可选 MPI

[#577](reports/9ach/template.md) 由 375884 与 GitHub CI 复核后关闭。CPU 求解器 `21ac3f8e` 的 [375889 三方计时](reports/9ach/README.md)复用了 9abm 全部输入。点粒子耗时减少 20.95%，刚体减少 28.77%。刚体比同机 C++ 多用 10.4% 时间，已知的 #2 轨迹差异保留。两版 Rust 37 个文件一致。375888 通过 1,020 项，59 项按原安排跳过，375890 确认离线并行包。#98 独立工作区的首次启动遇到 #578 和 #579，复核见 [9aci 作业](reports/9aci/queue.tsv)。

## 2026-12-27 UTC · 样例兼容性与发布草稿

`main` 在 `8c1fdb7d` 已归档旧引擎，[CI](https://github.com/LifeWorks/GROOVE/actions/runs/52079701528) 正常。v0.1.0 的 GitHub 发布草稿指向 `1aae781f`，三个包及清单的四个远端摘要均与本地一致。尚未公开。后续的[模板修复](reports/9acg/README.md)经 375877 和 375879 验证。由旧映射生成的存档在第 207 步结合后换回本地模板，17486 步释放时存档一致。#529、#576 已按完成关闭。#530 保持原始速率与明确诊断。#459 仍缺足以确认存档来源的资料。

## 2026-12-27 UTC · 独立安装验证完成

归档后的候选为 `1aae781f`。见[独立验证](reports/9ace/README.md)与[分发包校验值](reports/9acf/README.md)。375856 离线安装、文档、1,016 个测试、17→39 步续跑和下游处理通过。375859、375860、375861 验证 MPI 分发、Rayon 和混合离线重建与历史通信。375873 通过纯串行分发测试。#574 和 #575 均已推送并按证据关闭。候选与原验收的 Rust 求解器源码及依赖锁文件相同。

## 2026-12-27 UTC · 发布准备和源码归档

原版已在 `legacy-cpp-final` 保留，活动树以 Rust 为主。PBS 375853 因两端输入设置不一致缺少输出。[#575](https://github.com/LifeWorks/GROOVE/issues/575) 修正后，375854 完成 10 步对照，5 张表和 10 份随机数状态一致。功能矩阵生成器 [#574](https://github.com/LifeWorks/GROOVE/issues/574) 已逐字核对。后续按 [PLAN](PLAN.md) 做独立安装、续跑和并行分发测试。以下为先前记录。

## 2026-12-27 UTC · 合并后转入 Rust 维护

`main` 已快进到 `0b2fe8e9`，该版本的 [Rust 工作流](https://github.com/LifeWorks/GROOVE/actions/runs/52056566123) 和 [C++ 工作流](https://github.com/LifeWorks/GROOVE/actions/runs/52056566178) 均通过。此版本也是 [legacy-cpp-final](https://github.com/LifeWorks/GROOVE/tree/legacy-cpp-final)。[维护说明](../docs/legacy-cpp.md)区分历史基准和最后保留的原版源码。原程序和测试证据保留，后续开发使用 Rust。

[维护台账](reports/legacy-cpp/README.md)已核实 572 项，其中 496 项完成、57 项按停止维护关闭、19 项开放。新增的 57 条决定均保留类别 D 和原始审查链接，不计入修复。#459、#529、#530 保持开放。新手示例使用已有的 PBS 373466 程序核对，分段和连续运行的第 39 步存档一致。参考[后续建议](REMAINING_WORK.md)和[恢复命令](MAINTENANCE_RECOVERY.md)。下方保留各时间点的记录。

## 2026-12-27 UTC · #101 已关闭，冻结范围交付完成

[GitHub 回读](reports/9abu/close-101.json)确认 [#101](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530) 于 04:15:13 UTC 关闭，原因是完成。保留两条原有评论。共核实 572 个状态及 561 组标签、评论。累计关闭 496 项，其中 309 项实现修复、186 项验证修复和 1 项并行验收。开放的 76 项中没有已知交付阻因。各项保留原因见[审计记录](ISSUE_RESOLUTION_AUDIT.md)。

[最终交付](FINAL_ACCEPTANCE_REPORT.md)已覆盖 17 个工作包、225/225 单位及 P0–P11。求解器 `7a1c86ea` 与 PBS 结果均未变。仅交付 `rust-rewrite`。停止扩展范围，#98、#102 推迟，合并、切换和发布由维护者决定。以下按历史时间保留，过去的待办以本节为准。

## 2026-12-26 · P0 实际推进步数更正及 GitHub 回读

[374504](reports/9acd/README.md) 核对 373683 的原始作业，66 份成功输入中 65 份推进两步，1 份从第 0 步恢复并推进到原定终点第 1 步。另两份未运行。原摘要误将单步算作两步。[#573](https://github.com/LifeWorks/GROOVE/issues/573#issuecomment-8090106998) 的修正、复核和英文说明已推送并关闭。原 96 份输入摘要、七列原字段和所有候选输出不变。求解器仍为 `7a1c86ea`。技术工作包完成 225/225。最新[回读](reports/9acd/github.log.txt)为 572 项、关闭 495、开放 77。#101 已有[五项证据](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)，关闭仍待审批。

## 2026-12-26 · 技术验收及远端归档已核实

[交付报告](FINAL_ACCEPTANCE_REPORT.md)、[功能审计](FEATURE_PARITY_AUDIT.md)和[GitHub 台账](ISSUE_RESOLUTION_AUDIT.md)已完成。候选 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`。报告提交 `b977f364e3c2c9f53ce79b8830517ce871f90899` 已在 GitHub 回读，[生产树及验收证据](reports/9acc/README.md)核实。W16 完成，17 个技术工作包共 225/225 单位，A 52、B 18、C 18、D 0、待验证 0、E 4。严格比较退出 1 和 43 项说明均保留。不要按时钟重复综合作业。

[GitHub 实际核对](reports/9acc/github.log.txt)为 571 项、关闭 494、开放 77。#101 的[五阶段说明](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)已发布。状态仍为 Open，待确认关闭。没有未解决的交付级 Rust 故障。保持 `rust-rewrite`，不切换默认版本，不合并。以下均为过程记录。

## 2026-12-26 · 同版阶段验收和交付记录

[最终报告](FINAL_ACCEPTANCE_REPORT.md)和[功能审计](FEATURE_PARITY_AUDIT.md)已汇总，W15 完成，W16 待推送报告并核实远端版本。GitHub CLI 回读了 571 个状态和 560 组评论、标签。实际关闭 494、开放 77。#101 的[分阶段英文结论](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)已回读，关闭仍待确认。不要重复评论。

## 2026-12-26 · 候选全量结果复核

候选 [9va](reports/9va/README.md) 的 43 张差异表由 374477 归因，[374486](reports/9acb/README.md) 从 Git 重新生成并逐字节匹配。保留两次严格退出 1、26 项预期非零和九次初始失败。[374483](reports/9aca/README.md) 复核 33 张表、395 个进程步、105 条通信汇总、79 对文件和双节点性能。374480 失败与 #396 的旧参考有关，#572 修正后回读并关闭。GitHub 覆盖 571 项，已关闭 494 项。待在 #101 记录五阶段结论并发布交付报告。

## 2026-12-26 · 594 项归档、回放与 GitHub 对账

[9va](reports/9va/receipts.tsv) 的 594 项均已终止，568 项退出 0，26 项按预登记退出 1。保留九次独立的初始失败。374460 采集和 374461 Git 回放均严格退出 1，884 张表逐字节一致，17 张按预登记规则一致，43 张变化。P0–P11 索引 359 行。374456、374458、374459 核验 #570，374465、374466 定位第 5 步的联合决策，374467 复核 3,562 个目录。374468 的比较器缺陷 #571 经 374469 复核 1,296 阶段，6 处既有接触的编号按原速率表恢复。GitHub 台账 458 个原始项，112 个后来登记项，已关闭 493 项，#101 等待同版证据综合核对。

## 2026-12-26 · 同版验收 468 项和 Issue 回读

冻结版 `7a1c86ea` 已提交 468/594 项，459 项完成，退出状态均符合预登记。[9abr](reports/9abr/README.md) 保存了 #568 的 36 项表格逐字节对照和 #569 的 17 项 C++ 分段时间。只改测试驱动。同版的 221 项 GUI 交换中，一项的两个表示字段改变，内层状态一致。#568、#569 已在 GitHub 回读关闭。共核实 536 项 Issue，关闭 475 项。#60–#66 按要求翻译标题，保留原始正文、评论和 TSV 中的原标题。

## 12 月 26 日 01:49　9va 输出验证器修正和 212 项台账

[9va](reports/9va/protocol.md) 已提交 212/594，已结束 200，运行或排队 12。保留 #566、#567 的 6 次原始失败，重新执行受影响的 6 项，另 5 项同脚本布局首次就用修正后的检查。373943–373953 都以 0 退出。与 9ta 的 48 张表逐列对照，19 张有差异，涉及 90 个禁用输出对照的文件数、408 条快照归档计数和摘要、2 条 GUI 行序。未更换参考表。373590 原始 27/28 和 373734 独立 21/21 的区间表与 9fd、9ff 逐字节相同。审计已核实 446 项，391 项已实际关闭。

## 2026-12-26 01:19 CST — 统一候选已启动，Issue 已审 358 项

统一候选 `7a1c86ea` 修复 #564 和 #565。373222 的 9 项与 25 份输出一致。同一 CPU 的 [373255](reports/9abm/README.md) 按 C++ 墙钟中位数除以 Rust 得 2.521、0.790、0.550。373174 定位第 2 步跨层接触，原版漏检 #2 保持开放。373251、373252 完成测试清单。373263、373265 的编辑与 MPI 读回通过。`a3a8edb6` 冻结 [9va](reports/9va/protocol.md)，373327 起按负载选择五队列。W15、W16 未关。Issue 基线 458，新增 106，358 项已审，312 项已关闭。#222 保留原始超时，独立缓存证据已补充。

## 2026-12-26 00:56 CST — W13 已关闭，准备统一候选

[MPI 入口](mpi/LEGACY_ENTRY.md) 关闭 W13。`3ffdd160` 增加 `--mpi-inclusive`，372833 定向及独立读档 8/8。372863 以 `89f258f4` 驱动核实两个真实进程读名、两种坐标入口、步 11 推进和步 12 直接恢复，三个进程再次续跑，五个输出一致。证据 `562f5f93`。#563 已关闭，#561 和 #562 原版问题留开。初始 458 加 104 项后续，共实审 348，实际关闭 303，208 项尚需看证据，另 6 项遵循既有范围。92 个功能条目中 A 50、B 18、C 18、E 4，剩 G11d、G11e 两个统一交付判据。累计 219/225。

## 2026-12-26 00:44 CST — W12 已关闭，转 W13

[9abf](reports/9abf/README.md) 和 [9abg](reports/9abg/README.md) 关闭 W12。372536 复核历史命令。372602 保留末尾零列表失配，372635 保留测试缺项，372657 数据 46/46、两个编辑入口和两种读回均通过。求解器与数据程序 `60898dd8`，驱动 `ca8731c2`，证据 `60650c27`。#555–#560 已修复并逐个关闭。#244–#237 完成审查，#243 保留原版结论并附独立积分。台账实审 338，已关闭 296。累计 216/225，剩余 W13、W15、W16。

## 2026-12-26 00:27 CST — W11 已关闭，转 W12

W11 已按 [串行恢复矩阵](SERIAL_EXCHANGE.md) 关闭。O01c 为 B，原生快照、下一步输出和随机流判据不变。#545–#554 均已核实修复、上传及关闭。371887 六路，371998 十九路，372012 四组原档均通过且四组错误声明均拒绝，372019 有 356 项常规测试通过。372166 的独立刚体十五路通过。372229 有 1011 项通过、59 忽略。372317 定向及 43 项串行测试通过。证据截至 `49a0fbf6`，求解器 `f4f115a4`。累计 215/225 单位，剩 10 单位。首批 458 项加新增 95 项，共 553 项。已核实 325 项，150 项 A、37 项 D、137 项 E 和 1 项 F，实际关闭 283 项。222 项待审，另 6 项按既有范围单列。#246、#247 继续开放，#248 的收集问题已验证关闭。

## 2026-12-25 23:52 CST — W11 旧档与刚体，审计 291 项

R09b 依据 #164、[9jx](reports/9jx/README.md)、[9yo](reports/9yo/README.md) 关闭，保留上游缺陷和未标记档案的歧义限制。W11 还剩 O01c，总计 211/225 单位。#535–#544 已分别关闭。PBS 371371 复核 8 次调度，371489 有 19 路可比输出，371547 有 7 项独立恢复，371567 串行测试 1007 通过、59 忽略。371635 完成 24 路比较后触发 #543，371664 实际成键再解离的 8 路通过。371677 暴露 #544，371714 定向和 36 项模块均通过。备份 `cc2b3ae3` 含最新报告。审计已核实 291 项，关闭 254，246 待核实，6 项保持原范围限制。

## 2026-12-25 23:16 CST — W02 已关闭，继续 W11

[9aaq](reports/9aaq/README.md) 至 [9aax](reports/9aax/README.md) 完成 I02b、I03b、R10b、O05b。运行代码 `bae7f27e`，已推至 `0a8324f5`。完成 #520–#528、#531–#534 的提交后回读、英文说明及关闭。缺少模板和速率冲突的原样例 #529、#530 保留开放。原 C++ 球面简写只达到初始化，后续用两种 Rust 写法互证。370829 有 8 条存档续跑、72 组后续计数一致。370865 串行 1001 项通过、59 项忽略。371111 三模型 30 个中间流吻合，371112 有 40 项通过、1 项忽略，371120 通过旋转模型反例。其余证据见各自 receipts.tsv。

冻结权重 210/225。剩余 W11、W12、W13、W15、W16，合计 15 单位。#164 对照已存在，先看 [9jx](reports/9jx/README.md) 与 [9yo](reports/9yo/README.md)。Issue 复核至 #293 及新增 #534，255 条完成、219 条关闭、272 条待核，另 6 条依既定范围保留。继续 #292 向前，#101 必须保持开放。

## W09 已关闭，转入 W02

已完 206/225 单位。#512、#514 采用各自的状态更新和原版交换路径，见 [370183](reports/9aai/README.md) 和 [370289](reports/9aak/README.md)。#515 和 #516 的 [370328](reports/9aal/README.md) 与 [370344](reports/9aam/README.md) 验证 XYZ 和严格串行检查。#517–#519 的 [370455、370456](reports/9aap/README.md) 已完成。GitHub 已核定 232 项，实际关闭 198 项。#101 仍待最终验收。

## W09 接触转化与多通道

[369863](reports/9aad/README.md) 15 路通过，原版返回的追加观测量逐时刻复核。#509 和 #511 已关闭。[369979](reports/9aaf/README.md)、[370009、370010](reports/9aag/README.md) 分别核查两种杆独立捕获和显式平面的坐标分派。#513 已关闭。Issue 审计已核定 211 项，实际关闭 175 项。#512 和 #514 阻止 W09 关闭。

## W09 表面簇和显式单杆

R11c 共 250 组计数、245 帧和 225 个后续随机状态相同。369720 串行通过 991 项，59 项按原设置跳过。累计 200/225 单位，7 包仍有工作。#510 已在 `f468e1d9` 修复，`4e24a7d9` 已推送。Issue 已核实 199 项、实际关闭 164 项。#509 是 [369756](reports/9aaa/README.md) 的原版反例，`3a430bad` 正在核对。

## W06 纤维接触闭环，转入 W09

`fe541064` 已归档 9zk–9zp。#500、#501、#502 在推送后分别关闭。原版 15 条直接及往返路径、确定性文件比较 12 项、分区 9 段、空间模块 74 项、串行 990 项通过。累计 198/225 单位，剩余 7 包、27 单位。Issue 确认审计 183 项，实际关闭 149 项。待审核 312 项的影响，以台账为准。下一组 #332。

## 自由源和目标数验收，转入 W06

`932567bb` 已归档 W17 和 W06 初始对照。368953 的 71 帧和 64 个有效随机状态一致。369014 的全部 12 段及 16 个文件比较通过。369077 的 987 项通过，59 项按原配置跳过。W17 已验收，累计 196/225，剩余 8 包、29 单位。GitHub 审计 168 项，实际关闭 132 项。#500、#501、#502 和 #101 为已核实的开放门槛。

## W05 关闭，R09a 按原版实例重开

[368622](reports/9yv/README.md) 已通过 350 项，W05 关闭。原版 368683 证明 R09a 的先前范围有遗漏，按原权重重开 4 单位。当前 192/225，剩余 9 包 33 单位。GitHub 已逐项审查 144 项，确认关闭 112 项，#482、#494 与 #101 继续开放。

## W05 可变种群与双向穿越

24122c37 已归档 9yc–9yq，包括 #481 的普通源汇、目标数、双向转移与级联导入，#484–#491 修复后均通过。#483 原版源单独声明时错误补足，Rust 遵循守恒式。审计 134 项，实际关闭 103 项。W05 仍有 #482 和 #492。工程量仍按已关闭的 194/225 单位计。

## W03 验收与 W05 穿越状态

W03 的 #473–#477 已闭环。累计 194/225 单位，剩余 9 包、31 单位。W05 的 `72554024` 通过 [367957](reports/9xz/README.md) 耦合模块 348 项，41 项沿用忽略；[367991](reports/9ya/README.md) 通过 41 行。GitHub 实际关闭 88 项，#479、#480 为原版未修问题。#481 正在核对隔室种群。

## W03 独立模板与分区计数

[367330、367349](reports/9xj/README.md) 的单标签首行误判 #470 已修正。[367367](reports/9xl/README.md) 在四分区复现 #469 的 0,2,0，[367368](reports/9xm/README.md) 即时切点为 0,2,2，六段 24 条粒子记录通过。[367505](reports/9xn/README.md) 复现 #471、#472 两项误拒绝，[367520](reports/9xo/README.md) 在 `48b2f2cd` 通过 33/33，证据已推送 `fa11c441`。#466、#469–#472 已有关闭回执。下一项 #473 涉及原版可将新条件并入已有结合产物的行为。

## W03 分组速率与同模板新增声明

9409decc 完成 #461、#462，367011 为 5/5、367017 四组互换通过。#464 原版物种总数错误保持开放。367024 的 29/30 在 367094 恢复 30/30。8183a133、c449ea9c 修正 #466、#467 与 #468。保留 367117，367161 为 31/31。I04b 已验收，当前余 33 单位。

## W03 刚体速率优先级与自由转换

W03 的 #460 已在 ce718109 修正。366749 保留三项拒绝，366783 三种选择及九项互换通过。#463 的 366786 和 366801 均为 101，c353af61 对应 366849 为 30/30。新增 #461、#462，I04b 改为 D，保持 36 单位待完成。

## W08、W07、W10 证据已核实

PBS 366329、366409、366565 均为 0。[9wx](reports/9wx/README.md)、[9wy](reports/9wy/README.md) 核清了 792 个受影响帧和 #449 的 4 个首差。保留 Rust 的有效逆向通道。[9wz](reports/9wz/README.md) 核对了平面积分与双锚原姿态。六个工作包已完成，剩余 10 个包、36/225 单位，含候选验收和性能。继续 W03 与逐项 Issue 审计。

## 12 月 25 日 18:58 CST　W14 科学判定

[W14](reports/9ww/README.md) 已验收。未增加样本。317893、317896 独立重建每个原始观测，317899、317905 已核对独立协议。原 27/28 保留，9ua 两组表与原摘要一致。当前剩余 13 个工作包、41 单位。

## 12 月 25 日 18:52 CST　单档续跑与 Issue 审计

[9wv](reports/9wv/README.md) 的 `31423e7b` 已完成 W01。366120 原版对照两组，366132 停用锚点模块 42 项，366133 的 127 份旧档中 123 份可直接读入、4 份需配套隔室输入。366134 六项和 clippy 通过。保留 366128、366130、366133 非零记录。366123 确认 #455 变化后分片恢复。W08、W14 接续。

已按最新要求增加 [GitHub 审计](ISSUE_RESOLUTION_AUDIT.md)。首批 458 个开放条目，先查原问题再对照源码、提交和 PBS。已完成的关闭附分支限制和远端评论链接。逐项结果以 TSV 为准。

## 12 月 25 日 18:22 CST　W01 旧档累计时间

查重后创建 #458。`2187b8f4` 的 365909 通过 19 项 GSL，`53424838` 的 365997 通过 73 项分区测试，`a9ea54ce` 的 366022 通过 44 项数据工具测试。每组定向用例包含在模块计数中。单档 #457 待完成。

## 12 月 25 日 18:13 CST　W04 已关闭

[365772](reports/9wh/README.md) 在 capybara 通过定向及 52 项 gui_pairs。共享 touch 从 0 到 1，独立 back 从 1 到 2。#455、#456 的判定随测试归档，9wg 仍保留。下一项 W01。

## 12 月 25 日 18:10 CST　确认首轮范围

[功能审计](FEATURE_PARITY_AUDIT.md) 按 92 项能力对应 36 组源文件、下游及 P0–P11。
A 39、B 14、C 10、D 4、待验证 21、E 4。核对全部 16 个工作包的项目对应和权重，
177/225 单位已具证据，剩余 48。四份交付文档的相对链接均可定位。先按
[清单](REMAINING_WORK.md) 修正 W04 共享标签断言，接续 W01、W08、W14。
[最终验收报告](FINAL_ACCEPTANCE_REPORT.md) 尚未通过。仅修改相关模块后做定向回归。

## 12 月 25 日 17:47 CST　功能对等性审计

分支 `rust-rewrite`。停止按时钟扩充回归。已重新读取计划、恢复记录、矩阵、
全部历史索引与 #101。沿原版功能入口核对执行路径和既有 PBS 证据。
9ua 冻结于 `0bc23b82`，累计提交 538/594 项，已全部终止，复核作业
365112 对 850 张表未发现判定改变，20 个非零退出符合原计划。
尚未运行的 56 项保持未运行。最近求解器 `6679ec99` 处理 #455。
365005 和 365011 都暴露 #456 的共享标签初值断言，保留原失败记录。

## 12 月 24 日维护后恢复

14:29 CST 在 `rust-rewrite` 的 `cea171a` 恢复，保留维护后的 C++ 和 CI 提交。
已核对远端、[交接表](MAINTENANCE_RECOVERY.md#停机前交接表)、#101、
9hq 的 220 行、输入清单和 316507 的两份原始目标文件。
[330296](reports/9hs/queue.tsv) 在 maggard 的 n100 接续 318478，
启动时剩余 132 行待判定。新结果与 220 行原始记录分开保存。
历史 9gc 的 12 个非零退出、#208、#222 继续独立保留。

### 9ht 共用同一状态变化的刚体伙伴

[#249](https://github.com/LifeWorks/GROOVE/issues/249) 在 `a64c842` 修正。
330303 串行 739 项、330305 发布构建 639 项通过，范围有重叠。
330308 [144 组轨迹](reports/9ht/README.md)逐帧通过，原生及两种跨语言方向
各 144 次续跑通过。作业在维护后恢复工作的 zeke 节点 gpu015 完成。

### 9hu 至 9hx 点反应与续跑

- [9hu](reports/9hu/README.md) 的 `f5a504b` 允许两个产物调用同一条游离状态变化或移除规则，保留交错声明编号。330313 和 330315 分别通过 740 和 640 项。330317、330318、330322 的失败均已保留，涉及 [#250](https://github.com/LifeWorks/GROOVE/issues/250)、[#251](https://github.com/LifeWorks/GROOVE/issues/251) 和 [#252](https://github.com/LifeWorks/GROOVE/issues/252)。
- [9hv](reports/9hv/README.md) 的 330319、330320 在盒内和球内各通过 128 段空间分区比较。两个状态与两个伙伴使用四个结合通道，核对了重分区、三次变速、两种标签和两种结合顺序。保留 P9 多位点刚体缺口。
- [9hw](reports/9hw/README.md) 的 `a15a59b` 在无生成的点对串行模式中按末位补空次序访问，v47 另存次序。330325 核对全部 156 个完整参考，192 组原生拆分与 Rust 导出回读都通过。严格口径仍为 120/192，36 组头部数量不一致，另 36 组球内参考缺失 [#253](https://github.com/LifeWorks/GROOVE/issues/253)。330323、330324 使用了旧格式断言，`bd117a5` 分开核对端点和顺序，330327 串行 742 项、330326 功能 641 项通过。
- [9hx](reports/9hx/README.md) 的 `e9ecf9e` 修正 [#254](https://github.com/LifeWorks/GROOVE/issues/254) 的自由移除统计。330328 的测试漏算起始值，330332 通过 743 项。330329 和 330330 共 588 段，420 次完整目录比较一致。串行与功能检查范围重叠。

### 9hy 至 9ia 催化父模型追加与变速

`b983f40` 保留父模型的声明顺序，追加的两种伙伴可共用父模型的状态变化或移除反应。330335 串行 745 项和 330336 功能 643 项通过，范围有重叠。

- [9hy](reports/9hy/README.md) 六张表共 384 组 Rust 续跑通过。宽域与低扩散的 C++ 导入 256/256，返回 246/256。余下 10 组涉及球内移除 #253。原尺寸高扩散 128 组的 C++ 父模型和返回都缺失，保留 #214、[#255](https://github.com/LifeWorks/GROOVE/issues/255) 和三个非零退出。
- [9hz](reports/9hz/README.md) 在分区模式中分两批各加 32 个点，核对 896 段、2,688 帧次和 5,056 份分区检查点。330345 至 330348 缺少事件开关 [#256](https://github.com/LifeWorks/GROOVE/issues/256)。330353、330355 的检查程序误判无状态移除 [#257](https://github.com/LifeWorks/GROOVE/issues/257)。保留六份失败回执，330362、330364 至 330366 对原输出复查通过。
- [9ia](reports/9ia/README.md) 在确定性执行中核对 1,664 段、896 次全目录比较。64 条轨迹与 9hy 原尺寸对应记录一致。

### 9ib 平面与混合状态变化

`66569f0` 支持单个位点在游离时或解离时切换状态，要求粒子数固定。[9ib](reports/9ib/README.md) 的 330360、330361 共 48 组逐帧、原生和双向串行续跑对照通过。330357、330358 的首步断言 [#258](https://github.com/LifeWorks/GROOVE/issues/258) 经两版轨迹核实。种子 123 在两点都贴膜时第 6 步才成键，种子 1 第 1 步成键。`11786ab` 分别测试，330367 串行 748 项、330368 功能 646 项通过，范围有重叠。

### 9ic 至 9if 分区状态、串行恢复和反应性能

- [9ic](reports/9ic/README.md) 在 `11786ab` 上以 330376、330377、330378 验证膜上 A、膜上 B、两者均贴膜。共 384 段，4,488 帧次，按粒子编号重算游离与解离状态抽样，核对事件、重分区和连续三次变速。
- [9id](reports/9id/README.md) 的 `52d5001` 修复 [#259](https://github.com/LifeWorks/GROOVE/issues/259) 删除后下一步状态抽样顺序。330379、330380 分别通过 749、646 项。
- [9ie](reports/9ie/README.md) 的 `6c51b75` 支持无生成的点对在同一串行存档内交错声明两条变化和移除。`0607f3d` 恢复 [#261](https://github.com/LifeWorks/GROOVE/issues/261) 首步唯一可辨认的旧伙伴编号。330385 到 330387 的原版导入从 36/72 提升至 72/72，原版返回 72/72。两份严格回执均为 1，所有 72 组首步的原版 XYZ 头仍有 #7。330383、330384 和 330388、330389 的失败分别为测试 [#260](https://github.com/LifeWorks/GROOVE/issues/260)、[#262](https://github.com/LifeWorks/GROOVE/issues/262)。`e61ad45` 的 330391 串行 751 项、330392 功能 648 项通过，范围有重叠。
- [9if](reports/9if/README.md) 的 `5fc01b9` 登记反应性能方案。330393 在 maggard 的 n100、n097 完成 36 次测量。四进程 MPI 和每进程双线程的强扩展加速比分别为 2.55、2.59，弱扩展效率均约 59%。保留三个慢样本，并分别记录通信等待。不同进程数的相同 N 轨迹和反应摘要一致。原 9gc、#208 统计判定保持不变。

### 9ig 维护后同版回归

[登记计划](reports/9ig/protocol.md)固定 `5f7fe9a48d26a48aa7ce828c2216320185ae749b`。保留 265 个主项、7 个补充项，新增 25 个维护后专项。重跑 376 份原始表和新增对照。12 个原始非零退出和新增的 4 个均单独记录。另行推进 P9 多位点。330296 在 15:53 CST 已得到 250/352 行，仍在运行。

16:21 CST，[9ig](reports/9ig/queue.tsv) 已登记 124 个主清单或补充作业，其中 86 个终态。其余等待回执或尚未提交。另保留 [5 次 #246 中断](reports/9ig/attempts/issues.tsv)。331344 的平面区间表与 9gc 逐字节一致，继续保留 #208。331120 双节点性能任务在采集节点信息时停滞，已登记 #263。不要用中断记录替代已完成的数值判定。

### 9ih 多位点刚体接触组

分布式计算先找跨格连通的接触组，由最小粒子 ID 所在进程执行整组反应。提议位姿若遇到别组，会合并并从步首重算。结束后按成键关系拆分并迁移。第一版适用于固定粒子数的三维刚体。[331924](reports/9ih/receipts.tsv) 在 `36a97c6` 通过 752 个串行测试，332403 在 `6e55aad` 通过 3 项进程内通信对照。继续检查真实 MPI、更多竞争反应、分片和跨进程数续跑。[方法和限制](reports/9ih/README.md)

### 9ii 跨进程数续跑和转移矩阵

333119 在 `5f48a0f` 通过四项分区测试和一项串行对照，333686 在 `a17acae` 通过 757 项串行测试。[9ii](reports/9ii/README.md) 保留 333967、334139 的 11 段和 20 段完整结果以及失败日志。驱动 `f9a78e0` 按实体 ID 核对 CIF（[#268](https://github.com/LifeWorks/GROOVE/issues/268)）。`a08cb30` 支持各分区的矩阵与成员计时（[#269](https://github.com/LifeWorks/GROOVE/issues/269)）。334787 在七种模型上 35 段全通过。仅计四进程完整轨迹，共 28 次成键、25 次跨区成键、27 次解离、83 次迁移，含 43 次带键迁移。这批小例子每步只有一个接触组，需另外验证并发接触组和重算。

334776 遇到新增测试坐标格式 [#270](https://github.com/LifeWorks/GROOVE/issues/270)。修正后 334852 在 `d50e955` 通过五项分区测试和一项串行对照。包括远端单体对角计数、4→2→1→8 分区续跑及三种模板的逐步串行对照，详见 [9ih](reports/9ih/README.md)。

16:52 CST，9ig 已提交 221/297，200 项已取得终态，第二批复核 334287 的 168 项、281 份表没有新增判定差异。保留 13 次中断、#263–#267 以及 #208。330296 已记录 276/352 行。I04、R07、P9 统计与后续输入变化仍需继续。

### 9ig 完整结果

17:16 CST，[335394](reports/9ig/reviews/335394.log.txt) 对 297 项完成复核，281 项退出 0，16 项保留非零退出。414 份表中 403 份逐字节相同，11 份按原规则排除计时、资源或放置列后相同。九组统计仍为 185/186，保留 #208。保留 [15 次中断](reports/9ig/attempts/issues.tsv)、49 份原始文件和 14 份表。17:20 CST，335403 从 `878b9b6` 的 Git 文件独立重建[全部判定与反应性能摘要](reports/9ig/README.md)。后续求解器另做同版回归。

### 9ij 至 9il 多节点性能和独立接触组

- [9ij](reports/9ij/README.md) 用 `900e662` 修正 #263 的节点信息采集。335351 和 335369 在 n045、n046 各完成 36 组测量，四进程单线程强扩展加速比分别为 3.45 和 2.57，双线程分别为 3.17 和 1.79。保留慢样本与原始回执。
- [9ik](reports/9ik/README.md) 原始起点有 55/8192 组初始方向冲突，保留 #271。[9il](reports/9il/README.md) 改用分离起点，335318 暴露 #272。`7f63454` 在所有进程返回前同步清单写入结果。335331 六项通过。335329 的 8,192 个配对种子在一、二、四进程及中途转置网格时一致，独立比较 13/13 个区间达标，跨进程结合 2,001 次，带键迁移 1,405 次，解离 4,217 次。335389 已重放统计及两种点模型的性能数据。密集接触组重算及刚体性能仍需覆盖。

### 9im 和 9in 游离状态变化与当步结合

[9im](reports/9im/README.md) 在 `41b9e29` 分开独立变化和解离联动变化，335363 串行 760 项，335365 功能 656 项。335377 暴露反向产物列序 #274。335385 逐帧一致 186/216，另 30 例在恢复可结合状态后需要当步成键（#273）。`37181de` 通过 335386 的 216/216，含原生及两种跨语言续跑。335387 和 335388 分别通过 761 和 657 项，测试范围重叠。

[9in](reports/9in/queue.tsv) 在 `66dffdd` 将新状态用于归属端和相邻进程的结合判断。335391 串行 762 项，335392 功能 658 项。335393 保留旧检查程序的失败，驱动 `76767f0` 修正 #275，335395–335399 在 704 段对照中通过。335400–335402 均在混合模型种子 1 的第 7 步记录了撤销后的试算接触，下一步中止（#276）。330296 在 17:22 CST 得到 293/352 行，仍在运行。

17:26 CST，`92ed8a1` 在撤销后清除两端的试算接触，335404 串行 763 项与 335405 功能 659 项通过。[335406–335413](reports/9in/README.md) 的 1,088 段全部通过。三种平面布局共恢复 384 段。两版都跑完的 704 段中，122 段共减少 284 条试算记录，帧、事件、物种和观测值一致。335415、335416 继续验证独立逆变化与多次变速。

### 9io 和 9ip 独立逆变化及刚体重算

17:32 CST，[9io](reports/9io/README.md) 的 `7eaf0ec` 在 335415、335416 完成盒内和球内各 396 段，核对 9,000 份分片。72 个单进程连续对照共 58 次返回 U，其中 24 次当步成键。三次变速分别在第 1、4、7 步生效，另覆盖立即重存和不同网格。

[9ip](reports/9ip/README.md) 的 `9ec7c40` 在 335417 完成 7 项测试，335420 使用 `606be04` 驱动完成 5 段跨进程续跑。第 1、3 步试算成键后与邻组相遇，分别合并重算一次，最终只记两次跨区结合和两次解离。#222 作业 330296 现有 297/352 行，进度文件无表头。下一步继续刚体分区变速，准备下一轮同版回归。

### 9iq 分布式刚体变速

`59200e1` 保留 NRAM1、NRAM2，新增 NRAM3，记录当前输入和上个实际采样步的速率。各接触组在重启时按完整输入顺序淘汰被关闭的通道。335421 的 8 项通过，包含原生串行存档转入后连续两次变速和立即重存。335422 串行 765 项、335423 功能 660 项通过，范围重叠。335425 以 `f660a7b` 在六种模型共 [90 段](reports/9iq/README.md) 核对 24 次立即保存与 30 对结果，335426、335427 的 40 段与历史结果逐字节一致。17:39 CST，330296 进度为 301/352。下一步为第二轮维护后综合回归和大规模刚体负载。

### 9ir 刚体变速后同版回归

17:43 CST，冻结 `32fab5485c93f0cb705c2c1e7df7ce740ee4d2be` 的 [305 项计划](reports/9ir/protocol.md)。335428 从归档重放上一轮，335429 核对 424 份参照和增量归档。比对时同时保留 9ig 的判定及 9in 的 11 份修正表。另列 10 份新表。用[提交清单](reports/9ir/queue.tsv)和[回执](reports/9ir/receipts.tsv)检查进度，先完成依赖项及长作业。

[335509](reports/9ir/reviews/335509.log.txt) 复核前 65 项和 115 份实际输出。原版 335449 缺少测试模块，保留 [#277 的失败记录](reports/9ir/attempts/335449.log.txt)。335508 仅替换打包驱动为 `1b29a79`，47 项测试及 93 个进程帧完成。335448 的接触历史未通过独立计算，保留 #278 的原始判定。18:00 CST 已登记 110 项，97 项有终态。

### 9is 刚体工作线程和 9it 接触撤销

[9is 预设条件](reports/9is/protocol.md) 固定 36 次运行、20 步、512 至 2,048 个粒子。335468 的[基准](reports/9is/baseline/summary.tsv)包含 1,680 条逐步记录和 420 条通信汇总。第一版按接触组拆分工作后，335553 和 335557 发现首步调度 14 次，预期 2 次。修正 #279 后 `757bb2c` 在 335574 通过 9 项。保留 335555 的 #263 采样前中断，续查 [9is 作业](reports/9is/queue.tsv)。

[9it](reports/9it/queue.tsv) 的 `aea1d91` 在 335531 复现 #278，17 号种子第 2 步撤销接触反应时丢失原通道记录。`2b2fcae` 区分扫描之前的游离状态变化和扫描之后的接触提议，335537 的 766 项串行测试、335539 的功能测试与 335541、335543、335545 的三组平面对照已通过，继续核对 270 段接触反应和速率、追加、游离状态变化对照。

18:27 CST，9ir 的 305 项已全部结束。288 项退出 0，17 项退出 1，
包括原先的 16 项和 335448。305 条提交与回执已核对。另存 #277 的首次中断。
[335801 与 335803](reports/9ir/README.md) 严格判定均为 1，424 份参照中
410 份逐字节一致，11 份按预定排除项一致。#278 涉及一份缺表、两份变更。
199 个统计区间通过 198 个，保留 #208 的平面差异。

[9is 结果](reports/9is/README.md)包括同一对节点、三版共 108 次运行。
四进程双线程的强扩展耗时中位数从 239.648 降至 122.771 毫秒，
两进程双线程为 115.409 毫秒。四进程单线程从 147.297 增至 153.187 毫秒。
335555、335578 都在记录硬件时中断，335590、335607 重提完成。
[9it 复核](reports/9it/README.md)的 270 段接触和 460 段变速恢复原表，
六种几何 1,584 段追加恢复原表。球内种子 17 在第 6 步开始改变位置。
保留 #280 分区记录差异及 #281 缺档，335706 和 335726 已验证修订。

### 9iu 分层分区与带键恢复

`a2c483b` 保留原边际切分，增加逐层归属与局部交界面。
335680 串行 769 项、335682 空间 48 项与 93 个进程帧、335685 功能 661 项通过。
范围重叠。335738 的[对角负载](reports/9iu/README.md)中，四进程连续六次峰值
由固定切分的 512 和边际切分的均值 255.5 降至 128。第 2 步有 7 个非锚点
带键成员变更归属，1、2、4、8 进程恢复结果一致。保留 335772 的 #282，
单轴通信计数在 `1d65e54` 修正。335793 仅从 Git 恢复，450 个进程步、
200 条通信汇总和四段续跑各六个摘要通过。

### 9hs 高倍率原版积分接续

18:29:54 CST，330296 达到时限。PBS 为 −29，日志为 143。
[335804、335806](reports/9hs/README.md) 确认原 220 行和新增 100 行均在限内。
335805 在 craven n045 接续这 320 行，20:58:06 CST 完成剩余 32 行。
336377 暴露 #300 的速率标记计数问题。336381 和 336382 从 PBS 及 Git
分别复核 [352/352](reports/9hs/335805-rows.tsv)，最大绝对误差
2.8723951 × 10⁻⁶，序号 122。保留 #222 轨迹对照、另一倍率 348 行缺失
以及 #229、#243 的四个差异。

### 9iv 分区刚体追加与变速

`e04894b` 支持已有刚体分区存档交错追加模板与变速。
335809 专项 11 项、335811 串行 771 项、335812 功能 662 项、335813 空间
49 项及 93 个进程帧通过。范围重叠。335814–335816 的 130 段与 9iq 一致。
[335819](reports/9iv/README.md) 在盒内和球内核对 64 段、224 个存档。
保留 335818 的 #283 和 335821 的 #284。335822 从三进程分片恢复到
1、2、4 进程，12 段续跑与 72 份组件摘要通过。

### 9iw 分区刚体种群变化

`1de75e3` 的 [NRAM4](reports/9iw/README.md) 支持单模板生成、按状态
移除游离成员、编号有空缺的输出及空种群恢复。335824 暴露 #285，
335826 修正后通过 12 项。335828–335830 的 773、664、50 项测试范围
重叠，另有 93 个 MPI 帧。335831、335832 的三张表与 9iv、9iq 逐字节
一致。335833 核对 60 段和 310 个存档，335834 仅用 Git 中三进程分片
恢复至 1、2、4 进程，30 段和 90 个组件摘要一致。保留多模板增减及
独立统计验收。

### 9ix 同次续跑修改生成、移除、状态和成键速率

[335836](reports/9ix/README.md) 在 `1de75e3` 上通过 108 段、240 个存档。
335837 与 335838 复现 9iw。335843 从第 7 步关闭反应前及重启反应后
各六份分片进行 36 次续跑，108 个组件摘要一致。两种边界下 5、6、7
位点的持续关闭分支终态均为空，重启分支分别保留 14、16、14 个刚体。

### 9iy 和 9iz 解离时切换位点与双位点 RX1

`f8db315` 的 774 项串行和 665 项功能测试通过。335844–335846 的 #286
已保留。[335847–335849](reports/9iy/README.md) 验证 144 个不同起点、
每个起点两次原生恢复及两次串行读回。完整首次对照为盒形标准 24/72、
诊断 54/72、球形生成 18/24。球形移除保留 #232。已从逐分子存档复核
#88，保留 #105、#106、#164 与 RX1 缺失记录。

[双位点编号修复](reports/9iz/README.md) 在 `2ec65a1` 仅扩展串行入口的
RX1 读取条件。335853 和 335854 的诊断回传均由 134/144 提高到 144/144，
无标记对照复现原判定。标准版本保留 48/144。#287 的输入和第 5 步
输出均已归档。

### 9ja 和 9jb 条件结合及解离时切换

`69c7067` 允许同一产物在辅助位点不同状态下共用催化动作。
335855 串行 776 项，335856 功能 667 项。两组有重叠。
[335858](reports/9ja/README.md) 通过 144 组原程序对照及双向读回。
42 组解离 B 后激活，30 组解离 C 后激活，其余 72 组未激活。

[335862](reports/9jb/README.md) 通过 120 段。12 个起点在第 2 步切换
辅助位点后保留已有键，第 4 步按新速率解离。335866 从仓库重放
12 份第 3 步双分片存档，另沿 z 轴切分验证两类伙伴的跨进程结合。
168 个物理输出摘要一致。下一轮回归保留原 9ir 的判定及 #278 参照。

### 9jc 第三轮维护后同版回归

[清单](reports/9jc/plan.tsv) 在 `71bc6ac` 固定，求解器和驱动均为
`42c7d464e3bd40890cd892277f0cedc67c61342f`。322 项、453 张表，增加
17 项和 29 张表。335872 准备通过。335873 重放上一轮，保留 9ir
的 17 个非零退出、3 项差异、#208 和 #277。新版本继续按
[原参照](reports/9jc/protocol.md) 判断，16 个预期非零退出仍逐项记录。
[336314](reports/9jc/README.md) 的 322 项全部符合预设判定，436 张表
直接一致，17 张按登记列处理后一致。335892 至 335894 恢复 #278
三张原表。统计区间 198/199，保留 #208。336315 从 Git 重放
1,090 份文件及三组性能对照。刚体四进程单、双线程强扩展加速比分别为
2.1083 和 1.6528，等待占 36.715% 和 49.392%。

### 9jd 分区增减时的催化解离

[335876](reports/9jd/README.md) 在 `42c7d46` 上通过 36 组、216 段。
纯催化解离 54 次，全部切换指定端点。混合组解离时切换 12 次，
自由切换 165 次。335877 和 335878 复现 9iw 和 9ix 的四表。
335880 从 36 份带键存档重放后续 72 段，324 条组件记录和 504 个
输出摘要一致。接续多体穿越隔室，保留 #87 和 #167。

### 9je 多分子穿越和竞争

[335882](reports/9je/README.md) 96 组均通过，含原生、串行导入及返回。
1,056 帧有 72 次进入、83 次离开，26 步同方向有多个分子穿越，6 步
同进同出。77 步在穿越时至少一侧键数增加。335883 的 32 组对照与
9ir 的 335530 一致。保留 #87 和 #167。接续 R01 的 #80。

### 9jf 与 9jg 混合纤维解离和再结合

[335918](reports/9jf/README.md) 保留 #80 的 105/120。15 处分叉时
随机状态均一致。13 处恢复相关键，2 处仅撤回自由位移。335949 和
335959 从原始文件和归档分别核对，918 个导入时刻的键与随机状态一致。
4,160 帧中原版有 36 帧的自由粒子间距小于阈值，Rust 为 0。

[335998](reports/9jg/README.md) 192 组和三种续跑均通过，含 60 条换轨
轨迹、18 条多次换轨，六个方向共 86 次。保留 335979 及 #288 的
128 行原始前缀。多轨通过不改变 #80 的分母。

### 9jh 无状态双位点增减

[#289](https://github.com/LifeWorks/GROOVE/issues/289) 在 336013 复现，
双位点模板被当作普通结合规则。修正输入和串行适配后，336021
的 10 项、336026 的 778 项和 336028 的 669 项通过。336049 通过 36 段。
[盒体](reports/9jh/box.tsv) 16/40 直接一致。336077 复现 #107 和 #108。
修正创建和解离顺序后，[9jh](reports/9jh/README.md) 通过 12、780、
671 项。盒体直接对照 26/40，球体创建 8/8。保留 #164 的 14 组。
336106 返回 80/80。336116 从 6 份分区存档重放 18 段、54 条组件记录。
更正 #290 后，336139 的 160 帧带编号对照均保持整分子坐标集合，
36 帧有排列变化。保留 336132 原始两帧。接续多种刚体中指定一种增减。

### 9ji 至 9jk 多模板刚体增减及续跑

[9ji](reports/9ji/README.md) 支持三种可溶刚体中指定一种创建、移除或
按状态替换。336185 保留最初拒绝，336203、336204、336207 记录
#291、#292。修正后 336219、336220、336223、336225、336227 通过
15、12、783、674、50 项。修正 #293 输入和 #294 跳帧合并后，
`22c9681` 的 336280 通过 784 项。336278 核对 24 组、144 段和
744 条组件记录。336303 从 Git 中的 24 份三进程存档续到一和四进程，
144 条组件及 336 个文件摘要一致。

[9jj](reports/9jj/README.md) 的 96 组输入、192 个原生切点与 Rust
回读通过。原始盒体 20/48，球体仅创建 10/12，保留 #164、#232。
[9jk](reports/9jk/README.md) 的 `fe897a4` 修正 #295。336308 的
盒体标准返回 50/96、诊断返回 51/96，各 576 帧保留 RX1 和固定伙伴。
336309 的四张单模板表均与 9iz 相同。接续 #296 球体种子 17
两组分叉及多模板连续变速。#222 续算见 335805 的实时记录。

### 9jl 至 9jn 可溶刚体成键与边界

[9jl](reports/9jl/README.md) 复现 #296 两个分叉。修正第三方位点
判定后 A 的成键对象恢复，修正 #297 后 A0 与 B14 的成键恢复。
#298 保留默认球壁拒绝，兼容模式按原版先整体平移。336351 至
336354 在 `f20e423` 上通过 786、677、17、50 项。球内仅创建
12/12，双向交换各 24/24。两组盒体返回仍为 49/96。

[9jm](reports/9jm/README.md) 增加 96 组。336355 盒内 57/60、球内
60/60。修正 #299 后，336358 在 `1d80ef3` 上 120/120 组逐帧一致，
含 206 次成键、185 次解离。336359、336361、336363 通过 18、787、
678 项。336374 重放四条存档。336356 保留 9jk 返回结果。

[9jn](reports/9jn/README.md) 核对 312 段及 6 条有变化的物理历史。
336370、336371、336373 分别记录了第 4、8、4 步的外部位点距离，
与无诊断的 7 张表逐字节一致。336375、336376、336378 合计重放
120 段，336379、336380 从先前切点重放 48 段。变速和混合类型
的四张表一致。继续原速率平面续跑和多模板变速。

### 9jo 至 9jq 原始倍率与混合模板变速

[336383](reports/9jo/README.md) 在 `1d80ef3` 复现 16 组中等倍率对照，
每组 59 个原版文件。原始倍率的 16 组父状态和导入后四次编辑全部通过，
包括此前缺失的 8 个解离父状态。原版返回第一次请求缺失的 k = 250,000
半径共 8 对。保留 #222 原有 16 次超时。[336508](reports/9jq/queue.tsv)
按实际请求计算，独立于原始判定。进度文字交错见 [#302](https://github.com/LifeWorks/GROOVE/issues/302)。
336597 从 Git 复核 9jo 并验证四个并发进程的 48 条日志测试记录。

[336387](reports/9jp/README.md) 混合模板四次变速 216 段、480 份分区存档
通过。336388 的单模板 108 段和 240 份存档与 9ix 逐字节一致。
336390 的检查脚本取反两个返回值 [#301](https://github.com/LifeWorks/GROOVE/issues/301)。
`646ec23` 修正后，336458 从 36 个切点完成 108 次续跑，
252 个组件摘要、756 个输出摘要通过。继续扩展不同模板的生成和移除。

### 9jr 与 9jt 分开指定生成和移除模板

`db82893` 允许一种可溶刚体生成、另一种按自身位点和状态移除。
[9jr](reports/9jr/README.md) 的 20 项定向测试、790 项串行、
12 项分区和 681 项功能测试通过，各组有重叠。336939 在六个方向、
两种几何和两种状态条件下验证四次变速，432 段、960 份存档均通过。
336947 对原有 216 段及 480 份存档逐字节复核，336956 复验原 108 段。
337231 从 72 个切点完成 216 次不同布局的独立恢复。

[9jt](reports/9jt/README.md) 两种几何的 96 个开局、192 个原生切点及
同数量的 RX1 回读一致。盒内从头计算的标准和诊断版分别匹配 5/48
和 11/48，带标记的 Rust 到 C++ 返回分别提高到 40/96 和 76/96。
保留 #105、#106、#164、#232。337359 在 4,032 帧中分离了
[编号与运动差异](reports/9ju/protocol.md)，并发现 [#303](https://github.com/LifeWorks/GROOVE/issues/303)。
`b0c5033` 修正带标记的刚体移除帧。337502、337510、337521 的
12 张标准和诊断表分别与 9jt、9jm、9iz 一致。

### 9jv 输出顺序与 9js 第四次综合回归

[337765](reports/9jv/README.md) 在 2,112 个编号时点比对 184,750 个
中心和位点，修正 164 个 XYZ 行数和 70 个成员顺序，4,032 帧的数量、
运动和随机数判定未变。保留 #7 与 #164 的区别。[9jw](reports/9jw/protocol.md)
隔离试验只改变 RX1 刚体在移除当步的新增成员排列。

[9js](reports/9js/protocol.md) 在 `57a03f8` 登记 355 个作业、506 张表。
337873 预检、337879 上轮重放通过。338390 早期复核 21 个终态，
其中两次非零，36 张表全部符合登记。一个非预期退出 338005 后续从
启动日志确认是 #246，与 338011、338037 一并保留原回执，另行重试。
避免在有可用替代节点时将同一脚本重发至已记录启动异常的队列。

[338145](reports/9jq/first/README.md) 保存 336508 首批 54 个新积分。
与 Rust 及独立积分的最大绝对差均小于 5.368 × 10⁻⁶。#304 修复后
原始网格脚本与 `c345ffee` 一致，338221 首次复核的提取错误见 #305。
338266 在 `bff2bca1` 仅从 Git 复核通过。继续 336508 的原版回程，
保留前述 16 次超时。

### 9jw 至 9ka 串行恢复顺序和多种移除规则

[9jw](reports/9jw/README.md) 的 672 个对照中，75 个新增吻合，原有
吻合全部保留。在 `c242304` 只调整带 RX1 的刚体删除当步的生成顺序。
[9jx](reports/9jx/README.md) 的 16 张表与试验结果逐字节一致，标准回程
168/336，诊断回程 336/336。#164 无标签开局和 #105、#106 继续单列。

[9jy](reports/9jy/README.md) 允许多个可溶刚体模板按各自的状态条件
和概率移除，保留声明顺序和共享计数。#306 修正共享标签初值的测试；
#307 修正稀疏合并对不同分区的声明顺序核对。`2bdeb9e` 串行 794 项和
功能 685 项通过。9jr 的 432 段、960 份存档和 216 次跨布局恢复复现。
[9jz](reports/9jz/README.md) 的 96 个开局各做两个切点，原生和 RX1
各 192 次恢复全部通过。标准和诊断回程分别从 38、48 提升到 48、96
（各 96 次），无回退。保留 #232。

[9ka](reports/9ka/protocol.md) 在 339356 覆盖 24 种模型、432 段和
960 个时点。339643 打包 72 个切点，339674 在 `ced6f47` 的记录上
启动独立续跑。第四轮 [9js](reports/9js/protocol.md) 的 338830 复核
71 个终态和 119 张表，339620 复核 148 个终态和 276 张表，均符合
预登记。七个启动或超时中断已分开保存，含同一节点上的 339344 和
339359。继续补齐 355 个作业并独立重放。

### 9kb 至 9ke 多种生成规则与球内解离

[9ka](reports/9ka/README.md) 的 339674 重放 216 次续跑全部通过。
[9kb](reports/9kb/README.md) 的 `23a6354` 按声明位置分开抽取各类生成数，
按模板设定新生状态，并在稀疏轨迹间追踪各批编号。798 项串行、689 项
功能、26 项种群和 12 项分区测试通过，组内有交集。9ka 全部记录复现。
[9kc](reports/9kc/README.md) 144 个开局的原生与 RX1 恢复各 288 次通过。
盒内标准与诊断回程从各 64/144 提高至 96/144 和 144/144。

[9kd](reports/9kd/README.md) 的 340303 验证 36 种模型、648 段和
1,440 个存档。340693 保存 108 个切点，340703 从 Git 单独重放 324 次，
756 次组件比对及 2,268 次输出比对一致。六种三生成规则的停止分支均清空。

[9ke](reports/9ke/README.md) 复核 [#308](https://github.com/LifeWorks/GROOVE/issues/308)。
球内两类生成时，第 7 步 C13 解离后原版平移 10⁻⁹ nm。
`f58cdff` 只在兼容模式且整组可放入球内时重现该位移。240 个时点的
28,998 个中心和位点最大差由约 4.983 × 10⁻⁹ 降至 8.349 × 10⁻¹⁴ nm。
24 个开局及双向各 48 次回程全部吻合，三份较早的球内表逐字节不变。
799 项串行和 689 项功能测试通过。保留 #232 和 #164。

第四轮 340280 复核 221 个终态和 356 张表，340747 复核 286 个终态
和 431 张表，符合预登记。#222 的 [339739](reports/9jq/second/README.md)
已保存 111 个新积分点，339781 独立复核通过，含原 54 点。

### 9kf 首次在追加时启用种群变化

[341112](reports/9kf/341112.log.txt) 复现 [#309](https://github.com/LifeWorks/GROOVE/issues/309)。
新增生成和移除反应后，之前与另一粒子成键的接触仍需按结合前的扩散系数和条件恢复。
`3822f901` 修复后 [341200](reports/9kf/341200.log.txt) 通过 16 项，
[9kf](reports/9kf/README.md) 四种情形各核对六个前缀，含两次追加及最后停用两个生成反应。
341243、341249 和 341260 通过 801 项串行、691 项功能和 12 项分区测试，统计有重叠。
[9kg](reports/9kg/protocol.md) 对照固定种群、变速和种群增减时的分片，保留三个写出版本。
[9kh](reports/9kh/protocol.md) 接着处理原模型已经生成或移除过粒子后再追加类型。

### 9js 第四轮回归完成与 9jq 第三次快照

[341593](reports/9js/reviews/341593.log.txt) 核对 `57a03f8` 的 355 项，339 项正常退出，
16 项按原判定非零退出。保留 [7 次启动中断](reports/9js/attempts/issues.tsv) 的日志。
[341644](reports/9js/reviews/341644.log.txt) 从 `d0917ecd` 重放 1,209 个文件，506 份表中
489 份直接一致，17 份按预登记列比较一致。[统计判定](reports/9js/statistics.tsv)
仍为 198/199，338018 的失败为 #208。[双节点数据](reports/9js/README.md)
保留刚体弱扩展的单次长耗时和通信等待，不将该轮计时视为稳定提升。
下一轮纳入 9jx 的顺序修正和后续种群变化与分区追加。

[341657 和 341677](reports/9jq/third/README.md) 保存、重放 336508 的 172 个高倍率索引。
原先 111 个样本保持不变。与 Rust 和独立细化积分网格的最大绝对差均低于 5.368 × 10⁻⁶。
#222 四条原始轨迹仍在继续，样本数不与前两次相加。

### 9kg 分区追加生成与移除反应

[341358](reports/9kg/README.md) 使用 `3822f901`，核对 24 组、504 段及 960 个变动种群存档。
加入第三类成员时，原有两类成员的坐标、键和状态不变。341626 留存 144 个切点，
341659 从 `e9fa9051` 重放 648 次，1,584 个组件摘要和 4,536 个输出摘要匹配。
四组同时有三类生成和三类移除的用例分别验证了清空和重新增长。
[批次追加](reports/9ki/protocol.md) 继续核对在已有子代和空缺编号的条件下再次追加。

### 9kh 至 9ki 种群变化后再次追加模板

首次从可变种群开始追加时，原生 v48、RX1 中的 RA1 和 NRAM5 分别记录每批
新增类型的首个编号。之前生成的粒子保留原编号，已移除的编号不分给后来的粒子。
[9kh](reports/9kh/README.md) 保留 [#310](https://github.com/LifeWorks/GROOVE/issues/310)
和 [#311](https://github.com/LifeWorks/GROOVE/issues/311) 的首次构建日志。
`9fa9383e` 的 341923、341931、341938 和 341945 通过 18 项定向、803 项串行、
693 项功能和 12 项分区测试，统计有重叠。空种群可以再次接收两类分子。

[342043](reports/9ki/README.md) 比对 128 段和 256 个存档。
342158 从 `155c06ac` 的 56 个切点恢复 168 次，456 份组件摘要及
1,176 份合并输出摘要均一致。三种生成规则的用例在两次追加时分别从 24、49 开始编号，
最后两种速率分支保留 1 和 33 个成员。[复验说明](TESTING.md#rigid-additions-after-turnover)
提供原生、串行交换及 MPI 命令。下一步做 [M09 靠壁竞争](reports/9kj/protocol.md)。

### 9kj 至 9km 隔室内壁成键和反向重试

[9kj](reports/9kj/README.md) 记录 192 条历史，未修正时仅 28 条全程一致。
[#312](https://github.com/LifeWorks/GROOVE/issues/312) 在 `04235361` 共用两个伙伴的位移后
增至 [164 条](reports/9kk/README.md)。修正 [#314](https://github.com/LifeWorks/GROOVE/issues/314)
中的夹具后，342676 通过 804 项。[9kl](reports/9kl/README.md) 将合并后的反射放到
成键判定后，184 条全程一致。三轮居中控制各 96 条与 9je 一致。
[342814](reports/9km/README.md) 复现两端各 12 条历史。种子 17 和 832 首次尝试均被拒，
第二个粒子重试时 Rust 又按第一次顺序提出位姿，随后误选第三个伙伴。
[#313](https://github.com/LifeWorks/GROOVE/issues/313) 的修订在
[9kn](reports/9kn/protocol.md) 核对。保留所有未通过的对照和历史判定。

[9jq 第四份快照](reports/9jq/fourth/README.md) 的 217 个积分点与 Rust 和独立加密网格
都在 1.1 × 10⁻⁵ 内，342693 从 Git 复验。继续保存并核对 336508 的原始返回。

### 9kn 至 9kp 隔室九个续跑切点

[9kn](reports/9kn/README.md) 修复 #313。342933、342937 显示普通球面也改变了结果，
见 [#315](https://github.com/LifeWorks/GROOVE/issues/315)。`dcff5a6f` 将访问顺序更改
限于隔室。[9ko](reports/9ko/README.md) 的 343001、343002 通过 805、695 项。
343451 从 Git 核对五版、每版 192 组，最终 189 组逐字一致，3 组末位差 0.000001 nm。
385 次进入、192 次离开，62 步同时进出，167 步穿越并成键。

[9kp](reports/9kp/README.md) 首次出现的 26 次导入失败均在第 1 步。
[#316](https://github.com/LifeWorks/GROOVE/issues/316) 在 `4744c399` 按穿越前类型核对旧接触。
343319、343329 分别通过 806 项串行和 696 项功能测试，范围重叠。
保留提前启动的 343336，343414 已通过 576 个早期导入。343509 核对全部 1,728 个切点，
原生和双向串行均通过，C++ 导入有 16 条末位坐标差。见[重放方法](TESTING.md#inner-wall-reaction-and-transfer-history)。

[9jq 第五份快照](reports/9jq/fifth/README.md) 的 343486 在读取释放通道时遇到另一张速率表。
[#317](https://github.com/LifeWorks/GROOVE/issues/317) 修正后 343536 和 343544 重放同一份
241 行原始快照和上次 217 行。保留 #222 的终态与积分判定。

### 9kq 至 9ks 第五轮、双位点多轨竞争与速率文本

[第五轮](reports/9kq/protocol.md) 固定在 `0e94f674`，343714、343715
通过准备和前轮复验。343827 起共计划 385 项和 551 张表。344144 的
9ka 汇总表一致，初次重建输入却把首个移除速率的 0 写成了 0.0，
见 [#319](https://github.com/LifeWorks/GROOVE/issues/319)。保留原始失败。
`95195e71` 只恢复旧双移除模式的写法，344281、344283、344287 分别重放 9ka、9kd、9kg。

[9kr](reports/9kr/README.md) 在 343971 新增 192 组每轨双位点和两个可溶伙伴。
原生全部通过，冷启动 163 组、C++ 导入 186 组、反向 165 组严格匹配。
冷启动首次分歧 29 组全部出现 #80，16 组当步键已不同，13 组位置先不同。
两次导入在切点因重叠被拒。344243 修正了 344183 对 4 个切点的标记
[#318](https://github.com/LifeWorks/GROOVE/issues/318)，总数不变。
[9jq 的前三个原版返回](reports/9jq/early/README.md) 已由 343777 和 343807
验证，包含 302 次查表、21 个后续随机数状态及计数和末帧。继续 #222。

### 12 月 25 日 9jq 平面原速率返回完成

[336508](reports/9jq/README.md) 在 zeke 运行 2 小时 49 分 49 秒，00:05 CST
正常退出。344940 和 344986 核对了 16 组原速率返回的计数、末帧与 112 个随机数状态。
1,724 次查表中，1,676 次使用 250,000，48 次使用 2,500,000。286 个新增点都在
1.1 × 10⁻⁵ 内。与 Rust 的最大绝对差为 5.367276 × 10⁻⁶。
[八份快照](reports/9jq/summary.tsv) 的已有积分值和返回结果全部一致。
保留 #222 原版 16 次超时、#229、#243 和 #208。按[复验命令](TESTING.md#original-planar-returns)
即可从 Git 恢复，下一轮加入终态。#319 的[三个独立对照](reports/9ks/README.md)
共通过 1,188 段续跑，原始失败仍列入第五轮。

### 9ku 成键后另一对位点的接触记录

[相邻提交对照](reports/9ku/README.md) 344512 和 344524 定位到 #309。
第五轮 344262 保留 #320 的 47 行差异。345046 验证了额外 414 条接触的成键前运动参数和距离。
344709 保留 #214，扩大体积后保持每步期望生成数不变。344831 的种子 7 在初始帧间距不足，
345038 按 #321 单列这个拒绝，并保留另外 15 个起点。原版 6 次成键后都仍保存反向自由接触，
修正前 6 次缺失，修正后都一致。保留 `3822f901` 的行为。
345138 从 Git 重验。345130、345149、345159、345169 在 `31fb2db3`
分别通过 27、18、807、697 项，范围重叠。见[复验命令](TESTING.md#two-site-mobility-after-births)。

### 9kt 多轨释放的前后切点

[345472 和 345528](reports/9kt/README.md) 在相同求解器
`0e94f674` 上复核全部 87 个原生切点，第二次从 Git 独立重放。
分歧前导入后 616 帧一致。当帧的 30 对冲突中有 16 对在上一步已经
小于 2 nm，Rust 保留相关键。另 14 对只需撤回移动。后一帧 29 个导入均成功，
但 558 帧已全部偏离。保留 #80 和 9kr 的 163/192。

### 9kv 两位点条件行共用几何

`ed6d6cf5` 扩展 I04 和 R07。345628、345641 两种写法各 144 组与
9ja 一致，345636 的 120 段与 9jb 一致，含成键时改变辅助位点。
[9kv](reports/9kv/README.md) 保留 345624、345643、345644 的 #323
测试错误。`af17b00b` 修正输出请求后，345705、345718、345726
分别通过 20 项变速、809 项串行、699 项功能，范围重叠。
9kq 前 209 项的第三次抽查发现 345376 在 306 行后中止，
[#322](https://github.com/LifeWorks/GROOVE/issues/322) 的前后对照见 9kw。

### 9kq 维护后第五轮同版回归

`0e94f674` 的 [385 项](reports/9kq/README.md)全部终止，362 项为零，
16 项为预期非零，另 7 项非零。346809 与 346810 从原目录及 Git 重放
得到同一组 20 项变化，均退出 1。551 张表中 518 张直接相同，17 张
按预定字段比较相同，16 张不同。保留 #208 的 198/199 和
[#324](https://github.com/LifeWorks/GROOVE/issues/324) 的原始排队证据。
原数据含 9ks 的 #319、9ku 的 #320 及下列两组变化。346811 在修正输入生成器后
复现 [9ka 全部 432 段和 960 条组分记录](reports/9ks/README.md#fresh-cases-on-the-frozen-solver)。

### 9kw 至 9kz 切点复核和催化伙伴追加

- [9kw](reports/9kw/README.md) 在同一求解器上用 346119 核对 432 行，
  含 #322 中止前的原始 306 行。346174 对照 600 个状态。保留 346530，
  346614 按实际成键方向修正 #326 后独立通过。
- [9kx](reports/9kx/README.md) 的 `38b8db15` 可在追加后的刚体产物中
  使用既有催化状态变化。346429、346453、346456 分别通过 22、811、701 项，
  范围重叠。346759、346764 的原始退出见 #327。346775、346776、346805、
  346806 覆盖两种写法各 120 组。每种写法原生 600、串行回读 480 均一致。
  原版 C++ 导入 96/120、返回 192/240。小域例外仍计入分母。
- [9ky](reports/9ky/README.md) 保留 #325 的 5 个退出。#309 前后各复核
  666 个恢复步。346797 与 346804 用原始文件和 Git 核对相同的 7,510 份
  输入，1,027 条变化未改变既有接触、键、粒子状态和计数。
- [9kz](reports/9kz/README.md) 的 346808、346812 各 128 段和 448 个原生
  切点通过，包含分区、迁移、不同进程数以及推迟追加的独立实验。

### 9la 至 9le 刚体父模型和显式膜

- [9la](reports/9la/README.md) 在旧模板上追加游离状态变化。346819、
  346820 停在第 78 例。346824 单独复现 #328，`6ec144a9` 恢复位点，
  `4fc32778` 修正 #329 的第二次移动。346837 通过 25 项。346838、
  346839 各 96 组，原生切点 480、串行切点 384、原版导入 96 和
  两次返回共 192 均通过。
- [9lb](reports/9lb/README.md) 三版 MPI 表一致。346840、346842
  每种写法的 128 段、448 个切点有 6 次跨分区结合和 17 次带键迁移。
- [9lc](reports/9lc/README.md) 支持 v9、v16、v19 同一步两次变速。
  346835 暴露 #330，`bd518658` 按模型识别事件计数。346841、346843、
  346844 通过 3、817 和 707 项。[9ld](reports/9ld/README.md)
  保留 #331 至 #333 的原始输入错误及 346854、346855 的四个导入失败。
- [9le](reports/9le/README.md) 的 `cf5d3f0e` 修正 #334。346856 通过
  4 项，346858 和 346859 共 116 组，原生与串行各 464 个切点、
  116 次原版导入和 232 次返回通过。慢速方案 12 例保留此前的接触，
  暂停方案为零。每组 6 个起点因转角抬高 5.188 nm，独立记录。
  346860、346861、346862 分别通过 818、708、27 项，范围重叠。

### 9lf 第六轮同版回归

[方案](reports/9lf/protocol.md) 固定 `ac9582b3`，共 408 项、
593 张表。346867 校验通过。346869 在相同工具版上复核 9kq 的
20 个变化和退出 1。保留 9js 调度证据、16 个预期非零退出和 #208。
[队列](reports/9lf/queue.tsv)和[终态](reports/9lf/receipts.tsv)
已齐全。本轮不包含随后提交的多组分隔室代码。

12 月 25 日 01:44 CST，346886 在 craven 启动同版求解器的首项。
使用实时资源和排队量从五个队列选择。最终 craven 179 项、
maggard 45 项、zeke 184 项。408 项全部完成，392 项退出 0，16 项
符合预期的退出 1。本轮无中断重试。347368 核对 593 张表，576 张
直接一致，17 张按预定计时和节点规则一致。347369 用 Git 中的
1,399 份文件复现同一判定。199 个区间通过 198 个，保留 #208。
[主报告](reports/9lf/README.md)和[P0–P11 索引](reports/9lf/priorities.tsv)
记录双节点计时、逐作业版本、输出表及复核命令。固定四进程的
聚集负载峰值由 512 降为 128，平均每步从 61.040 降为 30.113 ms。

### 9lg 至 9li 多组分隔室

[9lg](reports/9lg/README.md) 的 `bb125b67` 支持同侧异类结合、常驻组分
和多组独立穿越，`cfed84c2` 拆分 #336 的两个反例。346873 通过 11 项。
[9lh](reports/9lh/README.md) 的 `7acc5acb` 支持不同模板顺序、多个 TX1
传输对及其速率和切点。346877、346878、346879 分别通过 12、822 和
712 项，覆盖重叠。保留 346871、346875 和 #337。

[9li](reports/9li/README.md) 保存 346880、346881 的起点帧失败及 #338。
346882 四模板 24 组，346883 六模板 36 组。共 120 次原生拆分、
240 次串行回读、24 次原版导入、120 次原版返回，已测项全部通过。
#335 的 36 个常驻组分场景不计原版启动。保留 #87 和 #167。

### 9lj 和 9lk 分区隔室

[9lj](reports/9lj/README.md) 在 `097ec2e8` 上通过 346929 的
3 项定向检查，以及 346934、346935、346937、346939 的
51、14、825 和 714 项检查，覆盖有交集。[9lk](reports/9lk/README.md)
保留 346959 的零步历史误判和 #339。以 `f99b7c39` 修正判据后，
346969 的 33 段全部通过。记录 38 次穿越、2 次跨进程结合、57 次迁移。
这些数量包含同一条轨迹在不同进程布局的重复。

第六轮 346964 已核对 63 个终态和 94 张表，暂时没有判定变化。
[各批审查](reports/9lf/reviews/receipts.tsv) 与开发作业独立。

### 9ll 隔室统计

[预登记](reports/9ll/protocol.md) `a252a9e0` 和[结果](reports/9ll/README.md)
`5fae5c6b` 分开保存。347010 在 maggard 跑完 8,192 个配对种子。
单进程、双进程各双线程、四进程第 5 步切换网格重启，逐种子记录相同。
22 项区间全部通过。#208 保留原判，不合并种子或覆盖历史数据。

9lf 第二批 347019 审查 112 个终态、186 张表，1 个预期非零退出，
判定变化为 0。

### 9lm 旧版 MPI 进程配对

[347056](reports/9lm/README.md) 在 `a6d5e603` 上验证 2 至 4 对
Rust 与 C++ 进程。80 次回传包含 44 次空分区，744 次复合体迁入，
12 轮跨进程拆分与重新成键。7 项数据测试、9bp、9bu、9co 对照均通过。
347067 和 347069 分别通过 826 和 715 项。受控运动与跨语言随机
续算分开验收。

### 9ln 至 9lr 显式膜多个催化模板

[9ln](reports/9ln/README.md) 使用 v44 记录各标签的转换次数。#340 的
原提示恢复后，347111、347113、347115 通过 8、830、719 项。
[9lo](reports/9lo/README.md) 保留 347121、347123 中 120 个原版
导入失败。修正 #341 的转换列表后，[9lp](reports/9lp/README.md)
的 347135、347142、347144 通过 9、831、720 项。347136 和 347138
原版导入 120 次、返回 240 次，原生和串行各 480 次续跑均通过。
各套件存在交集。

[9lq](reports/9lq/README.md) 对 #342 保留 347154 的单项失败和
347157 的 10 项通过。[9lr](reports/9lr/README.md) 每种速率方案完成
9 个双位点场景后，均在同一位点竞争时停止。保留 #343、347175、
347176 的原始证据和 #344 对应的首次编译结果。

9lf 的 347099 和 347177 先后审查 177 和 234 个终态，后一批核对
369 张表，两个预期非零退出，暂无判定变化。

### 9ls 竞争和并发的显式膜反应

[9ls](reports/9ls/README.md) 的 `709e4551` 通过 347198、347204、
347206，分别为 11、833、722 项，套件有交集。347200 和 347202
共完成 108 组、1,080 个逐步记录，原版导入 108 次、返回 216 次，
原生和串行各 432 次续跑通过。9lr 已跑通的 18 组及 180 个逐步记录
逐字段不变。36 组竞争各转换一次，同时结合的 36 组在第一步均有
一个键，第十步均已释放。保留首次编译失败的三份记录。

### 9lt 多种执行模式下的分段续跑

[347217 与 347219](reports/9lt/README.md) 在 24 个膜反应起点和 12 个
隔室起点运行 672 段。408 组完整输出与对应串行结果逐文件相同，
36 组直接与分段的最终原生快照一致。包含 Rayon、MPI、本地接触
搜索和混合模式。独立随机流的空间分区另行验收。

### 9lu 空间分区的显式膜与可溶组分

[9lu](reports/9lu/README.md) 的 `263b691b` 保留单催化模板的位点统计，
多个催化模板由作出反应决定的进程累计标签。347263、347271、347274
分别通过 15、834、723 项，套件有交集。347269 缺上游模型，保留
51 项通过与 1 项失败。#345 的驱动修正后，347283 通过 52 项，
93 条几何记录与 346934 逐字节一致。9lf 第五批 347245 核对 297 个
终态、443 张表，12 个非零退出符合原判定。

### 9lv 显式膜跨进程结合、释放与迁移

[347296 与 347297](reports/9lv/README.md) 两种中间速率方案共 360 段、
1,520 条逐步记录。120 组完整合并结果与对应的单进程分区运行一致。
每种方案的四进程首步有 10 次结合，其中 9 次跨分区，7 次带键迁移。
两次变速后各有 40 次新结合与 50 次释放。9lf 第六批 347323 已核对
364 个终态、533 张表、15 个预期非零退出，判定无变化。

### 9lw 显式膜锚定的配对统计

[PBS 347328](reports/9lw/README.md) 按 `07c3f5ae` 的方案运行
`9c0b188b`。16,384 个种子，10 个配对区间全部通过。第十步
结合比例为串行 33.40%、分区 34.36%。单进程、双进程混合、
四进程第五步换网格续跑的样本文件逐字节相同。仅覆盖当前三粒子
几何，保留 #208 的独立结论。

### 9lx 至 9lz 追加平面催化模板

[9lx](reports/9lx/README.md) 的首次断言 #346 已按双层格式修正。
347362–347365 依次通过 14、837、726、15 项，套件有交集。
[9ly](reports/9ly/README.md) 347366、347367 的 120 组原版导入、
240 次返回和原生及串行各 660 次续跑全部通过。60 对一次与分批
追加的六个摘要均相同。[9lz](reports/9lz/README.md) 347370、
347371 在三进程追加时缺少计划中的转移表，保留 #347 的原始证据。

### 9ma 追加后保留转移输出周期

`bccb329d` 修复 #347，允许新文件显式替换周期。
[9ma](reports/9ma/README.md) 中 347372、347373、347375 的 15、839、
728 项通过，有重叠。347374、347376 完成 810 段和 3,390 条观测，
八类输出 240 对完整比较及 60 条续跑后缀相同。两种速率历史中，
每次追加均保留原计数，新标签清零。两条四进程续算路径共发生
252 次结合，其中 108 次跨分区。下一步核对隐式表面多模板追加。

### 9mb 至 9me 隐式表面同批追加

[9mb](reports/9mb/README.md) 支持一批多个新杆，`54410234` 修复
#348。347385、347387、347388 通过 37、844、733 项。347389、
347390 重跑历史输入，347402 逐项解释第六轮的三行变化，保留 #351。
[9mc](reports/9mc/README.md) 的 192 个原版父存档导入、576 次原生、
576 次 SA1 接续成功。普通模式 192 次回传一致，复用模式 192 次不同，
347391 和 347392 退出 1，见 #349。
[9md](reports/9md/README.md) 的原版追加分列 #350、#352。
[9me](reports/9me/README.md) 的 `c902d01f` 增加全盒宽模式。
347403–347405 的 39、846、735 项通过，测试有重叠。
修复 #353 后，347408、347409 用存档复核全部 63 条可用轨迹和
96 次原生续跑。原版三模板追加中 33 条没有完整结果，仍未验收。

### 9mf 追加后转回普通续跑

[9mf](reports/9mf/README.md) 用 `b3075d23` 和 `94929ec4`
验证 #349。347423、347426、347427 的 42、849、738 项通过。
347424、347425 的 288 个父存档导入、864 次原生和 864 次 SA1
比较、576 次 C++ 普通回传一致。384 次结束诊断后续跑都能保留
同一轨迹。9mc 原有 192 条历史的放置、物理状态及存档摘要不变。

### 9mg 第七轮准备

[9mg](reports/9mg/protocol.md) 的提交为 `d42e60319858fe862514b603d11011e2bf38fb80`。
[347430](reports/9mg/reviews/347430.log.txt) 通过 433 项排期和 633 张表
的准备检查。[347431](reports/9mg/reviews/347431.log.txt) 独立复核第六轮通过。
计划 03:44 CST 起按可用节点和积压启动作业。统计汇总接受 9ll 和
9lw 的文字判定，冲突或缺少字段单列，保留 #208。

### 9mh 至 9mj 显式平面多个终态

[9mh](reports/9mh/README.md) 的 `c42403da` 通过 19 项定向、853 项
串行和 742 项功能测试。[9mi](reports/9mi/README.md) 的 144 个初态
经过 576 次原生、576 次串行续跑，144 次原版导入、288 次回传一致。
432 个 MPI 片段含 1,824 帧，144 组八类合并输出和 48 组重新分区后缀
全部一致。单终态的四张旧表逐字节复现。

[9mj](reports/9mj/README.md) 记录 #355 测试输入修正及 #354 复现。
`53168a9d` 用各终态的实际粒子数限制多个标签的合计。347452 的 20 项和
347453 的 855 项通过，包括与枚举独立比较的 1,764 组计数。347454 的
743 项功能测试全部通过。

### 9mk 至 9mm 平面反应两种声明顺序

[9mk](reports/9mk/README.md) 的 #356 已在 `8cae5526` 修正。
[9ml](reports/9ml/README.md) 保留 288 组对照中的 240 次原版未完成
和 48 次导入失败。#358 的修复版本 `b776a126` 通过 22 项定向、857 项
串行及 745 项功能测试。[9mm](reports/9mm/README.md) 导入 48 份完整
原版存档，1,152 次原生、1,152 次串行续跑和 576 次回传一致。
四次 Git 独立重放与首次运行的八张表逐字节相同，#357 的 240 次
缺失仍单列。9mg 已于 03:44 CST 启动，使用已固定版本。

### 9mn 至 9mt 显式平面的连续转换

[9mn](reports/9mn/README.md) 支持两种顺序、分支和中间态续跑。
[9mo](reports/9mo/README.md) 中 48 份导入轨迹末位不同，
[9mp](reports/9mp/README.md) 固定全部原始输入和双切点。
[9mq](reports/9mq/README.md) 单独修改投影未改善 #359。
[9mr](reports/9mr/README.md) 定位到初始放置的舍入顺序，
[9ms](reports/9ms/README.md) 恢复抽样中心再平移，144 次导入、
144 次返回、1,224 份中间随机状态一致。859 项串行及 747 项功能
测试通过。[9mt](reports/9mt/README.md) 新增两项定向测试，修复
#360 的报告取值，独立核实 720 个时间点及 318 个旧例。
第七轮同版回归独立推进，前三次复核分别覆盖 58、112、173 项作业。

### 9mu 至 9mx 跨进程续跑和中间态追加

[9mu](reports/9mu/README.md) 的远场位移不能直接用于近场，
[9mv](reports/9mv/README.md) 达到两种转换结果，实测间距仍超差。
[9mw](reports/9mw/README.md) 在目标附近复算一步后解决 #361，
216 段运行和 912 条记录通过，12 个近距初态转到第二个产物，
12 个远距初态保留中间态。[9mx](reports/9mx/README.md) 保存
48 组中间态追加、264 个原生和 264 个原版格式切点，48 次导入和
96 次返回均通过。两个新增分支均未实际触发，保留为追加兼容性对照。
9mg 复核 347749 已核对 215 项及 361 张表。

### 9my 至 9ng 同一催化位点和跨版本对照

[9my](reports/9my/README.md) 支持一个催化位点按底物状态选择不同反应。
[9mz](reports/9mz/README.md) 的 36 次导入及 36 次返回不一致留在
#362、#363。[9na](reports/9na/README.md) 保留同一对位点上一次的接触后，
72 次导入和 144 次返回一致，原版和 Rust 均未到达第三产物。
[9nb](reports/9nb/README.md) 保留 #364 的阶段歧义，分步恢复通过。

[9nc](reports/9nc/README.md) 记录 #365、#366 的不同速率原始结果。
[9nd](reports/9nd/README.md) 引入 v50，并保留 #368 的首次失败。
[9ne](reports/9ne/README.md) 的 `d2ab6ba9` 通过 30 项定向、865 项串行和
753 项功能测试。48 次原生续跑、48 次原版导入和 48 次自导入通过。
独立原版轨迹与返回 36/48 一致，12 条三步路径的负存活值见
[#369](reports/9ng/README.md)。隔离修改的 24 组诊断结果和 240 份
随机状态一致。原版结论保留。

[9nf](reports/9nf/README.md) 定位 #367。第七轮的 347896 和
347960 分别复核 331 和 383 项。565 张表中两张有变化，每张涉及
7 个初态的 8 个存档摘要。修正前后相邻提交的 32 行表分别与 9lf、
9mg 一致，98 个切点均保留原有载体。16 项预期非零退出已核实。

### 9mg 第七轮完整结果

12 月 25 日 04:51 CST 完成。固定 `d42e60319858fe862514b603d11011e2bf38fb80`，
[433 项](reports/9mg/README.md) 全部符合计划退出状态，417 项为零、16 项为非零。
严格审查 348010、Git 重放 348011 均返回 1。633 张表中 614 张逐字节一致，
17 张按预设排除项一致，2 张保留 #367 的原始差异。另有 #370 的隔室测试数
从 12 到 13，[原 12 项均保留](reports/9mg/selection.tsv)。#371 在
`864351bf` 修正，按实际提交的模式定位审查任务。
[106 条 P0–P11 记录](reports/9mg/priorities.tsv)已核对。230/231 个区间通过，
保留 #208 原判定。双节点四进程强扩展中每进程一线程时，刚体和反应分别加速
2.2387 和 2.6051 倍。#101 继续。

### 9nh 与 9ni 两次停用及恢复

04:54 CST，`d2ab6ba9` 的 [347992 和 347993](reports/9nh/README.md)
通过 384 段及 2,160 帧，第二步重分区后第三次转换一致。
[348009](reports/9ni/README.md) 的 18 个串行起点都在第三步到达 R。
原生和串行各 126 次续跑、18 次原版导入及 36 次交回原版均一致。
保持 #369 的未编辑异速结果。下一项为同一位点连续转换的 P11 分布比较。

### 9nj 至 9no 同位点连续转换的 P11 对照

[348012](reports/9nj/README.md) 在三个布局对 16,384 组初态逐个核对，
[348018](reports/9nl/README.md) 复用相同分区样本，仅更换串行比较方式。
两组各通过 14 个区间，共用样本只计一次。到 R 的默认串行和分区样本只有
4 和 13 个。348013 复核 9lw 的 10 项，348014 和 348015 分别通过
865 和 753 项。[9nk](reports/9nk/README.md) 保留 #372 及原始的 127/128。
[348019](reports/9nm/README.md) 核对 209 个指定起点，兼容模式与 C++
逐帧一致。#373 的 65 处分歧在 [348026](reports/9no/README.md) 双向切换
扫掠后全部复现，保留两种模式。

### 9nn 至 9ns 转换后结合及混合位移计数

[9nn](reports/9nn/README.md) 允许同一接头按膜位点的当前状态选择不同结合规则。
保留 #374、#375 的原始编译记录和 [9np](reports/9np/README.md) 的初态问题 #377。
[9nq](reports/9nq/README.md) 调整两处起始间距。
[9nr](reports/9nr/README.md) 的 `ae2e2cc3` 通过 34 项定向、869 项串行、
757 项功能测试。162 个初态原生及 Rust 串行回读全部一致，108 个中高速起点
与原版完全一致。慢速组原版 20 个轨迹一致，39 份可导入，其中 20 份续跑一致。
[9ns](reports/9ns/README.md) 复核 #378 的 20 份文件共 35 次混合位移拒绝，
全部保留。临时修改原版朝向后 #376 的 15 次倾斜消失，36 份慢速轨迹一致。
保留 #379 的 18 次游离接触间距冲突。未修改原版。

### 9nt 至 9nw 转换后释放及已结合复合体迁移

12 月 25 日 05:38 CST，[348043](reports/9nt/README.md) 通过 35 项定向，
348047 和 348048 在 `0805511e` 通过 870 项串行、758 项功能测试。
[9nu](reports/9nu/README.md) 保留 348045 的 #380，348049 核对
18 组释放和 10 组游离对照。204 帧、原生和串行各 168 次恢复、
28 次原版导入以及 48 次交回原版均一致。

[9nv](reports/9nv/README.md) 保留 #381 的 348050 和 #382 的 348052。
348056 的 60 段、210 帧验证不同起点的分区续跑。348057 重放 9nh 的
192 段、1,080 帧原始记录。[348059](reports/9nw/README.md) 通过 26 段、
102 帧和原始分片核对。两种声明次序均在第二步跨进程结合，第三步整对从
进程 2 到 3，再由两进程各两线程续跑，第四步释放。保留 #101 其他条件。

### 9oa 第八轮准备

12 月 25 日 05:39 CST，候选版本 `8478e0bc92ed63c8eeab7893687a41dbd0fb3c45`。
[468 项](reports/9oa/plan.tsv)、[712 张表及比较规则](reports/9oa/protocol.md)
已登记。保留 16 项预期非零退出及 #208。新增 35 项和 79 张表。
[348064](reports/9oa/reviews/348064.log.txt) 准备通过。
[348065](reports/9oa/reviews/348065.log.txt) 重放第七轮，按原判定返回 1，
只有 #367 的两张表及 #370 的一项测试计数变化。跟踪[提交](reports/9oa/queue.tsv)、
[回执](reports/9oa/receipts.tsv)和[审查](reports/9oa/reviews/queue.tsv)。

### 9oa 首批结果和 #383

首批 [348104](reports/9oa/reviews/348104.log.txt) 核对已结束的 20 个作业和
39 张表。348110、348134 在临时插入轨迹输出时仍查找 v51 之前的计数语句，
见 [#383](https://github.com/LifeWorks/GROOVE/issues/383)。
[348155](reports/9oa/queue.tsv) 保留 `8478e0bc` 和父作业 348075，
使用 `cde0d039` 的观察脚本，12 组轨迹、随机数状态和
[102 条记录](reports/9ko/review/trace.tsv)全部一致。348156 复核脚本
摘要与父作业约束的回归测试。两次中断不计入 468 项有效作业。

### 9nx 至 9oc 隔室追加

[9nx](reports/9nx/README.md) 在 `06c6a677` 支持续跑时追加同侧常驻组分和
新的穿越对。348070 通过 15 个测试，348071 和 348072 分别通过 872 和
760 项，三组有重叠。[348085](reports/9ny/README.md) 和
[348117](reports/9ob/README.md) 各 48 个起点，合计 768 次原生、768 次
串行重读、48 次原版导入和 192 次返回均一致。新通道观察到 14 次向外和
3 次向内穿越。原版含常驻组分的新起点仍保留 #335。

[348103](reports/9nz/README.md) 和 [348129](reports/9oc/README.md)
各 72 段、216 帧，均含共同端点。每组 162 项跨进程比对一致。
前者新增通道没有穿越，后者同时从两侧出发，新增通道向外 10 次，
向内 2 次。第三步关闭后均无新增穿越。以上结果在第八轮冻结后单列。

### 9oe 至 9oh 新常驻粒子的结合与解离

[348181](reports/9oe/README.md) 暴露测试脚本对首个样本的假设 #384。
[348186](reports/9of/README.md) 保持 `06c6a677`，两类新增产物各形成
12 条键，另 12 个原始位置对照不结合。120 次原生重启、120 次串行重读、
72 次原版返回一致。保留、释放及恢复穿越三条路径分别核对。

[348210](reports/9og/README.md) 的多进程初始观测表触发独立的
[#385](https://github.com/LifeWorks/GROOVE/issues/385)。`f80e0e5e`
允许合并只有表头的起点和拼接首个实测样本。
[348222](reports/9oh/README.md) 通过 72 段和 192 项比对。12 条键包含
1 条跨分区的 DJ，全部在混合模式中保持至第三步，第四步释放。
348224、348226 分别通过 873 和 761 项，范围重叠。
第八轮第三次审查 [348241](reports/9oa/reviews/348241.log.txt)
覆盖 140 个已结束作业和 246 张表，结果符合预期。

### 9oi 至 9ok 跨语言随机平移

[9oi](reports/9oi/README.md) 在 `d5d933da` 引入每个分区独立的随机流，
348253、348254 分别通过 874 和 762 项。两组测试有重叠。
[348290](reports/9oj/README.md) 通过两、三、四分区的 21 次启动，
全程 Rust 路径合计 468 次复合体迁移，其中二聚体 7 次。
[348307](reports/9ok/README.md) 只保留二聚体，6 次迁移、96 个空闲
分区步。每组 1,890 次比对一致，包含双向重新启动进程。
使用原版平移和随机抽样函数，仍需另测旋转、反应和原版进程存档。
第八轮 [348291](reports/9oa/reviews/348291.log.txt) 审查 187 个结果，
343 张表符合预期。

### 9ol 至 9om 显式膜混合初态

[9ol](reports/9ol/README.md) 在 `f82fa876` 按初始声明顺序追踪粒子。
348332 的 39 项、348334 的 878 项及 348336 的 766 项通过，范围有重叠。
[9om](reports/9om/README.md) 对 72 个起点分别在第一步暂停或降速再恢复。
每组 18 个 U 转为 P，36 个 P 转为 Q，18 个 Q 保持不变。两组合计
576 次原生续跑、576 次串行回读、144 次原版导入及 288 次返回原版一致。
[348344](reports/9oa/reviews/348344.log.txt) 审查 9oa 的 227 个已结束作业，
383 张表符合预期。另行跟踪 348367 的确定性工作线程和 348376、348378 的分区试验。

### 9on 至 9oo 显式膜初态并行续跑

[348367](reports/9on/README.md) 对 48 个起点切换工作线程和 MPI 布局，
864 段中有 528 组完整目录一致，48 份直接和分段最终存档一致。
[348376 和 348378](reports/9oo/README.md) 在相同的 24 个起点分别暂停
和降速。每组 216 段、912 帧、72 对等价路径全部一致。每组记录的
417 次迁移覆盖所有运行段及其他粒子，时间段有重复。
[348396](reports/9oa/reviews/348396.log.txt) 的第六次回归审查通过，
271 个已结束作业有 3 个预期非零退出，427 张表无新增差异。

### 9op 至 9oq 初始状态和产物的声明顺序

[9op](reports/9op/README.md) 在 `b67fa0f2` 允许首个声明状态作为反应产物，
包括中间态和终态，同时保留有环路径的拒绝判定。
348412 通过 41 项，348414 串行 880 项，348416 功能 768 项，范围有重叠。
[348419 和 348421](reports/9oq/README.md) 将同一批 27 个起点与六种
模板声明顺序、两种修改交叉。324 次原版导入和 648 次返回一致，
全部 3,240 个时间点的状态计数及标签与 9om 相符。
第八轮 [348439](reports/9oa/reviews/348439.log.txt) 核对 319 个作业，
12 个预期非零退出，489 张表无新增差异。

### 9or 至 9ot 刚体旋转与跨语言续跑

[9or](reports/9or/README.md) 在 `2f4567e4` 增加按原版成员次序重算质心的
刚体旋转。348464 串行 881 项、348466 功能 769 项通过，范围有重叠。
[348479](reports/9os/README.md) 的 62 个复合体有 418 次迁移，二聚体 6 次。
[348490](reports/9ot/README.md) 仅保留一个二聚体，6 次迁移及 96 个空闲
分区步。两组各 1,890 次主副本及随机流比对一致，48 次推进均有转向，
二聚体长度最大漂移小于 9e-13 nm。原版负责试算位姿，分区归属由 Rust 更新。
[348500](reports/9oa/reviews/348500.log.txt) 核对 355 个作业、544 张表，
12 个预期非零退出，无新增差异。

### 9oa 第八轮同版回归和 9ow 存档复核

12 月 25 日 06:58 CST，[第八轮](reports/9oa/README.md) 在 `8478e0bc`
完成 468 项，含 16 项预期非零和另计的 2 次 #383 观测中断。
[严格汇总](reports/9oa/reviews/348612.log.txt) 和
[Git 重放](reports/9oa/reviews/348613.log.txt) 均退出 1。
712 张表中 694 张直接一致，17 张按预定规则一致，1 张变化。
[9ow](reports/9ow/README.md) 对比五次运行，#359 仅改变 432 份原生和
48 份串行存档，中心坐标最大差约 1.10 × 10⁻¹⁰ nm，其余 7,680 个
文件相同。区间通过 258/259，独立端点通过 244/245，保留 #208。
[P0–P11 索引](reports/9oa/priorities.tsv) 共 144 条。两节点四进程
反应组单线程中位数 703.121 ms，最大 5,401.927 ms，保留全部计时。

### 9ou 至 9oy 原版单进程记录和两次状态试验

[348523](reports/9ou/README.md) 保存 24 对原版记录和 GSL 文件。
#386 是原版时间传递问题，#388 的 18 个原版返回无样本，
#387 的 6 个 Rust 命令误带双体参数。保留三项原始证据。
[348549](reports/9ov/README.md) 在 `2f4567e4` 读入 22 个可用断点，
原生、串行回读各 22/22。与原版 MPI 对比，原速计数 66/66，
加速 14/66，20 次有推进的末态随机流均不同。
[348598](reports/9ox/README.md) 对应 #389，原版每步先后两次尝试，
加速首步 27 加 25 次，12 步累计 391 加 281 次。单次试验对照
在 22 个时间点与 Rust 计数和随机流一致。
[348614](reports/9oy/README.md) 的 308 个确定性片段含 220 个工作进程
对照，全部 13 个文件一致，88 个二次续跑的终态和随机流一致。
下一步在独立随机流模式导入相同起点并验证分区续跑。

### 9oz 和 9pc 从串行断点进入独立分区

`de7a4dcc` 新增 `Dynamics::from_simulation` 和 `--import-native`，
也可用 `--import-cpp` 读取无连接、定数量的独立单站点。显式指定新种子，
保留原步数、位置、内部状态和累计计数。已有分区用清单续跑。
[348616–348618](reports/9oz/README.md) 的 56、885 和 773 项均通过，
空间作业的 93 行与第八轮相同。保留 [#390](reports/9pb/README.md)
漏打包的 348619。修正驱动 `b913a9f7` 后 [348620](reports/9pc/README.md)
通过 22 个原版起点、176 个片段、846 帧和 66 次清单恢复。
1,282 次归属变化包含重分区的影响。独立种子 53 在全部 20 个有后续
步骤的起点改变下一帧。继续核对累计标签和非固定种群。

### 9pd 和 9pe 显式膜由不同起点进入同一终态

`0e3a7106` 用起始状态与当前状态确定前驱，按实际经过的有向边分配
标签。保留 v44 及现有概率记录。[348622–348624](reports/9pd/README.md)
通过 45、889 和 777 项。驱动 `9583ee10` 的
[348626 和 348627](reports/9pe/README.md) 各跑 90 个起点，
含 45 个双通道同时转变和 9 个起点已在终态的对照。合计 1,800 行状态、
720 次原生和 720 次串行回读、180 次原版导入、360 次原版返回均一致。
同一起点到同一状态存在多条路径及循环图仍需单独处理。

### 9pf 和 9pg 汇合路径的确定性和分区续跑

[348628](reports/9pf/README.md) 运行 1,080 个片段，660 对目录和
60 次直接与分段终态一致。[348629、348630](reports/9pg/README.md)
每组 30 个起点、270 个片段、1,140 帧、534 次迁移，90 组等价布局一致。
两组各有 U→P 和 Q→P 各 21 次、3 个初态已在终点的对照。按粒子初态
复算每帧的累计观测量，独立、共享和未命名通道均符合。版本 `0e3a7106`，
驱动 `00084ed8`。

### 9ph 至 9pk 可增减的点粒子从串行转到空间分区

[9ph](reports/9ph/README.md) 的 `6b417b2c` 保留原生和 RX1 的粒子编号、下一编号和命名累计量。
348631–348633 通过空间 59 项、串行 892 项及发布构建 780 项，测试有重叠。
[348635](reports/9pi/README.md) 和 [348636](reports/9pj/README.md) 分别记录 #391 的 RX1 校验值解析和 #392 的起点清单判据。
[348637](reports/9pk/README.md) 使用 `a53cf32b`，36 个起点、180 段、876 帧通过，72 个续跑与对应连续轨迹一致。单份直接轨迹共生成 334 个、移除 369 个。每个起点显式指定新的分区随机种子。

### 9pa 第九轮同版回归准备

固定 `c8784b2a`，保留 468 项，加入 27 项及 72 张表。
[348642](reports/9pa/reviews/348642.log.txt) 通过 495 项及 784 张表的准备检查。
[348643](reports/9pa/reviews/348643.log.txt) 重放第八轮返回 1，仅 `9lt_plane_multi` 变化。
第九轮按 [9ow](reports/9ow/README.md) 单独确认的 #359 结果比较。保留第八轮原判和 #208。

### 9pl 和 9pm 从串行点二聚体进入空间分区

`8fed8b69` 按小编号归属整个二聚体，保留上一轮游离接触的距离、权重和原通道。
[348645–348647](reports/9pl/README.md) 在 #393 的同一测试断言失败。
测试修正版本 `ce616c25` 的 [348648–348650](reports/9pm/README.md) 通过空间 61 项、串行 895 项和发布版 782 项，范围重叠。八个原始检查点经过原生转换及四进程转两进程续跑，另核对了带状态二聚体的解离。

### 9pn 原始二聚体和游离接触的实机分区

[348652](reports/9pn/README.md) 使用 `ce616c25` 与 `adaca60a`。
19 份原始检查点含 21 个二聚体、4 条游离接触。两个新种子共 266 段、1,578 帧、1,350 次分区保存通过，76 次清单续跑与相应区段一致。
只计各起点和种子的一份直跑，326 帧中新增 122 个键、解离 146 个，42 个初始键最后剩 18 个。

### 9po 至 9pr 多次接触和从原生存档切换到空间分区

[9po](reports/9po/README.md) 的 348697 在第 56 个起点发现
[#395](https://github.com/LifeWorks/GROOVE/issues/395)。同一步先前已转换的两端仍是自由粒子。
`fc3539e3` 保留第一次转换，对第二次重新核对邻近粒子。
[9pq](reports/9pq/README.md) 的 348756、348757 通过 897 项串行和 783 项发布版测试，含三种种子共 72 次逐步恢复，范围重叠。
[9pr](reports/9pr/README.md) 的 348758、348760、348762 完成 153 个起点、918 段、4,998 帧次和 1,479 份分区保存。
9po 中已完成的九张整表或前缀均相同。原失败点 A1 到 B5 的间距已从 0.82267 nm 改为 1.06195 nm。

逐帧核对键表发现 [#396](https://github.com/LifeWorks/GROOVE/issues/396)。各布局均保留了 34 条解离和 184 条粒子增减场景的已结合伙伴记录。
保留 [218 条原记录](reports/9pr/bound.tsv)，按 [9ps](reports/9ps/protocol.md) 复核。

### 9pp 和第九轮第四次复核

[9pp](reports/9pp/README.md) 定位 [#394](https://github.com/LifeWorks/GROOVE/issues/394) 为 `9lh_directions` 新增两项隔室测试。旧的 13 项都保留了。
348850 以 `fed57c94` 复核 152 个已完成作业、273 张表，只有 348678 的 15 对 13 仍与原计划不同。下一轮先按固定候选的测试名称核实计划。

### 9ps 至 9pv 投票后清理游离接触记录

`ed665a8f` 按移动前的位置，在首次试移动的邻居消息中携带双方已确认的粒子编号。
[9ps](reports/9ps/README.md) 的 348838、348840、348842 通过空间 61 项、串行 899 项和发布版 783 项，范围重叠。
[9pt](reports/9pt/README.md) 的 348846–348848 核对 918 段，从 561 行保存结果的 64 行中仅移除原定 218 条记录。3,627 条有效接触和 44 个来源标记完全保留。轨迹、计数和所有 1,173 行状态不变。
[9pu](reports/9pu/README.md) 的 348849 对 19 个 C++ 起点重跑，三表一致。

[9pv](reports/9pv/README.md) 的 348892 逐进程核对 10,098 步。邻居轮次减少 5,346，消息减少 134，负载增加 28,412 字节（0.279%）。只比较通信量。348899 第五次复核第九轮已完成的 198 项、357 张表，仍只见 #394。

### 9pw 至 9pz 显式膜状态回到原点

`38b0d8aa` 支持单个独立有向环。按起始状态计算最短路径，再按每个粒子的剩余步数限制整圈数，独立、共享和无标签的计数同时核对。v44 格式不变。
[9pw](reports/9pw/README.md) 的 348934、348936、348938 通过显式膜 48 项、串行 904 项和发布版 786 项，范围重叠。含 4,900 组逐项枚举。
[9px](reports/9px/README.md) 的 348947、348948 对 72 个起点核对 720 步，144 次原版导入和 144 次返回全部一致。48 次回到初态，24 组随后再次正向转换。
[9py](reports/9py/README.md) 的 348961、348963 通过 216 段、912 帧和 72 对分区对照。[9pz](reports/9pz/README.md) 的 348966 通过 648 段、396 对目录，另与 9px 核对 180 份文件。
第九轮 348989 复核 274 个已完成作业、433 张表，保留 3 个预定非零退出及 #394。

### 9qb 至 9qf 同一起点的直接和间接转换

[9qb](reports/9qb/README.md) 的 `1fcebf63` 通过 19,208 组双路径计数枚举。349020、349022、349024 分别通过 48、905、786 项，范围有重叠。
[9qc](reports/9qc/README.md) 的 `1a701dc0` 支持同一起点的两条路径汇合，核对已用步数、共享标签和旧接触的来源。349056、349058、349060 的同一条新测试失败，已记 [#397](https://github.com/LifeWorks/GROOVE/issues/397)。
[9qd](reports/9qd/README.md) 的 349083 用两套程序核对 72 帧。同一放置新增零速率通道后，第二催化位点到目标的距离从 1.00548 变到 1.63865 nm，第二步都保持中间态。保留原始断言的失败记录。[9qe](reports/9qe/README.md) 的 `7f318bd4` 同时测试原有放置和三通道模型第一步校准后的放置，349095、349097、349099 分别通过 52、909、790 项。
[9qf](reports/9qf/README.md) 的 349113、349114 复核 144 个起点的 1,440 帧。72 次直达，24 次经两步到达，48 次因底面约束调整了放置并保持中间态。两种存档各核对 576 次，原版导入、返回各 288 次。

9pa 的 349031、349084、349139 依次覆盖 313、349、400 个已完成作业，表数 481、537、641，仅 #394 的测试数不同。349072 在导入阶段超时，保留 [#247 记录](reports/9pa/attempts/349072.log.txt)，349085 在原版次、原输入下重跑成功。

### 9qg 显式膜双路径分区续跑

[9qg](reports/9qg/README.md) 的 349136、349137 通过 432 段，1,824 帧，144 对等价布局。24 个起点一步直达，另外 24 个在恢复活性后第二步到达。保留中间速率时，后者均保持中间态。

### 9qh 至 9qj 双路径确定性与统计验证

[9qh](reports/9qh/README.md) 的 349138 在 72 个起点运行 1,296 段，792 对完整目录一致，另与 9qf 独立对照 360 份文件。`1c8e468d` 的 [9qi](reports/9qi/README.md) 由 349178 比较 16,384 对种子。单进程、双进程各两线程和四进程换网格的逐种子记录一致。17 项预设区间均达标。到第十步，串行和分区直达比例 23.93% 和 24.39%，经中间态到达为 5.15% 和 5.39%。[9qj](reports/9qj/README.md) 的 349186 对照前 128 条原版历史，包括 30 条直达和 9 条经中间态到达，1,280 个随机状态、原版导入和返回都一致。

### 9pa 第九轮同版回归结果

12 月 25 日 08:59 CST，`c8784b2a` 的 [495 个生产作业](reports/9pa/README.md)均按预期结束，479 个退出 0，16 个预期非零。349187、349231 先后检查 446、487 个完结作业。349236 严格汇总和 349237 归档重放均退出 1，仅 #394 的 `9lh_directions` 测试数由 13 变 15。767 张表直接一致，17 张按计划排除计时、放置字段后一致。349072 的三行结果和表头与 349085 的前缀一致。
[复核回执](reports/9pa/reviews/receipts.tsv)保留两次最终判定及可用中间记录。前七次分段复核的 PBS 历史已过期，另存[派发时间和程序日志](reports/9pa/reviews/log_only.tsv)。全部生产回执可用。
[P0–P11](reports/9pa/priorities.tsv) 共 184 条，259 个区间通过 258 个，其中 14 个为同样本更换串行对照，保留 #208。四进程强扩展每进程单线程时，刚体和反应模型加速比为 2.1395、2.5372。条件分区将峰值从 512 降到 128，平均步时从 82.414 降到 36.687 ms。

### 9qk 至 9qn 串行刚体转入分区

[9qk](reports/9qk/README.md) 的 `a81e8fc7` 修复 [#398](https://github.com/LifeWorks/GROOVE/issues/398)。七类启动不一致均能在发送组分前共同退出。349228、349229、349230 通过 62、910、791 项。
[9ql](reports/9ql/README.md) 的 `5ab12e5b` 支持以新种子从原生和串行文本刚体存档进入独立分区。349232、349233、349234 通过 64、912、793 项，范围有重叠。
[9qm](reports/9qm/README.md) 的 349239 核对 7 个模型、14 对切点、84 段和 644 帧。同格式的布局与续跑结果一致。14 对跨格式位姿和其中 10 对复合体 JSON 有差异。[9qn](reports/9qn/README.md) 的 349242 核对 56 份原始记录，84 个差异分量都能以绝对坐标加减复现。289 行的状态、伙伴和成员身份一致，绝对位点最大差值约 1.78 × 10⁻¹⁵ nm。

### 9qo 至 9qr 原版起点、追加与变速

[349245](reports/9qo/README.md) 恢复 128 个种子的 256 个原版切点。[349249](reports/9qp/README.md) 的 48 个起点覆盖四种反应历史，144 段共 1,104 帧全部通过。同一切点的首帧与原版对照，后续采用独立分区随机流。
[9qq](reports/9qq/README.md) 的 `a9b99782` 将剩余的刚体追加和变速交给新分区处理。349255、349256、349259 遇到测试通信版本不匹配，已记 [#399](https://github.com/LifeWorks/GROOVE/issues/399)。`bddea2cb` 的 349262、349263、349264 通过 66、914、795 项，测试范围重叠。
[349266](reports/9qr/README.md) 在盒中和球内验证 16 个起点，80 段共 520 帧和 128 份存档。同格式直接导入和分区存档续跑一致。跨格式 8 对位姿文本及其中 6 对复合体 JSON 有差异。

### 9qs、9qt 增减与隔室起点

[9qs](reports/9qs/README.md) 的 349275 在读取空种群 v44 时漏读两个结合计数，已记 [#400](https://github.com/LifeWorks/GROOVE/issues/400)。驱动 `9e8ae075` 的 349278 通过 160 段、960 帧和 840 份存档。20 个切点中 12 个保留已删除编号，4 个为空。单进程原生续跑共生成 296 个、删除 174 个。
[9qt](reports/9qt/README.md) 的 349279 通过 108 段和 768 帧。关闭两个通道后没有穿越。再开放的单进程原生续跑共 13 次穿越、8 次解离。跨格式保留位姿文本与部分复合体 JSON 的差异。

### 9qa 第十轮同版预检

[候选 `7819e46c`](reports/9qa/protocol.md) 冻结 517 个作业、835 张表和 16 个预期非零退出。349280、349281 的 [21 组测试名称](reports/9qa/inventory/selected.tsv) 均与计划匹配。349282 预检通过。349283 重放上一轮仍只出现 #394。

### 9qu 至 9qv 单点模型从早期版本追加

`fb7202e1f786ad436d5b5877c1b5225c9eca277d` 在分区前识别写出时的速率和已有批次，保留随机生成后实际分配的编号。
349285–349287 的 67、915、796 项通过，测试范围有重叠。
349288、349289 的[盒内和球内对照](reports/9qv/README.md)逐帧通过，
共 220 段、1,448 帧、1,272 条存档记录。按每个起点只计一条直接路径，
核对了 984 个新增粒子、298 次重试和 22 条带来源的相遇记录。
接触变状态和停用通道的起点目前只在原生文件上做了这组验证。

### 9qw 至 9qz 点接触变状态的双向文本续跑

[9qw](reports/9qw/README.md) 从五种原版和修正对照恢复 1,600 对输入。
`af816b35f430dcfda50fc3203a0f28ded2f001aa` 的 349340、349341 分别通过 916、797 项，范围有重叠。
[349360](reports/9qy/README.md) 严格退出 1。Rust 自续跑 1,600/1,600，
外部存档 1,597/1,600，拒绝的三例均为原版盒内间距 1.963509 nm 小于半径 2 nm 的
自由粒子，[#402](https://github.com/LifeWorks/GROOVE/issues/402) 已登记。
[349380](reports/9qz/README.md) 的 1,440 次 C++ 自续跑与 1,440 次读取 Rust 均完成。
修正对照双向各 3,600 帧的状态、标签、随机流一致，原版双向分别有 53、40 帧状态不同。
9qa 前三次复核至 46 项，349357、349358 按 #401 更正计数后通过，继续保留两张通信表的差异。

### 9rb 至 9re 接触变速与 9qa 第五次复核

[9rb](reports/9rb/README.md) 的 `f001776c` 新增 PC1。立即存档也能恢复上次接触的速率版本和通道。
349422 空间分区 67 项、349425 串行 917 项、349426 发布构建 798 项通过，各组有重叠。
[9re](reports/9re/README.md) 与 9qy、9qz 的 4,480 行完全一致。349460 因 #402 保留退出 1，349461 退出 0。
[9rc](reports/9rc/README.md) 的 349443 复核 608 个步骤的 1,592 份分区，盒内 1,956 和球内 3,615 条旧记录的伙伴均已结合。保留两张原始差异表。
349471 复核 122 项、211 张表，共 10 项 11 张差异表。349454、349463 在 n099 启动失败，见 [#403](https://github.com/LifeWorks/GROOVE/issues/403)。349466、349469 为同版补跑。349470 校验缺少作业目录时的 PBS 证据和异常回执。

### 9rd 及 9rf 至 9rl 变速、混合声明和同版证据

- [9rd](reports/9rd/README.md) 的 349502 复核五张通信差异表。反应分区每进程累计增加合计 231,984 字节，分片输出增加 144 字节。新启动 109 个进程各多两次全收集、少两次广播，续跑 15 个进程各类次数不变。保留 #401 原始失败。
- [9rf](reports/9rf/README.md) 记录 349507 的前 112 行和 349529 的全部 1,152 行。1,150 组继续到第十步，2 组重新启用逆反应时相距 1.963509 nm，原生和串行均拒绝，见 [#404](https://github.com/LifeWorks/GROOVE/issues/404)。
- [9rg](reports/9rg/README.md) 的 349538 采集八种混合声明的 640 对文本和 GSL。
  [9rh](reports/9rh/README.md) 的 `4be62d05` 分开处理正反向编号、结合产物及共享标签，349569、349572 和 349591 通过 67、918 和 799 项，范围有重叠。
  [9ri](reports/9ri/README.md) 的 349577 保留退出 1。632 份 Rust 回读一致，628 份原版成功导入。
- [9rj](reports/9rj/README.md) 核实 n097 的 21 个系统挂起，每个均无输出，取消后逐项补跑。349689、349781 验证了 [#407](https://github.com/LifeWorks/GROOVE/issues/407) 的前后回执和已登记选择。第九次 9qa 复核 350071 到 211 项、346 张表。
- [9rk](reports/9rk/README.md) 的 349760 区分 [#405](https://github.com/LifeWorks/GROOVE/issues/405) 跨产物排列和 [#408](https://github.com/LifeWorks/GROOVE/issues/408) 球内坐标。每个时长 9 份存档的键顺序不同，1 份坐标差一个浮点刻度。[9rl](reports/9rl/README.md) 的 `13c615e0` 使用 PB1 和按需科学计数法，349898 共 320 组全部精确恢复，349908 串行 920 项、349916 发布 800 项通过。

### 9rm 至 9rn 再现混合声明和原版回读

- [350091](reports/9rm/README.md) 用 `a6551356` 复跑 640 份。Rust 自续跑全部一致，634 份原版读入后两种续跑都保留最终状态。#406 的 6 份现在能独立核对前态转换和结合历史。严格作业仍退出 1，[另 6 份原版](reports/9rm/refused.tsv) 的 A 与产物态 B 间距均小于 2 nm，见 #402。
- 350097 空间 67、350112 串行 921、350120 发布版 801 项通过，覆盖有交集。
- [350361](reports/9rn/README.md) 完成原版读取 1,722 次。经 Rust 即时转写的 570 份共 2,840 帧与原版自续跑一致。独立 Rust 交回原版的 576 份共 2,880 帧中，状态和标签各 2,654 帧一致，位置 1,840 帧，关联数 2,667 帧，GSL 1,857 帧。保留 #126、#130、#131 和严格差异。

### 9ro 至 9rt 进程启动、检查点差异和混合自由转换

- [350406 和 350409](reports/9ro/README.md) 与 348878 的 704 行完全一致。不同主机上均成功，无法据此确定 #246 的原因。9qa 仍使用原命令。
- [350895](reports/9rp/README.md) 比较 350614 的 394 张表，362 张符合原规则。5 张通信表见 9rd。另 27 张共 4,332 行，1,328 行变化。1,901 个计数全部减少，142 个摘要变化。首次提交 350839 未给出有效驱动版本，计算前退出。
- [350883](reports/9rq/README.md) 生成 8 种顺序、640 份原版存档。`7c2884cf` 修正 [#409](https://github.com/LifeWorks/GROOVE/issues/409) 的产物位点方向。[351150](reports/9rr/README.md) 自续跑全过，原版仍有 640 份反应表格式不符。351152 与 9rm 完全一致。
- [351231](reports/9rs/README.md) 在 `c0ff7d2f` 修正 [#410](https://github.com/LifeWorks/GROOVE/issues/410) 后仅剩 [17 份 #402 重叠](reports/9rs/refused.tsv)。623 份读入和续跑一致。两版各通过 922 项串行、802 项发布版，另有 351101 空间 67 项，覆盖重叠。
- [351378](reports/9rt/README.md) 原版读取 1,711 次，559 次即时转写共 2,781 帧全部一致。独立运行交回原版的 2,880 帧中，状态 2,314、位置 1,156、标签 2,275、关联数 2,612、GSL 1,185 帧一致。

### 9ru 至 9sa 共享观测量和并行历史

[351461](reports/9ru/README.md) 和 [4 个后续作业](reports/9rv/README.md)
逐条还原 29 张表的 1,540 行变化。12,492 步、每版 30,905 个进程文件中，
原有的 15,206 条记录对应邻居已经成键，其中 6,056 条跨分区。位姿、归属、
状态和复合体未变。第十轮的 [352492](reports/9qa/reviews/queue.tsv)
覆盖 444 项、719 张表。另 5 张通信表见 [9rd](reports/9rd/README.md)。
[9rz](reports/9rz/README.md) 的独立对照与 craven 重试及历史参考的
10 张表共 4,512 行逐字节一致。#246 的中断仍保留。

[351811](reports/9rw/README.md) 确认共享标签的原版起始值。
[9rx](reports/9rx/README.md) 保留 351966 的 #411 和修正后的 352021。
`c51f70f9` 的 [9ry](reports/9ry/README.md) 通过串行 924 项、发布 804 项，
范围有重叠。352191 的 640 个 Rust 存档精确续跑。原版 392 个可恢复，
其余 240 个没有唯一拆分，另 8 个重叠。9 个同时重叠的样本计入前者。
[352472](reports/9sa/README.md) 的 1,504 次原版读取中，352 个即时改写
与原版自己的续跑在 1,740 帧都一致。独立运行仍有 #126、#130、#131 的差异。

### 第十轮 9qa 和第十一轮 9ra

第十轮 `7819e46c` 的 [517 个作业](reports/9qa/README.md) 退出符合计划，
501 个成功、16 个预期非零。另有 111 次中断或更正记录。353625 严格比较和
353702 Git 重放都返回 1。835 张表中 789 张完全一致，12 张按原排除项
一致，34 张变化涉及 33 项判定。变化均可由 [9sb](reports/9sb/README.md)
的原始文件与摘要复核。P0–P11 共 226 项分配，统计区间通过 275/276，
按独立样本计 261/262，仍保留 #208。四进程刚体单线程强扩展为 0.2989 倍，
点反应为 1.7909 倍，时间波动大，保留原始分布。

第十一轮 [9ra](reports/9ra/protocol.md) 固定 `fb8cc61c`，529 项、850 张表，
21 个预期非零。352731 和 352735 核对 21 组实际测试名，353741 通过，
353750 复现 9qa 历史结果。首项 353799，后续见 [提交记录](reports/9ra/queue.tsv)。

### 9sc 至 9sf 两次变速与反应编号

[#412](https://github.com/LifeWorks/GROOVE/issues/412) 于 `a434f77b` 修复。
[9sc](reports/9sc/README.md) 的 353201 串行 925 项、353202 发布 805 项、
353200 空间 67 项通过，有重叠。旧版 570 例出现声明重排。保留 #413 的
初次诊断及 [9se 修正](reports/9se/README.md) 和 #414 原始跨步判定。
[353421](reports/9sf/README.md) 在同一步核对完整模板，918 例变速、恢复及
最终续跑通过，原版 96 例计数多解、10 例重叠单列。两次延迟均计入行数。
[9sd](reports/9sd/README.md) 的盒内、球内 220 段与旧参考逐字节一致。
下一项是点模型分区转移统计和携带共享标签的原点续跑。

### 9sg 至 9sj 分区计时与平面存档

- [9sg](reports/9sg/README.md) 的 `5e3b5e99` 通过 926 项串行、806 项发布和 68 项分区测试，选集重叠。跨进程投票携带高编号一端的计时，成键和解离按反应顺序记账。NRDM7 支持原生或文本起点、变速及重新分区。354558、354560 在 MPI 计时层失败，保留 [#416](https://github.com/LifeWorks/GROOVE/issues/416) 记录。`b51bae39` 修正后，354702、354712 遇到既有 #384 的第零步观测定义。[9sj](reports/9sj/protocol.md) 正按实际时刻重新核对。
- [9sh](reports/9sh/README.md) 定位 [#415](https://github.com/LifeWorks/GROOVE/issues/415)。354150 重现全部 32 行，354143 的 16 个匹配速率回读完成，原速率仍缺 16 组半径。354632 从 96 份存档重建全部 8 处新增的 PB1 字段，其余字节均一致。9ra 保留 353833 和旧脚本的原始判定。

### 12 月 25 日 13:00　点粒子转移历史和连续追加

[9si](reports/9si/README.md) 验证 #416 的单字节通信，保留
[9sj](reports/9sj/README.md) 和 [9sk](reports/9sk/README.md)
暴露的 #417、#418。初版修正影响独立出生及消失的初值，保留
[9sm](reports/9sm/README.md) 三次退出 101（#419）。
`31d8bb82` 的 [9sn](reports/9sn/README.md) 十项均通过，空间 69、
串行 928、发布版 807 有重叠。192 段混合反应、40 段竞争、
639 条种群记录均与各自对照一致。
[9so](reports/9so/README.md) 保留第 4 步出生失败（#420）。
[9sp](reports/9sp/README.md) 指定 3.5 nm 后，355568、355576
在两次追加、变速及跨分区续跑的 32 段全部通过。`9ra` 第七次分段
审阅为 355722，提交时已取得 178 份终态回执。

### 12 月 25 日 13:17　旧版共享标签及膜面反应

[9sq](reports/9sq/README.md) 定位 #421，355880 的 24 个不可能计数
在 355949 全部拒绝，原值均可读回。`39a71a64` 上 356049 通过 930 项，
356059 通过 809 项，套件有重叠。
[9sr](reports/9sr/README.md) 的 356122 补充同一步独立计数后，原有
392 例和新增 231 例续跑一致，保留 17 例 #402。无独立记录仍拒绝
240 个歧义输入。原版后续 2,781 帧中，状态相同 2,334、坐标相同 1,160。
[9ss](reports/9ss/README.md) 的 356167 和 356171 在 192 段跨布局运行
中核对 1,200 帧、528 次转移统计。9ra 第十一次复核提交时保存了 272 份
终态回执。9st 356333、9su 356360 和 356367 开始 I04、R07 膜面测量。

### 12 月 25 日 13:46　平面点反应和跨进程续跑

`2b4dc25e` 支持催化剂、底物或双方位于盒底面。
[9sv](reports/9sv/README.md) 暴露 GUI 输入误选模型的 #423，
`d7c8d724` 修正后 [9sw](reports/9sw/README.md) 通过混合点
400 次自身续跑，完成的原版运行中 311/320 次可互换。
另存 9 个原版重叠点和 80 个原版异常运行的残缺记录。
[9sz](reports/9sz/README.md) 将可逆式分开声明后 240 帧五项一致，
保留单式差异 #130。[9sx](reports/9sx/README.md) 的 424 段
分布式对照通过，覆盖 60 份输入、3280 帧及 1212 份报告。
[9sy](reports/9sy/README.md) 发现 #425，`3eb95af9` 仅对孤立双平面
粒子增加终态距离判断。[9tb](reports/9tb/README.md) 只改变两个预期
拒绝点，141/160 次原版重启通过，另 19 个仍有重叠。混合对照及所有
独立新跑表未变化。PBS 串行 932、发布版 811、分布式 69 项通过。
9ra 第十七次复核保存 442 个终态，#415 保留两行单列。

### 12 月 25 日 14:15　9ra 完整复核与 9ta 新版方案

[9ra](reports/9ra/README.md) 在 `fb8cc61c` 上完成 529 项，505 项退出 0，
21 项预期非零，另 3 项异常退出。保留 8 次中断重投。357940 和
357965 均严格退出 1。850 张预期表中 825 张逐字节一致、17 张按登记
规则一致，7 张不同，1 张缺失。#415 对照见 9sh，#427 由
[9tg](reports/9tg/README.md) 重现全部 1728 行。#428 在 [244 个阶段映射](reports/9ra/priorities.tsv)
中标明缺失表。[9tj](reports/9tj/README.md) 核对 4686 个文件，保留 #429 的
首次对照。统计通过 275/276，去除重用样本的 14 行后 261/262，
#208 未过。双节点四进程单线程点模型加速 2.2628，刚体 0.3133。
9tn 另核对首步等待，不更改全程计时。

[9tc](reports/9tc/README.md) 双平面两个箭头 120 帧一致。
`d961a139` 的 [9td](reports/9td/README.md) 对照 888 组变速。
#426 修正后 [9tf](reports/9tf/README.md) 1056 段、4620 帧一致。
`3a6de70a` 追加新类型自由转换，`22a1bed5` 修正 #430。
[9tk](reports/9tk/README.md) 通过 937 项串行、816 项发布版和 69 项空间测试。
#431 调整首步取样后 [9tm](reports/9tm/README.md) 的 384 段、1680 帧、
864 份转换报告一致。[9ta](reports/9ta/protocol.md) 在 `af5fc241` 冻结
555 项、879 张表，解算器 `22a1bed5`。358280、358288 核对 21 组测试，
358434 准备通过，358435 复现上版严格退出 1。

### 9tn 至 9ts 启动、续跑和原速率平面反应

[9tn](reports/9tn/README.md) 的 358545 复算四轮 96 个中位数，
13,440 个进程步中有 121 次等待超过 20 毫秒，其中 95 次在第一步。
[9to](reports/9to/README.md) 的 `7bd4f5ba` 通过 69 项空间分区、
937 项串行、816 项发布测试。358811 在 n099 和 n100 启动超时，
见 #263。358813、358897 在 n048 和 n049 通过 [9tp](reports/9tp/README.md)
的 216 次启动。两个同步点只用于诊断。358882 通过
[9tq](reports/9tq/README.md) 的 36 段跨进程数续跑。`f7390bfe`
每进程只初始化一次输出目录。[9ts](reports/9ts/README.md) 的
359029、359039 和 359223 验证实际输出，保留 20 步全程结果。

[9tr](reports/9tr/README.md) 中 358953 确认 #432 的 708 行无表头计数。
359004 将 9jq 的 286 个原版积分值加入诊断表，读取最新 PB1 顺序。
32 例的 224 帧完全一致。保留 9sh 缺行停止和 #222 原版超时。

### 9tt、9tw 和 9tx 多种成键同时发生

`adb4e889` 在同一盒内按每个成键的两端累计三类事件。
[9tt](reports/9tt/README.md) 保留 359209 和 359218 的 #433 旧测试失败。
`2abb4b84` 的 359295 和 359298 分别通过 939 和 818 项，范围重叠。
旧单类存档保留原格式，多类存档使用 v52。[9tw](reports/9tw/README.md)
的 `5cc82393` 通过空间分区 69、串行 940、发布 819 项。合并工具读取
每个进程的成键与解离分类。[9tx](reports/9tx/README.md) 的 359662
复核 160 段、1,232 帧，含 184 次跨区成键和 8 次完整二聚体迁移。
分区计算使用独立随机流，比较相同分区种子的不同布局。

### 9tu、9tv 和 9ty 至 9tz 多类成键交换及首次膜追加

[9tu](reports/9tu/README.md) 的 359399、359401、359402 和 359405
保存原版 317103 的 16 组、528 份文件。[9tv](reports/9tv/README.md) 的
359488、359671、359805 和 359814 在 `2abb4b84` 核对全部 160 步、
160 个截点、720 个后续帧和 80 项输出，坐标最大绝对差 7.11×10⁻¹⁵
以内。重复末帧仅在与前一帧完全相同的情况下去重。

`71b57887` 支持固定盒内点粒子首次增加下表面类型。
[9ty](reports/9ty/README.md) 的 359726、359739、359745 分别通过
69、941 和 820 项，范围有重叠。[9tz](reports/9tz/README.md) 的 359991
验证两次追加、两次变速、原生与文本交换以及 96 段分区执行，核对 312 帧。
每个种子选一路合计有 5 次体相、1 次混合、2 次平面成键及 10 次体相解离。
追加后混合与平面解离仍需单独覆盖。9ta 的第七次复核已纳入 249 项。

### 9ub 至 9uf 取消解离及接触和释放联动

[9ub](reports/9ub/README.md) 的 360114 触发 [#434](https://github.com/LifeWorks/GROOVE/issues/434)。
`68d35a3a` 改在位置冲突解决后累计解离。360223 复核 96 段和 552 帧，
单路径体相、混合、平面各解离 15、2、16 次。种子 19 仅三个计数改变。
360233 通过 70 项，360239 和 360240 与原表一致。
[9uc](reports/9uc/README.md) 的 `e3c3b949` 支持接触转换与解离联动
共用状态声明，360258、360262 各通过 943 和 822 项，范围有重叠。

[9ud](reports/9ud/README.md) 归档原版 108 例。[9ue](reports/9ue/README.md)
保留 #435 三个初次失败。360415、360417、360420 的严格比较仍退出 1。
1,080 个原生与自写文本截点通过，1,074 个可读原版截点的导入状态一致。
6 个起点有自由粒子重叠，其中 3 个反向编号为 1，见 [#436](https://github.com/LifeWorks/GROOVE/issues/436)。
保留 #126、#130、#402 和反向速率非零时的独立求解差异。
[9uf](reports/9uf/README.md) 的 360539、360543、360544 验证原版自身
4,860 帧和经过 Rust 即时转写的 4,806 帧。9ta 第九次阶段复核纳入 333 项。

## 9ug 至 9ul 三通道变速与隔室追加

12 月 25 日 15:37 CST。`e3c3b949` 的 [9ug](reports/9ug/README.md)
与 [9uh](reports/9uh/README.md) 共 252 条路径、1,512 个阶段，覆盖三次
变速、已有键和共享计数。[9ui](reports/9ui/README.md) 分区续跑
660 段、2,280 帧通过。保留 #126、#130、#402、#436 的原版结果。
[9uj](reports/9uj/README.md) `c558c653` 支持为原有隔室分子追加通道，
串行 CI 945 项、发布版功能 824 项通过。[9uk](reports/9uk/README.md)
72 例原生和文本续跑各 504 次，316507 读回 216 次通过。原两种分子
分别穿越 17、19 次。[9ul](reports/9ul/README.md) 18 例 234 段通过。
单种子只有原内侧粒子穿越，361148 补五个种子。下一步覆盖原有分子
之间的新增同侧结合，并继续分离反向反应编号的影响。
9ta 第 12 次中间复核 361134 已验证 462 项。

## 9ta 第十二轮同版回归及 9um 至 9ut

12 月 25 日 15:56 CST。`22a1bed5` 的 [9ta](reports/9ta/README.md)
已完成 555 个作业，532 个返回 0，23 个预定非零，3 个 #246 中断均
已同条件重跑并保留前缀。完整复核 361607 和 Git 重放 361627 均返回
1。879 张表中 859 张逐字节一致，17 张按原有排除项一致，3 张受
#412 编号修正影响。[9us](reports/9us/README.md) 361721 与
[9ut](reports/9ut/README.md) 361730 复核 1,968 行、4,358 份归档文件，
原有输入的 256 个绝对编号记录文件以外均相同。保留首次脚本错误
361694 和 #437。统计 275/276，去重后 261/262。#208 的 359187
维持 27/28，359198 独立组 21/21。P0–P11 有 287 个索引分配。

[9um](reports/9um/README.md) 单进程去重后原外侧粒子穿越 15 次。
[9un](reports/9un/README.md) `526c30a6` 支持已有同侧模板追加新键，
串行和发布版功能各 947、826 项通过。[9uo](reports/9uo/README.md)
72 组共 1,008 次 Rust 续跑、216 次 C++ 返回通过。
[9up](reports/9up/README.md) 分区 260 段通过，确认 16 次跨区结合。
[9uq](reports/9uq/README.md) 与 [9ur](reports/9ur/README.md)
归档 96 例，反向速率启用时 C++ 的 1,024 份输出和随机状态文件与关停
对照一致。反向编号 0、1 各有 24 帧触发 #436，912 帧读回一致。
下一步推进无隔室刚体已有模板的结合追加及同版回归。

## 9uu 至 9uy 盒内与球内刚体追加及 9ua 清单

12 月 25 日 16:08 CST。[9uu](reports/9uu/README.md) 的 `366f9aad`
允许在固定粒子数模型为已有刚体追加全新结合产物，串行 CI 949 项、
发布版功能 828 项通过。[9uv](reports/9uv/README.md) 至
[9uy](reports/9uy/README.md) 共 216 条串行路径，1,512 次原生、
1,512 次文本续跑、648 次 C++ 返回全部通过。分区 936 段、2,520 帧，
54 次跨进程结合中 18 次由新规则触发。第十三轮
[9ua](reports/9ua/protocol.md) 固定 `0bc23b82`，361972、361974
已核对 21 组测试清单。刚体子集 27 项，隔室子集 19 项，逐名确认
增加 2 和 4 项。计划 594 个作业、944 张表、26 个预期非零退出。
后续继续可变种群中原有模板的新增相互作用，保留 #101 与原有例外。

### 9uz、9vb 至 9ve 刚体增减时追加已有模板间的结合

`5693d2cb` 的 [362188 和 362189](reports/9uz/README.md) 分别通过 951 和 830 项。
第一版验证脚本在 362246、362247、362257、362265 暴露 #438 和 #439，
保留原始结果。修订驱动 `00c9a191` 的 [216 条串行路径及 936 个分区片段](reports/9ve/summary.tsv)
全部通过。1,512 个原生切点和 1,512 个带配套随机数的串行导入分别一致。
108 条第二步追加的路径都有已退出的编号。18 条从零步延后追加 AB 的
四进程路径出现跨分区结合。此组只验证 Rust 读取串行格式。

### 9vf 至 9vi 单点粒子已有模板追加与分区恢复

`c329a30b` 修正 #440 后 [362622、362628](reports/9vf/README.md) 分别通过 954、833 项。
[9vg](reports/9vg/README.md) 160 个片段包括体相、混合与膜面内成键，
快速组去重后形成 188 个键、解离 178 次。
[9vh](reports/9vh/README.md) 60 条续跑路径原生及双向交换一致，另 4 条
种子 7 的固定盒形输入在启用前间距仅 1.701 nm，三个入口都按预期拒绝。
[9vi](reports/9vi/README.md) 的 312 个分区片段通过，24 条路径各只增加两段模板编号。

## 9vj 至 9vo 轴向激活与混合返回

[9vj](reports/9vj/README.md) 的 `4f27666d` 支持已有模板之间追加轴向或混合结合。
362982、362993 通过 955 和 834 项。363121 暴露 #441，
[9vm](reports/9vm/README.md) 的 `190f42c4` 允许将内禀结合率置零并保留解离，
363256、363265 通过 956 和 835 项。363273 在相邻独立轨道的导出检查停止，
#444 修正驱动后 [363368](reports/9vk/README.md) 的 140 段、560 帧及 24 次明确拒绝符合预期。
单进程共成键 18 次、解离 13 次，四进程首段发生 12 次跨区事件。

[9vl](reports/9vl/README.md) 的 363148、363150、363151 中 40 条原有距离冲突，
56 条可运行路径原生和导入全部一致，返回原版 50 条一致。保留两个退出 1。
[363454](reports/9vn/README.md) 的 42 次单步控制表明 #442、#443 的 6 条首次坐标分歧
均对应原版游离 CD 间距不足 2 nm。其前一帧导入都复现 Rust。
[363480](reports/9vo/README.md) 从 Git 独立重放三表逐字节一致。
9ua 第五次核对 363297 覆盖 190 项、338 表，5 个已知非零退出，无变化。
363001 在多段计算后 MPI 报进程异常退出，原记录与重试 363165 分开保留。

## 9vp 至 9vx 多催化剂、自由恢复及文本续跑

[9vp](reports/9vp/README.md) 的 `2cd6812b` 增补已有点位的接触和自由转换，
363645、363647 通过 958、837 项。相同模板和产物数的串行存档按正向声明数识别。
[9vq](reports/9vq/README.md) 修正 #445、#446 和 #447 三项驱动假设，
363903、363911 通过 352 段、1,440 帧。
[9vr](reports/9vr/README.md) 363867、363869 从 224 个切点比较 1,536 帧。
本版两种格式一致，原版一致 1,488 帧。
[9vs](reports/9vs/README.md) 364009、364014 逐项隔离首次分歧。
[9vt](reports/9vt/README.md) 的 `5137d8e6` 修复 #448，保留下一步自由恢复所需的接触历史。
364104、364108 通过 959、838 项。[9vu](reports/9vu/README.md) 364118、364126
在同一驱动下恢复 44 帧，原版一致 1,532/1,536，保留 #449 的四帧。
[9vv](reports/9vv/README.md) 364129、364131 的逐段归属、状态、坐标和计数结果不变。

[9vw](reports/9vw/README.md) 首次 364204 触发 #450，364231 原版 32 个对照都保留差异。
[9vx](reports/9vx/README.md) 364304 分开核对 #130、#451。
索引和速率两个诊断副本各 32 行，合并副本中断，19 行只留作部分证据。
保留 #452、#453，不抵扣 #449。9ua 第九次核对 364179 覆盖 356 项、542 表，
16 个已知非零退出，尚无判定变化。

### 9vy 至 9vz 分区导入识别 PC1

`b108030a` 修正 #447。364476 和 364485 分别通过 960 和
839 项。[9vz](reports/9vz/README.md) 的 364524、364526
在两种几何上检查七处存档、五个阶段和中间调度。736 段、
3,008 帧的自动、显式与原生路径一致。另有 64 次错误阶段按预期
拒绝。9ua 第十一轮 364626 复查 433 个完成作业、690 张表，
20 个非零退出均符合计划。

## 维护暂停

**2026-12-22 07:00 CST 开始收尾，已保存进度并暂停。**
[停机交接表](MAINTENANCE_RECOVERY.md#停机前交接表)给出最终提交定位命令、
本地保留文件及[恢复步骤](MAINTENANCE_RECOVERY.md#维护后首项工作)。
GitHub 备份仅更新 `rust-rewrite`。保留整个重写目标，维护结束后由用户重新启动 Codex。

- 07:00:05 CST，`qstat -u fengs` 正常返回空。五个队列均有响应，无需停止本次重写作业。
  维护前不再提交新的计算。07:00 复核 [50 项 Issue](reports/9gc/recovery/issue-status.tsv)，均无状态变化。
- [汇总版本 f23a608](https://github.com/LifeWorks/GROOVE/commit/f23a608e201cf61365eb4c316053c1a9f4bd4b79)
  与 GitHub 远端文件清单一致，[串行 CI](https://github.com/LifeWorks/GROOVE/actions/runs/51052545043)
  通过。CI 对 `actions/checkout@v4` 有一条运行环境弃用提示。另有 37 项工具及报告检查通过。
- 维护前最后一次功能提交为 `59ecc369003abc0f2a907ec321ad5c788426f3d7`。
  后续 `05504b5` 仅增加测试导出。实际同版求解器、原始判定和缺口见下表。
  [Git 独立恢复](reports/9gc/recovery/README.md)由 PBS 319317 验证。
- 维护结束时间预计为 2026-12-23 17:00 CST。确认服务恢复后先核对 #222，
  继续 I04、R07 及[全仓库计划](PLAN.md#current-execution-order)。保留 P0–P11 和 #101，延期 #98、#102。

前期背景见[2026-12-19 整体进展回顾](reports/2026-12-19-progress.md)。

## 06:00 维护前结果汇总

**实际验证版本为 `a83097922c79c07b24170c99dc6419d4c9f94691`。**
[9gc](reports/9gc/README.md) 的 272 项比较均已获得完整输出。
[调度终态](reports/9gc/receipts.tsv)和[原始日志](reports/9gc/raw.zip)中，
265 个主作业分别有 253 个退出 0 和 12 个退出 1。另 7 个补充作业均退出 0。
下列各组会复用同一批输入或作业，统计项、作业数和功能组分开报告。

| 类别 | 核对结果 | 证据和限制 |
|---|---|---|
| 通过 | 319069 串行 737 项，319075 发行构建 637 项，319038 物理 69 项、平面 6 项。 | [作业结果](reports/9gc/outcomes.tsv)有重叠。另核对 57 张专项结果表。 |
| 通过 | [主输入](reports/9gc/suite.tsv) 23/23，打包后四个种子 [92/92 直跑与续跑](reports/9gc/continuation.tsv)一致。 | 319242 成功读取 92 份输出，319245 核对 368 段。#172 的 [10 个旧版断点](reports/9gc/pivots.tsv)另跟踪至 400 步。 |
| 通过 | 线程切换 14 次、连续重启 48 段、混合重启 21 次、纯 MPI 返回 7 次、跨节点续跑 3 次。 | [线程](reports/9gc/threads/results.tsv)、[连续段](reports/9gc/chains/chain.tsv)、[混合布局](reports/9gc/hybrid/summary.tsv)与[双节点扩展](reports/9gc/scaling.tsv)分开计时。 |
| 未通过 | [12 个作业](reports/9gc/README.md#12-项未通过)中，10 个属于表面模型，1 个为原版隔室，1 个为平面统计。 | 已逐项保留原判定，诊断版结果另列。319003 的 #208 原始 27/28，独立 319233 为 21/21。总计 [185/186](reports/9gc/statistics.tsv)。 |
| 已解释的变化 | [376 张表](reports/9gc/tables.tsv)中 367 张逐字节匹配，6 张按预定规则匹配，3 张有变化。 | 严格比较仍退出 1。[六个相邻版本对照](reports/9gc/offset/README.md)把 8 行坐标修正定位到 #237。 |
| 输入受阻 | [次级输入](reports/9gc/secondary.tsv) 66/68。 | `sample_inputs/clathrin_pioneer/parmsMacroRate.inp` 第 184 行速率冲突。`sample_inputs/gagLatticeRemodeling/4-runRemodelingSim/newRates.inp` 需要匹配的基础模型。 |
| 兼容性有限 | [刚体导入](reports/9gc/bodies.tsv) 300/384，另 84 条需 RX1。坐标 381/384。 | 保留 #80、#87 及表面差异。P9 限于已验证的点模型，需扩大多位点刚体和组合规则。 |
| 缺少原版计算 | [9hq](reports/9hq/README.md) 的 k = 2,500,000 已有 220/352，k = 250,000 已有 4/352。 | k = 247.0475 为 348/352，保留 #229、#243。独立积分 [1,056/1,056](reports/9hr/README.md)，#222 原版轨迹仍未完成。 |

**恢复顺序。** 先按[维护指南](MAINTENANCE_RECOVERY.md#维护后首项工作)核对工作树和队列。
用[精确命令](TESTING.md#resuming-the-high-rate-reference)从原始或重建目录接续 #222 的 132 个缺失半径。
等待时推进 I04 和 R07，继续[全部计划](PLAN.md#current-execution-order)及 #101。
#98 和 #102 留到重写结束之后。功能矩阵仍为 2 组指定范围通过、17 组需扩大验证、
16 组部分支持和 1 组排除。现有证据不足以宣布全仓库重写完成。

**核对记录。** 06:00 CST 复查，未见本次重写作业处于运行或等待状态。
[50 项交接 Issue](reports/9gc/recovery/issue-status.tsv)状态与更新时间均未变，#101 五项未勾选。
[GitHub 串行检查](https://github.com/LifeWorks/GROOVE/actions/runs/51041635990)
通过 `49113ce0dbe65755f29908d8ad6dee1af8c40227`。该提交与 GitHub 对应的
5,209 项重写文件路径、模式及对象编号一致。冻结后未修改求解器。

## 9gc 维护前最终同版回归

芝加哥时间 04:00:00 冻结候选 `a83097922c79c07b24170c99dc6419d4c9f94691`。最后一次功能改动 59ecc36，05504b5 仅加入平面网格测试导出。首个 PBS 作业为 318968（domain_scale）。[主作业实际清单](reports/9gc/queue.tsv)按测试名保留最后一次执行的作业号，首轮中断见[复跑映射](reports/9gc/attempts/replacements.tsv)。原始目录为 `target/pbs/<作业号>.bcm11/`。对照[固定判据](reports/9gu/README.md)和[维护排期](MAINTENANCE_RECOVERY.md#维护前回归排期)。

04:08 CST，319003 为 27/28，保留 #208。318983、319177、319229 复核 1–64 线程，14 种续跑通过。318971 的包已完成 319113 全部 92 组续跑。318998 等 5 项出现 [#246](https://github.com/LifeWorks/GROOVE/issues/246) 的 Open MPI 退出提示，另外 35 项及混合作业 318969 触发 [#247](https://github.com/LifeWorks/GROOVE/issues/247) 的命令时限。保留首轮日志、调度记录和部分输出。仅重做中断项，沿用原提交、参数、时限和验收标准，降低并发。

04:17 CST，319263 为最后一个首次提交的主测试。全部 265 个测试均已启动。319069 串行 737 项，319075 发行构建 637 项，两组有重叠。319231 的 48 个连续段跨 32 次线程数改变，488 份文件一致。319236、319261、319262 通过 21 次混合重启、7 次切回 MPI、3 次跨节点续跑及 9 次计时。319233 独立横向 21/21。详见[中断记录](reports/9gc/attempts/README.md)。319239 保存并读回 116 个条目。[核验方法](TESTING.md#interrupted-regression-jobs)。

04:25 CST，319284 在 `e4f71b4221c447bfd8e2cd18dc523e897a785488` 仅用 Git 重建两份参考目标文件，复核 58 份输入和原有 220 行。没有新积分结果。见[恢复说明](TESTING.md#rebuilding-the-plane-inputs)和[原始日志](reports/9hq/recovery/prepare.log.txt)。

04:31 CST，已核对 272 个求解器测试名和 21 个本轮依赖。首批 40 个复跑全部取得 PBS 退出 0，包括 #246 的 5 个作业、#247 的 34 个主作业和混合作业。剩余 318968 双节点计时另测。初次及复跑结果分表保存。核对[调度终态](reports/9gc/attempts/receipts.tsv)和[复跑映射](reports/9gc/attempts/replacements.tsv)。

04:35 CST，319251 完成混合观测 896 段，319259 完成并行变速 792 段。中断项的最后一次复跑为 319298，capybara 提交前 4 个可用节点共 512 个空闲核，无运行或等待作业。[265 个主测试](reports/9gc/queue.tsv)及 7 个补充求解器作业保留 [1,360 个队列观测值](reports/9gc/scheduling/decisions.tsv)。原始中断另有 [205 条观测](reports/9gc/attempts/decisions.tsv)。

04:36 CST，319298 在 n048 和 n049 完成[36 次扩展性测量](reports/9gc/scaling.tsv)。
四进程每进程两线程时，强扩展加速比 3.1173，弱扩展效率 78.53%。
[调度记录](reports/9gc/receipts.tsv)中该项的 elapsed 为零，起止时刻为 04:34:56 和 04:36:27。
319300 首次汇总时发现 319217 报告退出 0 但没有目录和日志，见
[#248](https://github.com/LifeWorks/GROOVE/issues/248) 和[原始证据](reports/9gc/absent/README.md)。
319302 沿用原脚本、版本、参数及时限重做，48 行符合对照。
319313 复核[全部 42 对记录](reports/9gc/archive/verify_attempts.log.txt)，均已取得完整结果。
合计 314 次候选提交，未替换任何已完成的统计判定。

04:42 CST，319309 重新汇总。319310 归档，319311 在 ee180c4 只用 Git 复核
[903 项原始记录](reports/9gc/raw.zip)，含 376 张表、645 份独立内容。
[归档和重放清单](reports/9gc/archive/queue.tsv)与[终态](reports/9gc/archive/receipts.tsv)
保留 319300 的退出 1。按 b76d8dd 的判据，367 张表逐字节匹配，6 张按预定规则匹配。
319303–319308 用同一驱动重现 #237 修正前后各 80 行，
[三张表的 8 行变化](reports/9gc/offset/README.md)均为坐标差归零及关联判定变化。
另有 3 例 #87 的近壁差异保留。57 项专项均与所选对照相同。

04:47 CST，319314 对照原始目录。319315 从
`a90023318c03835379122c3d3dfab58c62ca119d` [独立重放](reports/9gc/review/verify.log.txt)。
九项协议、11 张输入表、三种布局每种 233,472 行，重现 185/186。
原版 #208 的 combined free_R 配对区间为 [−0.084770368, 0.013702615]，限值 ±0.08。
[功能矩阵](FEATURE_MATRIX.md)和[62 条阶段映射](PRIORITIES.tsv)引用 47 个不同作业。
主输入 23/23，次级 66/68，另外两份有明确阻因。319242 读回 92 份输出，
319245 核对 368 段、PSF 和 10 个历史断点。P9 限于所列点模型。

04:58 CST，319317 在 `4ce005138506549eaa9eddeec9789c7c4fae8b3b`
[从独立 Git 副本](reports/9gc/recovery/README.md)复核 9ga、9gb、9gc 及 9ha–9hr。
还原 64 张历史基线表，验证 9 个历史提交、60 份候选脚本和 37 项工具与报告测试。
[三个超时通知](reports/9gc/recovery/scheduler/notices.tsv)和调度终态分别保存。
05:00 CST 远端同名分支已核对到 `e7a090360a2e3451ee978aeb5e759d8e3c263c80`。
原目录和重建目录均可生成 #222 启动文件并重现原来的逐行表，本轮没有重启长计算。

<!-- 9gc-begin -->

以下 265 条均已按[调度终态](reports/9gc/receipts.tsv)和[输出索引](reports/9gc/tables.tsv)核对。七个补充作业、辅助作业及中断记录另列。

- `exit=0` 319298 domain_scale、318970 neighbors、318971 package、318972 state_competition、318973 candidates、318974 rayon、318975 sphere_add。
- `exit=0` 318976 space、319246 domain_coupled_resume_sphere、318978 domain_physics、318979 state_binding、318980 body_dual_distinct、319256 domain_coupled_resume_flat、318982 domain_fiber。
- `exit=0` 318984 dynamic_add、318985 body_bulk_distinct、318986 legacy_xyz_mixed、319253 domain_output_sparse、319233 domain_lateral、318989 concurrent、319279 body_anchor_distinct。
- `exit=0` 319266 domain_coupled_resume_combined、319275 site_switch_rigid_rates、318993 domain_competition、318994 competition、318995 body_dual_shared、319257 domain_output_rotation、318997 surface_workers。
- `exit=0` 319234 domain_rotation、318999 crossing、319000 body_bulk_shared、319267 domain_coupled_resume_axial、319002 site_switch_conditional_join、319004 point_observables、319005 body_anchor_shared。
- `exit=0` 319258 domain_states、319274 surface_workers_frames、319235 domain_sphere、319009 legacy_peer、319010 body_dual_plain、319011 domain_coupled_resume_axial_bulk、319012 site_switch_join_history。
- `exit=0` 319013 state_population、319014 domain_contact、319015 body_bulk_plain、319271 domain_output_flat、319017 domain_contact_dynamic、319018 state_control、319273 site_switch_rigid_sequence。
- `exit=0` 319260 domain_rules_rotate_one、319280 body_anchor_plain、319022 macro_rates、319237 domain_rules、319024 point_workers_plane、319025 domain_rules_sphere_one、319026 fiber_modes。
- `exit=0` 319238 contact_edits_serial、319028 switch_modes、319268 domain_output_combined、319030 domains、319265 domain_rules_rotate_both、319240 mixed_observations、319033 switch_observables。
- `exit=0` 319034 contests、319276 site_switch_surface_sequence、319036 domain_output_axial、319037 contact_states_forms、319038 physics_controls、319039 shards、319040 point_workers_axial。
- `exit=0` 319041 domain_rules_sphere_both、319042 gui_reactions_forms、319043 mixed_placement、319044 edits、319277 site_switch_surface_exchange、319046 domain_output_axial_bulk、319047 domain_coupled。
- `exit=0` 319048 contact_observables、319049 crowded_plane、319249 point_workers_sphere、319264 domain_rules_plane_flat、319248 domain_coupled_contact、319053 serial_offline、319054 population_observations。
- `exit=0` 319055 site_switch_compartment_transit、319272 domain_rules_plane_combined、319252 domain_coupled_pop1、319058 dense_plane、319059 dynamic_observations、319060 point_workers_offset、319061 domain_coupled_pop2。
- `exit=0` 319062 domain_output_sphere、319063 thread_package、319241 dynamic_observations_coupled、319065 site_switch_compartment_states、319066 domain_coupled_pop3、319067 anchor_replay_reference、319068 fiber_lines。
- `exit=0` 319069 serial_ci、319070 point_workers_rigid_release、319071 domain_coupled_sphere1、319072 site_switch_wide_add、319073 site_switch_compartment_switch_control、319074 suite、319075 functional。
- `exit=0` 319076 domain_coupled_sphere3、319077 point_workers_rigid_edits、319078 site_switch_wide_sphere_add、319079 domain_coupled_resume1、319080 wire_migration、319281 site_switch_wide_rates、319254 point_workers_rigid_transfer。
- `exit=0` 319247 domain_fibers、319084 site_switch_wide_states、319085 secondary、319282 site_switch_point_add_combined、319087 domain_output、319088 site_switch_wide_population、319089 explicit_cluster。
- `exit=0` 319269 point_workers_rigid_transit、319270 mixed_observations_exchange、319250 domain_coupled_resume2、319093 state_release、319094 site_switch_point_add_axial、319095 site_switch_wide_population_control、319096 domain_output_events。
- `exit=0` 319278 transfer、319283 site_switch_point_add_axial_bulk、319099 legacy_xyz_forms、319100 body_add、319101 domain_output_snapshots、319102 site_switch_point_add_bulk_axial、319103 site_switch_conditional_edits。
- `exit=0` 319104 site_switch_wide_population_shared、319105 sphere_population_shared、319106 site_switch_compartment_switch_only、319107 site_switch_compartment_states_middle、319108 site_switch_wide_population_overlap、319109 sphere_population_overlap、319110 site_switch_compartment_switch_after_switch。
- `exit=0` 319111 site_switch_compartment_states_last、319112 site_switch_wide_population_all、319113 continuation、319114 sphere_population_all、319115 site_switch_compartment_switch_switch_first、319116 site_switch_wide_population_ordinary、319117 site_switch_compartment_states_only。
- `exit=0` 319118 sphere_population_birth、319119 consumers、319120 site_switch_compartment_switch_switch_after_transfer、319122 dual_reverse_distinct、319123 site_switch_compartment_switch_middle、319124 site_switch_surface_rates_reference、319125 site_switch_state_release_early0_1。
- `exit=0` 319126 site_switch_compartment_switch_last、319127 dual_reverse_shared、319129 site_switch_compartment_switch_switch_middle、319130 unary_sphere、319131 dual_reverse_plain、319133 site_switch_assembly_observables_early0_1_0、319134 unary_switch_pair。
- `exit=0` 319135 dual_middle_distinct、319136 site_switch_surface_contacts_g2、319137 site_switch_compartment_switch_switch_pair、319138 unary_switch_reverse、319139 site_switch_surface_contacts_g3、319140 dual_middle_shared、319141 site_switch_assembly_observables_early0_1_1。
- `exit=0` 319142 unary_switch_pair_stock、319143 dual_middle_plain、319145 gui_exchange_forms、319146 dual_after_distinct、319148 site_switch_compartment_switch_switch_reverse、319149 unary_switch_reverse_stock、319150 site_switch_assembly_observables_early0_3_0。
- `exit=0` 319151 dual_after_shared、319153 gui_parallel_contacts、319152 site_switch_surface_prefix_reference、319154 point_workers_rigid_rates_unary_box、319155 site_switch_compartment_switch_distinct_pair_2、319157 dual_after_plain、319158 point_workers_rigid_rates_unary_sphere。
- `exit=0` 319159 gui_parallel_counts、319160 site_switch_assembly_observables_early0_3_1、319161 site_switch_surface_cluster_reference、319162 point_workers_rigid_rates_unary_switch_pair、319163 gui_parallel_models、319164 turnover_rates_box_none、319165 site_switch_compartment_switch_shared_reverse_3。
- `exit=0` 319166 point_workers_rigid_rates_unary_switch_reverse、319167 turnover_rates_sphere_all、319169 site_switch_compartment_switch_overlap_pair_1、319170 domain_rates_box_bound、319172 turnover_rates_sphere_none、319173 site_switch_state_release_early1_1、319174 domain_rates_box_free。
- `exit=0` 319175 turnover_rates_box_all、319178 site_switch_assembly_observables_early1_1_0、319179 domain_rates_sphere_bound、319180 body_sites_bulk_reverse、319182 site_switch_compartment_switch_distinct_reverse_4、319183 domain_rates_sphere_free、319184 body_sites_dual_reverse。
- `exit=0` 319185 site_switch_surface_timeline_both、319186 site_switch_compartment_switch_shared_pair_1、319187 body_sites_anchor_reverse、319188 point_workers_population_box、319189 site_switch_surface_capacity_small、319190 site_switch_assembly_observables_early1_1_1、319191 body_sites_bulk_rotate。
- `exit=0` 319192 point_workers_population_sphere、319193 site_switch_surface_capacity_single_small、319194 site_switch_compartment_switch_overlap_reverse_3、319195 body_sites_dual_rotate、319196 site_switch_surface_capacity_turnover、319197 catalytic_point、319199 site_switch_state_release_early1_3。
- `exit=0` 319200 body_sites_anchor_rotate、319201 site_switch_surface_capacity_single_turnover、319202 catalytic_trailing、319204 catalytic_leading、319205 site_switch_assembly_observables_early1_3_0、319206 compartment_rates_transfer、319207 domain_catalytic_box。
- `exit=0` 319208 site_switch_surface_capacity_placement、319209 site_switch_assembly_observables_early1_3_1、319210 site_switch_surface_capacity_single_placement、319211 compartment_rates_pair、319212 domain_catalytic_sphere、319213 site_switch_rigid_sequence_distinct、319214 plane_replay。
- `exit=0` 319215 point_workers_rigid_rates_turnover、319216 point_workers_rigid_rates_catalytic_point、319302 site_switch_rigid_sequence_shared、319218 sphere_population_distinct、319219 point_workers_rigid_rates_pair、319220 point_workers_rigid_rates_catalytic_trailing、319221 site_switch_rigid_sequence_overlap。
- `exit=0` 319222 sphere_population_plain、319223 point_workers_rigid_rates_transfer、319224 point_workers_rigid_rates_catalytic_leading、319225 site_switch_wide_population_distinct、319226 unary_box、319227 domain_removal_rates_box、319228 domain_removal_rates_sphere。
- `exit=0` 319242 downstream、319243 gui_parallel_population、319244 gui_parallel_dynamic、319245 history_compare_join、319251 gui_parallel_mixed、319255 domain_pair_states、319259 contact_edits_mpi。
- `exit=0` 319263 gui_parallel_coupled。
- `exit=1` 319003 domain_planes、319121 site_switch_surface_rates、319128 site_switch_surface_contacts_group、319132 site_switch_surface_contacts_both、319144 site_switch_surface_contacts_g4、319147 site_switch_surface_prefix、319156 site_switch_surface_cluster_plain。
- `exit=1` 319168 site_switch_surface_cycles_threshold、319171 site_switch_surface_timeline、319176 site_switch_surface_timeline_surface、319181 site_switch_surface_timeline_center、319203 site_switch_compartment_switch_distinct_pair_2_stock。

<!-- 9gc-end -->

[维护交接问题清单](MAINTENANCE_RECOVERY.md#github-问题与验收范围)区分未完成对照、原版差异、已复验修正和延期项目。保留[启动前 47 项](reports/9gu/issue-status.tsv)与[补充 #246–#248 后的 50 项](reports/9gc/recovery/issue-status.tsv)。

调度复核覆盖[首轮 214/217](reports/9ga/scheduling/decisions.tsv)、[第二轮 249/249](reports/9gb/scheduling/decisions.tsv)和[最终轮 272/272](reports/9gc/scheduling/decisions.tsv)的求解器作业。每次按提交时五个队列的积压和符合要求的可用节点核对。318394、318396、318398 仅保留实际队列和终态，[复查说明](TESTING.md#queue-selection)。

## 9gu 逐项回归判据

03:40 CST 在 `b76d8ddb7674120141ddf61cc7532b61f31369ca` 固定[历史对照](reports/9gu/README.md)。318961 从 265 个历史作业核对 376 张原始表，370 张逐字节比较，6 张仅在跨版本复核时单列计时及节点名。四项比较测试通过。保留 12 个原始退出 1，不能把符合历史预期的差异算成通过。[最终复验](TESTING.md#full-table-comparison)已定位到 #237 的三张表，保留比较退出 1。

## 9gt 历史输入恢复演练

318951 在 4846561 将[17 个历史作业](reports/9gt/README.md)的 57 份记录归档。共 159 个测试的 257 处引用，包含两个默认来源。保留 317661 的原始退出码 1。318956 在 ab60d88 仅用 Git 复核。318957 在 bd379b0 从 9gb 归档恢复全部 64 张旧基线，再结合本轮工作目录重做第二轮汇总，[46 份结果摘要](reports/9gt/restored-results.sha256)全部一致。

[打印命令](TESTING.md#recovering-inputs-and-commands)的 5 项测试通过，模拟核对 265 个主作业、7 个补充作业、21 处依赖和时间限制。319315、319317 已核对 9gc 的真实参数。仅复核已归档的结果时无需重建参考程序。

## 9gs 维护前验收复核

03:00–04:00 CST。以第二轮的 `e3ef77584b45738c9e1bd97c50298064e72bfbf0` 核对 [P0–P11](reports/9gs/README.md) 和 [#101](https://github.com/LifeWorks/GROOVE/issues/101)。[功能矩阵](FEATURE_MATRIX.md)列出 36 组功能的证据和缺口，[阶段索引](PRIORITIES.tsv)把 12 个验收阶段对应到 47 个不同作业。10 项索引测试及生成检查通过。保留 #208 和后续修复前的 #237、#238。

- P3 的 318938 用两个模型各做三条连续八段的重启，48 段中改变执行方式 32 次，[488 份文件](reports/9gb/chains/files.tsv)与串行段相同。
- P6 的 318942、318945、318946 核对 21 组混合续跑、7 次返回纯 MPI、3 条双节点续跑和 9 次[四核计时](reports/9gb/hybrid/summary.tsv)。三个布局含启动和输出的中位耗时依次为 1.67、1.57、1.43 秒。
- 318939 从 11 张输入表的三种布局重算[全部区间](reports/9gb/review/ensembles.tsv)并核对节点，318940 仅用 Git 重放。318947 在 4bc819f 加入混合布局后[再次复核通过](reports/9gs/crosscheck.log.txt)。原始判据 185/186。按[复核步骤](TESTING.md#priority-evidence)重现。
- [#244](https://github.com/LifeWorks/GROOVE/issues/244) 更正了第二轮报告中的来源。318691 核对 GUI、格式和旋转，318818 读取 92 条输出，318822 复核 368 段。生成索引时核对每张表的作业归属及 17 张归档表的原始摘要。
- 04:00 CST 冻结候选并启动 9gc。主清单、连续重启和混合布局都用同一提交。归档复核使用含该轮证据的单独提交。不要把三轮结果相加。

## 9hr 未结合密度的独立复核

318932、318933、318934 在 511b58b 分别完成三组 [352 个半径的独立积分](reports/9hr/README.md)。318936 在 0493d59 从 PBS 重建，318937 在 e9d67be 重放通过。1,056/1,056 达到 10⁻⁹ 的独立判据，最大绝对差 1.126 × 10⁻¹⁰ 以内。原版直接积分的 #229、#243 和整条轨迹的 #222 仍保留。无需改动 Rust 的数值计算。

## 9hq 平面网格的逐点判定

求解器最近的功能变动为 59ecc36。仅在测试构建追加导出 `05504b516fdcca9b01a89c4268f24fd2f510334f`。318929 的 69 项物理对照和 6 项平面测试通过。扩大到[逐半径直接对照](reports/9hq/README.md)，中等速率 348/352，保留 [#229](https://github.com/LifeWorks/GROOVE/issues/229) 和新建的 [#243](https://github.com/LifeWorks/GROOVE/issues/243)。318478 于 03:51:37 CST 达到四小时时限，调度器退出 −29。保存并复核 220/352 个返回值，均在限内。其余 132 个位置无原版结果。日志误写成功见 [#245](https://github.com/LifeWorks/GROOVE/issues/245)，修正驱动并通过六项结束状态测试。318966 在 6d68039 重新核对 9hq 和 9hr [原始作业及测试](reports/9hq/review/job.log.txt)，调度器确认退出 0。318930 在 03c45cf 复现 24 个原基准并通过 34 个新增的独立质量积分。318932–318934 在 511b58b 将独立对照扩展到 1,056 个位置。[复验](TESTING.md#complete-planar-grids)。保留 #222 的原始限制。

最终回归预先列出 [265 个主作业及 14 个依赖](reports/9ga/controls/final_plan.tsv)，另有 3 个线程作业，9gs 增补连续重启、混合布局和独立复核。[57 张专项对照表](reports/9ga/controls/final.tsv)含 9,760 行数据。旧两轮的本地复核通过，实际判定不变。

## 9hp 解离移除与游离移除变速

求解器 59ecc36，驱动 bedd5c8。318920 盒内和 318921 球内共 [256 个运行段](reports/9hp/README.md)，按段累计 192 次游离移除和 500 次解离移除，逐步核对两端编号和移除归属。318925 保存 11,326 份文件。318926 在 5207fd0 同时重放 9hn 和 9hp 的原始目录及归档，318927 仅用两份 Git 归档重放。共核对 13,664 份进程存档。[复验](TESTING.md#catalytic-rate-changes)。

## 9ho 催化变速的并行重启

318904、318907、318908 使用求解器 59ecc36 和驱动 c1ef21c。在 [96 条历史、1,920 个运行段](reports/9ho/README.md)中核对两次变速，第 3 步串行文本和第 10 步原生末态与串行专项相符。318922 从原始输出制表，318923 在 6bd9fe9 重放通过，1,152 个并行运行段的 21,072 份文件与串行对照一致。

## 9hn 交错声明的分区催化变速

求解器 `59ecc369003abc0f2a907ec321ad5c788426f3d7` 保留原生交错反应声明顺序。318898 串行 737 项、318899 发布构建 637 项通过，两套范围重叠。318900 和 318901 使用驱动 4aab26a，覆盖 [2,992 帧](reports/9hn/README.md)。318915 保存 10,704 份文件，318917、318918 在 73015c1 重放通过。原有串行交换的声明顺序限制不变。

## 9hm 解离路径和游离动作分别变速

求解器 `8403bb8883b5332d994b10cc52a924bfeda33fa4` 支持已有耦合反应单独改 `kcat`，或同时改成对速率，另可改已有游离动作的 `rate`。318891 串行 736 项、318892 发布构建 636 项通过，范围重叠。318893、318895 用 79f6f51，318896 用 dc38f99。共 [192 条历史](reports/9hm/README.md)，原生比较 384 次、串行导入 768 次、原版 C++ 返回 192 条。

318894 的 [#241](https://github.com/LifeWorks/GROOVE/issues/241) 和 318902 的 [#242](https://github.com/LifeWorks/GROOVE/issues/242) 是驱动声明顺序和计数列方向问题。分别在 dc38f99 和 2e937e5 修正。318903 汇总原始目录，318912 在 3766dd1 复核通过。所有结果目录均为 `target/pbs/<作业号>.bcm11/`。

## 9hl 分区点粒子种群变速

318880–318883 使用求解器 24b198b 和驱动 c049f6a，覆盖两种几何、两种父粒子条件。[736 个运行段](reports/9hl/README.md)的 6,592 帧中有 1,330 次生成和 938 次移除，均包含重叠运行段。318886 从原始文件归档，318888 在 0526184 同时验证原目录和 [23,812 份归档文件](reports/9hl/rank-files.zip)。318890 在 bd2e6d1 仅用 Git 归档重读 14,816 份进程文件。两次重放都通过。[复验](TESTING.md#point-population-rates)。

## 9hk 点粒子生成和移除变速

求解器 `24b198b7c511a5b072802cc7c80bf42ccaa74e0e` 支持已有的游离和成键父粒子生成、移除通道的 `rate` 替换。318878 串行 733 项通过。318879 发布构建 633 项通过，两套范围重叠。318884、318885 使用驱动 1aa6f23，覆盖 [48 条历史、1,264 个运行段](reports/9hk/README.md)。704 个并行段、12,496 份文件逐一匹配。318887 从原始输出制表，318889 在 bd2e6d1 核验通过。结果路径为 `target/pbs/<作业号>.bcm11/`。

## 9hj 刚体单向变速的并行续跑

318869–318872 从 9hi 选择 96 条历史，求解器 1818eb7，驱动 cf4dd3c。318876 从原始结果汇总，318877 在 11656ee 同时重读 9hg 和 [9hj](reports/9hj/README.md)。新增 1,920 段，1,152 个并行段与串行对应的 20,928 份文件完全一致。[复现](TESTING.md#unary-rate-workers)。

## 9hi 刚体单向反应变速

`7ef279391dba573ef816f92ea9ff35ae4951970f` 为刚体状态切换、整分子创建和移除增加 `rate` 替换。318850、318851 在 PBS 上通过 731 项串行、631 项发布构建测试。两组范围重叠。

- 318854、318856 复现 [#239](https://github.com/LifeWorks/GROOVE/issues/239)，早期创建的粒子在当前阶段关闭创建后仍须读回。修复 `1818eb7e405cb87ac7cfc953ac3e589beb7ee008`，318859、318860 重跑同样 731、631 项通过。318855、318857 的计数比较范围 [#240](https://github.com/LifeWorks/GROOVE/issues/240) 在驱动 `022859672f2efa99d8333f2a1e40659744498641` 修正。
- 318861–318866 的 [192 条历史](reports/9hi/README.md)包括 384 次原生重启比较、960 次串行文本导入比较，原版与诊断 C++ 隔室返回各 96 条。318868 从原始输出制表，318874 在 f2169d1 重新核对全部通过。[复现](TESTING.md#unary-rate-replay)。跨执行模式的重启见 9hj。

## 9hh 隔室解离位移

- 求解器 `3bb953ac281d9c388709046b3db796500ab0fd4e` 修复 [#237](https://github.com/LifeWorks/GROOVE/issues/237)。318838 串行 729 项，318839 功能 629 项，范围重叠。保留 318574 和 318706 在旧求解器上的失败。
- 318836 同侧成键及 318840 穿越的 [168 条历史](reports/9hh/README.md) 经 318842 复算，1,272 帧返回坐标完全一致。4 条历史发生 7 次解离，36 份未舍入位姿的最大绝对坐标差从约 3.85 × 10⁻⁹ nm 降至 4.80 × 10⁻¹⁴ nm。
- 318843、318846 使用 240f6cd 的对照，648 个运行段通过。318852 在 28d8c7d 从原始目录重跑并核验通过。[复验](TESTING.md#compartment-release-displacement)。

## 9gb 维护前第二轮同版回归

芝加哥时间 12 月 22 日 01:30 启动，固定 `e3ef77584b45738c9e1bd97c50298064e72bfbf0`，最后修改求解器的是 `cef77aa34aa4ab20982f94020d8bfd64d5db1add`。从 318587 开始，按[本轮清单](reports/9gb/queue.tsv)在 `target/pbs/<作业号>.bcm11` 查日志和输出。沿用 9ga 的回归范围，分拆膜接触，使用 9hb 归档平面对照，另外核对 9ha–9hg。完整运行参数、依赖和实际队列见清单。保留 #208、#222 和 #237 的原始判定。04:00 CST 再冻结最终候选版。

[P3、P4 补充](reports/9gb/threads/queue.tsv) 用 318623 的串行及 Rayon 版本，318847 构建、318848 以 64 核执行、318849 复核。两组 1 至 64 线程的 14 个跨配置重启通过。另见[结果](reports/9gb/threads/results.tsv)和[复现](TESTING.md#pinned-thread-sweep)。[新增 31 张表](reports/9ga/controls/extended.tsv)与各自专项记录一致。318702 在提取输入函数后漏传方向，单列 [#238](https://github.com/LifeWorks/GROOVE/issues/238)。保持求解器不变，改用 0daffad 驱动，318808、318811 和 318814 分别复核穿越和两组并行输入。

[第二轮报告](reports/9gb/README.md)收录 242 个作业，228 个退出 0，14 个退出 1，最晚 02:04 CST 结束。318867 汇总，同版 185/186 项统计通过。#208 保留原始失败，#237 和 #238 在本轮旧版本上分别有记录。318873 归档 [833 份原始证据](reports/9gb/raw.zip)，318875 在 9e12aa0 读回并逐份复验。

<!-- 9gb-begin -->

12-22 02:05 CST，已核对全部 [242 个 PBS 终态](reports/9gb/receipts.tsv)。验收另核对输出表。

- `exit=0` 318587 domain_scale、318588 domain_physics、318589 crowded_plane、318590 serial_ci、318591 point_observables、318592 serial_offline、318593 functional。
- `exit=0` 318594 plane_replay、318595 legacy_peer、318596 dense_plane、318597 sphere_population_distinct、318598 package、318599 state_population、318600 thread_package。
- `exit=0` 318601 sphere_population_plain、318602 neighbors、318603 state_control、318604 sphere_population_shared、318605 candidates、318606 fiber_lines、318607 macro_rates。
- `exit=0` 318608 sphere_population_overlap、318609 space、318610 suite、318611 switch_modes、318612 body_dual_distinct、318613 sphere_population_all、318614 wire_migration。
- `exit=0` 318615 switch_observables、318616 body_bulk_distinct、318617 sphere_population_birth、318618 secondary、318619 physics_controls、318620 body_anchor_distinct、318621 explicit_cluster。
- `exit=0` 318622 dual_reverse_distinct、318623 rayon、318624 domain_rules、318625 body_dual_shared、318626 dual_reverse_shared、318627 state_release、318628 mixed_placement。
- `exit=0` 318629 body_bulk_shared、318630 dual_reverse_plain、318631 transfer、318632 domain_coupled、318633 body_anchor_shared、318634 dual_middle_distinct、318635 domain_fiber。
- `exit=0` 318636 body_add、318637 domain_competition、318638 dual_middle_shared、318639 body_dual_plain、318640 domain_coupled_sphere3、318641 state_competition、318642 domain_coupled_contact。
- `exit=0` 318643 body_bulk_plain、318644 domain_coupled_resume1、318645 sphere_add、318646 dual_middle_plain、318647 body_anchor_plain、318648 domain_coupled_pop1、318649 state_binding。
- `exit=0` 318650 domain_fibers、318651 dual_after_distinct、318652 fiber_modes、318653 domain_output、318654 dynamic_add、318655 dual_after_shared、318656 domain_rotation。
- `exit=0` 318657 domains、318658 concurrent、318659 domain_coupled_resume2、318660 dual_after_plain、318661 domain_coupled_pop2、318662 contests、318663 turnover_rates_box_none。
- `exit=0` 318664 competition、318665 domain_output_events、318667 shards、318668 domain_sphere、318669 crossing、318670 turnover_rates_sphere_all、318671 domain_coupled_pop3。
- `exit=0` 318672 edits、318673 domain_output_snapshots、318674 turnover_rates_sphere_none、318675 domain_output_combined、318676 domain_lateral、318677 turnover_rates_box_all、318678 domain_coupled_resume_sphere。
- `exit=0` 318679 domain_rules_rotate_both、318680 domain_coupled_sphere1、318681 body_sites_bulk_reverse、318682 domain_contact、318683 gui_reactions_forms、318684 body_sites_dual_reverse、318685 continuation。
- `exit=0` 318686 domain_coupled_resume_flat、318687 domain_output_axial、318688 body_sites_anchor_reverse、318689 domain_output_sparse、318690 mixed_observations_exchange、318691 consumers、318692 contact_edits_serial。
- `exit=0` 318693 body_sites_bulk_rotate、318695 site_switch_wide_population_control、318694 domain_contact_dynamic、318696 body_sites_dual_rotate、318697 domain_rules_sphere_both、318698 body_sites_anchor_rotate、318699 domain_coupled_resume_combined。
- `exit=0` 318700 legacy_xyz_forms、318701 domain_output_axial_bulk、318703 domain_output_rotation、318704 site_switch_conditional_edits、318705 domain_rules_plane_flat、318707 legacy_xyz_mixed、318708 point_workers_rigid_transfer。
- `exit=0` 318709 domain_coupled_resume_axial、318710 point_workers_rigid_rates_turnover、318711 domain_rules_plane_combined、318712 site_switch_rigid_rates、318713 domain_states、318714 site_switch_point_add_combined、318715 point_workers_rigid_rates_pair。
- `exit=0` 318716 domain_output_sphere、318718 domain_coupled_resume_axial_bulk、318719 point_workers_rigid_transit、318720 surface_workers、318721 contact_states_forms、318722 point_workers_rigid_rates_transfer、318723 site_switch_point_add_axial。
- `exit=0` 318724 anchor_replay_reference、318725 domain_output_flat、318726 site_switch_conditional_join、318727 site_switch_wide_add、318728 site_switch_point_add_axial_bulk、318729 domain_rules_rotate_one、318730 surface_workers_frames。
- `exit=0` 318731 contact_observables、318732 site_switch_point_add_bulk_axial、318733 domain_rules_sphere_one、318734 site_switch_join_history、318735 site_switch_compartment_switch_distinct_pair_2、318736 site_switch_compartment_states_middle、318737 population_observations。
- `exit=0` 318738 site_switch_rigid_sequence、318739 site_switch_assembly_observables_early0_3_1、318740 site_switch_compartment_states_last、318741 site_switch_wide_sphere_add、318742 point_workers_plane、318743 site_switch_compartment_switch_shared_reverse_3、318744 site_switch_compartment_states_only。
- `exit=0` 318745 site_switch_surface_sequence、318746 dynamic_observations、318747 site_switch_compartment_switch_overlap_pair_1、318748 site_switch_compartment_switch_middle、318749 point_workers_axial、318750 site_switch_wide_rates、318752 site_switch_state_release_early1_1。
- `exit=0` 318753 site_switch_compartment_switch_last、318754 site_switch_surface_exchange、318755 dynamic_observations_coupled、318756 site_switch_compartment_switch_only、318757 site_switch_assembly_observables_early1_1_0、318758 point_workers_sphere、318759 site_switch_wide_states。
- `exit=0` 318760 site_switch_compartment_switch_distinct_reverse_4、318761 site_switch_compartment_switch_after_switch、318763 site_switch_compartment_transit、318764 mixed_observations、318765 site_switch_compartment_switch_switch_first、318766 site_switch_compartment_switch_shared_pair_1、318767 point_workers_offset。
- `exit=0` 318769 site_switch_wide_population、318770 site_switch_assembly_observables_early1_1_1、318771 site_switch_compartment_switch_switch_after_transfer、318772 site_switch_compartment_states、318773 site_switch_surface_contacts_g2、318774 site_switch_compartment_switch_overlap_reverse_3、318775 site_switch_state_release_early0_1。
- `exit=0` 318776 site_switch_compartment_switch_switch_middle、318777 point_workers_rigid_release、318778 site_switch_surface_contacts_g3、318779 site_switch_state_release_early1_3、318781 site_switch_assembly_observables_early0_1_0、318784 site_switch_compartment_switch_control、318785 site_switch_compartment_switch_switch_pair。
- `exit=0` 318786 site_switch_assembly_observables_early1_3_0、318787 site_switch_assembly_observables_early0_1_1、318788 point_workers_rigid_edits、318790 site_switch_compartment_switch_switch_reverse、318791 site_switch_assembly_observables_early1_3_1、318792 site_switch_surface_prefix_reference、318793 site_switch_assembly_observables_early0_3_0。
- `exit=0` 318794 site_switch_rigid_sequence_distinct、318796 site_switch_rigid_sequence_shared、318797 site_switch_surface_cluster_reference、318798 site_switch_rigid_sequence_overlap、318800 site_switch_wide_population_distinct、318802 site_switch_wide_population_shared、318804 site_switch_wide_population_overlap。
- `exit=0` 318806 site_switch_wide_population_all、318807 site_switch_surface_timeline_both、318808 compartment_rates_transfer_retry、318809 site_switch_wide_population_ordinary、318810 site_switch_surface_capacity_small、318811 point_workers_rigid_rates_pair_driver、318813 site_switch_surface_capacity_single_small。
- `exit=0` 318814 point_workers_rigid_rates_transfer_driver、318815 site_switch_surface_rates_reference、318816 site_switch_surface_capacity_turnover、318817 site_switch_surface_capacity_single_turnover、318818 downstream、318819 site_switch_surface_capacity_placement、318820 domain_pair_states。
- `exit=0` 318821 site_switch_surface_capacity_single_placement、318822 history_compare_join、318823 gui_exchange_forms、318824 gui_parallel_mixed、318825 contact_edits_mpi、318826 gui_parallel_dynamic、318827 gui_parallel_contacts。
- `exit=0` 318828 gui_parallel_coupled、318829 gui_parallel_counts、318832 gui_parallel_models、318833 gui_parallel_population。
- `exit=1` 318666 domain_planes、318702 compartment_rates_transfer、318706 compartment_rates_pair、318762 site_switch_surface_contacts_group、318768 site_switch_surface_contacts_both、318782 site_switch_compartment_switch_distinct_pair_2_stock、318783 site_switch_surface_contacts_g4。
- `exit=1` 318789 site_switch_surface_prefix、318795 site_switch_surface_cluster_plain、318799 site_switch_surface_cycles_threshold、318801 site_switch_surface_timeline、318803 site_switch_surface_timeline_surface、318805 site_switch_surface_timeline_center、318812 site_switch_surface_rates。

<!-- 9gb-end -->

## 9hg 刚体变速的并行续跑

- `a93e77343f0f847f53c796c02ddfa7c66a1caa6e` 上的 318582、318583、318584 分别验证种群变动、隔室内成键、进出隔室。六种执行配置共 [1,080 个运行段](reports/9hg/README.md)，660 个与串行对照逐文件相同，60 条历史在整段运行和中途切换配置后都和 9hd、9hf 的末步存档一致。
- 318585 从原目录复算 19,872 个文件，318586 用 e3ef775 复核通过。[复现](TESTING.md#rigid-rate-changes-across-workers)。这些对照针对确定性运行，独立保留分布式验收和 #237。

## 9hf 隔室穿越与同侧成键变速

- 求解器 `cef77aa34aa4ab20982f94020d8bfd64d5db1add`，允许同一步两次变速，旧相遇速率存入 v46。318567、318568 以及修复后的 318575、318576 通过 727 项串行和 628 项功能检查，范围重叠。318570 和 318571 暴露的 [#236](https://github.com/LifeWorks/GROOVE/issues/236) 已修复，保留 TX1 行末格式。
- 318572 的 120 条穿越历史有 50 次进入、37 次离开。318574 的 48 条同侧反应历史中 24 条用到 v46。[全部 168 条](reports/9hf/README.md) 有 336 次原生续跑，336 次标记回读和 168 次原版导入。返回 C++ 的计数与随机数状态全部一致，末帧 167/168 完全一致。
- 318574 退出 1。保留 [#237](https://github.com/LifeWorks/GROOVE/issues/237) 的逐帧失败，1,272 帧中有 1 帧的一个坐标舍入不同。318577 复算、318579 复核通过。[命令](TESTING.md#compartment-rate-edits)。

## 9he 整分子位点排序和输入清单

- 当前求解器 `42fe1229f48ac6ee087cdf1681eae1e8cd7168a0`，318553 的 725 项串行检查及 318554 的 626 项功能检查通过。318555–318560 在体相、双来源和多锚点模型中反序或循环移动位点，保留原有作用顺序和计数。支持 `0` 和大小写混合的 `NULL`。
- [256 条历史](reports/9he/README.md) 与原位点顺序对照一致。200 个原版导入通过，56 个需要 RX1。#164 的 2 个 XYZ 差异仍保留。318563 复算、318565 验证通过。[命令](TESTING.md#whole-body-site-order)。
- [#235](https://github.com/LifeWorks/GROOVE/issues/235) 在 93eb05d 修复。318561、318562 使用 42fe122 的源文件，合计 554 个文件逐项核对成功，23、66 个输入通过，2 个已知阻塞。后续同版回归包含 9ha–9he。

## 9hd 刚体增减期间多次变速

- 求解器 `bcc7ae441f52cd5ba7d541fafa932861177b640e` 支持单类型刚体边增减边更改成键和解离速率。318540 的 724 项串行检查和 318541 的 625 项功能检查通过，范围有重叠。创建、移除速率保持原值。
- 318542–318545 的 [#234](https://github.com/LifeWorks/GROOVE/issues/234) 在脚本 ac2241a 修复。318546–318549 的 [576 条历史](reports/9hd/README.md) 完成 1,728 次原生续跑和 2,304 次 Rust 导出再导入。318550 复算，318552 核验全部原始结果。144 条使用 v45，114 个切点带刚解离的粒子对，288 对标签对照一致。[复现](TESTING.md#rigid-turnover-rate-edits)。
- 下一轮纳入以上四组。独立 C++ 和 Rust 自身交换分别记录，保留 #208 与 #222 的原始结论。

## 9hc 双来源声明顺序

- `2b0b5d5ef733eccdeaffb47f8db7a4fe40658383` 按创建产物的类型匹配声明，按输入顺序抽样。318519、318520 通过 722、624 项，范围重叠。318521–318524、318526–318530 的 [288 条历史](reports/9hc/README.md) 计数、坐标、随机数、标签、原生及双向续跑都通过。
- 318535 复算标签和分配记录，318536 用原始文件复核。每组 73 次创建，仅反序时 12 条历史改变，与对应 C++ 输出一致。[复现命令](TESTING.md#two-source-declaration-order)。
- 9554c21 增加两个高反应速率的积分样本，318531 的 69 项物理对照、6 项平面单元测试以及 318534 的 723 项串行检查通过。求解器实现最近一次修改为 2b0b5d5。下轮综合回归纳入 9ha、9hb、9hc 和 9fz，保留 #208 与 #222 原始结果。

## 9hb 归档平面重放

- [32 条平面历史](reports/9hb/README.md) 在 b6cc898 的 318517 全部匹配原生四次编辑和最终快照，原生续跑和 RX1 再读一致。24 个可用的 C++ 导入相符，16 个中等速率回传逐字复现输入。原速率的 8 个父存档、16 个回传仍未取得。318516 的 #233 已修复，318525 通过原始数据核验。
- 318490 的中等速率对照匹配 25 个文件和 100 个积分值。高反应速率只算出前 4 个所需积分，下一行达到 840 秒时间上限。318478 是另一档速率的分行诊断，单列进度。[复现命令](TESTING.md#replaying-archived-planar-histories)。

## 9ha 球内刚体增减

- b03a141 支持单模板在球内创建和移除，按球体体积计算来源强度。沿用原有的球内放置、刚体运动和几何条件。318496、318497 在串行交换的相对坐标断言失败，#231 已改为沿用逐坐标误差小于 1e-12 的判据，其余字段及原生存档仍逐字对比。318500 发现对照变量重名，见 #230。
- `6465d131cf84111e153cb7224f323a49d6ac934d` 的 318504 通过 721 项，318505 通过 623 项，范围重叠。318506 复测 96 例盒内模型。318498、318499 使用盒内参考，未取得首例。318503 改用 311745 球形参考，取得 18 行后未能完成 3-loss-17-0，见 #232。
- 9db45bc 仅修改驱动。318508、318510–318513 将五种标签的原生分段和 RX1 读回与外部参考分开验证。318509 只做创建的球形参考对照。318514 汇总、318515 复核 [480 条历史](reports/9ha/README.md)，两种续跑各 960 次、125,885 个位置通过。48 个独立创建对照的坐标和随机数全部一致，P 状态创建计数有 24 个差异，见 #105。[复现命令](TESTING.md#spherical-rigid-turnover)。

## 9ga 维护前首轮同版回归

318564 归档、318566 逐一复验 760 份[原始结果](reports/9ga/raw.zip)，[读取方法](TESTING.md#offline-overnight-evidence)。

- 00:22 CST 已取得[全部 217 条终态](reports/9ga/receipts.tsv)，318502 复核 [329 张表](reports/9ga/tables.tsv)、日志摘要和短存档。193 个作业退出 0，24 个非零，详见[问题、修复及最终判据](reports/9ga/README.md)。统计检验 185/186，#208 仍为 27/28。318452 在 27 行后被 PBS 终止，318494 单独补跑末组，合并结果 29/32 与 9ez 一致。[复核命令](TESTING.md#overnight-regressions)。


- 2026-12-21 23:30 CST 已核对在跑作业并启动。固定提交 `f9b5e3c25949b6484a99b0d8f18238f28d7f6d5b`，最近的求解器修改为 `df0ee44e0395aad4192bb398751aa24a9981fae9`。两者之间只改了两个 PBS 驱动。首轮从 [9cv](TESTING.md#candidate-13921dc) 覆盖范围扩展，旧提交结果分开记录，保留 #208 原始 27/28 判定和 9ff 独立诊断。
- 318248 强弱扩展、318250 统计、318252 串行检查、318254 发布构建功能测试已提交。所有实际参数见[首轮作业清单](reports/9ga/queue.tsv)，每个作业的日志为 `target/pbs/<作业号>.bcm11/job.log`，结果与日志同目录。
- 同版 PBS 作业号见下方追加记录。按[维护前回归排期](MAINTENANCE_RECOVERY.md#维护前回归排期)处理失败、复测和冻结。

### 首轮初判和独立复测

- 318258 的 7 项失败来自缺失的输入文件。#224 在 8e0d44a 更新打包脚本。318286 测试同一求解器，39/39 通过。318305 保留 #208 的 27/28。318307 为独立诊断。
- 318255 的发行包经 318290 核对 92/92。318332 的 92 组下游读取计 253,028 个原子，随后历史末步摘要只有 88/92 相符。318442 的初版诊断假定第 97 步接触数相同，#227 改按端点比较。318472 读完 368 段 PSF，十个有差异的检查点用新旧存档续到第 400 步均与直跑相同。#175 前后重算都与新版一致，未支持 #175 为分叉点。318479 以 1f8ce4e、3e95835 重放，10/10 分别对应原版和新版存档，定位为 #172。新旧续跑均与直跑相同。
- 9fz 的 318236、318237 在 df0ee44 通过 719、621 项，范围重叠。318238 重放有状态宽模板。318239–318241 对 CSV 头的计数错误见 #223。首轮无状态刚体双来源及可变种群最初使用了固定种子的几何，4e4828a 用每个种子的初帧构造接触，保留拒绝记录，318375、318380、318383、318386、318387、318389 重跑。
- #225 在 `f59d9176cf3306bdfcc856eca7d590251320b304` 修复创建反应先于可逆反应的全局编号。318392 的 20 例创建输入全部支持双向续跑。318423、318425、318427、318430、318433、318435、318437、318439 分开检查标签。318391、318393 新测试通过，但两项既有表面变速测试失败，另建 #226。
- `4308a356040b7f5eec19f77193cd54226d947069` 保留变速之前的产物次序。318454 通过 720 项。318456 通过 622 项功能测试，两组范围重叠，318458、318460、318462、318464、318466 复测表面变速、追加、容量及接触。318466 保留 #183 的 7/8，和 318453 一致。318481 用 997bf46 驱动复测可变种群。此组独立于 9ga。

- #228 的 318379 在 601 秒被 PBS 终止，调度器给出 -29，输出表为空，判为未完成。997bf46 在脚本完整执行后才记成功，并用 `rust/tools/pbs_receipts.py` 获取实际状态。
- #229 记录 C++ 有限速率积分表的 3 个负值。保留原始数据，见 [9fp](#9fp-纯平面串行验证)。
- 318485 对照 9cv 有 62 张公共结果表逐字节相同，归档 177 和 377 个文件的内容均与固定提交相符。318394 的 792 次编辑和 318407 的混合模型都已完成。对照 [9fz](reports/9fz/README.md) 时将首轮和修复后的复测分开。

<!-- 9ga-begin -->

12-22 00:22 CST 已登记的 217 个作业均已对照[调度终态](reports/9ga/receipts.tsv)复核。

- `exit=0` 318248 domain_scale、318250 domain_physics、318252 serial_ci、318254 functional、318255 package、318256 neighbors、318257 candidates。
- `exit=0` 318244 body_anchor_distinct、318247 body_anchor_shared、318253 body_anchor_plain、318259 fiber_modes、318260 domains、318261 contests、318262 shards。
- `exit=0` 318263 edits、318264 crowded_plane、318265 serial_offline、318266 dense_plane、318267 thread_package、318268 fiber_lines、318269 suite。
- `exit=0` 318270 wire_migration、318271 secondary、318272 explicit_cluster、318273 rayon、318274 state_release、318275 transfer、318276 body_add。
- `exit=0` 318277 state_competition、318278 sphere_add、318279 state_binding、318280 dynamic_add、318281 concurrent、318282 competition、318283 crossing。
- `exit=0` 318286 space_retry、318287 point_observables、318288 legacy_peer、318289 state_population、318290 continuation、318291 state_control、318292 macro_rates。
- `exit=0` 318293 consumers、318294 switch_modes、318295 switch_observables、318296 physics_controls、318297 domain_rules、318298 mixed_placement、318299 domain_coupled。
- `exit=0` 318300 domain_competition、318301 domain_coupled_contact、318302 domain_coupled_pop1、318303 domain_rotation、318304 domain_coupled_pop2、318306 domain_coupled_pop3、318307 domain_lateral。
- `exit=0` 318308 domain_coupled_sphere1、318309 domain_fiber、318310 domain_coupled_sphere3、318311 domain_coupled_resume1、318312 domain_fibers、318313 domain_output、318314 domain_coupled_resume2。
- `exit=0` 318315 domain_output_events、318316 domain_sphere、318317 domain_output_snapshots、318318 domain_coupled_resume_sphere、318319 domain_contact、318320 domain_coupled_resume_flat、318321 domain_output_sparse。
- `exit=0` 318322 domain_contact_dynamic、318323 domain_coupled_resume_combined、318324 domain_output_rotation、318325 domain_coupled_resume_axial、318326 domain_states、318327 domain_coupled_resume_axial_bulk、318328 domain_output_flat。
- `exit=0` 318329 domain_rules_rotate_one、318330 domain_rules_sphere_one、318331 domain_output_combined、318333 domain_rules_rotate_both、318334 gui_reactions_forms、318335 domain_output_axial、318336 contact_edits_serial。
- `exit=0` 318337 domain_rules_sphere_both、318338 domain_output_axial_bulk、318339 domain_rules_plane_flat、318340 domain_rules_plane_combined、318341 domain_output_sphere、318342 contact_states_forms、318343 anchor_replay_reference。
- `exit=0` 318344 site_switch_wide_add、318345 contact_observables、318346 population_observations、318347 site_switch_wide_sphere_add、318348 dynamic_observations、318349 site_switch_wide_rates、318350 dynamic_observations_coupled。
- `exit=0` 318351 site_switch_wide_states、318352 mixed_observations、318353 site_switch_wide_population、318354 mixed_observations_exchange、318355 site_switch_wide_population_control、318356 legacy_xyz_forms、318357 site_switch_conditional_edits。
- `exit=0` 318358 legacy_xyz_mixed、318359 site_switch_rigid_rates、318360 surface_workers、318361 site_switch_conditional_join、318362 surface_workers_frames、318363 site_switch_join_history、318364 site_switch_rigid_sequence。
- `exit=0` 318365 point_workers_plane、318366 site_switch_surface_sequence、318367 point_workers_axial、318368 site_switch_surface_exchange、318369 point_workers_sphere、318370 site_switch_compartment_transit、318371 point_workers_offset。
- `exit=0` 318372 site_switch_compartment_states、318373 domain_pair_states、318374 point_workers_rigid_release、318375 body_bulk_distinct_retry、318376 site_switch_compartment_switch_control、318377 gui_exchange_forms、318378 point_workers_rigid_edits。
- `exit=0` 318380 body_bulk_shared_retry、318381 point_workers_rigid_transfer、318382 site_switch_point_add_combined、318383 body_bulk_plain_retry、318384 point_workers_rigid_transit、318386 body_dual_distinct_retry、318385 site_switch_point_add_axial。
- `exit=0` 318387 body_dual_shared_retry、318388 site_switch_point_add_axial_bulk、318389 body_dual_plain_retry、318390 site_switch_point_add_bulk_axial、318394 contact_edits_mpi、318395 site_switch_compartment_states_middle、318396 gui_parallel_contacts。
- `exit=0` 318397 site_switch_compartment_states_last、318398 gui_parallel_counts、318399 site_switch_compartment_states_only、318400 site_switch_compartment_switch_middle、318401 site_switch_compartment_switch_last、318402 site_switch_compartment_switch_only、318403 gui_parallel_models。
- `exit=0` 318404 site_switch_compartment_switch_after_switch、318405 gui_parallel_population、318406 site_switch_compartment_switch_switch_first、318407 gui_parallel_mixed、318408 site_switch_compartment_switch_switch_after_transfer、318409 site_switch_state_release_early0_1、318410 site_switch_compartment_switch_switch_middle。
- `exit=0` 318411 site_switch_assembly_observables_early0_1_0、318412 site_switch_compartment_switch_switch_pair、318413 site_switch_assembly_observables_early0_1_1、318414 site_switch_compartment_switch_switch_reverse、318415 site_switch_assembly_observables_early0_3_0、318416 site_switch_compartment_switch_distinct_pair_2、318417 site_switch_assembly_observables_early0_3_1。
- `exit=0` 318418 site_switch_compartment_switch_shared_reverse_3、318419 site_switch_compartment_switch_overlap_pair_1、318420 site_switch_state_release_early1_1、318421 site_switch_assembly_observables_early1_1_0、318422 site_switch_compartment_switch_distinct_reverse_4、318424 site_switch_compartment_switch_shared_pair_1、318426 site_switch_assembly_observables_early1_1_1。
- `exit=0` 318428 site_switch_compartment_switch_overlap_reverse_3、318429 site_switch_state_release_early1_3、318432 site_switch_assembly_observables_early1_3_0、318434 site_switch_assembly_observables_early1_3_1、318436 site_switch_rigid_sequence_distinct、318438 site_switch_rigid_sequence_shared、318440 site_switch_rigid_sequence_overlap。
- `exit=0` 318441 site_switch_wide_population_distinct、318443 site_switch_wide_population_shared、318444 site_switch_wide_population_overlap、318445 site_switch_wide_population_all、318446 site_switch_wide_population_ordinary、318447 gui_parallel_dynamic、318448 gui_parallel_coupled。
- `exit=0` 318450 site_switch_surface_rates_reference、318457 site_switch_surface_prefix_reference、318461 site_switch_surface_cluster_reference、318469 site_switch_surface_timeline_both、318470 site_switch_surface_capacity_small、318471 site_switch_surface_capacity_single_small、318473 site_switch_surface_capacity_turnover。
- `exit=0` 318474 site_switch_surface_capacity_single_turnover、318475 site_switch_surface_capacity_placement、318476 site_switch_surface_capacity_single_placement、318479 history_compare_join。
- `exit=1` 318242 body_dual_distinct、318243 body_bulk_distinct、318245 body_dual_shared、318246 body_bulk_shared、318249 body_dual_plain、318251 body_bulk_plain、318305 domain_planes。
- `exit=1` 318332 downstream、318431 site_switch_compartment_switch_distinct_pair_2_stock、318442 history_compare、318449 site_switch_surface_rates、318451 site_switch_surface_contacts_group、318453 site_switch_surface_contacts_both、318455 site_switch_surface_prefix。
- `exit=1` 318459 site_switch_surface_cluster_plain、318463 site_switch_surface_cycles_threshold、318465 site_switch_surface_timeline、318467 site_switch_surface_timeline_surface、318468 site_switch_surface_timeline_center、318472 history_compare_retry、318494 site_switch_surface_contacts_g4。
- `exit=-29` 318379 site_switch_point_add_flat、318452 site_switch_surface_contacts_replay。
- `exit=101` 318258 space。

<!-- 9ga-end -->

当前开发阶段为 **9gc**，先核对[维护前排期](MAINTENANCE_RECOVERY.md#维护前回归排期)和本页顶部的最新记录。已完成[分区移除变速](#9hp-解离移除与游离移除变速)、[催化并行续跑](#9ho-催化变速的并行重启)、[分区催化变速](#9hn-交错声明的分区催化变速)、[解离变速](#9hm-解离路径和游离动作分别变速)、[分区点粒子变速](#9hl-分区点粒子种群变速)，另见[单向变速](#9hi-刚体单向反应变速)、[隔室解离位移](#9hh-隔室解离位移)、[第二轮回归](#9gb-维护前第二轮同版回归)、[并行变速](#9hg-刚体变速的并行续跑)、[隔室变速](#9hf-隔室穿越与同侧成键变速)、[位点顺序](#9he-整分子位点排序和输入清单)、[种群变速](#9hd-刚体增减期间多次变速)、[双来源声明顺序](#9hc-双来源声明顺序)、[平面重放](#9hb-归档平面重放)、[球内刚体增减](#9ha-球内刚体增减)、[刚体来源及锚点](#9fz-恢复点)、[纯平面串行验证](#9fp-纯平面串行验证)、[阶段清单](PLAN.md#issue-101-work-list)。最近一次同版回归见 [9gc](reports/9gc/README.md)。

## 9cv 后的恢复点索引

**9fa–9fl 旋转、平面、轴向及球内分区**

- [球内动态粒子](#9fl-恢复点)、[近壁统计](#9fk-恢复点)、[球内分区运动](#9fj-恢复点)、[轴向分区输出](#9fi-恢复点)、[轴向统计对照](#9fh-恢复点)
- [分布式轴向点和换轨](#9fg-恢复点)、[游离点独立复验](#9ff-恢复点)、[点粒子分区输出](#9fe-恢复点)、[平面及半空间统计](#9fd-恢复点)、[平面与混合点反应](#9fc-恢复点)
- [旋转扩散统计](#9fb-恢复点)、[分布式二聚体旋转](#9fa-恢复点)

**9er–9ez 膜簇、有限位点与确定性续跑**

- [单规则并行续跑](#9ez-恢复点)、[平面单杆存档](#9ey-恢复点)、[单规则有限位点](#9ex-恢复点)、[球面簇反射对照](#9ew-恢复点)、[反射偏移的运算顺序](#9ev-恢复点)
- [有限位点竞争](#9eu-恢复点)、[四种杆的连续变速](#9et-恢复点)、[平面载体与重复捕获](#9es-恢复点)、[四种膜杆的反复解离](#9er-恢复点)

**9ed–9eq 多位点、隔室及膜反应**

- [球面簇自然回退](#9eq-恢复点)、[单类膜杆先变速再追加](#9ep-恢复点)、[双杆接触变速](#9eo-恢复点)、[膜模型交错变速](#9en-恢复点)、[隐式膜串行交换](#9em-恢复点)
- [隐式膜连续追加](#9el-恢复点)、[交错追加与变速](#9ek-恢复点)、[刚体变速](#9ej-恢复点)、[结合前接触记录](#9ei-恢复点)、[条件速率](#9eh-恢复点)
- [多位点刚体追加](#9eg-恢复点)、[隔室辅助状态](#9ef-恢复点)、[多位点种群](#9ee-恢复点)、[多位点状态约束](#9ed-恢复点)

**9dt–9ec 接触统计、动态种群和追加**

- [重新启用接触](#9ec-恢复点)、[追加与关闭接触](#9eb-恢复点)、[分区追加](#9ea-恢复点)、[分区续跑变速](#9dz-恢复点)、[合并放置通知](#9dy-恢复点)
- [动态种群统计](#9dx-恢复点)、[亲本生成](#9dw-恢复点)、[结合和移除](#9dv-恢复点)、[独立种群归属](#9du-恢复点)、[接触切换统计](#9dt-恢复点)

**9dj–9ds 分布式反应、输出及状态**

- [分区接触切换](#9ds-恢复点)、[游离和解离联动](#9dr-恢复点)、[状态配对](#9dq-恢复点)、[独立状态归属](#9dp-恢复点)、[事件合并](#9do-恢复点)
- [复合体快照](#9dn-恢复点)、[逐步日志](#9dm-恢复点)、[分区输出](#9dl-恢复点)、[多规则统计](#9dk-恢复点)、[多规则归属](#9dj-恢复点)

**9cw–9di 串行交换、观测及下游工具**

- [末帧重排](#9di-恢复点)、[混合存档](#9dh-恢复点)、[独立状态与生成移除](#9dg-恢复点)、[联动状态](#9df-恢复点)、[动态点对](#9de-恢复点)
- [独立生成移除](#9dd-恢复点)、[追加与变速](#9dc-恢复点)、[接触计数](#9db-恢复点)、[跨平台复核](#9da-恢复点)、[轨迹导入](#9cz-恢复点)
- [存档交换恢复点](#9cy-恢复点)、[接触切换恢复点](#9cx-恢复点)、[GUI 反应](#9cw-恢复点)

**较早版本**

参见 [9cv](#9cv-恢复点) 和[上一轮回归](#9cu-恢复点)。

此前为 **9ct**，先读[恢复点](#9ct-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9cr**，先读[恢复点](#9cr-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9cd**，先读[恢复点](#9cd-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9cc**，先读[恢复点](#9cc-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9cb**，先读[恢复点](#9cb-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9ca**，先读[恢复点](#9ca-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9bz**，先读[恢复点](#9bz-恢复点)和[计划](PLAN.md#acceptance-review-and-next-work)。

此前为 **9bi**，先读[恢复点](#9bi-恢复点)、[本轮报告](reports/9bi/README.md)、[MPI 消息说明](mpi/README.md#legacy-neighbor-messages)和[计划](PLAN.md#next-serial-checkpoint-tests)。上一阶段 9bf 的[低解离率统计](reports/37a2b3eaa688/README.md#低解离率统计)已归档。

此前为 **9be**，参见[恢复点](#9be-恢复点)。

此前为 **9bd**（2026-12-20）。先读[功能矩阵](FEATURE_MATRIX.md)、[特殊存档核查](CHECKPOINT_MATRIX.md)和[运行记录](#9bd-恢复点)。

此前为 **9bc**，Rust `567d38852001`，C++ `e70069b77426`。先读[阶段报告](reports/567d38852001/README.md)、[恢复操作](#9bc-恢复点)和[下一轮计划](PLAN.md#next-serial-checkpoint-tests)。

此前为 **9bb**，最终求解器 `9df5cf2ce0dd`。先读[阶段报告](reports/9df5cf2ce0dd/README.md)、[恢复操作](#9bb-恢复点)、[存档审查](ARCHIVE_AUDIT_2026-12-19.md)和[下一轮计划](PLAN.md#next-serial-checkpoint-tests)。

此前为 **9ba**，主提交 `ea5cc6e5f4f2`，v16 修正 `0b7e177bda64`。先读[核验报告](reports/ea5cc6e5f4f2/README.md)、[存档审查](ARCHIVE_AUDIT_2026-12-19.md)、[恢复操作](#9ba-恢复点)和[下一轮计划](PLAN.md#next-serial-checkpoint-tests)。

此前为 **9az**，求解器 `16a045d51067`。先读[阶段报告](reports/16a045d51067/README.md)、[恢复操作](#9az-恢复点)和[下一轮计划](PLAN.md#next-serial-checkpoint-tests)。本阶段 PBS 作业已结束。重计算、完整回归和计时都提交 PBS。

此前为 **9ay**，求解器 `482cb62c75ac`。先读[阶段报告](reports/482cb62c75ac/README.md)、[恢复操作](#9ay-恢复点)和[下一轮计划](PLAN.md#next-serial-checkpoint-tests)。本阶段所有 PBS 作业均已结束。

上一阶段为 9ax。求解器 `8c8a86a` 和 `a8ac1ce`。先读[阶段报告](reports/a8ac1ce55014/README.md)和[恢复点](#9ax-恢复点)。本阶段作业均已结束。上一阶段 9aw 的求解器为 `7a44d47`，历史对照与不均匀 MPI 分区测试为 `02f5926`，见[9aw 报告](reports/7a44d4797da7/README.md)。

此前 `df3662f`，见[簇碰撞、可逆增删、v16/v17 交换和 MPI](reports/df3662f93c71/README.md)。此前 `6120304`，见[显式平面交换、簇重试和混合事件](reports/6120304655de/README.md)。此前 `e5cf4c2` 对应[簇检查、粒子增减与高速率验证](reports/e5cf4c2768ad/README.md)。此前 `14afba3` 对应[单粒子多锚点交换和释放修正](reports/14afba39b3c8/README.md)。此前 `093438f` 对应[六位点薄盒存档交换和第 10 步诊断](reports/093438f6446d/README.md)。此前 `ccdd768` 对应[五类型存档交换与跨模式恢复](reports/ccdd768ba5fc/README.md)。此前 09c49ae 对应 [三类型条件适配器存档交换](reports/09c49ae179c4/README.md)。此前 823eb50 对应 [v14 间接结合与轴向伙伴的存档交换](reports/823eb50c694f/README.md)。此前 4e1605f 对应 [膜吸附后平面结合的方向修复](reports/4e1605fdfe04/README.md)。此前 a25ef3f 对应 [固定隐式膜二聚体存档交换](reports/a25ef3f7b344/README.md)。此前 724e084 对应 [同位点竞争与跨模式恢复](reports/724e084b52be/README.md)。此前 43bc84b 的 [条件反应和断点验证](reports/43bc84b50f71/README.md) 可独立复核。此前的 [多类型组装验证](reports/9b2425ae5ec2/README.md) 对应 9b2425a。1–64 核实测对应 8c93822，见 [并行验证报告](reports/8c938223ce1d/README.md)。路线为 Serial → Rayon → MPI + Rayon。根工作区和原 MPI 工作区不依赖 Rayon。按文末 P1–P6 和 TESTING.md 恢复，1–64 线程复现与性能实测均已完成。P0 是已测模型的串行基线，仓库整体仍有未验证范围。

第 9au 阶段完成 P0 双位点链增长和断点恢复对照，盒内及球内固定数量的可逆点对（含部分耦合状态切换）已支持 C++ 检查点导入和写回。额外清单 68 份输入有 55 份独立模型和 5 份追加输入通过校验，另 3 份可用 --template，2 份需用 --legacy-copies 指定数量，1 份可用 --template-dir 明确选择测试目录。另有 1 份速率冲突和 1 份需要基础模型的续跑文件。VALIDATE_SUITE 模型校验 23/23，结构校验 23/23。点模型检查点为 v4，双站点为 v5，记录转移时为 v6，更多站点为 v7，单类型隐式面为 v8，显式膜定位为 v9，隐式膜定位为 v10，盒内添加后为 v11，独立移除池需存储抽样次序时为 v12，点对变更速率后为 v13，多类型隐式面网络为 v14，多锚点为 v15，显式面网络为 v16，隔室为 v17，变数量体相组装为 v18，显式平面状态为 v19，双来源为 v20，球内旋转网络为 v21，双位点球面杆为 v22，断环后需保留未投影边的多锚点状态为 v23。薄盒第 10 步的轨迹差异已定位到原版网格漏检，保留 Rust 的重叠检查。完整仓库迁移仍在进行。基线是 `8159fc9`。9aw 修改了 C++ 串行入口和隔室读写。Makefile、CMake、MPI 入口和样例保持原样。历史探针用 `8159fc9` 源码。Rust 工作保存在本地 rust-rewrite 分支。退出后应回到同一工作区，先检查当前分支及未提交的改动。

## 重新进入

```bash
git status --short --branch -uall
git log -3 --oneline
qstat -u fengs
cat rust/PLAN.md rust/STATUS.md
bash rust/reports/567d38852001/verify.sh --local
cargo test --locked --offline -j1 --test coupled compartment:: -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
cargo test --locked --offline -j1 --test coupled serial_explicit_plane -- --test-threads=1
cargo test --locked --offline -j1 --test coupled serial_anchor_simultaneous -- --test-threads=1
```

打开 [使用说明](README.md) 和 [测试说明](TESTING.md)。最近的发布和跨模式记录见 `tail target/pbs/316095.bcm11/job.log` 和 `tail target/pbs/316096.bcm11/job.log`。其他项目的 PBS 作业保持原样。大计算只通过 PBS，登录节点使用单任务小测试。

## 独立粒子串行版基线

- 根 Cargo 工作区，纯 Rust 库与 CLI，离线构建，独立 Rust CI。输入结构、模型校验、状态分组、单站点规则、MT19937、刚体平移旋转、反射盒、生成和移除、状态切换、坐标导入、XYZ、PDB、PSF、计数表、直方图、原生检查点与受限 C++ 导入均已有实现。源码在 `rust/src`，测试在 `rust/tests`。
- `--inspect` 可以读取 VALIDATE_SUITE 非备份输入 23/23 的块结构。独立粒子阶段仅 `create_destroy/create.inp` 与 `unimolecular_reverse/uni_reverse.inp` 通过 `--check`，已跑缩短版。该数字仅统计这套输入。
- PBS `311146.bcm11` 参考编译及对照成功，GCC 11.5.0、GSL 2.6、seed 123。Rust 两个样例的 10 帧坐标、计数 CSV、初始 XYZ、PSF、单体表与直方图通过回归。create_destroy 第 39 帧实际 270 行，C++ 头写了 274，Rust 采用 270。原始文件在 `target/pbs/311146.bcm11/{create_destroy,unimolecular_reverse}/DATA`。两个 C++ restart.dat 均已手动导入核对末帧坐标。
- 原生检查点保留随机数，17 步分段到 39 步与连续执行的检查点逐字节相同。C++ 导入只支持单站点无结合点粒子，使用 -f 的规则和显式新种子。旧 RNG 文件和完整 C++ 重启写回尚未移植。
- 登录节点格式、Clippy、严格 rustdoc 及 25 项轻量测试通过。PBS `311168.bcm11` 首轮统计成功。基线 PBS `311170.bcm11` 发布构建通过 26 项测试，含 6 个单元、19 个集成和 1 个文档测试，exit=0。128 种子状态占比 0.661458，理论 0.663973。平均生成存量 570.734375，理论 573.212348。详细阈值见 TESTING.md。
- `rust/pbs/run.pbs` 已通过 bash 语法检查。实际提交过 reference.pbs 和 validation.pbs。远程 GitHub Actions 尚未执行。测试不依赖 target 下保留的作业目录。清理 target 前先保留需要的原始输出。

## 第 6a 阶段进度与验收

- `complex.rs` 和 `simulation.rs` 实现稳定粒子编号、双向连接、连通分量、删除和槽位复用。每个分量以最小成员编号为键。API 可整组替换连接，失败时保留原状态。支持环、并行边和拆分。固定连接的类型不能声明移除或状态变化。
- `rigid.rs` 按质量中心传播，成员共用平移和旋转。旋转后装不进盒子时整个提议取消。CLI 新增 Rust 专用 `--links FILE`。PSF、PDB、直方图和二聚体表使用分量信息。使用说明中的五粒子示例已实测，分段到 23 再到 60 与连续运行的 v2 检查点逐字节相同。
- `checkpoint.rs` 写 v2，保存编号、分配计数和规范化的连接。读取 v1 时按存储顺序分配编号。旧可执行程序生成的 v1 样例在 `rust/tests/fixtures/create_destroy/v1.rsdat`，保留原字节。测试覆盖校验和正确但结构错误的快照。
- `spatial.rs` 支持跨分量站点邻域和严格重叠查询。CLI `--contacts NM` 只读起始状态或恢复状态，输出 CSV。网格结果与逐对穷举一致。五粒子示例以 100 nm 查询时恰有 26 对，含表头共 27 行。查询不会阻止碰撞。
- 复用 `311146.bcm11` 的串行对象文件运行小型 C++ 对照程序，核对刚体属性、单次指定运动和低扩散阈值。27 个数值误差均小于 1e-13。脚本与复现方法见 TESTING.md。原 C++ 仓库源码未改动。
- PBS `311173.bcm11` 初测通过。补齐小于 1e-50 的平移扩散系数归零后，`311174.bcm11` 发布复测 exit=0，43 项全部通过（12 个单元、30 个集成、1 个文档测试）。8,192 个种子的平移均方位移为 1.500617 nm²，理论值 1.5 nm²，容差 0.081190 nm²。原 128 种子分布与 C++ 文件对照仍通过。登录节点轻量测试 41 项通过，2 项多种子测试按设计跳过。格式、Clippy、严格 rustdoc 与脚本语法检查通过。
- 第 6a 阶段只验证了固定连接和空间查询。原始 VALIDATE_SUITE 的可执行覆盖仍为 2/23。Rust 的固定连接文件是独立扩展。固定连接不能替代动态结合、解离和碰撞处理。

## 第 6b 阶段进度与验收

- 本地分支 `rust-rewrite` 的 `134a1db` 保存了第 6a 阶段。第 6b 阶段提交为 `e3f4e27`。未推送到远端。
- `pair.rs` 提供三维点粒子对的结合概率、密度比与历史校正。复用 PBS `311146.bcm11` 的对象和可执行文件生成 224 组对照值与三条短轨迹。两项接触极限的 C++ 密度比有相消误差，已用独立 70 位计算校验。复现脚本、误差阈值和例外见 TESTING.md。
- `binding.rs` 支持两种各有一个中心站点的各向同性点粒子、一个微观速率可逆规则、反射盒。已接入解离、结合、刚体平移、自由异类站点重叠重试、产物计数和 v3 快照。固定连接和独立粒子继续写 v2。动态模型拒绝固定连接混用和 C++ 重启导入。
- 种子 123，普通速率、快速结合解离、持续结合三条短跑的 33 帧 XYZ 和计数均匹配 C++。提取时核实并删除 C++ 重复的最后一帧和计数行。三组都在第 3 步保存再运行到第 10 步，最终快照与连续运行逐字节相同。已实测 README 中的 CLI 命令。
- 非备份 VALIDATE_SUITE 结构读取 23/23，原生 `--check` 为 3/23。新增 `bimolecular_reversible/rev_3D/parms3d.inp`。其余 20 个输入仍不支持。大范围多粒子碰撞顺序、平衡分布、性能和完整时长都未验证。第 6b 阶段按编号遍历，采用 64 次重试上限，已在 6c 调整。只检查未结合的异类站点。详见 README。
- 登录节点 53 项测试通过，4 项按设计留给 PBS。格式、Clippy、严格 rustdoc 和脚本语法通过。PBS `311219.bcm11` 发布验证 exit=0，57 项全部通过（15 单元、41 集成、1 文档）。作业启动时 HEAD 是 134a1db，日志记录的源码和测试 SHA-256 已核对。接触结合 3000/8192，理论 0.36819736。用 0.5 的测试解离概率，结果 1505/3000。原始 2,000 粒子输入运行 25 步，最后有 1 对结合，从第 10 步恢复与连续运行最终快照完全相同。未跑完整 700,000 次迭代。

## 第 6c 阶段进度与验收

- `serial_order.rs` 复现 C++ 盒内网格及邻居访问次序。空间查询仍按稳定编号返回。`binding.rs` 按原粒子顺序抽取位移，按结合先后选择解离对象，保留解离后概率为零的抽样。自由粒子碰撞按顺序重试，每个移动粒子最多 10 轮。重试耗尽且仍有自由异类站点重叠时，回退自由移动，必要时撤销受影响的解离。最后这层检查是 Rust 的保护措施。
- v3 连接行现在按结合次序保存。旧 v3 文件可读，已丢失的历史顺序无法推回。需要精确复现旧结果时请保留原提交和编译环境。v1/v2 回归仍通过。
- `reaction.rs` 新增不同类型三维点粒子的成对宏观速率转换，拒绝混用、超出或达到扩散上限的输入。`run_code_tests/BimolecularTest3D/parms3d.inp` 已通过 `--check`。此文件在验证套件之外。非备份 VALIDATE_SUITE 仍为 23/23 结构读取、3/23 原生校验。二维、同类结合和多站点反应仍未开放。
- 新增 8 个 C++ 参考案例，80 个时间步的 XYZ 帧、计数和 MT19937 游标全部匹配。每组第 1、5 步均保存后恢复，覆盖同一快照同时有二聚体和自由相遇历史，以及后结合的粒子编号更小的情况。首个分歧和修复细节见 TESTING.md。
- PBS `311340.bcm11` 在 n066 重编译 C++ 和 Rust，exit=0。24 个种子各 64 粒子运行 500 步，全部 1,224 个采样时点计数匹配。末态结合对数差的均值和标准误均为零。直方图按各时间块内行排序后完全一致。原始比较表见 `target/pbs/311340.bcm11/comparison/results.csv`。C++ -O0 和 Rust release 的进程用时中位数分别约 0.265、0.215 秒，峰值常驻内存最大值为 5,632、2,560 KiB。优化级别不同，这些数据仅用于记录本次运行。
- PBS `311342.bcm11` 首轮 64 项通过。固化 24 个种子的 120 个 C++ 输出摘要后，`311343.bcm11` 发布复测 exit=0，65 项通过（20 单元、44 集成、1 文档）。提交作业时 HEAD 为 e3f4e27，已核对发布作业中记录的 SHA-256。原始 2,000 粒子输入运行到第 25 步有 3 对结合，分段和连续运行快照一致。该输入的这一结果仅验证 Rust 续跑，未与 C++ 直接对照。登录节点 60 项轻量测试通过，5 项留给 PBS。格式、Clippy、严格 rustdoc、脚本语法均通过。
- 本轮只在本地 `rust-rewrite` 分支保存。用 `git log -3 --oneline` 查提交号。未修改原 C++ 源码，未推送远端。

## 第 6d 阶段进度与验收

- 第 6c 阶段保存于 `81fa67d`。本轮作业在该提交基础上使用工作区源码，原串行 C++ 程序来自 `311340.bcm11`。复现与刷新流程见 [TESTING.md](TESTING.md#population-and-symmetric-pair-references)。PBS `311397.bcm11` 用于定位原始差异，拥挤放置第 0 步 ID 17、批量解离第 2 步 ID 0 首次不同。以 `311398.bcm11` 的最终对照为准。
- `placement.rs` 按顺序检查相容站点，每次重放立即更新网格。部分指定坐标时保留给定中心，只重放未指定的点。给定点互相冲突或 50 轮后仍无法放置时明确报错。解离后沿 x 轴微移第一个反应端点 1e-9 nm，并限制在盒内。无法解除的重叠仍按原先策略回退。
- 二项分布在 `n min(p, 1-p) >= 14` 时使用纯 Rust BTPE。11 组 GSL 参考流的 704 个样本和每组随后的随机数均匹配。对照程序在 PBS 编译，Rust 运行不依赖 GSL。
- 现在支持单一类型、单个无状态中心站点的同类可逆结合。微观与宏观速率都已验证。动态模型仍限一个规则、各向同性平移、零旋转和反射长方体。保持 v3 快照格式，旧版本回归继续通过。相同输入要逐字节复跑时请保留同一求解器版本和工具链。
- PBS `311398.bcm11` 对照 exit=0。6 个案例共 111 帧 XYZ 和计数全部匹配，发布测试也核对了每个非初始步的 MT19937 游标。原 rev_3D 粒子数和速率不变，缩短到 25 步并逐步输出，最后 997 + 997 个自由粒子和 3 对结合，游标 297。拥挤放置末态为 0 对，40 对解离场景末态为 25 对。另有同类微观、宏观和三点竞争三组 10 步对照。
- **薄盒例外**。第七个案例为 60 × 60 × 5 nm，种子 123。初始坐标一致，第 1 步起不同。C++ 的四层 z 网格只查邻层，导致第 2 步无结合时 ID 7 和 31 的间距约为 1.544757 nm，低于 2 nm。Rust 保留径向范围内的全部候选并检查自由站点间距。第 25 步 C++ 有 6 对，Rust 有 5 对。此例只要求初始帧匹配，另测守恒、间距与断点续跑。
- PBS `311401.bcm11` 发布测试 exit=0，74 项通过（22 个单元、51 个集成、1 个文档）。两种点粒子模型各 8,192 个种子，均为接触结合 3000/8192，下一步条件解离 1505/3000，通过六倍标准误阈值。登录节点 68 项轻量测试通过，6 项留给 PBS。同类示例第 4 步恢复到第 10 步与连续运行最终检查点逐字节一致。

## 第 6e 阶段输入清单

- [validation.tsv](tests/fixtures/inventory/validation.tsv) 列出 23 个非备份样例的类型和反应声明数及模型校验结果。全部能读取结构，仍只有 3 个通过原生校验。20 个拒绝案例的首个错误分为 9 个参数选项、8 个膜相关模板、2 个混合反应和 1 个球形边界。通过首个检查之后可能仍有未实现功能。测试会发现漏掉的输入和意外放行。运行 `cargo test --locked --offline -j 1 --test serial validation_inventory` 即可单独核对。
- 增强清单测试后，PBS `311404.bcm11` 发布复测 exit=0，74 项全部通过，已核对作业日志记录的 SHA-256。登录节点 68 项通过，格式、Clippy、严格 rustdoc 和 PBS 脚本语法均通过。当前工作仅保存于本地 `rust-rewrite` 分支，未推送远端。用 `git log -3 --oneline` 查提交号。

## 第 6e 阶段实现与验收

- 在 `0792893` 基础上，结合判定从类型改为类型和站点状态。允许不同类型的单中心站点在解离时触发一个有标签、独立速率为零的状态变化。重放保留状态，撤销解离时还原粒子。v3 已有状态、连接和相遇历史，重启时按站点状态校验连接和历史。固定组和独立粒子的检查点格式未变。
- 首轮 PBS `311555.bcm11` 的混合状态初始坐标触发 C++ 重叠警告。调开坐标后 `311556.bcm11` 无警告，exit=0。原始数量 117、两种解离分支、四对并发解离、混合状态及自由相遇 6 组各 11 帧，XYZ、计数及可用的 60 个游标均匹配。每帧恢复后结果与连续运行一致。原始输入用 CLI 分段第 4 步至第 10 步已核对。没有运行全部 2,000 万次迭代。
- PBS `311558.bcm11` 发布验证 exit=0，85 项通过。已核对 SHA-256。8,192 个独立种子中解离 4,127 次，条件状态变化 3,143 次，均在六倍标准误以内。登录节点 78 项通过，7 项留给 PBS。格式、Clippy 和严格 rustdoc 通过。VALIDATE_SUITE 的模型校验改为 4/23，新增 `michaelis_menten/michaelis.inp`。剩余 19 个的首个错误见测试清单。
- 当前代码假设每个动态粒子只有站点 0，ID 与存储位置相同。单条规则可以由相遇端点和状态确定。后续多条规则需要保持唯一映射，涉及粒子增删时还需拆分编号和存储位置。

## 第 6f 阶段实现与验收

- 第 6e 阶段保存在 `db20960`。多条规则按无序的类型与站点状态查找，正序、倒序重复均拒绝。允许额外的单站点旁观粒子。按规则分别处理距离、候选、解离抽样和产物计数。v3 继续使用原有站点和粒子状态恢复每条相遇记录。独立的多规则模型暂时不能混入生成或移除。
- PBS `311559.bcm11` 对照 exit=0，新增 7 组 77 帧，含竞争、交换规则次序、不同半径、并发与部分解离、两个相遇历史、同类与异类竞争及旁观粒子。全部 XYZ、计数及非初始步游标匹配。CLI 在第 3 步断开至第 10 步的最终快照与连续运行一致。另测相同类型不同状态及正反序重复规则。
- PBS `311560.bcm11` 发布验证 exit=0，91 项通过，SHA-256 已核对。登录节点 84 项通过，7 项在 PBS 验证。格式、Clippy、严格 rustdoc 通过。套件仍为 4/23。
- 第 6g 阶段的首轮脚本 `311561.bcm11` 因输入未声明 checkPoint 未执行参考模拟。已改为仅给 C++ 对照增加检查点选项。

## 第 6g 阶段实现与验收

- 第 6f 阶段保存在 `dc22be0`。新增 `turnover.rs`。点粒子保留永久编号，删除后按原顺序压紧存储。相遇、连接、输出、检查点和网格次序由活跃编号查找位置。支持自由粒子移除、以自由粒子或完整二聚体为父体的生成，以及带标签的解离后移除。失败步骤保留原随机数与粒子状态。v3 保留编号分配游标，可恢复空群体和有编号间隙的群体。
- 对照作业 `311562.bcm11` 和 `311563.bcm11` 中，原 C++ 程序在单独构造的自由移除、解离联动移除案例中分别异常退出。未用失败作业制作参考数据。Rust 另测指定端点删除、清空群体、低编号删除后的结合和历史恢复、无效历史、非法规则、无法放置的回滚。删除后的 C++ 一致性尚未验证。C++ 的槽位重用与 Rust 保序压紧可能导致后续轨迹差异。
- `311564.bcm11` 三组短对照成功。最终 PBS `311571.bcm11` 重跑三个案例及延长版，exit=0。33 帧 XYZ、计数和非初始步游标匹配。原 clock_model 参数、4 个种子每个 2,000 步，84 帧计数及 XYZ 匹配。种子 1、3 发生生成，种子 123、2 未发生生成。每个种子在第 997 步恢复至第 2,000 步的检查点与连续运行一致。原始 CLI 示例从第 5 步至第 10 步验证通过。未跑完整 2,000 万步。VALIDATE_SUITE 目前结构读取 23/23、模型校验 5/23。
- 登录节点 94 项轻量测试通过，格式、Clippy、严格 rustdoc 通过。PBS `311572.bcm11` 发布测试 103 项通过，4,096 个种子的末态子粒子均值 0.99218750，理论 0.99902344。作业启动后新增长跑回归，测试文件和启动时哈希不同。已将 validation.pbs 改为复制源码、输入与固定测试数据，独立构建并在测试结束时验证副本哈希。以 `311573.bcm11` 复测为准。

- 新版独立副本复测 `311573.bcm11` exit=0，103 项通过，结束时作业自动核对副本哈希。第 6g 阶段提交为 `5a1732c`。

## 第 6h 阶段实现与验收

- 新增 bound_pair_time.dat、event_counters_time.dat，分开统计当前结合对数和累计结合次数。7 个案例的两张表、切分后续跑输出与 C++ 参考一致。参考来自 `311559.bcm11`，提取时删除重复的末行和末时间块。
- 动态快照 v4 在首行附加累计起点与次数。v3 可读，缺失的历史累计次数无法推回，恢复点成为计数起点，输出 event_counter_origin.txt。已保存并测试第 6g 阶段生成的 partial-v3.txt，验证迁移后继续运行的物理状态与随机流。v1/v2 继续兼容。
- PBS `311577.bcm11` 发布验证 exit=0，106 项通过，作业结束时副本哈希通过，已和工作区源码核对。登录节点 97 项轻量测试、格式、Clippy、严格 rustdoc 通过。套件校验 5/23。第 7a 阶段二维参考作业为 `311578.bcm11`。

## 第 7a 阶段实现与验收

- 第 6h 阶段保存在 `b7c8aaa`。新增显式平面单站点动力学、二维概率与密度、存活重加权、膜面约束、二维事件计数和 v4 续跑。箱体下表面 z 固定，禁止混合维度、隐式膜与取向约束。rev_2D 可通过模型验证，当前结构 23/23、模型 6/23。
- PBS `311578.bcm11` 产生 120 行 C++ 径向数据与 3 组轨迹。直接结合概率的最大绝对差约 1.013e-5，原积分有微小负尾值。密度最大绝对差 1.91e-10。独立积分 `311579.bcm11` 对未结合密度作环形面积积分与网格细化。24 个点上，Rust 通量与未结合概率补数差小于 1e-9。误差仅限测试采样点。
- `311583.bcm11` 首次发布验证未通过。1,600 粒子第 1 步的结合数同为 5，Rust 游标 418、C++ 422。C++ 在避碰重抽样时也对固定的 z 分量取高斯数，已按原逻辑修正，并对膜上结合体的扩散率按原步长取整。复测作业 `311586.bcm11`。登录节点 104 项轻量测试、格式、Clippy 与严格 rustdoc 通过。

- PBS `311586.bcm11` exit=0，115 项通过，副本哈希通过。3 个案例共 33 帧坐标、计数、关联事件表、非初始随机游标匹配，每帧恢复一致。1,600 个粒子运行 10 步，末步 22 个二聚体。未运行完整 70 万步。8,192 个种子中 4,834 次结合，强制解离概率为 0.5 时观察到 2,439 次解离，均通过六倍标准误检验。

## 第 7b 阶段实现与验收

- 第 7a 阶段保存在 `f92381c`。支持反射盒中显式膜面与三维单站点粒子的可逆结合。沿各轴按扩散率分配收缩量，膜面高度固定，混合模型只允许一种事件类别。输入清单结构校验 23/23，原生模型校验 7/23。
- C++ `311582.bcm11` 产生 5 个案例，55 帧轨迹、计数、事件表及非初始随机游标匹配，每帧恢复一致。3,850 粒子示例第 10 步有 1 个二聚体，未跑全程。PBS `311587.bcm11` exit=0，120 项通过，8,192 个种子有 1,823 次结合，916 次条件解离，六倍标准误内。登录节点 107 项、格式、Clippy、严格 rustdoc 通过。

## 第 7c 阶段实现与验收

- 第 7b 阶段保存在 `dfa85ee`。新增 AssociationAngles 和 Simulation::orient_and_link。支持体相中分离组件的角度约束和固定连接，先验证两个组件和边界再写回。既有组件成员一起移动，不抽取随机数。该几何 API 不检查第三方重叠，不开放动态多站点模型。
- C++ `311588.bcm11` 5 组、每组 6 个阶段，共 180 行坐标与 Rust 匹配，欧氏距离误差低于 2e-8 nm。另测刚体旋转协变性、角度符号、已有组件、非法姿态回滚和 v2 恢复后 60 步逐步一致。登录节点 112 项、格式、Clippy、严格 rustdoc 通过。PBS `311591.bcm11` exit=0，125 项通过，副本和源码哈希一致。
- 第 7d 阶段参考 `311598.bcm11` exit=0，原始 C++ homoTrimer 和 hexamer 各四个案例。未启用新输入，结构 23/23，模型 7/23。

## 第 7d 阶段实现与验收

- 第 7c 阶段保存在 `12f921d`。新增单一类型、两种无状态站点的体相组装，支持整组取向、分离、闭环、旋转贡献、碰撞重试、位移限制、组件尺寸事件及 v5 续跑。相遇键包含两个站点，快照还保留移动率、权重、空闲站点顺序和事件计数。模型校验 10/23，结构校验 23/23。
- C++ `311598.bcm11` 两种模型各四个短案例。首次诊断 `311599.bcm11` 中 homoTrimer 第一步两个站点过近，增加整组重抽样。第二次 `311600.bcm11` 第十步第 964 号粒子差异来自已经结合的候选伙伴，保留对应随机抽样后 `311601.bcm11` 两组千粒子 XYZ 和表格仅多原程序重复末行。
- PBS `311602.bcm11` 发布验证 exit=0，共 136 项，作业副本与源码哈希通过。8 组 88 帧逐帧坐标、计数、事件、游标和 v5 恢复匹配。homoTrimer、closed_homoTrimer、hexamer 原始输入均从第 5 步恢复到第 10 步与连续运行一致。4,096 个种子闭环 3,897 次，符合六倍标准误阈值。轻量测试 119 项、格式、Clippy、严格 rustdoc 通过。没有运行原始百万到十亿步全程。长时间、多组件冲突、墙面拒绝与重试次序仍可能产生差异。退化姿态与越界共享拒绝计数，尚无转移表输出。

## 第 7e 阶段实现与验收

- 第 7d 阶段保存在 `1e977d3`。三类型双站点规则按两个类型及站点组合匹配。9 行条件规则合并为 3 个产物，保留相邻站点占用要求、宏观结合速率换算及按产物的解离抽样。新增转移矩阵、寿命表、v6 检查点和恢复校验。
- C++ `311604.bcm11` 共 12 组。默认搜索在 `311605.bcm11` 的 999 粒子对照一致，两个 300 粒子模型第 2 步起偏离。原程序 z 向四层网格漏掉中心跨两层但站点可接触的粒子对。保留默认完整搜索，`--serial-neighbors` 只用于比对，检查点禁止混用。`311608.bcm11` 轨迹匹配，宏观速率案例第 6 步两次合并造成对角计数多 1，已按原程序扣除同一步先记的停留次数。
- PBS `311611.bcm11` 发布验证 143 项通过，exit=0，作业内哈希通过。132 帧坐标、拷贝数、事件表、结合对、转移表、非初始随机游标、v6 逐帧恢复均通过。其中两个 300 粒子参考采用兼容选项，另对三个未修改输入用默认搜索从第 5 步恢复到第 10 步。没有运行原始长程。在登录节点轻量测试 124 项通过，随后按 Clippy 建议将 coupled.rs 测试的定长分块改为 as_chunks，只有这一个文件与作业清单不同。格式、严格 Clippy、rustdoc 通过。

## 第 7f 阶段实现与验收

- 第 7e 阶段保存在 `9408a32`。单类型模板扩展到 3 至 64 个无状态站点。支持对称与不同站点、共享观测列、中心零速率排斥和站点释放后的排序。v7 保留每个粒子的站点顺序，恢复时检查排列、所有三维局部坐标及键。双站点 v5/v6 保持兼容。
- C++ `311612.bcm11` 9 组。手工对照发现原空间搜索只接受编号不同的站点，已改为按规则匹配。PBS `311616.bcm11` exit=101，旧 CLI 警告断言在名称更改后失效。更新断言后 `311618.bcm11` exit=0，149 项通过，清单哈希通过。登录节点轻量测试 128 项、格式、严格 Clippy 和 rustdoc 通过。
- 99 帧包含三个 100 粒子模型及对称键、不同站点和反复解离。轨迹、计数、观测量、事件、结合对、非初始随机游标及恢复一致，三个未修改输入在第 5 步恢复后与连续到第 10 步一致。没有运行一亿步全程。单类型更多站点不支持辅助条件，尚未验证大网络中冲突、长程稀有事件和性能。

## 第 7g 阶段实现与验收

- 第 7f 阶段保存在 `00035f7`。新增隐式平面和球形隔室积分、平面位点容量、刚体吸附和解离、面内扩散、反射偏移与 v8 续跑。不显式创建隐式粒子。当前只支持一类对称双站点杆和一种隐式平面，不接受任意朝向或组合反应。
- C++ `311617.bcm11` 数值基准 72 行，包含两侧隔室透过率、解离和捕获面积，最大绝对差 7.11e-15，独立径向积分通过。球形隔室公式只提供数值 API。C++ `311620.bcm11` 隐式平面 5 组，共 55 帧。轨迹、游标、结合数、事件、拷贝数及逐帧恢复匹配。原始 200 粒子模型第 5 步续跑至 10 步与连续执行一致，未运行原始 50 万步。单粒子探针覆盖反复结合和解离，原始粒子数短程没有结合。
- PBS `311621.bcm11` exit=0，158 项通过，清单与当前源码一致。轻量测试 135 项、格式、严格 Clippy 和 rustdoc 通过。单体表省略原程序的无列名隐式占位条目，仍需进一步检验大密度和长期行为。

## 第 7h 阶段实现与验收

- 第 7g 阶段保存在 `33b7bb9`。新增球内随机放置与刚体旋转、最远点反射、单站点径向取向、球面扩散和解离。沿用 v8，校验半径与附着方向。支持示例指定的两种模板，未覆盖任意球面组件。首次单粒子比较发现结合后直接归一化与 C++ 在第二步偏离，沿用原程序投影点位移和越界反射后通过。
- C++ `311622.bcm11` 五组 55 帧，`311631.bcm11` 的 500 粒子原始对照只差重复末帧。发布验证 `311632.bcm11` exit=0，165 项通过，清单与当前源码一致。轨迹、游标、事件、拷贝数、结合对、v8 逐帧恢复通过。原始球形输入第 5 步续跑至第 10 步结果一致，末步一个结合。没有运行一百万步全程。轻量测试 140 项、Clippy、格式和严格 rustdoc 通过。

## 第 7i 阶段实现与验收

- 第 7h 阶段保存在 `06cbba9`。支持两类非旋转杆和一类向上偏移的平面粒子，三条可逆规则。按参与组分的锚定情况使用体相、混合或平面核。实现法向恢复、面内角度分配、计数表和 v9 逐帧恢复。极点方位不唯一时选顺时针。双锚定四粒子组分通过几何和移动测试，未单独与 C++ 逐帧对照。
- PBS `311633.bcm11` 的 C++ 数据有 18 组，其中 10 组显式膜共 110 帧。原始粒子数的三个案例在前 10 步没有反应，另有定向溶液内、膜接触与强制解离。对照 `311634.bcm11` 只差重复末帧和末行。发布验证 `311636.bcm11` exit=0，172 项通过，清单与源码一致。2,048 个随机种子中 1,113 个混合接触成功，理论概率 0.552316。轻量测试 144 项、Clippy、格式和严格 rustdoc 通过。

## 第 7j 阶段实现与验收

- 第 7i 阶段保存在 `166d30c`。新增与两类显式杆共用的有限隐式膜，处理显式键和隐式占用、混合接触、重复释放、面内扩散及 v10 续跑。高密度探针最初有约 0.0002 到 0.0028 nm 的高度偏差，按临时膜粒子的旋转和反射顺序投影后与 C++ 一致。检查点校验高度、站点姿态、占用和累计事件数。
- C++ `311633.bcm11` 余下 8 组及 `311635.bcm11` 两组高密度探针共 110 帧。坐标、拷贝数、事件表、结合对、非初始随机游标和逐帧续跑通过。原始规模对照 `311641.bcm11` 仅差重复末帧，两组前 10 步无反应。双锚定的结合次序、移动及解离只做内部不变量验证。平面通量使用逃逸关系与圆盘积分上限，`311638.bcm11` 的 18 个数值对照通过，误差范围见 TESTING.md。
- PBS `311642.bcm11` 发布验证 179 项通过，exit=0，清单与源码一致。2,048 个种子发生 1,422 次吸附，预期概率 0.698215。登录节点 148 项、格式、严格 Clippy 和 rustdoc 通过。尚未进行原始千万步及以上的全程验证。

## 第 7k 阶段实现与验收

- 第 7j 阶段保存在 `02a2323`。支持单站点粒子在平面和球面上的结合、解离及旋转，保留 v8。C++ `311644.bcm11` 的平面反复解离第 9 步暴露了膜面距离错误。原程序从膜站点测量，现已在两个隐式平面求解器扣除膜站点高度。共 110 帧，5 帧仅有打印的零值符号差异，保留原始和零符号规范化摘要，其他坐标、计数、事件和随机游标通过。两个原始输入在第 5 步恢复后与连续运行到第 10 步一致。
- 新增 [套件外输入清单](tests/fixtures/inventory/other.tsv) 和自动测试。排除 5 个笔记本备份后，另有 68 个输入，65 个可读结构，13 个通过独立模型校验，包含全部 4 个 run_code_tests。5 个 add 文件需结合原模型，3 个缺少同目录模板。16 个明确关闭 clusterOverlapCheck 的输入现在继续检查后续模板，另 6 个启用该模式的输入仍被拒绝。
- PBS `311646.bcm11` 发布验证 183 项通过，exit=0，清单与源码一致。轻量测试 152 项、严格 Clippy、格式和 rustdoc 通过。

## 第 7l 阶段实现与验收

- 第 7k 阶段保存在 `34b6c83`。支持 `-r FILE -a FILE` 在一类双站点杆与一个隐式平面的模型中增加第二类杆。保留站点占用、拷贝数、旧粒子 ID、累计事件与已有产物列顺序。原生 v8 切换到 v11，后续续跑使用相同输入和 add 文件。默认使用全盒新坐标和连续随机流。run.pbs 支持 ADD。
- PBS `311649.bcm11` 在 C++ nItr 为 6 时 SIGFPE。改为 11 后 `311650.bcm11` 成功生成三组前后各 10 步的参考。原程序只恢复了盒宽，放置时 xLeft 和 xRight 都为零，并在放置后再次读取随机状态。仅对照选项 `--serial-add` 复现 x=0、重复的随机流和观察到的额外抽样。新增每对杆的 XYZ 头行比实际多 3，并缺少切换处轨迹，提取脚本检查这些条件。三组共 63 个可比坐标帧和 66 组计数通过。默认模式单独验证续跑和保留已吸附粒子。
- PBS `311657.bcm11` 发布验证 187 项通过，exit=0，清单与源码一致。轻量测试 155 项、Clippy、格式、rustdoc 及 README 增量续跑示例通过。套件外 68 个输入中，16 个独立模型和 3 个与原模型配对的 add 文件通过校验。球面添加仍未支持。

## 第 7m 阶段实现与验收

- 第 7l 阶段保存在 `dc0fc5f`。新增 `--import-cpp FILE --cpp-rng FILE` 及 `RNGwrite`，支持小端 LP64 平台的 5000 字节 GSL MT19937 文件。仅原有独立点粒子模型可导入。文件自身没有模型、迭代或配对信息，必须使用相同步骤的文件。原生续跑仍使用单一检查点。
- C++ `311658.bcm11` 提供 1 和 108 个点的第 17 步检查点。第 17、34、39 步的随机状态与第 20、30、39 步的轨迹通过。首次对比时，较大案例有 8 个粒子的末位舍入差异，最大 1.14e-13 nm。按原程序单次碰壁先反射位移再累加后，从头执行、导入及第 22 步再次续跑的终态相同。
- PBS `311660.bcm11` 通过 192 项，exit=0。仅 gsl.rs 与作业快照有差异，按 Clippy 建议使用定长 as_chunks，下一次发布测试复查。轻量测试 160 项、严格 Clippy、格式、rustdoc 和文档示例通过。

## 第 7n 阶段实现与验收

- 第 7m 阶段保存在 `0520c26`。新增 `--export-cpp`，仅支持一种独立单站点点粒子、单字符状态及状态切换。在末步同时写出 restart.dat 和 rng_state，保留原生检查点。旧格式的网格编号可能随移动时序不同，C++ 读取后重建网格。
- PBS `311664.bcm11` 对 1 个点、108 个点和高频双向切换分别在第 17 步导出。C++ 分别读回两个程序的检查点，五个输出文件逐字节相同。与不中断运行对照，后续轨迹、共同的计数行和最终随机状态相同。
- PBS `311665.bcm11` 通过 195 项，exit=0。两份作业清单与源码一致。轻量测试 163 项、严格 Clippy、格式、rustdoc 和文档示例通过。

## 第 7o 阶段实现与验收

- 第 7n 阶段保存在 `dbe8ce6`。支持 testAdd/sphere 和 sphere/1 的原始 parms.inp。两端均参与反射，按结合端计算距离、投影与释放，移动时沿大圆平行搬运杆的朝向。限无旋转扩散的对称双站点杆。套件外 68 个文件中，18 个独立输入和 3 个添加文件可通过模型校验。
- PBS `311667.bcm11` 为 70 和 341 nm 球生成十组 10 步参考。两组 100 杆的坐标摘要完全相同。三个单杆案例有坐标差异，持续吸附在第 7 步最多差一个打印单位，反复释放两组最大分量差分别为 0.000009 和 0.000280 nm。原始坐标已保留，差异原因待查。计数、事件表、随机游标和原生断点续跑全部一致。
- PBS `311684.bcm11` 通过 200 项，exit=0，作业清单与工作区一致。轻量测试 167 项、严格 Clippy、格式、rustdoc 和文档示例通过。

## 第 7p 阶段实现与验收

- 第 7o 阶段保存在 `32b1685`。球面 v8 添加第二种杆并续跑到 v11，两种半径均可用。与盒子共用迁移和计数逻辑，按球面面积计算密度，添加位置必须在球内。兼容选项在球面复用放置随机流，保留实际 x 坐标。
- C++ `311683.bcm11` 的六组添加用例包括每种半径的自由、已吸附和 100+100 杆。发布测试 `311689.bcm11` 在小球第 12 步失败。诊断作业 `311691.bcm11` 定位到 B 的第 78 根杆，显式接触和球面接触的抽样顺序不同。按 C++ 网格顺序拆分后，`311692.bcm11` 两种邻居范围下全部坐标一致。原生模式与兼容模式均验证中途续跑。
- PBS `311693.bcm11` 通过 204 项，exit=0，作业清单与工作区一致。轻量测试 170 项、严格 Clippy、格式、rustdoc 及 README 新示例通过。套件外 18 个独立输入和 5 个配对添加文件通过校验。球面上已连接的两根杆使用弦长约束、刚体转动和局部平面核，已验证几何、结合顺序及释放，仍缺对应的 C++ 结合轨迹和长程统计。

## 第 7q 阶段实现与验收

- 第 7p 阶段保存在 `b5c27b7`。允许显式表面与溶液杆具有相同的平动扩散率。成环协作因子 loopCoopFactor 缺省为 1，与原 ParsedRxn 继承的默认值一致。新增套件外 4 个独立输入，目前 22 个独立输入与 5 个添加文件通过校验。
- PBS `311690.bcm11` 的 6 组等扩散率参考包括 3955 粒子短轨迹。持续吸附的单组第 2、5、7 步有 7 个 y 坐标与 C++ 相差 0.000001 nm，原始 XYZ 已保留，其余逐帧对照通过。PBS `311701.bcm11` 的 15 组六站点或七站点参考均通过，包含三种 100 粒子模型和相同、不同站点的快速结合/释放。均为 10 步。
- PBS `311715.bcm11` 通过 207 项，exit=0，清单与源码一致。轻量测试 172 项、严格 Clippy、格式及 rustdoc 通过。

## 第 7r 阶段实现与验收

- 第 7q 阶段保存在 `17452cd`。多站点模型支持对称和不同站点的成对宏观速率，保留显式 offRatekb。length3Dto2D 默认为两倍 sigma，显式指定时传递给平面相遇核与隐式表面上的第二次结合和释放。纯三维反应不受它影响。
- PBS `311716.bcm11` 的低速率探针在 10 步内未结合，增加接近扩散上限的对照后，`311717.bcm11` 生成四组参考。两组高速率均发生结合和释放。C++ 记录的四个速率与原生换算值一致，逐帧摘要、计数、观测量、随机流游标与恢复检查通过。
- PBS `311718.bcm11` 通过 211 项，exit=0，清单与源码一致。轻量测试 176 项、严格 Clippy、格式、rustdoc 通过。二级清单仍为 22 个独立输入和 5 个添加文件通过。两行报错已推进到更晚的字段校验。

## 第 7s 阶段实现与验收

- 第 7r 阶段保存在 `2d47fc8`。允许在 `-r` 时用参数文件 `-a` 修改 nItr 与输出间隔。原始输入和模板的指纹保持不变，时间步长及反应参数仍不能修改。支持多次续期。v11 的 `-a` 仍需指定原添加文件。
- C++ PBS `311719.bcm11` 用 1 和 108 个点在第 39 步续跑至 59，与未中断运行的计数、轨迹和 GSL 文件一致。Rust 逐帧核对第 42、49、56、59 步和全部计数、末步 GSL 文件，并核对原生重启状态。点对模型另测两次延长、改变输出间隔及无效输入拒绝。
- PBS `311720.bcm11` 通过 215 项，exit=0，清单与源码一致。轻量测试 180 项、严格 Clippy、格式、rustdoc 和文档示例通过。

## 第 7t 阶段实现与验收

- 第 7s 阶段保存在 `ad8f40f`。指定 `--export-cpp` 时按 checkPoint 先发布带步号的 GSL 文件，再发布同编号文本检查点。中途退出后优先用 restart.rsdat 续跑 Rust，跨程序恢复只使用完整的同一步文件对。保持原有独立单站点状态切换模型限制。
- PBS `311722.bcm11` 中 C++ 回读 Rust 第 17 步的编号文件后，三组短轨迹和随机流对照通过。PBS `311723.bcm11` 实测 run.pbs 的 IMPORT_CPP、CPP_RNG、EXPORT_CPP，第 34 步和末步的五个文件与连续运行逐字节相同。
- PBS `311725.bcm11` 通过 217 项，exit=0，两份源码清单均已核对。轻量测试 182 项、严格 Clippy、格式、rustdoc 通过。

## 第 7u 阶段进度与验收

- 第 7t 阶段保存在 `8dd965b`。PBS 初测 `311726.bcm11`，加入强制检查后 `311728.bcm11` 通过。两种半径、两种释放方式、八个种子，每组 1000 步。逐步占用和累计次数、最终 5000 字节随机流全部一致。第 333 步恢复后快照、末帧、随机流与连续运行逐字节相同。
- 重复释放时最大坐标分量差分别为 0.000238 和 0.052505 nm。诊断作业 `311727.bcm11` 和 `311729.bcm11` 只改作业内 C++ 副本，轨迹与原版相同。大球第 3 步法线偏差翻倍后仍在 C++ 绝对容差内。保留 Rust 的单位向量旋转并覆盖两种符号和零倾角。累积误差仍未完全解释。详见 TESTING.md。
- 轻量测试 183 项，严格 Clippy、rustdoc、格式通过。PBS `311730.bcm11` 全量 219 项通过，exit=0，已核对源码清单。长程回归仅依赖提交的 C++ 摘要和模型。

## 第 7v 阶段进度与验收

- 第 7u 阶段保存在 `d8f50ea`。无隐式膜的球使用真实体积、出生与初始位置拒绝采样、整组旋转后径向反射。独立粒子和固定刚体沿用 v2。导入 C++ 时验证形状和半径，导出写入真实面积。统一非空群体在二项概率 0、1 时的 GSL 随机消耗，影响此前独立粒子零移除率和饱和移除率的随机流。
- 原 C++ 在 `311731.bcm11` 只写出初始帧。仅在 PBS 副本对隐式膜查表增加条件后，`311732.bcm11` 的前三组完成，主动移除样例在第 6 步输出后中断。`311733.bcm11` 四组通过，`311737.bcm11` 回读成功。短程移除实验 `311738.bcm11` 遇到默认输出间隔为零，显式设置 transitionWrite 后 `311739.bcm11` 五组完成。第 5、6 步原版 XYZ 多报两行，同时检查原始哈希和正确行数。更长的移除轨迹没有完整 C++ 对照。
- `311741.bcm11` 用上述 C++ 副本从 Rust 第 5 步重启，三组末帧、计数序列和 GSL 流通过。重跑双站点千步组 `311742.bcm11` 仍全部通过，循环释放最大坐标分量差为 0.000172 和 0.052410 nm。
- 轻量 190 项、严格 Clippy、格式、rustdoc 通过，文档中的球体续跑示例实测通过。发布验证 `311740.bcm11` 共 227 项通过，exit=0，已核对三份源码清单。256 个种子初始半径平方均值除以半径上限平方为 0.590787，理论值 0.6。200 步平均存量 26.796875，理论值 26.507157。

## 第 7w 阶段进度与验收

- 第 7v 阶段保存在 `2526017`。球内体相点粒子对沿用 v4。接触半径必须小于直径，结合收缩到弦上，已结合状态整组反射，解离微移不会穿墙。初始位置重采样和子粒子生成受球面约束。
- `311743.bcm11` 的参考程序在碰撞检查停止。`311745.bcm11` 对 PBS 私有副本第二处隐式面查表加条件后，六组各 11 帧及计数、事件表、游标、逐步重启通过。三对粒子对照需 --serial-neighbors，首步游标为 50，默认完整搜索为 52。两种模式的检查点禁止混用。该选项现也支持盒内点粒子，不禁用最终重叠检查。
- 轻量 197 项、严格 Clippy、格式、rustdoc 通过。文档中的三对粒子续跑例子实测通过。PBS `311746.bcm11` 全量 235 项通过，exit=0，已核对清单。近壁接触 2997/8192 次结合，1513/2997 次解离，均在预设范围内。

## 第 7x 阶段进度与验收

- 第 7w 阶段保存在 `cc321ac`。独立粒子的零强度生成规则仍消耗一次随机数。移除时重复抽到同一粒子会重抽，出生复用最近空位。末尾存活粒子填补空位后移到抽样队尾。生成位置不可用时保留原始粒子、编号和随机流。
- 通常写 v2。抽样次序不同于存储行序时写 v12，追加所有存活槽位的排列。v1/v2 仍按行序读取。旧版本不能恢复未记录的抽样顺序，重放应保持相同程序版本。
- 未修改的 C++ 在 `311747.bcm11` 的纯移除样例、`311748.bcm11` 的复用第 7 步后中断。对照 `311750.bcm11` 三组 30 帧通过，逐帧核对计数、坐标、每步 GSL 文件哈希和 Rust 恢复，XYZ 头继续写真实行数。实测文档的第 3 步 v12 续跑示例，末步文件与完整运行一致，末步随机流与 C++ 文件逐字节一致。
- 轻量测试 201 项、严格 Clippy、格式、rustdoc 通过。发布作业 `311752.bcm11` 共 239 项通过，exit=0，源码清单已核对。

## 第 7y 阶段

- 第 7x 阶段保存在 `364c662`。现支持 bondedComplexWrite、续跑切换间隔和 C++ 导出元数据。输出仅含显式成键组，按稳定编号排列成员，按反应物顺序写入端点。点用单位四元数，共线模板采用最短旋转。固定连接使用局部标签和实际距离。
- PBS `311759.bcm11` 的未修改 C++ 三组 12 帧 JSON 已冻结，按中心位置及站点映射，四元数正负同解。12 帧均通过，已实测 README 示例。更多成员及平行连接有 Rust 测试，尚无多成员 C++ JSON 对照。
- 轻量测试 206 项、严格 Clippy、格式、rustdoc 均通过。发布作业 `311765.bcm11` 共 245 项通过，exit=0，已核对清单。

## 第 7z 阶段

- 第 7y 阶段保存在 `246e68f`。支持最多 64 个站点的辅助占用条件，区分未指定、要求空闲、要求已占用。相同端点同时匹配正反顺序。多站点的后续条件可以只写速率，沿用同一产物的几何、标签和闭环参数。拒绝不一致的解离速率和有歧义的条件。
- 原样例 nItr=2，未修改的 C++ 在 `311766.bcm11` 默认间隔为零而停止。只在 PBS 输入副本中指定两项间隔为 1 后，`311767.bcm11` 已完成原始步数及另五组短程对照。45 条声明合并成 6 个产物。55 帧的坐标、计数、随机游标、事件、共享观测值、v7 续跑均通过。原规则速率相同，另用不同速率验证六个产物的全部 16 种辅助占用和两种端点顺序。
- 轻量测试 210 项、严格 Clippy、格式、rustdoc 均通过。发布作业 `311768.bcm11` 共 250 项通过，exit=0，已核对清单。清单只新增 cooperative_flat_clat.dir/parms.inp 可用，已实测 README 中的校验命令。

## 第 7aa 阶段

- 第 7z 阶段保存在 `d5b646a`。球形容器已允许可旋转的体相刚体组装，沿用球面整组反射和几何校验，提前拒绝超直径模板或结合距离。未通过投影的成键放弃且保留原连接。显式平面模型不能在球内使用。
- `311769.bcm11` 初始八组靠墙等对照后，`311770.bcm11` 增加了确实越界的两组。使用第 7w 阶段带两处无隐式面防护的计算节点 C++ 程序。10 组 110 帧对照通过，双站点第 3 步反射，七站点第 2 步由站点触发反射。v5/v7 在每一帧恢复。另做两组 2048 步 Rust 在第 733 步续跑验证，已实测 README 第 3 步示例。
- 轻量测试 213 项、格式、严格 Clippy、rustdoc 通过。发布作业 `311771.bcm11` 共 254 项通过，exit=0，已核对清单。

## 第 7ab 阶段

- 第 7aa 阶段保存在 `781f893`。assocDissocWrite 可在初次输入、续跑计划中启用。按步记录已提交的成键和解离，包含闭环、隐式面和联动解离。撤销事件时丢弃待写记录。原生快照不变，C++ 写回沿用 accocDissocWrite 的原拼写。Rust 使用稳定编号，空槽复用后与 C++ 的索引可能不同。
- `311772.bcm11` 未修改 C++ 的十组对照共 80 条记录通过。九个文件逐字节一致。implicit/cycle 的四条 BREAK 完全一致，C++ 缺少的四条 BOND 由同一步计数表独立核对。续跑分段拼接、稀疏采样、取消解离、共享表面重复捕获通过，已实测 README 日志示例。
- 轻量测试 217 项、格式、严格 Clippy、rustdoc 通过。发布作业 `311776.bcm11` 共 258 项通过，exit=0，已核对清单。

## 第 7ac 阶段

- 第 7ab 阶段保存在 `1133278`。导入 C++ 检查点时恢复每个可移除类型的 monomerList。校验长度、成员类型、重复、缺失与越界。按类型合并进现有 v12 抽样顺序。旧格式只保存当前槽位，不能从中恢复 Rust 过去分配的稳定编号。
- `311750.bcm11` 的 reuse、growth 和 zero 分别从 3、1、2 恢复，核对余下所有坐标帧、计数和随机流。之前 reuse 的第 7 步随机数相同但 final_coords.xyz 第 25 行不同。现在该文件和 rng_state 均与完整运行逐字节相同。已实测 README 示例。
- 轻量测试 219 项、严格 Clippy、格式和 rustdoc 通过。发布作业 `311784.bcm11` 共 260 项通过，exit=0，已核对清单。

## 第 7ad 阶段

- 第 7ac 阶段保存在 `39c4774`。盒内无状态、独立单站点的生成与移除可以定期导出 C++ 检查点及 GSL 状态，保留声明顺序、初始拷贝数、原始速率、生成半径、单体抽样次序和空状态字节。旧程序的 numTotalUnits 可能包含已移除行。Rust 按实际存活数写入。
- 原版 C++ 自读 `311786.bcm11`，首次导出对照 `311788.bcm11` 定位重启时 xLeft、xRight 默认为 0。无论哪个写入器，C++ 重启生成的新粒子都在 x=0。已在 CLI 和 README 提示。请优先用原生检查点。作业 `311790.bcm11` 验证 C++ 读取两种检查点的每行坐标、计数、事件、随机流一致。另在该作业私有 C++ 读取器中只恢复两项边界，三组坐标均与连续运行一致。已有状态切换导出在 `311792.bcm11` 回归通过，README 示例实测通过。
- 轻量测试 222 项、严格 Clippy、格式和 rustdoc 通过。发布作业 `311791.bcm11` 共 263 项通过，exit=0，已核对清单。

## 第 7ae 阶段

- 第 7ad 阶段保存在 `efcf789`。旧版检查点导入现在支持长方盒内无状态、固定数量、单站点的可逆点对，校验两个方向的规则、速率、组成员、相遇历史、累计次数和抽样次序。仍拒绝有空槽、状态耦合、平面、球内和刚体点对。
- `311559.bcm11` 的七组输入共 70 份检查点均实测可以导入。保存八对文本和 GSL 样本，逐步重启对照坐标、计数、链接与全部随机数状态，13 种破坏测试通过。`partial-5` 的首个产物必须以 1、0 顺序抽样。快速测试 225 项、严格 Clippy、格式和 rustdoc 通过。发布 `311793.bcm11` 共 266 项通过，exit=0，清单已核对。
- 已启动下一阶段的对照。原版读取器续跑时计数表含断点，XYZ 从下一步开始。修正 `311794.bcm11` 的对齐方式后，`311795.bcm11` 使用 CONTROL_ONLY=1，八组原版自读均与连续计算一致。

## 第 7af 阶段

- 第 7ae 阶段保存在 `473d04a`。盒内可逆点对已能写回 C++ 文本和 GSL 文件。写回首次反应物、组成员、每产物抽样次序、活动相遇及累计成功次数。拒绝缺少历史计数的 v3、超出 C++ 有符号整数的次数和不支持的组合。不同产物间的全局顺序不保存在 C++ 文件中。
- `311796.bcm11` 和 `311800.bcm11` 的原版读取器均验证了八组断点续跑的 XYZ、拷贝数、连接、事件和 GSL 状态。状态切换回归 `311798.bcm11` 和生成移除回归 `311799.bcm11` 均通过。Rust 逐一恢复 70 份编号文件及七份终点文件，验证后续轨迹。README 往返示例实测通过。
- 轻量 228 项、严格 Clippy、格式和 rustdoc 通过。发布 `311797.bcm11` 共 269 项通过，exit=0，清单已核对。
- 已启动下一阶段对照。`311801.bcm11` 使用 CONTROL_ONLY=1，带两处保护的球内参考程序六组自读均与连续计算一致。

## 第 7ag 阶段

- 第 7af 阶段保存在 `e1a932f`。球内无状态可逆点对沿用 v4，旧格式导入验证容器形状、半径和两端径向位置。旧格式不记录邻居搜索策略，many 需要 --serial-neighbors。README 的三对粒子第 3 步导入导出示例已运行。
- 球内 `311805.bcm11` 六组、盒内 `311806.bcm11` 八组均通过 C++ 自读、C++ 读取 Rust 导出、Rust 读取 C++ 导出三种续跑。球内仍使用 `311745.bcm11` 的两处保护，盒内为未修改参考程序。60 个球内编号文件均能往返。轻量 230 项、严格 Clippy、格式和 rustdoc 通过，完整发布回归将与下一阶段合并。

## 第 7ah 阶段

- 第 7ag 阶段保存在 `b58e47e`。维度、扩散、法向量和角度支持成对方括号或圆括号，数组常量 pi、M_PI 不区分大小写。只在角度位置支持 nan。保留 Rust 已有的 -M_PI 写法。清单仅一处变化，旧的 pi 诊断前进到尚不支持的多站点生成规则。
- `311816.bcm11` 对照五组原版程序的两种写法，XYZ、计数、50 对 GSL 文件完全相同。Rust 五组对照也通过。轻量 233 项、严格 Clippy、格式和 rustdoc 通过。发布 `311815.bcm11` 包含球内点对往返，共 274 项通过，exit=0，清单已核对。
- 下一阶段的原版对照 `311817.bcm11` 提示第三方粒子需靠近投影后的中心。`311818.bcm11` 调整了第三方坐标，十组均成功。启用检查的两端在第一次拒绝后可能从另一端再选择一次。旧 Rust 仅记一次且提前移动，结果不同。

## 第 7ai 阶段

- 第 7ah 阶段保存在 `516f344`。刚体连接时每对中心都需双方模板启用 checkOverlap 才检查，默认关闭。已选但被拒绝的尝试会保留另一端的机会和未成功连接的候选权重。原先的两粒子首步为 1 次拒绝、游标 46，修正后 2 次拒绝、游标 18。第二步也需要上一步两个候选的权重。重放旧任务时请使用对应代码版本。
- `311818.bcm11` 十组 C++ 对照，110 帧坐标、连接和事件表及 100 个随机数文件全部匹配，每帧恢复通过。清单中的 18 项现报告未支持的隐式面组合。轻量 235 项、严格 Clippy、格式和 rustdoc 通过。发布 `311819.bcm11` 共 276 项通过，exit=0，清单已核对。
- 已准备下一阶段混合刚体对照。`311820.bcm11` 的 4 字符模板名列错位，已修正并新增初始坐标核验。使用 `311821.bcm11` 的 far、near、contact、default、cycle 和 population。纯体相 contact 与 default 的 clusterOverlapCheck 开关不影响原版结果。

## 第 7aj 阶段

- 体相允许 2 至 64 站点的不同刚体共存。匹配、速率继承、端点法向量、网格范围、位移和恢复校验使用各自的模板。任一模板超过两个站点时使用 v7。纯体相接受 clusterOverlapCheck，表面分支仍拒绝开启该选项。对照修正了接近整圈的相位旋转。
- 原版对照 `311821.bcm11`，初次比较 `311823.bcm11`。472 个两站点和 192 个七站点刚体的十步轨迹每帧 2952 行，未发生连接。另用两体控制检查成功连接和重复释放。原始输入 500000000 步没有执行。库存清单新增两项独立输入通过。
- 多种子初次比较 `311825.bcm11` 在种子 11 第 9 步得到 td1，原版为 td3。随机流相同。改为连接时用最后一个空闲站点补位，释放时追加。修复后 `311827.bcm11` 六组比较和 `311828.bcm11` 共 36 个运行全部通过。后者核对 396 帧和 360 个随机数文件，种子 11 已纳入逐帧恢复测试。提取命令见 TESTING.md。
- 轻量 238 项、严格 Clippy、格式和 rustdoc 通过。发布验证 `311829.bcm11` 280 项全部通过，exit=0，清单已核对。下一阶段原版六组开关对照 `311830.bcm11` 已生成。

## 第 7ak 阶段

- 第 7aj 阶段保存在 `23f59d7`。新增体相规则 excludeVolumeBound，已占用端每端贡献一次零概率访问，不参与新连接和历史权重，跨组运动及恢复校验保留排斥半径。清单另有两份独立输入通过校验，未执行原始长程模型。
- `311833.bcm11` 查出没有观测标签时缺少空文件。已按原版创建空 observables_time.dat。短程比较现在核对完整表格及末帧重复，新增截断、错行和随机流失败探针。盒内 `311830.bcm11` 对 `311834.bcm11`，球心 `311838.bcm11` 对 `311839.bcm11`，沿 z 轴移动 96 nm 后 `311840.bcm11` 对 `311841.bcm11`，18 个运行共 198 帧和 180 个随机数文件通过。球形原版对照沿用 `311745.bcm11` 的两处无隐式面保护。启用排斥时双粒子第 2 步、三粒子第 3 步出现球壁修正。
- 混合刚体重新核对 `311836.bcm11` 与 `311837.bcm11` 全部通过。轻量 240 项、严格 Clippy、格式、rustdoc 和两个 Python 失败探针通过。发布验证 `311835.bcm11` 共 282 项通过，exit=0，清单已核对。

## 第 7al 阶段

- 第 7ak 阶段保存在 `4837a5c`。初始计数组可以用逗号分隔，单个小写状态字符优先精确匹配，再尝试大写。原版 `311842.bcm11` 在最后一组只有数量、没有写明状态时段错误。Rust 保留默认状态。四种显式写法在 `311843.bcm11`、`311844.bcm11` 逐帧逐表逐随机文件相同。
- 同类型的不同状态参与配对时按有序反应端点选择状态，只有两个模式完全相同时才将内禀速率加倍。自由粒子每步按槽位至多匹配一次独立状态变化，刚解离的粒子跳过。反应标签歧义、重复状态变化、负速率和非法分组都在运行前拒绝。
- 初次两粒子比较 `311845.bcm11`、`311846.bcm11`。扩展后 `311847.bcm11` 对 `311848.bcm11` 和 `311851.bcm11`，六组小例与 117 粒子原始规模对照均通过。十步原始规模没有成键，保留逐帧恢复和原始计划第 5 步分段测试。未运行原始一亿步。额外清单共 28 份独立输入与 5 份添加输入通过。
- `311852.bcm11` 发现 partial 种子 37 第 5 步游标不同。4 步后距离 46.769079 nm，小于搜索半径，但两点相隔两个 z 网格。默认完整搜索游标 117，原版及 --serial-neighbors 为 111。保留默认行为及差异探针。`311853.bcm11` 的 128 次串行邻域对照全部匹配，完整搜索另有上述一处差异，计数相同。partial 首步 20 次连接，十步内有 21 组曾连接。chance 有 44 组在连接前自由转换。
- 245 项轻量测试、严格 Clippy、格式、rustdoc、提取复查和 README.md 第 3 步断点示例通过。发布 `311850.bcm11` 全部 288 项通过，exit=0，清单已核对。验证结束时无相关 PBS 作业。

## 第 7am 阶段

- 在 `4ff5ff6` 上继续。共享面的锚点、反应列、角度和几何按端点解析。去掉追加模型读取和输出时的两次换列，旧产品自然保留首列。v10 和 v11 未改变格式。
- 原版 `312003.bcm11` 与对照 `312004.bcm11` 覆盖 4 种站点次序及 3 种事件，132 帧、120 个随机状态和完整表格通过。逐帧恢复与键事件端点、缺失或冲突角色测试通过。轻量 247 项、严格 Clippy、格式和 rustdoc 通过。发布 `312007.bcm11` 共 290 项通过，exit=0，清单已核对。
- 四站点参考 `312008.bcm11` 的正侧壁案例未撞壁。改用 `312009.bcm11` 的负侧壁，第二步能观察到非锚点引起的反射修正。

## 第 7an 阶段

- 提交 `f715f83`。v8 保存所有站点，按右手系校验姿态，拒绝拉伸和镜像。原版 `312009.bcm11`、`312011.bcm11` 和对照 `312010.bcm11`、`312013.bcm11` 的 16 组短程案例覆盖 176 帧和 160 个随机状态。轻量 250 项、发布 `312014.bcm11` 293 项通过。
- 下一组平面对照首次捕获未触发，`312016.bcm11` 已调整初始高度触发捕获。

## 第 7ao 阶段

- 两份 `parmsffl.inp` 通过模型校验。v10 记录每个显式体的锚点与显式键，检查刚体姿态和相对取向。加入载体转动阻力、平面转动、双标签输出、拥挤时撤回结合以及按实际成员求和的拖曳系数。
- 原版 `312016.bcm11` 和对照 `312018.bcm11` 七组通过。扩展到 `312044.bcm11` 和 `312046.bcm11` 十组，110 帧、100 个随机状态和所有表格通过。two 的第十步有两个旁观站点坐标相差一个末位，原始差小于 5e-9 nm。拥挤组第三步非反应站点距离小于 1 nm，四次拒绝后第六步结合。十组都已核对逐帧恢复。
- 轻量 257 项、严格 Clippy、格式和 rustdoc 通过。发布验证 `312047.bcm11` 301 项通过，exit=0，清单一致。4096 个种子下一次和两次锚定的平面位移二阶矩分别为 1.9024、0.9908（预期 1.92、1），转角二阶矩为 0.005473、0.001222（预期 0.005445、0.001216）。
- 单独的平面双锚定后再结合控制，Rust 已覆盖六种先后顺序、旋转和逐步恢复。C++ 的 `312020`、`312022`、`312023`、`312026` 构造二维积分表超时。另提交 `312048.bcm11`，须单独检查，不能计入前十组。

## 第 7ap 阶段

- 固定数量、无状态的体相单站点点对可在盒内和球内修改已有可逆反应的两项内禀速率。支持原生 v4 载入、v13 连续恢复和 C++ 读写。保存首次更新前的旧存活概率，检查原始和组合指纹以及邻居模式。输入清单可识别单独的九条反应修改，原大型多站点模型仍不可运行。
- 快速测试 262 项，PBS 312053 发布测试 306 项。312049 串行四组基线覆盖同类及异类的已结合与未结合历史，36 份逐步随机状态一致。312052 从第二及第五步导出再在 C++ 续跑，八次后缀比较通过。312057 从 PBS 读串行检查点并改变速率，末态随机文件相同。命令见 TESTING.md。
- 312048 完成前一阶段较慢的面内结合对照，312056 比较全部 11 组、121 帧和 110 份随机状态。新增一组在第一步吸附、第二步结合，逐步吻合。

## 第 7aq 阶段

- 额外输入 clathrin_pioneer/fel/parmsfel.inp 和上级同名文件可加载，注意 e 模板的一个坐标不同。支持特定辅助位点条件及零速率默认项、两个二聚体连接和成环、连接后整组吸附。v14 分别记录三类运动的 20 个尺寸档。按速率和扩散系数区分面内表。串行邻居模式及新网络跳过同一对的第二条直接连接，普通体相模型保留原先的平行边能力。
- 312055、312060 和 312061 为探测。312059 最初发现异类结合的角度偏差，按 C++ 的近极点法向及正负 π 判定修正。312062 正式基线，312063 和最终 312065 比对通过。19 组、209 帧、190 份随机状态，五个指定坐标仅末位舍入不同，详见 TESTING.md。312048 的面内结合也已纳入常规恢复测试。
- 快速测试 267 项，312064 发布测试 311 项，格式、Clippy、文档和脚本检查通过。每组从各步快照恢复，检查存量、事件表和重算校验和后的错误输入。尚无任意多锚点投影和长时联合统计保证。

## 第 7ar 阶段

- 新增 clathrin_pioneer/fela/parmsfela.inp。共线模板按带符号轴距校验，拒绝无法推断的横向法向量。混合网络的两个自由组分靠墙结合时统一反射，保持相对位置。继续使用 v14。
- 312066、312070 探测和 312069、312071 初次对照。312072 建立 28 组基线，312073 找到最后一个末位舍入差，312074 对照通过。覆盖原始 100 体、两类吸附与释放、六种方向和三档步长，七组先连接再吸附。308 帧、280 个随机文件及五张表，五处坐标舍入限制见 TESTING.md。
- 270 项快速测试、314 项发布测试（312075）通过，已核对清单、格式、Clippy、文档、脚本及 README 分段续跑。

## 第 7as 阶段

- 两个 parms_kd100_*.inp 可用 --legacy-copies clat=100 验证与运行，100 仅为示例。--inspect 提示缺失名称。普通校验仍拒绝缺数量，禁止覆盖现有数量、混用新旧速率或猜默认值。显式数量纳入检查点身份，支持参数续跑。清单 33 份独立、5 份追加可直接校验，另 2 份需明确数量。
- 312076 独立制作 C++ 现代等价输入，312077 和最终 312083 对照。十组 110 帧、100 个随机文件和五张表一致，另对两份原始文件的 90 个速率逐项核验。312079 通过 run.pbs 的 LEGACY_COPIES 参数测试。274 项快速测试、318 项发布测试（312080）及格式、Clippy、文档和脚本检查通过。

## 第 7at 阶段

- 四个 kd 目录均支持载体在前的不可逆平面规则、绕轴转动、四个同站点结合及一个零速率排斥。v14 保存转移矩阵、事件、位置和随机状态。清单直接支持 37 份独立、5 份追加，另 2 份需数量。
- 312084 生成 23 组 C++ 对照。312085 暴露轴向翻转及重抽差异。312088 复测通过，19 组双粒子 209 帧、190 份随机文件及全部 23 组表格含 500 维转移矩阵一致。四组 200 粒子前 10 帧一致。第十步 C++ 的 8、14 号粒子 d 站点相距 0.857508 nm，小于 1 nm。Rust 重抽后 2.390756 nm，游标从 253 到 281，其他位置不变。严格校验双方摘要和随机字节，未取消排斥。串行遗漏原因待查。
- 276 项快速测试和 321 项发布测试（312089）通过，每帧恢复一致。格式、Clippy、文档、脚本和清单哈希通过。原始百亿步未运行。

## 第 7au 阶段

- 支持 clathrin_pioneer/ap2cla/parms.inp。41 条规则合并为 11 个产物。条件匹配区分载体占用和显式连接，支持 3 个目标、6 对配对、零速率默认和中心排斥。显式禁用转移时允许保留正整数矩阵尺寸。清单 38 份独立与 5 份追加直接校验，另 2 份需指定数量。开启表面簇扫描的三个变体仍拒绝。
- 312091 至 312096 探测中修正四字符坐标偏移及过大、过小概率参数。最终 312097 生成 37 组 C++ 参考，312098 对照 407 帧、370 个随机文件与五张表完全一致。逐帧 v14 恢复与 64 个占用组合双向测试通过。快速 280 项，发布 325 项（312099），清单校验、Clippy、文档、格式与脚本通过。

## 第 7av 阶段

- 支持 clathrin_pioneer/test/parmscross.inp 的 48 条规则、17 个产物、两种直接载体结合、三个条件目标及 500 维转移矩阵。上级同名输入在第 110 行引用缺失的 ap2(ae)，未改原始文件。显式产物相同宏观解离率转换后按 C++ 首个值及 1% 相对误差检查，其他原有严格检查保留。清单直接支持 39 份独立、5 份追加，另 2 份需数量。
- 312100、312102、312103、312104、312105 先核对原始人口、近壁及强制事件，降低强制吸附步长以避免超出概率范围。312107 生成 35 组完整 C++ 短对照，312108 定位余下舍入，最终 312112 通过。385 帧有 4 组 18 个坐标分量相差 0.000001 nm，按行和轴限定，其余一致。轴向结合对照有零向量夹角警告，输出均有限。350 个 RNG 文件、8 个观测量、计数、事件及矩阵一致。283 项快速测试，329 项发布测试（312113），每帧恢复、格式、Clippy、清单、文档及脚本检查通过。

## 第 7aw 阶段

- 清单 42 份独立、5 份追加直接支持，另 2 份需指定数量。invivo 两份 251 粒子模型及相同 macro 模型通过。对接触连通组按遇到顺序重抽，冻结成员不动，两个锚定组按 xy 检查。重抽使用发起组反射面和完整六轴随机数，超过 30 对用十个子步。100 次失败回退。球面及显式膜簇扫描未覆盖。
- 312114、312115 预试，312116 生成 17 组 C++ 参考，312117 暴露三体重抽差异。312118 隔离 C++ 副本记录两份轨迹并核验原始字节，见 target/pbs/312118.bcm11/job.log。class_Cluster.cpp 比较未初始化的 i2，当前串行构建将 16 对数作 32 项并二次重抽。--serial-neighbors 复现该顺序，第二步游标 540。原生去重并重启一致，游标 266。
- 312120 通过 187 帧、170 个完整 RNG、五张表与转移矩阵对照，两组 22 个分量有末位误差。快速 289，发布 336（312121），格式、Clippy、文档、清单和脚本检查通过。

## 第 7ax 阶段

- 支持 ap2clafcho、ap2clafchoeps、ap2clafchoeps4site 三份模型。自由共线伙伴用模板 x 轴到观测轴的最短旋转，保留直立锚点的绕轴限制。投影为零时复现 C++ 反向旋转。释放后按发起方自由列表及另一方固定站点编号排序。无指定坐标的表面网络在串行邻域模式下按 C++ 双向顺序重新放置，之后仍检查真实反应位点间距。
- 312122、312124、312125 和 312130 核对 35 组，312131 检出一个探针超出盒边，改为盒内起点。312133 生成 50 组最终 C++ 参考。312134 编译时发现重命名遗漏，312135 定位末位误差。312136 通过 550 帧、500 组完整 RNG 及五张表。base_fcho_cycle 第 9、10 步各有一个 x 值相差 0.000001 nm。4 组极点参考有零向量警告，轨迹均有限。
- 快速 293，发布 341（312137）。逐步重启、站点守恒、观测量、参考再提取、清单、格式、Clippy、文档与脚本检查通过。

## 第 7ay 阶段

- 清单 48 份独立、5 份追加直接支持，另 2 份需指定数量。pucadyil、#pucadyil#、clathrin_invitro_invivo/invitro 三份输入初始各一个七站点刚体，最后两条规则改变粒子数量。v15 保存占用站点及顺序，释放最后一个站点时按整个刚体反射。移除后 ID 不复用，空人口也能重启。
- 312139 极高速率试验，312140 在独立 C++ 副本中记录概率并核对输出。高达 10000000 时出现第二站点时间差，见 TESTING.md。312141、312142 定位边界与释放问题，312143 强制清空时 C++ 段错误，空人口与混合增删用 Rust 守恒测试。312144 是 46 组完整参考。312148、312149、312150 分别核对独立脱离率、部分脱离与随机数。312152 最终通过全部 506 帧、五张表和 460 个完整 RNG。未放宽坐标容差。
- 变动人口回归又检出候选查找混淆槽位和 ID，已改正。快速 298，发布 349（312151）。逐步重启、损坏记录、清单、格式、Clippy、文档及脚本检查通过。

## 第 7az 阶段

- 支持 flat_clat-ap2-pip2.dir 的两份输入。显式粒子仍保留自己的 ID、位置和连接。只在已知平面点间没有反应时跳过平面内部搜索。适配体靠近刚体并吸附时保留原三维相遇的存活率，以新相对扩散系数计算下一步权重。
- 312153、312154、312156、312157、312158 逐步加入三个目标和串联对照。312160、312161 证实吸附后 C++ 仍使用旧存活率，修正前过早产生第二条边。312162、312163 的 38 组参考与比较完整通过，418 帧、380 组 RNG 与五张表无偏差。之后仅为 spatial.rs 增加一个单元测试。快速 302，发布 353（312164），格式、Clippy、文档、清单和脚本检查通过。
- 312159、312165 验证原始 5400 和 500400 粒子的两步计算，对首步检查点重启后的第二步结果逐字节核对。后者最终测得单核首步 0.851 秒，峰值 471100 KiB，不含轨迹与拓扑 I/O。未验证百万步运行。

## 第 7ba 阶段

- 先对内外模板名称、几何、移动参数及反应站点做一致性检查。采样中心后先判断内外，再抽取朝向。球内刚体组共同反射，只有未结合的单体能转移，保留原 ID 并按新模板重置朝向。恢复时验证中心所在区域、粒子数和 ID。
- 312166 发现 C++ 只识别四字符坐标名，312167 用副本改短名核实坐标，但高倍率下种子 3 段错误。312168、312169 和 312171 校验 11 组对照。312172 和 312173 增至 16 组，含原始 100 粒子、同站点及异站点保持和循环释放。160 组完整随机状态、四张非轨迹表和 15 组完整轨迹相符。outside3 在第 2 步 C++ 即使进入速率为 0 仍越界，Rust 反射。两条不同轨迹分别固定完整摘要。成功转移只验证了 Rust 双向行为和续跑。
- 快速 307，发布 359（312174），格式、Clippy、文档和输出路径检查通过。发布后仅对本阶段测试增加修正校验和后伪造内外类型的拒绝断言、清理行编辑夹具尾空格，单独重跑隔室快速测试通过。

## 第 7bb 阶段

- 新增 --template NAME=FILE 和 Model::load_with_template。仅在默认路径缺失时接受指定文件，核对内部名称和声明。路径不进入指纹，内容进入指纹。不改原始输入，不自动挑选其他目录中的同名模板。
- RefinedGagSphere/R50 用 A_R50.mol，clathrin_pioneer/parms.inp 显式选择 macro/pip2.mol 后可校验。该选择是对照假设，无法确认原始意图。父目录的 parmsMacroRate.inp 仍报同一产物角度不一致。默认清单的 4 项缺失保持不变。312176、312178 的 4 组对照包括 44 帧、40 组完整随机状态和五张表，全部一致。快速测试 310，格式、Clippy、文档、清单和脚本通过。发布回归与下一阶段合并。

## 第 7bc 阶段

- 支持 gag_coat/solution 和显式指定 A_R65.mol 的 RefinedGagSphere/R65。只移除游离粒子。修正原本阻断可移除类型动态结合的固定边校验，保护已结合成员。新版本保存刚解离二聚体的端点，防止其他近距离站点造成整个解离被回退。限于直接解离的两粒子，下次运动恢复正常排斥。校验释放站点、原键距离、自由顺序、历史和 ID 空洞。
- 312180、312181 首次的近距离对照存在初始重叠，换方向后得到有效初态。312182 加速移除 12 粒子时 C++ 第一步后段错误。312183、312184 用 10 组有效对照定位动态结合及释放问题。312185 全部通过，110 帧、100 组完整随机状态、五张表无偏差。两种增长分别从 2 到 3、2 到 12。删除操作本身只做原生回归，含最后粒子、非连续 ID、已结合组保护和 ID 耗尽回退。快速 316，发布 368（312186，含 7bb），格式、Clippy、文档及脚本检查通过。

## 第 7bd 阶段

- 312187 和 312189 的 C++ 文件证实反应保留先声明的有效角度，零速率后备规则不覆盖角度。转换仅给定速率的反应时使用默认半径 1 nm，随后相遇仍用实际产物半径。修正 7bb 中的定位，显式提供 pip2.mol 后父目录宏观输入在第 184 行触发解离率冲突（10.001708 与 11.018050，超出 1%），仍拒绝。原输入未改动。
- 312190、312191 暴露对照中速率单位混用，修正构造器。312193 在独立对照副本采用同级 macro 示例的兼容速率。312194 校验 10 组共 110 帧、100 组完整随机状态及五张表相符。单元测试核对 27 个换算值。快速 319，发布 371（312195），格式、Clippy、文档、脚本通过。

## 第 7be 阶段

- 支持 enzyme/parms_clat_enzyme.inp 的两状态显式平面点及四类型网络。状态转变复用接触取向，恢复共同面内质心，不保留接触键，不计入结合计数。已转换的点不能进入后续结合。检查状态、自由站点计数、可观察量、瞬态不生成额外产物列和伪造检查点。
- 312196、312198 定位状态改变事件的平面平移差异。312199、312200 对照共 12 组，包括原始 6410 粒子，132 帧、120 组完整随机状态、五张表全部一致。随后收紧未配置平面时的分支条件，避免误拒普通四类型输入。快速 322，发布 375（312201），格式、Clippy、文档及脚本检查通过。

## 第 7bf 阶段

- 新增两种可溶刚体分别或同时生成的模型，按声明顺序抽样、放置，保留零速率产品和近墙随机抽样。检查连续 ID、初始类型顺序、禁用来源、缺站点、版本及重算校验码的非法检查点。原始清单新增 1 份直接通过。
- 312202、312204 初探。一个指定坐标的对照起始重叠，改用另一对站点后，312206、312207 和加入零速率保护后的 312208 共 8 组，88 帧、80 组完整随机状态、五张表全部匹配。快速 325，发布 378（312209），清单散列、格式、Clippy、文档和脚本通过。

## 第 7bg 阶段

- 新增 gagsphere/parms.inp，校验历史边界标志、球面径向载体、三种体相站点对及刚体形状。对照全体 200 个刚体时开启 --serial-neighbors，使初始放置按 C++ 顺序重抽一个粒子。默认仍检查可反应站点并完整搜索。修正 omega 接近零时的 1e-4 弧度跳过条件。覆盖两端分别捕获二聚体后整组移动 20 步，尚无此情形的 C++ 长程对照。
- 312210、312214、312215 定位放置差异。312216、312217、312219 共 9 组最终对照全部匹配，99 帧、90 组完整随机状态、五张表，第 6 步捕获及第 7 步释放。快速 329，发布 383（312220），格式、Clippy、文档、脚本和源文件清单通过。
- 312221 用本阶段代码重测两站点球形模型，32 组每组 1000 步，释放坐标分量最大差 0.000062 和 0.052433 nm。312222 用后续未提交的短臂旋转试验把后者降到 0.010433 nm。

## 第 7bh 阶段

- 保留相对站点向量，只在双站点球面接触恢复临时载体时按 C++ 的绝对分量容差选旋转方向，增加容差两侧、正负倾角及零倾角单测。312222 试验有效，312223 和 312224 试验引入额外世界坐标舍入，后者超出原小球上限，未采用。
- 312225、312226 初验，312230、312231 重跑。两种半径、持续吸附与反复释放、每组 16 个种子，共 64 次，每次 1000 步。逐步占用、累计事件、末步 5000 字节随机流一致，第 333 步恢复的 Rust 结果逐字节一致。原有种子大球反复释放偏差由 0.052433 降为 0.010433 nm，8 个新种子最大为 0.019709 nm，仍未达到完全相同。小球两组分别为 0.000062 和 0.000034 nm。
- 快速 330，发布 385（312229），格式、Clippy、文档、脚本及源码清单通过。

## 第 8a 阶段

- 新建 rust/mpi 独立工作区，原串行库继续禁止 unsafe 且不依赖 MPI。按 x 划分、最低层通信使用 Open MPI 4 的字节集合传输，所有进程保留完整群体、按串行顺序消耗随机数，仅所有者计算运动。校验 v1 消息、初末快照、身份、边界、长度与校验码，失败时不提交当前步骤。仅 rank 0 写常规串行文件，尚未测试扩展性能。
- 312232 前七组通过，第八组作业目录和 source 名称冲突，改用 results 子目录。312233 在单机 Open MPI 4.1.8 对照 9 个模型，每组 1、2、4 进程及 2→4 续跑，全部输出与串行 Rust 逐字节相同，两个错误测试正确终止。并非原 C++ MPI 对照。快速 334 项，发布 389 项（312234），另有 MPI 传输长度检查、严格 Clippy、格式、脚本、文档和散列通过。

## 第 8b 阶段

- 固定组按最小粒子 ID 所在区域分配，仅一个进程变换整个组。其余进程按同一顺序抽样，合并时恢复原有物理槽位。--links 仅限首次运行。新增跨区固定组与普通粒子的逐步模拟对照，覆盖不等宽划分、空分区和迁移。
- 312235 在 1、2、4 进程及 2→4 续跑时对照 12 组，包括跨域盒内与球内二聚体和三体闭环，全部文件与串行 Rust 一致，两个故障测试通过。快速 335，发布 390（312236），格式、文档、Clippy、脚本和源文件清单通过。

## 第 8c 阶段

- 按位点绝对坐标分配搜索，截断距离可跨多个分区，每步从全量状态重建邻域。交换 NRSC 记录并校验身份、所有权、距离和重复，恢复串行排序。主搜索并行，交互决策、传播和重试仍在所有进程重复。--contacts 支持只读 CSV 查询。
- 312238 通过 16 组 1、2、4 进程及 2→4 续跑，新增可逆点对、已结合成员移除、环和三聚体，另有 5 组查询及 2 项故障测试。全部与串行 Rust 逐字节一致。快速 339，发布 394（312239），格式、文档、Clippy、脚本和源文件清单通过。

## 第 8d 阶段

- 每步按初始位置决定所有权。各进程按相同顺序处理释放、容量、选择与随机抽样，由所有者完成捕获定位、游离或附着运动，交换坐标后按表面模型检查投影。单元测试按步验证每个进程的消息和完整快照，并要求发生释放和再结合。
- 312240 对照 19 组 1、2、4 进程及 2→4 续跑，新增平面和球面循环、平面 200 粒子。结果与串行 Rust 逐字节一致。快速 340，发布 395（312241），格式、文档、Clippy、脚本和源文件清单通过。

## 第 8e 阶段

- 串行与 MPI 共用解析、模型构造、导入、恢复和导出检查。进入分支前逐参数比对，只由 rank 0 输出。312243 通过 19 组完整及续跑、5 组接触查询、3 组输入查询、历史数量、追加日程、串行 C++ 导出与再导入、3 项故障测试。快速 342，发布 397（312244），格式、文档、Clippy、脚本和源文件清单通过。
- 312242 与 312245 在单机用原始提交 8159fc9 构建 C++ MPI，种子 123，无生成和移除，40 次更新。初始坐标完全相同。1、2、4 进程的 C++ MPI 有 4、9、1 个采样点与 Rust 一致（共 9 个）。4 进程时 C++ 分区总量、汇总与直方图均从 108 增至 124，原因待查。Rust 全程 108 且不同进程数全部输出一致。详见 TESTING.md。

## 第 8f 阶段

- --local-motion 仅限未链接的独立粒子。主进程按原顺序处理事件和抽样，按位置用 MPI_Alltoallv 分派刚体变换并收回结果。所有进程启动时仍载入完整状态，非主进程确认后释放。验证 NRSW 消息、错误回滚、空分区及重启。
- 312249 通过原 19 组及 9 组按需分发、各自续跑与错误测试。快速 344，发布 399（312250），格式、文档、Clippy、脚本和清单通过。312252 在单节点 5 万粒子、80 步验证输出完全一致。串行 1.05 秒、复制模式 3.09 秒、按需模式 4.24 秒，按需非主进程峰值内存从约 37 MiB 降至约 28 MiB，主进程升至约 47 MiB。未获得加速。

## 第 8g 阶段

- --local-motion 只有 rank 0 装入完整初态和检查点，工作进程核对模型、终点和 NRSI 起点消息，接收首个来源的连续数据时避免复制。测试包含工作进程不存在的检查点和错误的起始信息。
- 快速 345，发布 400（312259）。312257 全部 MPI 对照通过。312258 相同规模复测，串行 1.08 秒、复制模式 3.18 秒、按需模式 4.06 秒，按需非主进程峰值降至约 17 MiB，主进程约 47 MiB。文件逐字节一致。格式、文档、Clippy、脚本、清单通过。

## 第 8h 阶段

- --rank-output 由主进程对已完成的帧分区，整个组归最小 ID 成员所在分区，共享表面未占用量只计到 rank 0。保留标准输出。312262 对照 19 组分区表、坐标与标准文件，312263 对照 C++ MPI 单进程初始 CIF，按粒子和位点匹配。快速 347，发布 402（312264），格式、文档、Clippy、脚本与散列通过。
- 312261 另做 16 种子状态变化对照，48 次 Rust MPI 运行与串行逐文件相同。原 C++ MPI 四进程在 15/16 条轨迹中出现非守恒采样，一、二进程均未出现，详见 TESTING.md。仍未确定偏差根因。

## 第 9a 阶段

- 新增 nerdss-data 可执行文件。按相同时间行合并各进程计数与直方图，选择指定列和组成，统计含指定类型的组数和最大拷贝数，读取变长 XYZ 和多进程 CIF。保留 cargo run 默认执行模拟器。见 DOWNSTREAM.md。
- 312272 通过 19 组 Rust 读回、逐列及直方图合并比较和原 MPI 回归。快速 353，发布 408（312273），格式、Clippy、严格文档、脚本、源清单通过。

## 第 9b 阶段

- 312274 在未修改的 C++ 串行程序上对照自由扩散、状态变化与角落反射，33 帧、30 个随机游标、逐步恢复一致。拒绝非中心位点、不兼容的扩散、越界起始位置和损坏模型。快速 356，发布 411（312278），312277 通过 21 组 MPI 对照及其中 11 组按需模式。格式、Clippy、文档、脚本与散列通过。
- 312279 复用 312263 的原 MPI 程序输出逐步 CIF，计数表与未增加输出时相同。四进程第 1 步即出现 ID 65 和 77 跨分区重复，第 40 步 108 个唯一 ID 中有 16 个各出现两次，恰好说明 124 个中心记录的来源。重复 ID 对应不同位置，不能仅据此确定程序内部错误的根因。Rust 读取器可检测到 ID 65 的重复。

## 第 9c 阶段

- 平面模型核对显式标志、数量、单成员组、位点、扩散和高度。312280 显示 C++ 单粒子质量加权中心有 3.6e-15 nm 量级舍入，仅放宽冗余中心检查。312282 的角落案例在导入后相差一位浮点数，按 C++ 从初始位置平移到指定位置后，312283 三组双向续跑全部通过。快速 357，发布 412（312284），脚本、严格 Clippy、格式、文档和清单通过。清除 C++ 文本夹具末尾的多余空行后另跑平面测试 4 项均通过。
- 312285 和 312287 在独立作业副本中分别尝试仅恢复球面初始中心的平移舍入和模拟 C++ 角度舍入。32 条历史的最大偏差未下降，个别分量有 ±0.000001 nm 的差别。未采用这两种试验改动。

## 第 9d 阶段

- 上阶段保存于 `6f3ed66`。312290 在隔离副本观察到首次第二个转角出现约 4e-9 nm 偏差，第三次结合显著放大。312295 至 312306 的诊断跟踪到绝对坐标旋转、释放后反射及载体首步运动。只在 PBS 副本插桩，未修改 C++ 源码。
- 双位点球面杆用绝对坐标旋转，逐步更新短臂位置，所有进程按相同顺序记录共享载体。原生 v22 额外保存载体中心和位点，恢复时检查位置、方向和长度。旧 v8 仍按旧算法运行并写回 v8，追加模型可读取两版。新增校验和正确但内容损坏、两极运动和静止测试。
- 312307、312308、312311、312312 已消除重复结合误差。持续结合仅大球种子 13 第 221 步有一个分量差一位。312313、312314 验证沿切面运动和单成员质量加权中心的舍入顺序后消除该误差。312317 和 312318 均用未改动参考 311146，在 64 组 1000 步中严格核对所有六位小数坐标、逐步状态、事件、完整随机流及第 333 步续跑，全部通过。该结果限于这些对照。
- 最终轻量 359，发布 414（312315），MPI 312316 通过。两组长对照、发布及 MPI 清单、格式、严格 Clippy、文档和脚本检查通过。

## 第 9e 阶段

- 上一阶段保存于 `e9c5202`。新增 `nerdss-data join counts|histogram|xyz`，依次读取分段结果，只在相邻段末首完整记录相同时去掉一份，不按时间戳合并。支持空帧和重复显示时间，检查格式、行数、列名、时间顺序和边界差异。
- 三段原生测试的拼接结果与连续执行逐字节一致。312319 中 21 组 MPI 两进程切换四进程的续跑通过。4 组刚体模型时间表每五步记录，第三步切换额外保留观测值，对照脚本只在比较时去除。登录节点轻量 362，发布 417（312320），MPI 与发布清单、格式、严格 Clippy、文档及脚本通过。

## 第 9f 阶段

- 上阶段 `7def846` 为两份实际归档的源码版本。运行 `qsub rust/pbs/package.pbs` 或 `qsub -v INCLUDE_MPI=1 rust/pbs/package.pbs`，从作业开始时的 HEAD 取构建源码，不含工作区未提交改动。包含 GPL 许可、工具链版本、锁文件、重建源码、二进制、示例和生成的 API 文档。未安装或发布。
- 312324（串行）及 312325（含 MPI）均成功。分别在 `target/pbs/作业号.bcm11/` 下保存 tar.gz 和 SHA-256。解包到不同目录，通过源文件及全包校验、3+7 步续跑与连续 10 步对照、轨迹与计数拼接，MPI 版另用两进程续跑并比较全部文件。登录节点核验归档摘要与解包源码清单通过。

## 第 9g 阶段

- 上阶段 `cdb2c08`。312326 在 n079 构建 8159fc9 的 C++ -O3 与 7def846 的 Rust release。50,000 点基准第一份 C++ 超过 120 秒，不能作为有效计时。312327 复用相同程序，改为 5,000 点、80 步、六个种子。312328 在同一节点用外部 timeout 消除短任务的 Python 轮询误差，完整结果见 TESTING.md 末节。
- 24 组 64 点 500 步的计数历史全部相同，C++、Rust 中位耗时 0.0614、0.1310 秒。独立点六组计数、首末坐标和末尾随机状态相同，中位耗时 4.0056、0.1374 秒。两种负载 Rust 内存峰值均较低。时长含初始化和输出，不能推广到其他规模。重新执行 `qsub rust/pbs/benchmark.pbs` 会从记录的基线及新 HEAD 构建。

## 第 9h 阶段

- 上阶段 `96aeb1f`。新增 `--local-contacts`。仅写入进程建立完整模拟状态，按当前绝对位点及截断距离分发有序记录，各进程重建局部网格，写入进程复核回包、过滤规则并处理重抽、事件、位置和随机流。不能与独立粒子 `--local-motion` 混用。不代表完全分布式状态，写入进程仍持有全图，搜索尺度很大时各进程可能收到全部位点。
- 模拟通信覆盖截断等号、ID 重排、迁移清理、错误负载、空任务和损坏回包时回滚。312330 真实 MPI 通过全部 21 个控制，其中 4 组相互作用模型另以局部搜索在 1、2、4 进程启动及 2 进程续跑，2 组局部搜索另核对分片表格和坐标。5 组有意失败的启动均按预期退出。轻量 364，发布 419（312331），清单、格式、严格 Clippy、文档和脚本通过。

## 第 9i 阶段

- 上阶段 `aac7193`。点对模型至多 128 个粒子时直接比较，保留同一复合体排除、截断等号、分区和排序规则。312335 的 7 种规模、每种 4 个种子全部输出逐字节一致，128 点中位耗时从 0.2581 降到 0.0979 秒，130 和 256 点仍用网格。312332 重跑 24 个种子的 64 点对照，C++、Rust 中位耗时 0.0575、0.0483 秒。详见 TESTING.md。
- 登录节点轻量测试 365 项、格式、Clippy、文档、脚本检查通过。312333 发布测试 420 项、312334 MPI 21 组及拒绝用例通过，快照校验通过。

## 第 9j 阶段

- 上阶段 `6a4b559`。新增 `--template-dir DIR` 和 `Model::load_with_template_dir`，必须读取同一目录全部模板，不回退到输入同级文件。`parmscross.inp` 与测试目录中的输入完全相同，但两个模板不同。默认诊断不变，显式选择测试目录可使第 66 份输入有可验证的加载方式。这不证明历史作者意图。
- 312339 的两个新测试误把快照内容作为路径，改为写入文件再恢复。312340 全部 423 个发布测试通过，含 292 粒子十步逐步快照及第 4 步交叉重启。312338 的 MPI 全部对照及四进程目录选项通过。登录节点 367 项和格式、Clippy、文档、脚本检查通过。

## 第 9k 阶段

- 上阶段 `8c75b1c`。`--local-motion` 支持自由粒子和带固定连接的刚体混合。按最小成员编号分配整个分量，复用串行反射和旋转。`NRSG` 消息按自由粒子、再按分量顺序传输成员和整组抽样值，保留 `NRSW` 无连接路径。写入进程仍持有全图。
- 登录节点 369 项通过，含 8 分区迁移、损坏请求和回包失败时回滚。格式、Clippy、文档、脚本通过。312344 MPI 21 组通过，14 组局部运动含盒内、球内两对、闭环、跨进程数恢复及球内分区输出。312345 发布 425 项通过，作业快照与源码匹配。

## 第 9l 阶段

- 上阶段 `0cd6306`。`--local-motion` 增加独立平面和球面模型。共享容量、释放、捕获、事件和载体运动留在写入进程。`NRSP` 只发放当步可独立移动的粒子和抽样值。复用串行变换，v8 和 v22 分开处理。写入进程仍持有全部状态。
- 312348 全部 21 项真实 MPI 对照通过，17 项局部运动含平面 200 粒子、平面及球面捕获释放。312349 全部 425 个发布测试通过。312350 和 312351 两组共 64 条千步球面轨迹与 C++ 的事件、占用、打印坐标和随机状态一致。登录节点 369 项、格式、Clippy、文档、脚本检查通过。

## 第 9m 阶段

- 上阶段 `f7da6a9`。`nerdss-data merge-cif --ranks N --step ITER PDB_DIR` 输出单进程布局，保留粒子编号、坐标及位点，重新编号原子。整帧校验后才写出。旧版脚本未改动。
- 312354 在 21 个 MPI 案例中合并 32 帧，Python 独立读取的所有中心、位点及坐标相同，单进程读取合并文件后中心表一致。312355 全部 426 项发布测试通过，登录节点 370 项及静态检查通过。

## 第 9n 阶段

- 上阶段 `bfc422e`。新作业 `qsub rust/pbs/suite.pbs` 使用全部原始数量和参数，种子 123。312359 共 23/23 通过。串行和 4 进程局部模式完整十步输出一致。2 进程复制模式第 3 步重启后，串行及 4 进程局部模式的后缀全部相同，最终快照与坐标和连续运行相同。清单校验及各案例最后一项比较都通过。
- 作业目录中的 `results.tsv` 和 `results/编号/commands.log` 记录各例结果。短程检查不代表全部时长、统计或 C++ 一致。

## 第 9o 阶段

- 上阶段 `e142213`。支持固定数量、无状态、同一维度类别的可逆平面和混合点对。核对表面标志、数量、几何、扩散、转换长度和各维度累计计数。312362 的 20 个原始双粒子检查点导入及 4 个 Rust 导出交由原 C++ 续跑通过。312369 全部 MPI 控制及平面和混合导入、导出、局部搜索通过。
- 312365 发现 1600 粒子原始平面数据超出小样本误差。312366 分析后按 TESTING.md 限定偏差，仍只使用 Rust 重建的合法概率。312367、312370 的 1600 和 3850 粒子共 20 份检查点全部续跑到原末坐标及随机状态，独立读出 559 对同距离记录的最大去权重误差 7.133e-5。312368 发布 430 项通过，登录节点 374 项以及格式、Clippy、文档、脚本检查通过。

## 第 9p 阶段

- 上阶段 `fe294a3`。`d628f99` 为构建版本。312371 为串行包，312372 含 Open MPI 4 程序。两份均从 Git 提取源码，离线构建并解压到独立目录。平面示例从原 C++ 第一步恢复，第 4 步分别保存原生和 C++ 格式，再次重启的剩余输出和连续轨迹末状态一致。二进制包保存在各自 `target/pbs/作业号.bcm11/` 下，未发布或安装。
- 双进程包另测局部接触、分区输出和合并后读回。已校验内外 SHA-256 及源码清单。

## 第 9q 阶段

- 上阶段 `d81536d`。312373 暴露一个历史输入只允许一次更新，测试现按原文件截止步数选择分段位置。312374 逐项验证额外清单。65 项两步、一项一步的完整原生快照一致，最大 500400 粒子。含 55 项常规、5 项追加、2 项选用 8 份、3 项指定模板文件、1 项指定模板目录。2 项不完整输入的拒绝原因符合预期，未当作运行成功。作业清单和脚本检查通过。
- 完整重测用 `qsub rust/pbs/secondary.pbs`。23 份验证输入另用 `qsub rust/pbs/suite.pbs`，不要把短程检查当作全时长或 C++ 一致证明。

## 第 9r 阶段

- 上阶段 `2511362`。`--resident-motion` 在输出之间保留分区坐标，按新归属直接迁移，允许反射盒、球、平面及独立状态切换，保留随机顺序。各进程仍需重放随机抽样并保存状态标签，写入进程在输出时重建完整坐标。原模式保留。
- 312377 真实 MPI 通过 21 个控制和额外的六组直接迁移、稀疏输出、恢复与错误注入。312378 的 50000 粒子 80 步四种模式输出全部一致，串行、4 进程复制、局部派发、直接迁移耗时分别为 1.06、2.81、3.69、1.61 秒。详见 TESTING.md。312379 发布 433 项、登录节点 377 项及静态检查通过。

## 第 9s 阶段

- 上阶段 `8b0e53d`。`--resident-motion` 可在启动时指定固定连接，也可从检查点恢复。NRST v2 下发有序成员和固定扩散系数。跨分区时最小编号决定归属，允许不同分量交错排列，必须整组到达。按串行顺序重放随机抽样，每步重算质量中心，只有归属进程更新位姿。
- 312381 在 1、2、4 进程及不同进程数重启下验证新增盒内、球内、闭环和稀疏输出。312382 发布 434 项、登录节点 378 项及静态检查通过。312383 独立粒子性能复测四种模式输出一致。

## 第 9t 阶段

- 上阶段 `183d09e`。串行与 NRST v3 共用生成、移除、填补空位和内部状态更新。保留全局顺序和随机流，坐标直接迁移，按需汇总。允许空集合和跨进程数续跑。
- 312384 真实 MPI 验证 14 组直接迁移及稀疏输出、C++ 导出和错误拒绝。312385 复测 23 份原始验证输入，312386 复测额外 68 份输入（66 份短续跑和 2 份预期错误）。312387 发布 436 项、登录节点 380 项和静态检查通过。

## 第 9u 阶段

- 上阶段 `f371cfd`。`--print-system-info` 将分子、位点、连接和分量报告写到输出目录的 system_information.dat，包含分段端点和 timeWrite 采样。使用稳定 ID，省略 C++ 特有的空槽、子格编号等字段。报告开关不影响检查点指纹。
- 313000 真实 MPI 通过 21 个控制及重启、稀疏输出和异常检查，313001 发布 439 项、登录节点 383 项及静态检查通过。两份源码清单和提交内容已核对。

## 第 9v 阶段

- 上阶段 `7ed0d41`。`--debug-force-assoc` 先做常规选择抽样，再根据首接触的正概率决定是否尝试。`--debug-force-dissoc` 作用于隐式表面，串行主循环中的显式解离按原群体抽样。要求原生续跑保留参数，禁用这类运行的 C++ 导出。
- 313003 四类模型各四种参数组合的坐标、计数和 160 份随机状态通过原始 C++ 对照。313004 通过 MPI 原有控制和三组强制事件对照。313005 发布 442 项、登录节点 386 项和静态检查通过。

## 第 9w 阶段

- 上阶段 `cce01c1`。模板、粒子和状态变化反应共用跨类型状态编号，检查导入时的全局编号，保留模板内局部编号。支持 C++ 原有 `-v`、`-vv` 空操作。
- 313010 通过 3 组盒内与 2 组球内短对照，包括 50 次编号检查点续跑和 5 组双向交换。球内对照沿用 311739 的单处空表保护。原始 C++ 在两种半径均访问缺失的隐式表，见 313006、313007、313008。313011 发布 443 项、登录节点 387 项和静态检查通过。

## 第 9x 阶段

- 上阶段 `87a0664`。允许球内独立无状态点生成和移除时导出，支持独立模型显式 transitionWrite 采样及写回。盒内 x=0 的续跑警告仅适用于盒内。
- 313019 对照带单处保护的球内 C++。16 次导入和 4 组双向续跑通过，逐项检查原版第 5 步移除后的 XYZ 行数错误。313020 的 MPI 控制通过，313021 发布 445 项、登录节点 389 项及静态检查通过。

## 第 9y 阶段

- 上阶段 `6d494d7`。源码 `c9e0fa7` 的串行与 Open MPI 版分别在 `target/pbs/313022.bcm11`、`target/pbs/313023.bcm11`。解包后验证四组示例，新增多类型状态切换和变数量样例的报告、导出、重启与直接迁移，外部校验和、内部文件、源码清单均已核验。
- `rust/COMPATIBILITY.md` 汇总当前已验证范围、原始程序偏差和切换前检查。原有构建和安装目标保持不变。

## 第 9z 阶段

- 上阶段 `dbfd664`。模板和反应均验证全局状态号、位点标签和伙伴索引。即使同一类型两个状态成键，也按输入中首个反应物记录解离抽样顺序。
- 313027 有 12 组短对照，包括 7 组有状态点对。120 次 C++ 导入和 36 组 C++ 双向续跑均通过。313028 真实 MPI、新增的 4 进程直接读入和局部接触模式通过。313029 发布 447 项、登录节点 391 项和静态检查通过。

## 第 9aa 阶段

- 上阶段 `836fadf`。沿用 v4 到 v13 的叠加规则，要求相同反应表达式和位点标签，保留未修改产物的速率、键和旧存活信息。
- 313030 六组标记点对与原版 C++ 续跑一致，比较 54 个随机状态、时间序列与 12 组 C++ 回读。313031 发布 448 项、登录节点 392 项和静态检查通过。

## 第 9ab 阶段

- 上阶段 `185090c`。固定数量点对的解离可改变端点状态。保留状态反应标签、独立速率和声明顺序，校验双向引用和概率。C++ 交换要求先声明点对再声明状态变化，耦合移除尚未支持。
- 313056 的 25 组短对照含 13 组耦合控制，250 次导入和 75 双向续跑通过。313054 的 MPI 模式与续跑通过。313055 发布 450 项、登录节点 394 项和静态检查通过。

## 第 9ad 阶段

- 上阶段 `2e4709f`。9ac 无标签刚体在盒内与球内续跑，313089 的 27 组双向对照及 313091 发布 453 项通过。313090 已通过刚体 MPI 续跑，但旧的负例仍要求拒绝独立刚体，现改为拒绝带连接的刚体。
- 9ad 的 313136 全部 32 组、320 次导入及 96 对 C++ 续跑通过，313137 MPI（含独立刚体与标签的四进程续跑和拒绝连接）通过，313138 发布 455 项、登录节点 399 项及静态检查通过。313141 主清单 23/23，313142 其他清单 66/68，保留两项无法唯一确定的输入。
- 核对 313138 清单发现顶层忽略规则漏掉 8 个必需 XYZ 参考文件。已补入，新增按提交归档验证及跨作业核验。包内增加多位点刚体标签示例。

## 第 9ae 阶段

- 上阶段 `3f3c2eb`。313144 从提交归档跑完全部 455 项，313145、313146 分别生成含 5 个示例的串行包和 MPI 包。313148 的 evidence.pbs 复验这三个作业及 313137、313136、313141、313142，源码和清单匹配，两份输入仍标记 blocked。
- `qsub -v SERIAL_PACKAGE=313145.bcm11 rust/pbs/continuation.pbs` 作业 313147。23 份原始输入，种子 1/17/123/4096，各 200 次更新，在 97 断开。91 组通过，二维点对种子 1 在连续段出现加权概率越界。该提交的包仅用于复现，暂不切换生产程序。

## 第 9af 阶段

- 上阶段 `3f3c2eb`，原发布包的第 95 步越界已由 313149 与 313152 定位到粒子 584 和 1298。313157 修复后与 C++ 的 200 步轨迹、计数和 20 个随机流一致，94 步续跑一致。仍严格校验已存的生存记录、三维和组装路径。新增单元测试和发布全规模回归。
- 登录节点 400 项及静态检查通过，313154 的 32 项、313155 主清单和 313156 其他清单已通过。

## 第 9ag 阶段

- 上阶段 `24e472b`。313160 干净归档发布测试 457 项、313161 和 313162 两种归档、313153 至 313156 对照与清单、313165 汇总验证通过。313164 的 23 个输入四种种子共 92 项在第 97 步续跑到 200 完全一致。
- 313163 在原版第 95 步保存了已成键的 584 和 1298 的负生存记录，旧读取器只通过第 90 步。313166 核对连接与权重后仅丢弃已消耗记录，90、95、100 三次导入到 200 的末坐标与随机流一致。401 项调试测试和静态检查通过。

## 第 9ah 阶段

- 上阶段 `a8df26e`。313172 从提交源码通过 458 项，313173、313174 归档和 313175 的 92 项长续跑通过。313176 汇总时反斜线多写导致 diff 失败。已修正 evidence.pbs，313182 已核验该提交的两包、发布测试、313168 至 313171、313175 和 313166 共九项。
- 新命令 `nerdss-data xyz-pdb --model INPUT --step ITER TRAJECTORY` 按四字符标签还原位点，留空不可推断的连接分组。313180 的 23 个末帧原子数正确，7 个有同期 PDB 的样本除分组字段外逐字节一致。登录节点 404 项调试测试、静态检查通过。

## 第 9ai 阶段

- 上阶段 `d89c575`。313187 发布 461 项，313188 / 313189 串行及 MPI 包，313190 的 92 组长续跑、313180 / 313183 至 313186 和 313191 汇总全部通过。其他 68 个输入仍有两个资料缺失或不一致。
- 313192 Rust 原始全程和 30,000 步断点续跑的全部 30,001 行采样、末坐标和检查点相同。313192、313193 的两种原版 C++ 均在 133 步崩溃。313197 确认槽 341 已删除而下标仍用于访问组。313196、313198 仅在私有 C++ 对照中跳过空槽，首次 500 步计数一致。313198 从包开始的完整流程成功。

## 第 9aj 阶段

- 上阶段 `a657d78`。313201 的 35 组、350 次导入及 105 对续跑通过。313200 多类型 MPI、四进程驻留及检查点通过。313202 全 23 份、313203 其他 66/68、313204 捕获当步导入通过。登录节点 406 项及静态检查通过。

## 第 9ak 阶段

- 上阶段 `6b88fd6`。新增同时含平面和体相的 3 份控制。313206 提供原始混合快照；313209 共 38 组短对照、380 次导入和 114 对 C++ 续跑通过。313208 已验证混合模型 rank 输出。登录节点 407 项、格式、Clippy、文档及脚本检查通过。

## 第 9al 阶段

- 已验证求解器 `2c5403a6df37f002ed8d620d03c7577d8ee16f1f`。本阶段只增加升级检查和文档、报告。见[验证报告](reports/2c5403a6df37/README.md)，列出两个包的校验和、逐例结果、已知限制和复现流程。日志和二进制仍在本地 target/pbs/JOB_ID.bcm11。不要把 target 当作唯一记录。
- 313208 MPI、313209 检查点对照 38/38、313210 主清单 23/23、313211 额外清单 66/68（另两项按预期拒绝）、313212 平面 200 步与捕获前后导入通过。313213 从干净快照通过全部 464 项发布测试。313214 串行包、313215 MPI 包和 313218 汇总校验均通过。
- 313216 在 4 个种子下 92 次续跑通过。313219 使用新版直接读入 d89c575 的第 97 步检查点（313190），续至 200 步的计数、末帧和原生检查点与两版输出逐字节一致。313217 原始生成移除样例完成 59,999 步，中途 30,000 步重启后 30,001 条采样一致。原版 C++ 在第 133 步崩溃，只有私有空槽修补版做了 500 步对照。
- 本次作业全部完成。未发布、未切换默认程序。现有 CI、旧 PBS 日志选项及未跟踪的 rust/pbs/README.md 和 check_output.sh 保持原状。

## 第 9am 阶段

- 上一版求解器 `2c5403a`，验证报告提交 `8b13e03`。移除按输入反应行数选择模型的分支。完整性约束保留在相应规则校验中。允许在不改变两组内部顺序的情况下交错声明。407 项原有快速测试、5 项新增测试、格式、Clippy、rustdoc 和脚本检查通过。
- 313473 额外输入通过 66/68，另两项如期拒绝。313474 的 38 个对照与 313476 的 200 步平面复核通过。313475 缺少 SOURCE_JOB 参数，在运行前失败，已由 313476 替代。

## 第 9an 阶段

- 求解器 `581e1d1`。313471 MPI、313472 主清单 23/23、313473 额外清单 66/68、313474 检查点 38/38、313476 平面复核、313477 发布测试 469 项、313478 和 313479 打包、313480 长路径 92/92、313481 汇总、313482 从 2c5403a 升级 92/92，全部通过。313475 的参数错误已由 313476 替代。
- 仅修改独立的 nerdss-data 工具、验证和文档。17 项 reader 测试通过。8 列比较使用了既有脚本和模拟输出，详情见 TESTING.md。原始 108 粒子完整时长测试在 PBS 313483 运行。

## 第 9ao 阶段

- [验收报告](reports/01f1bfa170a1/README.md) 可离线复查。求解器 `581e1d1`，读取工具和最终打包源码 `01f1bfa170a1298fce0f91fd999b197da98ab822`。313488 从 Git 归档通过 473 项发布测试。313491 MPI 和 313492 主清单 23/23 再次通过。313482 从上一版求解器恢复全部 92 项。
- 313483 用原始双状态输入完成 19,999,999 步，10,000,000 步分段，40,001 行数据与最终原生快照、坐标一致。9 个指定时点通过理论范围检查，前 100,000 步共 201 行数据与未修改 C++ 比对通过。仅一个种子。
- 313489、313490 的首轮包通过运行测试。313493、313494 去掉 MPI 绝对路径后仍存在哈希差异。改为在独立临时副本中统一 Cargo 工作区。313495 和 313496 的 MPI 归档逐字节相同。使用 `target/pbs/313497.bcm11` 串行包或 `target/pbs/313495.bcm11` MPI 包，两个包的求解器与读取工具相同。运行 `bash rust/reports/01f1bfa170a1/verify.sh`，同一集群可加 `--local`，均已通过。未发布、未切换默认程序、未改原始输入和 C++。
- qstat 中没有遗留的本项目任务。原有工作区 CI 与 PBS 日志修改和两个未跟踪文件保持原状。

## 第 9ap 阶段

- [单规则隐式面报告](reports/9810d7386ec1/README.md)。求解器 `10a507d`，归档 `9810d73`。导入及导出只支持一个共享隐式面、一种固定数量的自由粒子和一个可逆规则。验证模板、几何、表面容量、状态、接触记录和事件计数。v8 球面杆旧快照缺少载体坐标，继续使用原生恢复。v22 球面杆可写回。
- 313500 最初的 100 次导入通过。313502 的 30 组写回互比均通过，但额外比较 C++ 从自己检查点恢复和连续执行时，全部 RNG 不同。盒内 free 首次恢复时载体再次移动，cycle 第 7 步已有计数差异。313503 扩展到 200 次导入和 60 组写回。313505 和最终源码复跑 313514 在 20 个控制中通过 200 次 Rust 导入，C++ 分别读取原始、转换和 Rust 从头模拟写出的文件，60 组三方续跑轨迹、计数、末帧和随机数一致。仍有全部 60 组 C++ 自身重启偏差。
- 313504 四 rank 复制和两 rank 本地运动通过，313507 提交归档 475 项发布测试通过，快速测试 418 项通过。313508、313509 用原始输入和种子 123、1、2，各完成 499,999 步盒内及 999,999 步球内。所有 45,006 个采样点守恒，种子 123 在 50% 原生分段一致，全部种子在 90% 用 Rust 写回的串行格式恢复，剩余计数、末帧和 RNG 一致。
- 313510、313511 对照相同种子的 C++ 前 5,000 步，另有 60 次从 C++ 恢复。计数、终点和 RNG 一致。球内种子 2 的 4,000 和 4,500 步有两个坐标分量相差 0.000001 nm。三种子结果只验证重启和守恒。
- 本地串行归档 313513 和 MPI 归档 313512 均含 `example/implicit`。已运行 `bash rust/reports/9810d7386ec1/verify.sh` 和同一命令加 `--local`。未发布、未改原程序及默认入口。原 CI、59 个 PBS 文件的日志修改与原两个未跟踪文件保持原状。

## 第 9aq 阶段

- [阶段验证报告](reports/cb130a4ac782/README.md)。求解器 `cac6f4e`，打包及说明 `cb130a4`。一个固定种类、两处不同位点、一个无条件可逆反应、反射盒。只覆盖单体与单键二聚体，要求历史上也没有更大组装事件。恢复互为伙伴的键、抽样顺序、自由位点次序、组件几何和迁移率、消耗及保留的接触记录。取消计数在文件和事件输出中位置不同，有专门回归测试。
- 313516 的 80 次导入均通过。313517 和 313519 另在 24 个保存点用 C++ 读取原始、立即重写和独立 Rust 模拟写出的检查点，轨迹、计数、末帧和 RNG 一致。包含两种千粒子输入。313520 用新共享反应解析器重复上一阶段 200 次导入和 60 组三方比较并通过，原 C++ 自身恢复偏差仍在。
- 快速测试 421 项、格式、Clippy、API 文档和 PBS 脚本检查通过。313518 MPI 通过四 rank 复制和两 rank 本地接触模式。313521 发布测试 478 项，313522 的 23 个主模型各 10 步通过。313526 的 68 个补充输入中 66 个运行，另两个预期拒绝。313524 串行包和 313525 MPI 包均含 `example/assembly`，可离线解压检查。没有发布或替换原默认入口。
- 313528 的 92 个 200 步分段试验通过。313529 读取 313480（旧求解器 `581e1d1`）的 92 个第 97 步快照，续跑至 200 步的检查点、坐标与计数一致。执行 `bash rust/reports/cb130a4ac782/verify.sh` 检查保留结果，加 `--local` 校验集群文件。原有 CI 和 PBS 日志改动及两个未跟踪文件未纳入提交。

## 第 9as 阶段

- 9ar 的 `8ba42fc05fab` 扩展单类型、固定粒子数、单可逆规则的盒内链和环读写，识别结合顺序、闭环、20 档事件计数及 excludeVolumeBound。313531 在 C++ 原版下做 50 个三粒子试验，6 个形成环。两份 seed 7 初态有重叠，Rust 仍拒绝，改用 C++ 第 1 步存档。313545 通过 480 次导入、48 组三方读取。313548 复查隐式面 200 次导入及 60 组三方对照。313556 全量比较发现 seed 123 在两个模型中各有 2 个二聚体间相遇权重偏差，最大 0.001424。保留 [诊断报告](reports/8ba42fc05fab/README.md)。
- 9as 的 `b42a5d7a2e1c` 识别两端之一或同时由单体变为二聚体时的旧扩散率。313567 在原版 C++ 的 2 种千粒子模型、3 个种子、第 97 和 200 步比较 24,976 条相遇记录，最大权重绝对误差 1.36e-13，原限值 1e-12。第 97、194、200 步共 18 次导入的末帧和 RNG 完全一致。313563 复跑 480 次导入和 48 组三方验证均通过。
- 快速测试 425 项，313559 发布测试 482 项，Clippy、文档、格式与脚本检查通过。313562 覆盖 MPI 复制和本地接触。313564 对 23 个主模型各跑 10 步，313565 的 68 个补充输入中 66 个执行，另两个按预期拒绝。313560 串行包、313561 MPI 包均含 8 个示例，新增 example/chain，可读回第 5 步环。原 C++ 入口保留，未发布。
- 313566 的 92 次续跑与本版整跑一致。与 313528 的旧版相比 6 份末态摘要变化，第 97 和 200 步只变动了 18 处相遇权重及校验和。旧存档缺失的历史不能普遍反推。313568 限定两个版本和具体端点逐项检查，92 份旧快照续跑后均与新版整跑逐字节一致。313569 验证 276 次分段合并及 253,028 个 PDB 原子。执行 `bash rust/reports/b42a5d7a2e1c/verify.sh --local` 验证原始结果与归档，离开集群时去掉 --local。详见 [报告](reports/b42a5d7a2e1c/README.md)。原有 CI 和 PBS 日志改动及两个未跟踪文件未纳入提交。

## 第 9at 阶段

- 求解器 `96f29ffdd333`，见 [报告](reports/96f29ffdd333/README.md)。313572 用原始 C++ 和旧版 Rust 跑 homoTrimer、hexamer 各 3 个种子，每隔 100 步对照，最初 38/60 个 RNG 一致。313574 确定 seed 1 的第 295 步开环不应立即抽闭环随机数，313575 定位 hexamer seed 17 初始同名位点重叠。Rust 对 hexamer 用 --serial-neighbors 复现随机初始放置，对外给坐标保持原策略。313576 遇到第 294 步 C++ 两个结合列表顺序不同，现按逐位点记录恢复并校验伙伴清单。313578 达到 57/60。
- 313577 和 313579 找到 homoTrimer seed 123 第 767 步下壁附近的结合。现在对盒内单类型固定数量、单规则双位点模型整体反射结合双方。313580 和 313590 的 60/60 个抽样帧、RNG、事件计数一致，65,611 个保留接触的权重差最大 1.36e-13。两种邻居模式分别从 C++ 第 700 步恢复至 800 的 313591 通过。313595 用串行包逐帧比较 1,203 帧，480 份 RNG 和两个计数表一致。第 674 步粒子 958 的一个 y 值相差 0.000001 nm。最大实测组分仅 3 个粒子。
- 快速测试 429 项，313583 发布测试 486 项，格式、Clippy、文档及脚本检查通过。313584 串行包、313585 MPI 包，313586 MPI，313587 的 480 次导入和 48 组三方重载，313588 的 23 个主模型各 10 步通过。313589 的 68 个补充输入中 66 个执行，另 2 个按预期拒绝。313592 的 92 份末态与 313566 逐字节一致，313593 的 92 次升级、313594 的数据读取与合并通过。`bash rust/reports/96f29ffdd333/verify.sh --local` 校验通过，离开集群时去掉 --local。qstat 已确认本次 PBS 作业全部结束。原有 CI 和 PBS 日志改动及两个未跟踪文件保留。

## 第 9au 阶段

- 路线已按 Serial → Rayon → MPI + Rayon 更新到 PLAN.md。用 de5ba2f 修正链两端连续结合、共享粒子解离、结合前相遇历史和外部位点检查，862475a 改善接触处剩余概率精度。保留 v5 格式。见 [P0 报告](reports/862475ae9e0a/README.md)。
- 313596 的原始 C++ 与上版 Rust 只有 70/600 帧 RNG 一致，313604 定位外部位点冲突。313627 与 313640 得到 600/600 帧坐标、计数、RNG 一致，最大组分 6，组间合并 78 次，分离 275 次。313629 三路续跑的 600 份末态逐字节一致。42,856 条保留相遇中有 79 条权重与 C++ 的绝对差超过 1e-12，最大 1.021e-10。313623 和 313628 用 70 位十进制复算同输入，修正后最大单步误差从 4.404e-12 降至 5.254e-16 以内。
- 快速 432 项，313630 发布 489 项。313631 与 313636 打包，313632 MPI，313633 空缓存串行离线构建，313634 千粒子抽样 60/60，313635 重载，313637 主清单，313638 补充清单，313639 续跑，313641 从 313592 升级 92 份旧存档，313642 下游检查均通过。执行 bash rust/reports/862475ae9e0a/verify.sh --local 校验原始结果，离线时去掉 --local。

## P1 可选线程池接入

独立 rust/rayon 工作区保存 Rayon 1.12 的锁文件。根工作区和 MPI 仍单独离线构建。线程数通过 RAYON_NUM_THREADS 设定，默认 1，线程池不参与模型指纹。调度接口只接收划分好的任务。当前阶段只完成接口接入，数值计算仍走串行。离线 cargo check、线程池单元测试和 Clippy 通过。用 qsub rust/pbs/rayon.pbs 和 qsub rust/pbs/serial_offline.pbs 复测提交版本。

P1 提交 502460f 的 313645 使用 1、2、4 个线程在 25 个模型上完成 75 次整跑与分段目录对比，313646 空缓存串行构建通过。

## P2 共享空间搜索和独立运动

串行流式网格和只读并行网格共享 probe，按插入顺序扫描前序点，合并按分片顺序。MPI halo 查询使用同一入口。独立粒子预先按原序抽样，再并行做平移旋转，固定组和反应决策仍按序处理。副本式 MPI 的运动使用相同入口。新增倒序调度和空分片测试。使用 rust/pbs/rayon.pbs 复查实际多线程目录和跨模式恢复。

P2 提交 4a7425c 的快速测试 434 项，313647 的 75 份摘要与 313645 一致，313649 空缓存构建，313651 MPI 主清单，313652 千粒子对照通过。

## P3 和 P4 运行记录

313653 编译计时工具，313654 申请单节点 64 核，依赖 313647 通过后运行。检查 qstat -u fengs 和 target/pbs/313654.bcm11/job.log。先通过跨线程存档与目录校验后才计时，不能在登录节点执行。命令和指标定义见 TESTING.md。

313648 发布验证 491 项通过，313650 MPI 回归通过。313654 仍由调度器等待可用资源。

## P5 MPI 本地运动

副本、局部和驻留 MPI 共用按原序抽样和只对本进程粒子应用的运动代码。驻留模式按成员在本地数组的位置存放提议，重用槽位时仍按全局槽位顺序抽样。无池时直接执行。固定组留在原顺序。22 项分布式测试通过，包含倒序执行时的跨区、空进程和固定组。验证入口为 mpi.pbs 和 suite.pbs。仍存在集中的决策与汇总。

P5 提交 e5c1c20 复测，313655 MPI，313656 主清单，313657 发布 491 项，313658 空缓存构建和 313659 Rayon 均通过。313659 与 313647 和 313645 的 75 条输出摘要相同。

## P6 混合计算

独立 rust/hybrid 工作区复用 MPI 传输和 Rayon 私有线程池。先用 MPI_Init_thread 检查 MPI_THREAD_FUNNELED，再创建线程池。只有初始化线程调用 MPI。313660 的 1×4、2×2、4×1 共 21 组跨配置续跑以及 7 次返回纯 MPI 均通过。313662 在两个节点各 1 进程、每进程 2 线程，通过 3 组对照。313664 固定 4 个 CPU，三种配置各跑 3 次，输出一致。原有 MPI 使用 MPI_Init。两节点测试中 Open MPI 报告进程未绑定或可用核心全部分配，不作为绑定性能证据。

## 并行版本打包和恢复

- 8c93822 的串行包、MPI 包、含锁定依赖的离线源码包分别由 313665、313666、313667 构建。源码包位置为 target/pbs/313667.bcm11/nerdss-parallel-8c938223ce1d.tar.gz，在新空 Cargo home 下重建四种入口并比对输出。313668 和 313670 的 92 份续跑及旧版升级、313669 的 600 帧链增长、313671 的读取和合并均通过。验证命令为 bash rust/reports/8c938223ce1d/verify.sh --local，离开集群时去掉 --local。
- 313661 在 65,536 粒子上测至 16 核，313673 复核全部文件摘要。16 线程空间查询相对串行 3.44 倍，独立运动 0.89 倍。速度结论只适用于该工作负载和节点。默认仍用串行。已归档 threads16 数据。
- 313663 的 32 核测试和 313675 校验通过，已归档 threads32。该节点 32 线程的空间搜索为串行 4.37 倍，运动 0.70 倍。两种模型跨线程恢复、末态和接触顺序、距离位模式均通过。
- 2026-12-17，zeke 有两份其他作业因反复启动失败被系统挂起，未改动。314259 在 kevlishvili 成功验证 32 核结果，随后 qmove 将 313654 移至该队列，保留依赖。313654 在 gpu014 使用 64 个 CPU，313674 复核全部原始文件，均 exit=0。threads64 数据已归档。空间查询串行 227.764 ms，32 线程 36.910 ms，64 线程 34.319 ms。运动 64 线程 67.242 ms，串行 57.475 ms。P3、P4 在这些输入上完成。三个节点型号不同，比较时使用各自串行基线。

## P0 多类型双位点重启和轨迹验证

2026-12-17 在 kevlishvili 队列运行，仅用 CPU。按 [复现步骤](TESTING.md#typed-two-site-restarts) 重新提交。下列编号的完整后缀均为 .bcm11，主日志在 target/pbs/<作业号>.bcm11/job.log。恢复前先读最后一行和对应结果表。

- b88b75f 加入多模板、多产物的 C++ 双向存档，保留按产物排序的解离抽样列表、矩阵、寿命和计时。69a2465 将原先拒绝 hetTrimer 的 CLI 测试改为真实导出和解离续跑，保留对条件规则的拒绝。旧测试所在的 314280 已由 314281 全部 494 项通过的结果取代。原生存档版本未变。
- 314273 生成原始数据。314264 的 300 粒子组未选择串行邻居，314270 对照开启该选项后通过。314275 加入转移统计，100 个导入和 30 组三路原版续跑通过。314277 的单类型 480 次导入、48 组三路续跑通过。314278 的单规则隐式面 200 次导入和 60 组三路续跑通过，原版自身连续与断点运行的随机数差别仍见 TESTING.md。314279 的 600 帧与旧归档完全一致，保留原有 79 帧权重差异。
- 314289 首轮长轨迹 60 帧中 6 帧吻合，59 份可读。314292 定位第 60 步上壁结合，89bb55f 修复多类型共同反射、串行初始排斥与解离后微小接触误差。314298 通过 60 次导入，42 帧吻合。314306、314307、314308 定位三个种子在第 444、310、571 步的整步回滚。c371d2b 检查直接连接仍无改善。314319 的独立诊断显示接触的是原来同一条链的两个自由端。9b2425a 在同一复合体发生拆分、两边冻结且计时吻合时才允许端点间微小误差。
- 最终求解器 9b2425a。314330 经原版 C++ 做 100 次导入与 30 组三路恢复。314329 在 999 和 300 粒子、种子 1、17、123 各走 1,000 步。60 份可导入，随机数、计数和转移表 60/60 一致。XYZ 文本 57/60 一致，差异是 999 粒子种子 17 的第 400、600、900 步。六个末帧与原版一致，六次从第 500 步原生续跑均与各自连续运行的末态逐字节一致。314337–314342 逐步核对包含初始帧的 6,006 帧，计数一致。11,702,691 行 XYZ 中 371 行差异，最大欧氏距离差约 1.4143e-6 nm。此结果限于 --serial-neighbors 对照模式和这些输入。
- 314334 空 Cargo home 离线构建，314332 的 25 个 Rayon 用例，314333 的 21 次混合续跑、7 次返回纯 MPI 均通过。314335 用三个新输入对照串行、两种 Rayon 线程数、4 秩 MPI、2 秩各 2 线程及回到串行的完整输出。前一版 c371d2b 的独立 MPI 全套回归为 314316。旧的 1–64 核报告再次通过 --local 校验。
- 314331 从 9b2425a 的 git archive 离线运行完整 release 测试，496 项全部通过（含本地跳过的 57 项）。登录节点通过 439 项快速测试、格式、Clippy、rustdoc、PBS 脚本语法、日志检查和 README 的 C+B 续跑示例。下次登录先执行下面的核验。去掉 --local 可在没有原始 PBS 工作目录时复核提交内的表格和摘要。

```bash
git status --short --branch
git log -8 --oneline
qstat -u fengs
bash rust/reports/9b2425ae5ec2/verify.sh --local
bash rust/reports/8c938223ce1d/verify.sh --local
```

## P0 条件反应与结合前的接触历史

- 43bc84b 支持同一产物的多行结合速率、正反向反应中的附加位点条件，区分未指定、空闲与占用。适用于盒内、固定数量、每种粒子两个无状态位点、每个反应位点只有一个配对位点的可逆组装。同一产物的解离速率和成环因子各需一致。原生格式和原 MPI 入口不变，旧文件已丢失的接触记录无法补回。
- conditional-join 用例中，A 第一步与 B 结合，A+C 之前的接触按空闲速率 1 计算，第二步速率变为 1e7。修复前会提前结合并成环。现在从坐标、原版检查点、原生检查点及转换后的文本恢复，第二步都只有一条键，坐标与 GSL 文件同原版一致。
- kevlishvili 队列 314431 生成 16 个对照。314432 通过 160 次导入和 48 组三路 C++ 续跑，含 6 个条件反应输入的 60 次导入和 18 组续跑。314433 在 9 条千步轨迹中验证 90 次导入，全部通过，9 次第 500 步原生续跑末态逐字节一致。90 个采样点的随机数、计数及转移表一致，XYZ 文本 87 个一致，3 处分歧与 9b2425a 原有结果相同。
- 314442–314444 对条件反应 300 粒子、种子 1、17、123 逐步对照，3,003 帧计数及末态随机数一致。2,702,700 行坐标中 3 行差约 1e-6 nm。使用 --serial-neighbors 对照，默认邻居搜索未改。314440 的 6 个输入各通过 5 种模式以及从混合模式回到串行的续跑。
- 314434 从提交归档运行全部 498 项 release 测试通过。314435 空 Cargo home 离线串行构建，314436 的 25 组 Rayon，314437 的 21 组混合和 7 组回到 MPI 均通过。314438 单规则隐式面 200 次导入和 60 组三路续跑通过，保留原版自身连续和续跑随机数不同的 60 组记录。314439 单类型 480 次导入和 48 组三路续跑通过。此前高反应速率的 79 帧权重差异仍未解决。
- 314431–314433 在提交前启动，日志中的 HEAD 为 4e5b332。已用 63 份源码摘要对照两项 Rust 作业、并行构建和 43bc84b 归档。[报告及复核说明](reports/43bc84b50f71/README.md) 已保存。登录节点 441 项快速测试、格式、Clippy、rustdoc、PBS 脚本检查及 README 条件续跑示例通过。没有原始 PBS 工作目录时去掉 --local。

```bash
git status --short --branch
git log -4 --oneline
qstat -u fengs
bash rust/reports/43bc84b50f71/verify.sh --local
cargo test --locked --offline -j1 --test coupled assembly::conditional_restart -- --test-threads=1
```

## P0 同位点竞争与跨模式续跑

- fda8357 支持双位点组装的多个候选伙伴。原版模板中的伙伴编号按数值排序，产物编号按声明顺序保存。读档分别验证两张表，再核对占用物种、产物编号、伙伴位点、反向键和每个产物的抽样列表。限定盒内、固定数量、每种粒子两个无状态位点、一个产物两端的类型或位点不同。没有改变原生存档版本、默认邻居搜索或 MPI 入口。
- kevlishvili 队列 314811 用原版 311340 生成 20 个输入的对照。314812 的 200 次短程导入和 60 组三路 C++ 续跑通过。314813 的 120 次长轨迹导入通过，但新增的 30 个采样点有 14 个随机数状态不同。314822 种子 1 一致，314823 种子 17 第 217 步出现外部位点重叠，314824 种子 123 第 410 步发生竞争失败后位移重试，计数在第 412 步分歧。保留两项 exit=1 记录。初版完整测试 314814 通过 499 项，314815–314821 的离线、并行和旧存档对照均已结束。
- 724e084 修复多类型外部重叠检查，并让本步竞争失败的粒子在重抽位移时继续检查刚被占用的位点，下一步不保留这一限制。新增两个三粒子回归测试。314842 的 200 次导入和 60 组三路续跑仍通过。314842 和 314843 在修复后、提交前启动，日志 HEAD 为 fda8357，编译用求解器源码与 724e084 相同，仅缺最后新增的单元测试。
- 314843 复测 12 条千步轨迹，120 次导入及 12 次中途原生恢复通过。随机数、计数和转移表 120/120 一致，XYZ 文本 117/120 一致，剩下的三处均为旧版 999 粒子种子 17 的第 400、600、900 步。新增同位点竞争 30 个采样点已全部一致。
- 314853–314855 对 300 粒子、三个种子逐帧验证。3,003 帧的两种计数以及 2,702,700 行打印坐标完全一致，三个末态 GSL 文件均一致。314851 对 10 个输入验证 50 项模式对照。314856 从 314813 的原版文件恢复，种子 17 跑 200→220→300，种子 123 跑 400→420→500。两个窗口的 10 项模式对照及回到串行均通过。
- 314844 从 724e084 归档运行全部 501 项 release 测试通过。314845 空 Cargo home 离线串行构建，314846 的 25 组 Rayon，314847 的 21 组混合和 7 组回到 MPI 均通过。314848 单规则隐式面 200 次导入和 60 组三路续跑通过，保留原版自身断点运行的 60 组随机数差异。314849 单类型 480 次导入和 48 组三路续跑通过。314850 独立 MPI 全套回归通过。314852 高速率 600 帧结果同原归档，仍有 79 帧权重差异。重计算只走 PBS。登录节点通过格式、Clippy、rustdoc、PBS 日志检查、重叠和存档小测试及 README 的续跑示例。
- 复核 [本轮报告](reports/724e084b52be/README.md) 时，没有原始 PBS 目录可以去掉 --local。新提交的作业使用 [测试说明](TESTING.md#competing-two-site-partners) 中的顺序，并替换相应的作业编号。

```bash
git status --short --branch
git log -4 --oneline
qstat -u fengs
bash rust/reports/724e084b52be/verify.sh --local
cargo test --locked --offline -j1 --lib competing_ -- --test-threads=1
cargo test --locked --offline -j1 --test coupled -- assembly::shared_site_rejects assembly::serial_distinct_products --test-threads=1
```

## P0 固定隐式膜二聚体的 C++ 存档交换

- 求解器 a25ef3f，扩展对照脚本 0d2fddd。沿用原生 v10。支持反射盒、固定粒子数、每粒子一个直接吸附位点和一种可溶二聚体产物。覆盖两种杆以及带旁观位点的旋转刚体。校验共享载体、游离容量、双向键、吸附前接触、对称速率、分维度计数和 ff、fp 观测量。C++、原生格式和默认邻居模式均保留。
- 314862 暴露大盒子载体半径舍入、空观测文件和早期续跑超时，314864 首次通过常规矩阵。314872 和 314874 在提交后复查 20 组输入。314875 加入平面结合和缩短的续跑，找到一处坐标末位差，依赖作业 314876 未运行。314877 和 314878 复测 21 组输入，包含前面的 20 组。
- 在原有矩阵之外，314880、314881 使用 312003 的 12 个反应及位点顺序用例，增加 120 次导入、36 次三路续跑和 60 项跨模式检查。合计 330/330 次 Rust 导入的最终 XYZ 和 GSL 与连续原版相同。常规矩阵 99/99 组三种来源的完整 C++ 续跑彼此相同。将原版读取自己的存档与原版连续运行比较，仅 near 第 2 步续跑的末态 GSL 一致。Rust 独立初始化的 two 两个坐标和 soluble 第 2 步独立生成存档续至第 8 步的一个坐标有打印末位差，原始差均低于 5e-9 nm。详见 [差异表](reports/a25ef3f7b344/rounding.tsv)。
- 165 项串行、Rayon 1/4 线程、MPI 4 进程、混合 2×2 检查通过。第 1 步导入，第 8 步交接，第 10 步比较，包含混合回串行。314865 从归档运行 503 项发布测试通过，314866 空 Cargo home 离线构建通过，314867、314868、314871 的 Rayon、混合及 MPI 均通过。314869、314870、314873 在旧矩阵共验证 880 次导入和 168 组三路续跑。
- 本轮 [报告](reports/a25ef3f7b344/README.md) 与 [作业复现步骤](TESTING.md#implicit-dimer-restarts)。314879 三个起点的九次原版续跑均完成，planar 第 1 步从 Rust 独立存档恢复时出现方向偏差，脚本因此返回失败，数据见 [修复前的慢速对照](reports/a25ef3f7b344/slow.tsv)。

```bash
bash rust/reports/a25ef3f7b344/verify.sh --local
cargo test --locked --offline -j1 --test coupled serial_implicit_dimers -- --test-threads=1
```

## P0 平面结合前的旋转精度

- 当前求解器 4e1605f。原版在膜面上逐次平移和旋转绝对位点，旧 Rust 使用相对中心的偏移量。短吸附臂使极小的差异改变了原版程序选择的旋转方向。现仅在 v10 多位点刚体吸附过程中使用绝对坐标，原生格式、球面、杆和较大网络保留原有逻辑。旧版独立生成的平面结合前存档仍可能包含该误差。
- 314882、314883、314885 用临时固定概率的几何诊断程序定位旋转分支，不计入原版验收。诊断目录曾继承指向工作区的 src 符号链接。临时修改已撤销，src、include、EXEs 与 8159fc9 比较无差异。诊断副本已隔离。原版验收始终使用 311340 的同一二进制程序。
- 314886 从 4e1605f 归档通过全部 504 项发布测试。314887 离线构建、314888 Rayon、314889 混合模式和 314892 独立 MPI 均通过。314890、314891、314894 的旧版存档交换回归通过。314895、314898 验证位点顺序及跨模式续跑。314893 对 planar 第 2 步独立生成存档的末态打印坐标发现一处末位差，314896 和 314897 未运行。314900 使用其中已通过的三个起点，9 对输入逐份与 314901 核对一致。验证脚本见 88e85e8。
- 314901 与 314895 合计 33 组、330 次导入，最终 XYZ 和 GSL 均与连续原版一致。314902 和 314898 合计 165 项模式验证通过。原生 v10 可继续读旧存档。同一版本内各模式末态逐字节一致。由 a25ef3f 换到 4e1605f，escape、crowded 和 soluble 的末态原生哈希有变化，打印坐标和随机数文件仍相同。逐位复现应固定求解器版本。
- 314900 用原版二进制完成九次慢速续跑。planar 从第 1 步读取三种存档后，轨迹、末帧、四张表和随机数逐字节一致。合并 99 组常规和 3 组慢速，102 组最终 GSL 和统计表均一致。原版存档与 Rust 转存档的轨迹 102/102 一致，独立生成存档 100/102 一致。两处打印差分别为 soluble 从第 2 步至第 8 步、planar 从第 2 步至第 10 步。另有 two 独立初始化末帧的一处打印差。三处原始差均小于 5e-9 nm。原版自行恢复后，只有 near 第 2 步的最终随机状态与不中断运行相同。
- [本轮归档](reports/4e1605fdfe04/README.md) 附校验脚本。所有本轮 PBS 作业已结束。未改动原有 CI、PBS 日志设置和两个未跟踪文件。

```bash
bash rust/reports/4e1605fdfe04/verify.sh --local
cargo test --locked --offline -j1 --test coupled serial_implicit_dimers -- --test-threads=1
```

## P0 v14 间接结合与轴向伙伴

- 求解器 `823eb50` 支持固定数量、无状态、无转移表的 `fel` 和 `fela` 盒内模型与串行 C++ 双向交换。按模板宽度计算物种编号，保留辅助条件声明顺序、每种产物独立的抽样列表、观测量、环和三个维度的 60 个事件分箱。间接伙伴不额外消耗膜位点。原生格式与默认邻居搜索未改动。
- `kevlishvili` 的 314917、314918 覆盖 47 个模型、470 次导入。所有末帧和 GSL 数据与原版连续运行一致。314929、314930 覆盖串行、Rayon 1/4、MPI 4 和混合 2×2，共 235 项通过，含跨模式恢复和混合模式回到串行。
- 141 组三路原版续跑中，Rust 转存的轨迹与原版存档续跑全部一致，Rust 独立生成的有 125 组逐字节一致，另 16 组有六位小数打印差异。三个来源的随机数和四张表一致。原版读取自己的存档，仅 8 组的最终随机状态与连续原版相同。314915、314916 初查发现的差异已按样例、步、行和坐标逐项限制，详见[原始值](reports/823eb50c694f/rounding.tsv)。
- 314931 逐帧检查发现 `carry` 从第 2–5 步恢复时，第 8 步首个 `f` 的第 3 个位点 y 值差异小于 3.45e-10 nm。314932 检查三种 Rust 路径各 2,585 帧和 2,115 个后续随机状态，并核对三种原版续跑各 1,034 个中间或末步 GSL 文件。仅允许该位点 4e-10 nm 内的已知舍入差异，Rust 各路径之间逐字节一致。
- 314919 发布测试 506 项通过。314920 离线构建、314921 Rayon、314922 混合、314925 独立 MPI 以及 314923、314924、314926–314928 的旧版存档回归通过。本轮 PBS 作业均结束，原有 CI、PBS 日志改动及两个未跟踪文件保留。[报告](reports/823eb50c694f/README.md) 和 [复现步骤](TESTING.md#indirect-and-axial-restarts) 已归档。

```bash
bash rust/reports/823eb50c694f/verify.sh --local
cargo test --locked --offline -j1 --test coupled serial_network -- --test-threads=1
python3 -B rust/pbs/test_compare_network_xyz.py
```

## P0 三类型条件适配器

- 本地提交 `09c49ae` 在现有 v14 框架中支持 `ap2cla` 固定数量、无状态、单锚点的盒内模型。保留 3 个受膜位点控制的目标、6 种共享 `leg` 观测量的结合产物和不参与结合的中心位点。原版即使关闭统计也写出 `transitionMatrixSize = 50`，此前 Rust 丢弃该值并填入默认 500。现在保留声明值，关闭统计时只写时间和表头，超出 C++ 整数范围的值在创建目录前被拒绝。原生 v14 格式、默认邻居搜索和抽样规则未变。
- 新增 8 组原版样本和 3 项 Rust 测试，覆盖三条结合臂、未吸附时不结合、吸附后结合与释放、对称和非对称位点、错误条件与顺序、采样列表和统计宽度。`arm1held_2` 在第 1 步吸附，第 2 步连接，此时 `ap2Mem=1`、`leg=0`。`arm1break_2` 在第 3 步释放。
- 初查 314936，正式作业 314939。在 `kevlishvili` 对照 312097 的 37 个模型，370 次导入通过。原版直接导入、原生恢复与串行再导入各核对 2,035 帧和 1,665 个后续随机状态，全部与连续原版一致。111 组三路原版续跑的轨迹、末帧、随机数和 5 张表完全一致。原版读取自己的存档，仅 far 第 2 步及 join13 第 1、2 步复现连续运行的最终 GSL。
- 314940 发布测试 509 项，314941 纯串行离线构建、314942 Rayon、314943 混合、314946 MPI 均通过。314944、314945、314947–314951 为旧版存档回归。314952 验证 37 个模型在串行、Rayon 1/4、MPI 4 和混合 2×2 间恢复，共 185 项。原版 C++、既有 60 份 CI 与 PBS 改动、两个未跟踪文件均保留。见[完整报告](reports/09c49ae179c4/README.md) 和[测试步骤](TESTING.md#conditional-adapter-restarts)。

```bash
bash rust/reports/09c49ae179c4/verify.sh --local
cargo test --locked --offline -j1 --test coupled serial_network -- --test-threads=1
```

## P0 五类型网络存档交换

- `ccdd768` 已将[隔离试验](reports/09c49ae179c4/README.md#five-type-experiment)的修复合入共享求解器。支持固定数量、无状态、盒内的 `parmscross`，含 17 个产物、两类直接膜锚点和 `clat` 转移统计。`tt` 默认行的解离速率保留 1.0，实际抽样继续使用首行的 1.0002653992808688。原生 v14 格式、MPI 入口与默认搜索顺序保持不变。增加错误速率、矩阵、寿命、时钟、产物和不兼容拓扑测试。
- 在 `kevlishvili` 上用 311340 和 312107 的原版作对照。315277 定位舍入差异，315279 正式验证 35 个模型的 350 次导入。直接导入、原生恢复和串行再导入各核对 1,925 帧和 1,575 个后续 GSL 状态，全部一致。105 组三路 C++ 回读的随机数和统计表一致。4 个从头运行的模型和 9 组独立生成后回读的轨迹存在末位舍入差异，原始坐标差小于 6.76×10⁻⁸ nm。原版读取自己的存档时，只有 10/105 组复现连续运行的最终 GSL。精确续跑使用 `restart.rsdat`。
- 315293 完成串行、Rayon 1/4 线程、MPI 4 进程、混合 2×2 共 175 项恢复检查。分段输出一致，最终原生存档与不分段运行逐字节一致。315294 和 315296 使用 315277 的同源二进制，完成 6 次百步运行和 18 次续跑，覆盖 292 个显式粒子的两个种子。共核对 1,524 帧，打印坐标均相同。
- 315281 发布测试 512 项通过。315282 纯串行离线构建、315283 Rayon、315284 混合、315287 MPI 均通过。315280、315285–315286、315288–315292 为旧版回归。见[结果与校验清单](reports/ccdd768ba5fc/README.md)和[复现实验步骤](TESTING.md#five-type-serial-restarts)。保留已有 CI 和 PBS 日志改动。下列本机核验需要保留的 PBS 目录，移到其他机器时省略 `--local`。

```bash
bash rust/reports/ccdd768ba5fc/verify.sh --local
python3 -B rust/pbs/test_five_type.py
cargo test --locked --offline -j1 --test coupled serial_cross -- --test-threads=1
```

## P0 六位点薄盒侧向锚点

- `093438f` 已支持一个隐式载体类型和一种固定数量的六位点粒子。原版反应先写膜载体，Rust 内部先放可溶粒子。交换时只调整该反应的端点顺序。保留 v14、默认搜索、运动和重叠检查。4 组可离线运行的小样本覆盖结合、解离、吸附及吸附后运动，另有 7 种损坏存档测试。
- 在 `kevlishvili` 上对照 311340 和 312084。初查 315376 找到测试脚本对空观测量文件的错误假设，原版从头运行创建空文件，回读时省略。315380 重新验证 19 组双粒子模型的 190 次导入，直接导入、原生恢复及串行再导入各检查 1,045 帧和 855 个后续 GSL 状态。57 组三路原版回读均一致，只有 5 组原版自身回读复现连续运行的最终 GSL。精确续跑使用 `restart.rsdat`。
- 315377 在选择运动前补入粒子对，改变了抽样顺序。315379 改在运动选择后、重叠检查前补入。四组 200 粒子模型第 9 步结束时，8、14 号粒子位于不相邻的格子 164 和 365，原版未将两个 d 位点送入重叠检查。补入后第 10 步距离从 0.857508 nm 变为 2.390756 nm，GSL 游标从 253 变为 281，与 Rust 一致。只在 PBS 作业目录内编译临时副本，原 C++ 保持原样。
- 315388 从第 1–9 步的 36 个原版存档分别续跑，前 9 步与原版一致，第 10 步与补入检查的 C++ 一致。Rust 拒绝 4 个原版第 10 步重叠存档，接受 4 个诊断存档。315387 完成 95 项单节点跨模式验证。315381 发布测试 514 项，315382 独立 MPI，315383 Rayon，315384 混合，315385 离线串行，315386 五类型回归，均已通过。见[报告与清单](reports/093438f6446d/README.md)和[复现步骤](TESTING.md#six-site-serial-restarts)。本机核验需要原 PBS 目录，其他机器省略 `--local`。

```bash
bash rust/reports/093438f6446d/verify.sh --local
python3 -B rust/pbs/test_five_type.py
cargo test --locked --offline -j1 --test coupled serial_slab -- --test-threads=1
```

## P0 单粒子多锚点存档与释放

- `f7ded36` 增加 C++ 串行读写，覆盖 `#pucadyil#` 和 `pucadyil` 两类模型。一个七位点粒子最多通过三个不同位点连接同一隐式载体槽。保留连接顺序、各位点产物、空闲载体数、分量阻力、移除池和生成移除反应记录。关闭簇检查且原粒子仍在时可交换。更换粒子后即使数量恢复到一也拒绝导出。外部文本无法证明旧编号是否曾被回收。
- `kevlishvili` 上 315392 通过原有 22 组。315393 增加 90 组，315394 中 `small_partial1`、`small_partial2` 和 `small_partial11` 的 30 个检查失败。315405 用独立 C++ 副本记录 366 次判定，48 条轨迹及 480 个 GSL 状态与原版逐字节相同。
- `14afba3` 在多锚点单粒子分量释放时从已取整的扩散系数扣除一个载体的阻力。小模型最后一个锚点的释放概率从 0.08739465 变为 0.09737316。独立复算与 35 次实际脱附全部一致，包含旧算法漏掉的三次。v15 格式保留，修正前后后续轨迹可能不同。
- 315406、315407 对照 112 组十步模型，1,120 次导入和 876 组三方 C++ 回读通过，无坐标例外。原版从自身存档重启只有 43 组的末步 GSL 与原版连续运行一致。逐步复现请固定求解器版本、模型和参数并使用 `restart.rsdat`。
- 315408 发布测试 519 项通过，含三锚点和部分释放。315409–315412 分别通过独立 MPI、Rayon、混合和空缓存离线构建。315413 和 315414 从第 1 步导入、第 8 步切换执行模式，到第 10 步比较输出和原生存档。串行、Rayon 1 和 4 线程、MPI 4 进程、混合 2×2 共 560 项均通过，末步原生存档与串行不分段运行逐字节一致。已用 `verify.sh --local` 核对原始作业、源码哈希、释放记录和测试样本。

```bash
bash rust/reports/14afba39b3c8/verify.sh --local
cargo test --locked --offline -j1 --lib single_body_release_uses -- --test-threads=1
cargo test --locked --offline -j1 --test coupled serial_anchor -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
```

## P0 开启簇检查的 v15、粒子增减与极高速率

- `b1de7ac` 允许 v15 开启簇检查。导入时核对原版和模型标记，两个方向的错误设置都拒绝。315433 完成 23 组固定粒子数对照，230 次导入及 207 组三方重启通过。单粒子样本没有两个可溶分量相互碰撞，不能验证实际重试行为。
- `e5cf4c2` 增加从一个粒子只增不减的存档交换。原版 `numComplexs` 和模板副本数保留初值，当前数量从总单元数、模板数量表、粒子槽和分量列表交叉核对。315442 加上 `cluster_growth` 后共 240 次导入、216 组三方 C++ 重启、120 项跨模式检查（315450）通过。原版自身重启仅 8 组末步 GSL 与连续执行相同。增长样本从第 2 步恢复后，第 3 步原版新增槽 4 的 x 为 0，连续执行为 193.40323936 nm。
- 315452 逐步验证 2 组删除和补充样本，每组 10 步，串行、Rayon 1/4 线程、MPI 4 进程、混合 2×2 的输出和原生断点一致。第 3 步清空，第 4 步新编号为 4。压缩存储时不复用已退役的稳定编号。发生删除后用 `restart.rsdat`，原版文本无法恢复下一个可用编号。等量替换也禁止导出，外部存档需确认未曾回收编号。
- 315434 首次积分探针因重复计算超时，315435 对零逆反应速率跳过结果恒乘零的积分，保留二分过程和最终积分。315453 从 312144 重建高速率输入，20 份记录一致。速率 10000000 时，收紧 GSL 容差到 1e-9 和 1e-10 后四个种子轨迹和随机状态相同。315448 的 Rust 从头执行和 40 次导入均与收紧容差的 C++ 一致。原版默认值 1e-5 下三个种子附着时间不同，Rust 保留原有积分算法。
- 315443 发布版 523 项通过，315444–315447 分别通过 MPI、Rayon、混合及干净缓存离线构建，315449 通过关闭簇检查的 220 次导入和 66 组回读。所有重计算均使用 `kevlishvili`。详见[验证报告](reports/e5cf4c2768ad/README.md)和[重跑方法](TESTING.md#cluster-growth-and-high-rates)。

```bash
bash rust/reports/e5cf4c2768ad/verify.sh --local
cargo test --locked --offline -j1 --test coupled serial_anchor -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
```

## v16 显式平面交换、真实碰撞和混合事件

- `0948712` 实现无状态三类型 v16 的 C++ 读写，原生格式不变。平面点有真实粒子槽和质量。适配器的一端刚附着时，另一端可能保留附着前的体相相遇概率。315514 暴露缺失的空转移表，315516 发现 6 份存档回读时未能重建先前的扩散系数。修复后 315518 和 315542 均通过 38 组、380 次导入、342 组三方续跑。三方比较原版读取自身存档、Rust 转写、Rust 从头生成。342 组最终 RNG 全部匹配原版连续运行。315528 和 315544 各做 190 项跨模式核对。两套参数都只使用一个平面点、一个适配器及一到两个可溶粒子。
- 315512 和 315530 只改 PBS 私有副本，检查两个或三个真实粒子的运动。80 次运行中 25 次触发重试，共 68 次。每次阻塞接触、子步及重抽前后的随机游标均相符，含 4 次游标回绕。800 份完整 RNG 一致。11 组双粒子模型的原始候选列表不同，涉及虚拟载体和冻结端点。315546 用未插桩的发布版复核了 80 组完整输出和末步恢复。另有 315517、315529、315551 的几何扫描，240 种组合中 238 个完成，14 nm 下种子 5、7 的初值因自由位点重叠被正确拒绝。
- 315541 共 32 个种子，每个 4096 步，每步 3 微秒。生成 23612 次，删除 23384 次。3552 步在附着状态下同时发生增删，其中 4 步还有新粒子首次附着。见[粒子编号](reports/6120304655de/concurrent.tsv)。第 2048 步恢复后逐步比较余下 65536 份快照。按每步可删除数量计算的条件二项分布和泊松生成分布共 8 个分组通过，最大标准化偏差 2.85。模型不可逆，尚未验证平衡分布。
- 315533 暴露种子 4 第 3586 步的有效连接被旧读取器拒绝。`6120304` 依据两端实际位点、模板法向和放置时使用的角度容差校验。保留 315531 的四组事件前后原始文件和精确输入，勿修改 `rust/tests/fixtures/anchor_turnover/model.inp` 的空白字符。315543 已通过四组事件的 20 项串行、Rayon、MPI 和混合续跑。删除或替换始终使用原生存档。
- 最终求解器的 315535 和 315545 复核上阶段 v15 的 240 次导入、216 组三方回读及短程编号回收。315536 发布版含忽略用例共 527 项通过。315537–315540 对应 MPI、Rayon、混合和干净缓存离线构建。所有重计算均在 `kevlishvili` 完成。详见[报告](reports/6120304655de/README.md)和[重跑方法](TESTING.md#cluster-retries-turnover-and-v16-exchange)。

```bash
bash rust/reports/6120304655de/verify.sh --local
cargo test --locked --offline -j1 --lib multi_anchor_roll -- --test-threads=1
python3 -B rust/pbs/test_five_type.py
```

## 9av 恢复点

求解器 `df3662f93c713383bc580531bc255aa5033ee94a`，分支 `rust-rewrite`。
[报告与原始汇总](reports/df3662f93c71/README.md)和[重跑命令](TESTING.md#thresholds-turnover-and-compartment-exchange)已保存。
从新机器恢复时去掉 `verify.sh` 的 `--local`，即可仅校验仓库内的证据。

- 315588、315613 覆盖 80 组簇回放。516 次含真实接触的扫描、68 次重试和 800 份 RNG 均匹配。真实样本包括 30、32 项，29、31 项由三成员刚体的受控候选表补齐。仅串行兼容路径计入虚拟接触和方向，原版 C++ 的 #1 仍在。
- 315585、315587、315586 分别以每秒 1,000、100,000、1,000,000 的解离率各跑 64 个种子、每个 10,000 步，后半程逐步比对原生恢复。低速组没有完整脱附，不能据此估计平均寿命。315615 关闭生成和删除，64 组单体各跑 1,000 步，逐步拷贝数与最终 RNG 均匹配 C++。三成员刚体增删和末锚脱离同步增删的前后快照保存在 `rust/tests/fixtures/reversible`。
- 315583、315584 共 620 次缩小模型导入。315612 在 5,400 粒子的 v16 平面上比较三份原版存档，跨越多次同时捕获。v17 通过 156 份存档，按 #13 拒绝 outside3 第 2、7、8、10 步。原版 C++ 读取 16 组自身存档和转写存档均崩溃。315614 单独补齐模型字段后 32 对续跑通过。继续计算用原模型与 `restart.rsdat`，不要直接用原版程序加载隔室文本。
- 新建 [#25](https://github.com/LifeWorks/GROOVE/issues/25) 至 [#29](https://github.com/LifeWorks/GROOVE/issues/29)，已补充根因和验证结果。#25 尚需原版读取器修复。#26 至 #29 的 Rust 修复在本地求解器提交中。以后每确认一个新 bug 就立即查重并单独建 issue，写复现、影响、原因、具体方案和验收测试。根因待查时先登记证据，确认后更新。
- 315607–315611 分别通过发布回归 531 项、MPI 21 组、Rayon 25 个模型、混合模式 21 次重启及 7 次返回纯 MPI、空缓存离线构建。P5 已把工作派发和回收改为 Scatterv/Gatherv，保留迁移用的 Alltoallv，未做性能结论。

## 9aw 恢复点

- `315623` 的 1,024 条自然轨迹全部通过第 50 步恢复。72,978 次扫描和 23,613 次重试，29、30、31 项分别有 122、107、95 次。`315633` 对照 11 个目标，5 个完全匹配到目标后一步，1 个仅匹配到目标步，另 5 个提前分叉。见[逐例记录](reports/7a44d4797da7/paired.tsv)。原版 C++ 的种子 22 见 [#32](https://github.com/LifeWorks/GROOVE/issues/32)。保留 Rust 排斥检查。
- `315619`、`315626`、`315635` 逐步扩展观测，使用相同的 16 个种子，每个 30,000 步，3 µs 每步，表面解离率 1,000/s。碰撞对涉及三、四成员可移动刚体的重试分别有 348、21 次。`boundary.tsv` 记录自然三成员 29、31 项和四成员 29 项。涉及三、四成员的这四次临界扫描没有重试。额外的跟踪没有改变任何观测值。
- `observations.tsv.gz` 存放 7,811 段已结束的位点占用、2,382 段右删失记录、798 段全部右删失的整粒子附着记录，以及粒子数量、复合物大小和增删直方图。位点 Kaplan–Meier 中位数为 9.735 ms。整粒子末锚寿命中位数未知。三个等长区间的平均粒子数为 9.842、26.366、42.534，仍在增长。
- `315620` 对照 21,600 粒子的 v16 第 1–3 步。`315627`、`315634` 验证 C++ 隔室修复，后者从源码全量编译。16 个旧配对、4 个新位点模型、一个 v16 非隔室对照通过。`outside3` 第 2 步仍触发 #13，未计入该步回读。旧文本需要 `-r restart.dat -f original.inp`，新 TX1 可直接 `-r restart.dat`。使用同一步 `rng_state`。旧二进制仍不安全。历史诊断 `315641` 通过 32 条，`315642` 从 `8159fc9` 重建的可执行文件和 `311340` 相同。
- `315624` 和 `315628` 在同一台机器交替测量 48 和 256 步。256 步四进程从 2.80 s 降到 2.59 s，混合 2×2 从 3.46 s 降到 3.26 s。串行 2.28 s，短任务无收益。P5 仅对固定数量、单类型、单个双状态位点、每方向一条规则、至少 4,096 个粒子的 resident 模式按 ID 分区决策。非本地运动跳过高斯缩放，仍同步推进随机流。接触事件仍由主进程决定。
- `315636–315640` 分别通过发布测试 534 项（含忽略项和文档测试）、MPI 23 组、Rayon 25 个模型、混合重启 21 项和返回纯 MPI 7 项、空缓存离线构建。`315643` 对 5,003 个高频切换粒子验证 3 进程到 2×2 和 2×2 到 4 进程双向重启。`315621`、`315622` 是早期混合和 MPI 回归。
- [#25](https://github.com/LifeWorks/GROOVE/issues/25) 已补充本地修复和验证说明。新增 [#30](https://github.com/LifeWorks/GROOVE/issues/30)、[#31](https://github.com/LifeWorks/GROOVE/issues/31)、[#32](https://github.com/LifeWorks/GROOVE/issues/32)、[#33](https://github.com/LifeWorks/GROOVE/issues/33)。#30、#31、#33 已本地修正。以后每确认一个新 bug 即查重、单独建 issue，写明复现、影响、原因、方案和验收，未定根因及时补证据。

## 9ax 恢复点

2026-12-19。本地实现 `8c8a86a`、`a8ac1ce`。报告包含原始观测、决策日志、时序表和复核脚本。使用 `bash rust/reports/a8ac1ce55014/verify.sh --local`，没有本机 PBS 目录时去掉 `--local`。

- 315673 复现 6 个首次分叉，涉及 5 条独立前缀。#32 为非法几何反例，#37 已传播的运动重复抽样，#38 系统重叠否决范围不同。三类仍有差异。
- 315658 的 16 × 80,000 步已跑完，315672 核对全部临界扫描。315670 在 56 个目标步的随机分支中验证 29、31 项的三成员重试。315662 回放两次持续 9 µs 的整粒子脱附。另有 2,098 段右删失。种子 1–16 的快照和附着起点在 `target/pbs/315658.bcm11/<seed>/80000.{rsdat,ages}`。更改运行期限需保持模型指纹兼容。#34 和 #35 已本地修复。
- 315647、315671 验证 21,600 粒子的 v16 存档从 10、50、90 到 100。第 10 步起跑第 15 步持续分叉，见 #39。315649 全量重建 C++，#13 外部单体闭合壁通过四种子各 500 步。保留历史越界档案拒绝。
- 315660 两节点实测 27 次与串行目录一致，含切换决策分区和 NRSW v2 尾部随机状态同步。三状态模型通过混合 4×2 到 MPI 8 进程续跑。#36 由选定节点间路由网卡解决启动问题。跨节点仍慢于串行。
- 315664–315668 发布测试 536 项，MPI 23 组、Rayon 25 个模型、混合 21 项及返回纯 MPI 7 项、空缓存离线构建均通过。新增问题 #34–#39 已逐一登记，详细观测保留在本地报告。

## 下一阶段

按 [P0 计划](PLAN.md#next-serial-checkpoint-tests) 优先排查 #39 的第 15 步第 7776 行 pip2 及其余 34 行。随后处理 #37 与 #38，保留 #32 物理边界。长期跟踪增加独立种子，保留未结束区间，验证断环后恢复及强制出隔室。P5 分离集合通信与运动抽样开销，继续分散无冲突事件。见 [PBS 命令](TESTING.md#long-follow-up-and-two-host-validation)。重计算、MPI 和性能测试用 `kevlishvili` 队列。保留原有 CI 和 PBS 日志改动、两个原有未跟踪文件以及其他项目的作业。

## 9ay 恢复点

2026-12-19，`rust-rewrite`，实现 `482cb62c75ac`，见[完整证据](reports/482cb62c75ac/README.md)。重新登录后先核对本地状态。不要覆盖已有的 CI、PBS 保留输出改动和未跟踪的 PBS 说明与检查脚本。

```bash
git status --short --branch
git log -3 --oneline
qstat -u fengs
bash rust/reports/482cb62c75ac/verify.sh --local
```

如果 PBS 临时目录过期，去掉 `--local`。重计算提交至 PBS，见[重跑命令](TESTING.md#serial-and-distributed-follow-up)。315675 是无效的历史统计批次，315697 用新内核重放旧批次时发现差异。旧内核复现仅用于 315700、315701 的诊断。不要将这些记录混入 315699。

- 315677、315679、315710、315714 修正 #39 的重抽上限。第 15 步 35 行差异消失。150 次 v16 帧对照仍有 6 次相差至多 0.000001 nm，15 次 RNG 全同。
- #37 和 #38 的修正在 315710 将 11 项配对回放改善至 8 项全程一致。#32 的 22、29、52 三个种子仍需修正 C++ 对照。保留 Rust 几何检查。
- 315703 短试验 1,024 项。历史连续两步自然宽度 31 的三成员重试已进入测试。315699、315712、315713 修正 #42 后以种子 17–32 运行至 80,000 步，三次整粒子脱附均可恢复。后续从独立种子 33 起扩充，保留 `.ages` 和 `.rsdat`。
- 六条环边分别打开后均可续跑，#43 特殊状态需 v23。315694、315711 修正 C++ #40、#41 后 8 项 v17 强制跨越通过。315705–315709 回归通过，含 #44 的测试目录修复。
- 315695 双节点 262,144 粒子，27 次输出完全一致。P5 分区切换减少重复随机流推进，仍慢于串行。继续测量远端运动、通信及输出耗时，分散无冲突接触决策。

## 9az 恢复点

2026-12-19，求解器 `16a045d51067`。已将[阶段报告](reports/16a045d51067/README.md)、校验表和可独立重算的统计记录保存在仓库中。回到原目录检查本地 `rust-rewrite` 分支，保留已有的 CI、PBS 输出配置和辅助文件。

```bash
git status --short --branch
git log -3 --oneline
qstat -u fengs
bash rust/reports/16a045d51067/verify.sh --local
```

PBS 临时目录过期时去掉 `--local`，重新生成数据见[作业命令](TESTING.md#cluster-guard-and-motion-profile)。旧作业号是本地来源记录，重跑后用新作业号接续。

1. #32 用 315939 完整重建 C++，315940 对 315929 的 11 项碰撞回放全部相同。315633 的历史对照保留 3 个差异。下一步验证高密度、相邻网格及粒子增删时的拒绝与事件计数。
2. #39 的七处输出舍入差异已消除。315913 和 315920 原始数值见 `targeted.tsv`，315934 的 v16 帧 150/150、随机状态 15/15 一致。继续跟踪全体双精度最大误差，增加其他种子。
3. 315911、315912、315935、315924、315928 为 33–64 号种子、每条 80,000 步。8 次整粒子脱附重放成功，种子 34 长区间已固定。315925 缺观测，不参与汇总。从种子 65 开始，保存每 5,000 步的 `.ages` 和 `.rsdat`，新批次分析时调整 `cohort.pbs` 和汇总脚本的种子范围。继续找自然双环和宽度 29、31 的三成员直接重试。
4. 原生单环、构造双环断裂和再闭合已回归。C++ #45、#46 已修正，315941 多粒子跨越和 315942 原单粒子跨越各 8 项，315947 放置顺序测试通过。
5. 315931–315933、315945 通过 MPI、Rayon、离线及混合回归，315950 归档 540 项通过。315936、315938 的 #47 和 315948 的 #48 已修复并由 315953 复验。跨节点计时 27 次及 315955 启动对照 24 次完成。`NERDSS_MPI_POLAR` 默认关闭。继续减掉重复前缀推进及本地抽样，分发无冲突接触决策。将启动、初始分发、写入和同步等待分开测量。

## 9ba 恢复点

2026-12-19。主提交 `ea5cc6e5f4f2`，v16 修正 `0b7e177bda64`。见[本阶段报告](reports/ea5cc6e5f4f2/README.md)、[审查清单](ARCHIVE_AUDIT_2026-12-19.md)和[PBS 参数](TESTING.md#natural-topology-and-long-parallel-comparisons)。脚本从仓库根目录运行。作业 ID 均带 `.bcm11` 后缀。

```bash
git status --short --branch
git log -3 --oneline
qstat -u fengs
bash rust/reports/ea5cc6e5f4f2/verify.sh --local
```

- 315958、315959 为第 65–96 号种子原始队列。315961 统计，315970、315971 复跑完整脱附，315977 复现自然三成员重试。下一批从 97、113 起各跑 16 个种子，保持步长、解离率、粒子生成率和 80,000 步随访一致。保留同一步 `.ages` 与 `.rsdat`。切勿将 315963、315967 的密集及成环组并入寿命样本。
- 315960 保留历史 C++ 原始数据，Rust 在第 167 步失败。315968 只复用 C++，315982、315993、315999 和 316000 为中间诊断组。316001 为两项 C++ 修正加投影搜索的三种子对照。316002 验证第 166 步原生分段和第 180 步 C++ 存档续跑至 200。316010 复核 27 份中间存档的导入与单步恢复。原版、只修几何、再修存活记录的存档应分开。继续用同一作业的模型和 GSL 文件。历史负权重与离面坐标不得作为有效恢复点。
- 315965 为 384 步跨节点计时。316003 归档回归 545 项，316004 Rayon 25 个模型，316005 MPI 23 个模型，316006 混合 21 项及返回 MPI 7 项，316007 库存审查，316008 独立决策，316009 离线串行。跨节点测速固定 ID 分块和独立接触均默认关闭。
- 下一轮按 [PLAN](PLAN.md#next-serial-checkpoint-tests) 处理自然再闭环、更多独立样本、尚未覆盖的存档和带反应模型的并行瓶颈。保留串行、Rayon 和 MPI 模式，所有重计算继续走 PBS。新确认的 bug 逐项登记，保留首次分叉证据。

## 9bb 恢复点

2026-12-19。分支 `rust-rewrite`。本地提交 `4836a921682d` 处理串行交换、隐式载体、复杂分块和重加权接触，`cf1a42cab8b7` 轮换随机流前缀的生产进程，`9df5cf2ce0dd` 增加 v18 受限交换和测试。见[核验报告](reports/9df5cf2ce0dd/README.md)、[逐文件清单](reports/9df5cf2ce0dd/audit.tsv)、[复跑命令](TESTING.md#repeated-closures-growth-and-reactive-mpi)。

```bash
git status --short --branch -uall
git log -5 --oneline
qstat -u fengs
bash rust/reports/9df5cf2ce0dd/verify.sh --local
```

若本地 PBS 原始目录已清理，去掉 `--local`。重计算与计时均交给 PBS。注意已有工作区 CI、PBS 输出设置与 PBS 帮助文件独立于本阶段，避免整目录暂存。

- 316013–316016、316025 的统计和闭环验证已完成。种子 97–128 共 5 个完整脱附，33–128 累计 20 个，仍无整粒子中位数。下一批从 129 开始。设计跨 80,000 步的延长观察，保持原年龄、粒子 ID 和删失口径。双环压力模型另存，20 次原位点闭环。
- 316038、316040 检查 26 个新增交换和全仓 96 个输入。现有 73/78 独立模型可导出。余下的时钟模型、v19–v21 及 v18 绑定后状态均需单独处理。跟踪 [#56](https://github.com/LifeWorks/GROOVE/issues/56) 与 [#9](https://github.com/LifeWorks/GROOVE/issues/9) 的 C++ 载体修正。旧程序不能作为修复后的对照。
- 316037 最终归档 548 项通过。316028、316029、316031、316035、316039 分别覆盖 Rayon、离线构建、接触委派、MPI 与混合恢复。316036、316041 两组跨节点计时均慢于串行，保持开关默认关闭。后续优先减少每次决策的通信往返，再复测。按 [PLAN.md](PLAN.md#next-serial-checkpoint-tests) 继续。

## 9bc 恢复点

2026-12-20，分支 `rust-rewrite`。按顺序为 `a4b71da` 分批接触与共享粒子增删抽样、`c20f329` 串行交换扩展、`567d388` 共享反应编号修复、`e70069b` C++ RX1 跟踪。见[证据和局限](reports/567d38852001/README.md)及[重跑命令](TESTING.md#extended-follow-up-and-serial-exchange)。

```bash
git status --short --branch
git log -6 --oneline
qstat -u fengs
bash rust/reports/567d38852001/verify.sh --local
```

无保留作业目录时去掉 `--local`。本批任务已结束。316071、316072 的 32 条轨迹各 10 万步，316102 核验 640 个断点。316087、316088 复盘 7 个完整脱附。下一组从 161 开始。单条续跑需保留同一步的 .ages 和 .rsdat、原始模板和输入。不要直接将 10 万步末尾的右删失当作完整事件。

316095、316096、316098 分别验证 release、混合、MPI。316097 扫描 96 项。316099 构建串行 C++ 并生成原生存档，316104 交叉续跑，316105 复跑 26 例，316109 检查 36 个 v18 断点，316113 再续跑 32 例。316112 的 RX1 提取无效。316106、316107、316110 复测两节点，暂不启用默认并行。新问题 #57–61 已登记。保留已有 CI 和 PBS 改动，其他项目作业不动。

## 9bd 恢复点

分支 `rust-rewrite`。原有 CI 和 PBS 输出改动不纳入重写提交。先运行 `git status --short --branch`、`git log -5 --oneline`、`qstat -u fengs` 和 `python3 -B rust/tools/feature_matrix.py --check`。所有大计算走 kevlishvili。原始证据位于 `target/pbs/作业号.bcm11`，先检查 job.log 最后一行与逐项结果。

- 316115、316116 为种子 161–192，每条 150,000 步。316117 核验 960 个检查点，316118、316119 复盘全部 19 次整粒子脱附。均已结束。合并 33–192 后共 46 次，尚不能估计中位寿命。见[9bd 核验报告](reports/e2e89a33e784/README.md)，`bash rust/reports/e2e89a33e784/verify.sh --local` 已通过。
- `d54c7ca` 修复 #62–64。316121 保留初次对照。316126 通过 108 项交叉比较，316127 通过 551 项 release 测试。
- `e2e89a3` 实现粒子增删广播和 MPI 计时。316124 混合、316125 MPI 和 316132 接触测试均通过。316130 测 2,000–100,000 粒子，316131 测动态数量。316122、316123 的 Clippy 安全说明已移回相应 unsafe 块。
- 316140 追加 v1 中段交换和 v23 历史拒绝测试，551 项 release 测试通过，见 `9e6870d`。

## 9be 恢复点

2026-12-20。9bd 的 316115–119 已核验归档。源代码、历史矩阵和小型测试都在本地 rust-rewrite 分支。不要暂存现有 CI、其他脚本的 PBS 输出选项或 PBS 说明草稿。

- #66 的 C++ 修复为 `db508a1`。316143 是旧 1D 基准，316146 修复后原有 13 个负比值全部消失。316148 以同一程序扩展到高解离速率和显式面积。316147、316149 和 316150 依次核验数值积分、20 条轨迹和输入边界。316151 为完整 release 回归。
- 运行 `qsub -q kevlishvili rust/pbs/fiber_reference.pbs` 生成独立对照。用 `python3 -B rust/pbs/fiber_controls.py target/pbs/作业号.bcm11` 与 `rust/tests/fixtures/fiber/trajectory.tsv` 比较。用 `qsub -q kevlishvili rust/pbs/fiber.pbs` 运行小范围 Rust 测试。
- 第一批采用盒内同一直线上各一个无状态点、一个可逆规则和轴向扩散。20 条轨迹共 752 步，407 次核计算、80 次结合、75 次解离。检查六位坐标、绑定数、随机数状态校验值和第 1 步原生拆分后的逐步快照。详见[一维报告](reports/67a6b14986fb/README.md)。
- 316152 暴露 #67，`0780cba` 修正 TwoD 头部语义、捕获面积和纤维标志。316154 验证 160 项双向交换，316155 通过 556 项 release，316156 混合、316157 MPI 均通过。
- 316158 仅在隔离副本放开粒子数量，56/60。316160 和 316161 单独比较微移修正后的 C++ 和历史程序，均为 58/60。`3ae528c` 同时处理 #68、#69、#70。316163 为 60/60，316164 通过格式、Clippy 和 7 项聚焦测试。316165 的新几何检查脚本错误 #71 另见 316170。316166 完整回归、316167 离线、316168 Rayon。
- 316166 在多粒子版本通过 558 项 release 回归，316167 空 Cargo 注册表离线构建通过，316168 通过 25 个模型的 1、2、4 线程与跨模式恢复，316170 核验全部 2,080 帧坐标和排斥间距。

## 9bf 恢复点

2026-12-20。分支 `rust-rewrite`，求解器 `37a2b3eaa688`。先运行 `git status --short --branch`、`git log -5 --oneline`、`qstat -u fengs`、`python3 -B rust/tools/feature_matrix.py --check`。已有的 CI、PBS 输出参数、PBS 使用说明草稿和 kade 作业保持原状。新发现的缺陷立即分别登记 GitHub Issue。

- 316171 的混合维度初测为 81/96，问题 #72。316172 修复后为 96/96，316173 通过 128 项 C++ 双向交换，316174 通过格式、Clippy 和 9 项聚焦测试，316177 使用固定版本进行 release 回归。
- 316175、316176 已提交种子 193–208 和 209–224，每条 200,000 步。316178 在两个作业都成功后核验 1,280 个检查点。316179、316180 在对应上游成功后复盘。全部走 kevlishvili。**不要重复提交**。检查各自 `target/pbs/作业号.bcm11/job.log` 末行、种子数、年龄表和状态文件。模拟与复盘都指定 `REVISION=37a2b3eaa68828fd5cb74728b5b86e93d20fddb2`。
- 统计归档需保存 316178 的 coverage.tsv、observations.tsv.gz、压缩的 model.inp，合并两份 loss.tsv 后核对全部事件、右删失和每个时间段的暴露量。此前数据及方法在 [9bd 报告](reports/e2e89a33e784/README.md)。继续跨维度与多体存档测试。
- 316177 通过 560 项 release；316181 通过 240 项多粒子存档、绑定计数和随机数核验。用 `python3 -B rust/reports/37a2b3eaa688/check_mixed.py --local` 复算。

## 9bg 恢复点

2026-12-20，`rust-rewrite`，基于 `9d1811d` 的工作区。316175、316176、316178、316179、316180 均以 `exit=0` 结束。已归档并核对全部 1,280 个断点和 16 次整粒子脱附，详见[9bf 报告](reports/37a2b3eaa688/README.md#低解离率统计)。本轮没有提交新作业。

- P02 支持对小端 LP64 单条邻居消息做离线编解码、全局 ID 映射和位点配对。复算见[测试指南](TESTING.md#legacy-mpi-neighbor-messages)。`cargo test -j1 --locked --offline --test data -- --test-threads=1` 通过 19 项。316182 的 320 条消息全部通过字节往返和拓扑核对，共 16,752 个单分子复合物记录。
- 316188 的双分子作业未完成。保留下来的 64 条消息都能逐字节往返。逐文件运行 `mpi-wire --topology`，43 条通过，4 条出现成员重复，15 条配对不一致，2 条复合物不连通。这里按每条消息首个错误计数。这批样本仅用于协议测试，无法证明轨迹正确或确定作业中断原因。
- 后续工作是结合接收进程已有成员验证外部 ID，再核对跨步迁移和归属。消息缺少模型、随机状态和完整的相遇历史，不能直接恢复模拟。

## 9bh 恢复点

2026-12-20，分支 `rust-rewrite`，求解器 `dbaf1815b0f3`。先运行 `git status --short --branch`、`qstat -u fengs`、`python3 -B rust/tools/feature_matrix.py --check`、`python3 -B rust/reports/dbaf1815b0f3/check.py --local`。每次提交前比较 maggard 和 kevlishvili 的可用节点、空闲 CPU 和排队情况，选择更空闲且能容纳任务的队列，两者无固定优先级。此前示例中的队列名仅作历史记录。

- [本阶段报告](reports/dbaf1815b0f3/README.md)和[重跑命令](TESTING.md#mixed-fiber-competition-and-neighbor-replay)。316448、316454 分别 104/120、105/120。316449、316451、316456 核验几何和续跑。316452 有一组超时，已由 316454 取代。316450 模式分派已修复，316453 通过 288 项交换。316455 验证 320 条接收和 8 条重复消息。316457 的 32 项跨模式和 8 项回到串行均通过。上述作业已经结束。
- 新登记 #78、#80、#81、#82。下一步跟踪 #80 的快速解离差异，继续 P0 维度转换及非启动子轴向运动约束。P02 已可离线合并和移除整簇，仍需验证带归属变化的真实进程更新。不要把通过单个模型的结果视为全部完成。

## 9bi 恢复点

2026-12-20。以 `4221d91` 为起点，316458 在 maggard 通过 72 组共 2,496 步的 1D 与 3D 竞争对照，316459 通过 112 项双向交换。执行 `python3 -B rust/reports/9bi/check.py` 核对[报告](reports/9bi/README.md)。下一步 I05 跟踪 #83，核对变速时的相遇历史和多轮续跑。R01 的非启动子禁止穿越只适用于两个已在纤维上的普通粒子，不能直接套给启动子。

## 9bj 恢复点

2026-12-20，求解器 `a470cf66014e8fa14304a43c15ed3e4d85b96953`。#83 的轴向变速即时存档已经修复。支持按顺序多次传入 `-a`、从原模型或变速序列前缀恢复，以及在一次表面物种追加前后更改调度。[复跑方法](TESTING.md#ordered-restart-changes)。短测试通过 14 项。按空闲 CPU 选择 maggard，316460 的 18 个集成测试程序合计 427 项和 1 项文档测试通过，316461 的 32 组跨模式拆分和 8 组串行返回通过。两份 job.log 末行均为 exit=0。

恢复时先执行 `git status --short --branch`、`qstat -u fengs`、`python3 -B rust/tools/feature_matrix.py --check`。按 [PLAN](PLAN.md#acceptance-review-and-next-work) 继续 R01 多条纤维、I04 和 R07。侧聊的 14、14、7、1 是验收分组建议，矩阵逐项状态仍需证据。长期寿命研究独立进行。最终回归须使用届时的同一版源码。

## 9bk 恢复点

2026-12-20。多条独立平行纤维的首轮 316463、316464 复现 #84，`c445ee4` 已修复。根据当时空闲资源选用 maggard，316466 的 48 条轨迹和 316467 的 80 项交换全部通过。两项已结束。运行 `python3 -B rust/reports/9bk/check.py` 复核[两轮结果](reports/9bk/README.md)。R01 仍需处理近邻纤维和维度切换。继续 I04、R07，#85 的双位点单分子反应顺序应按模板判断，存档保留原始反应编号。

## 9bl 恢复点

2026-12-20，分支 `rust-rewrite`。#85 已修复，316469、316470 验证 `d7ba12f`。加入状态条件的串行读写后，以 `aad3dc8` 提交三项同版作业。两队列无等待任务，maggard 可用 CPU 更多。316472 通过 40 组轨迹、40 组原生拆分和 80 项交换。316473 的 433 项集成测试和 1 项文档测试通过，316474 的 32 组跨模式拆分和 8 组串行返回通过。均已结束。

核验 `python3 -B rust/reports/9bl/check.py` 和 `python3 -B rust/tools/feature_matrix.py --check`。[测试步骤](TESTING.md#conditional-site-switches)。继续 R11 显式膜和球面簇扫掠、M09 隔室。I04、R07 仍有结合状态变化等未覆盖路径。

## 9bm 恢复点

2026-12-20。按空闲资源选用 maggard。316475 在 `20febe5` 验证 42 条显式膜轨迹，316476、316477 在 `ba2cf6e` 验证 51 条显式膜及球面轨迹和原生拆分、435 项集成、1 项文档及 1 项球面子步测试，全部通过。执行 `python3 -B rust/reports/9bm/check.py` 核对[报告](reports/9bm/README.md)。下一步 M09 隔室内外两侧分别结合及刚体反射。R11 保留自然大簇、多种球面几何和回退行为的验证任务。

## 9bn 恢复点

2026-12-20，`0dfd104`。隔室内外可分别结合，外侧成簇后按整体反射。316478 的 16 条轨迹、16 个原生拆分和 32 项双向续跑通过。316479 的 436 项集成、1 项文档和 2 项指定单元测试通过。两项提交时 maggard 空闲资源更多，作业均已结束。核验 `python3 -B rust/reports/9bn/check.py` 和[报告](reports/9bn/README.md)。下一步 P01 分发竞争反应的候选概率。M09 仍需验证穿越后再结合。

## 9bo 恢复点

2026-12-20，`ff4c836`。两个队列均无排队作业，maggard 空闲 CPU 更多。316480 的 36 组分布式候选计算及 2 项单元测试通过，316481 的 439 项测试和 316482 的 32 项跨模式及 8 项串行返回全部通过。作业已结束，执行 `python3 -B rust/reports/9bo/check.py` 复核[报告](reports/9bo/README.md)。后续 P02 测试传输中的归属与跨步迁移。P01 最终裁决、刚体候选和多节点性能仍待推进。

## 9bp 恢复点

2026-12-20，`4aa2d4a`。maggard 当时可用 670 核，kevlishvili 无空闲节点。316484 已结束，2、3、4 进程共 33 轮和 903 次归属变更通过。执行 `python3 -B rust/reports/9bp/check.py` 复核[报告](reports/9bp/README.md)。下一步 M09 穿越后结合。P02 已覆盖受控平移，仍需接入反应中的成键和拆分。

## 9bq 恢复点

2026-12-20，`1110629`。316485 至 316487 为隔室定位作业，#86 已修复并反馈。316489 完成 24 例，含 14 例穿越后结合，3 例保留 #87 的物理差异。316490 同版 440 项测试通过。两次提交时 maggard 资源较多，作业均结束。执行 `python3 -B rust/reports/9bq/check.py` 核验[报告](reports/9bq/README.md)。下一步 I05 支持追加体相点类型。

## 9br 恢复点

2026-12-20，`32c3393`。316491 的 16 项追加拆分及 32 项串行交换通过。316492 同版 442 项测试通过。316493 至 316497、316499 和 316500 的 MPI 候选、跨模式、旧消息迁移、显式膜和球面、位点状态及隔室回归通过，保留 #87 三例物理差异。提交逐次比较两队列，均为 maggard 空闲资源更多。相关作业已结束。核验 `python3 -B rust/reports/9br/check.py` 和[报告](reports/9br/README.md)。下一步 R01 显式指定近邻平行纤维的独立归属。

## 9bs 恢复点

2026-12-20，`f8e3b74`。316501 通过 48 组近邻独立纤维对照及原生拆分，316502 通过 32 组跨模式对照及 8 次返回串行，316503 通过 443 项测试。每次提交时 maggard 的空闲资源更多，作业均结束。运行 `python3 -B rust/reports/9bs/check.py` 核验[报告](reports/9bs/README.md)。下一步 I04、R07 两位点刚体的状态选择与结合产物编号。R01 维度转换仍需核验。

## 9bt 恢复点

2026-12-20，`f3ffc49`。316513 和 316514 通过全部 48 组状态轨迹、48 次原生拆分和 96 次串行交换。#88、#89、#90 已修复并反馈。316507 是修正 #88 后的 C++ 对照，保留 316466 旧版差异。运行 `python3 -B rust/reports/9bt/check.py` 核验[报告](reports/9bt/README.md)。同版 316515 通过 446 项测试，316516 至 316524 的九张回归表与前版相同。逐次比较队列后均用 maggard，作业已结束。下一步 P02 跨进程的成键、拆分及迁移。

## 9bu 恢复点

2026-12-20，`a84ea3e`。316525 的 MPI 受控反应通过 12 次跨区拆分、12 次重新成键和 33 轮迁移，316526 通过 447 项测试。均按当时空闲资源选 maggard，已结束。运行 `python3 -B rust/reports/9bu/check.py` 核验[报告](reports/9bu/README.md)。本阶段只处理已选定的反应。下一步 M09 同时验证内外侧多伙伴竞争。

## 9bv 恢复点

2026-12-20，求解器 `937199e`，对照脚本 `c653bb0`。316533 的 450 项测试、316535 至 316537 的三张回归表通过。316538 双侧竞争 24 例通过，含 1 例末位舍入，详见[报告](reports/9bv/README.md)。#91 至 #94 均已登记并在本地修正，#94 的复测说明只保存在此仓库。均按当时空闲资源选 maggard，作业已结束。运行 `python3 -B rust/reports/9bv/check.py` 复核。下一步 I05，向已有生成或移除反应的体系追加点类型。

## 9bw 恢复点

2026-12-20，`ada981f`。316540 的 16 次动态追加拆分和 32 次串行交换通过。316541 的定员对照与 9br 相同。316542 通过 451 项测试。三次均选择当时更空闲的 maggard，作业已结束。运行 `python3 -B rust/reports/9bw/check.py` 核验[报告](reports/9bw/README.md)。下一步 R11，核对簇重试耗尽后的逐对扫掠。

## 9bx 恢复点

2026-12-20，`c08abce`。316546 显式膜密集簇 32 组全部一致，#95 已在本地修正。316547 的 51 组回归与 9bm 相同，316548 的 453 项测试通过。均选择当时空闲资源较多的 maggard，作业已结束。运行 `python3 -B rust/reports/9bx/check.py` 核验[报告](reports/9bx/README.md)。下一步 P01 动态粒子种群的分布式反应处理。

## 9by 恢复点

2026-12-20，`bee263b`。316549 验证 MPI 模式 3 的 18 组动态种群及 162 次分工。316550 与 9bo 的 36 组结果一致，316551 通过 453 项测试。均按当时空闲资源选 maggard，作业已结束。运行 `python3 -B rust/reports/9by/check.py` 核验[报告](reports/9by/README.md)。下一步 R01 可溶粒子在两条平行纤维之间解离和重新结合。

## 9bz 恢复点

2026-12-20，`73507f0`。316554 通过 168 条轨迹、168 次原生拆分和 336 次串行交换，有 8 条实际换轨。316555 通过 454 项测试，316556 至 316559 及 316561 的六张表与前版相同。各次均为 maggard 空闲资源更多，作业已结束。运行 `python3 -B rust/reports/9bz/check.py` 核验[报告](reports/9bz/README.md)。下一步 I04、R07 带状态位点的多伙伴竞争和球形边界。

## 9ca 恢复点

2026-12-20，`85853e2`。316566 复现 #96，修复后 316568 通过全部 96 组竞争、96 次原生拆分和 192 次串行交换。球内沿用专用对照 311745，盒内用 316507。316569、316571 与 9bt 两表相同，316570 通过 455 项测试。按每次提交的空闲资源选用 maggard，作业已结束。运行 `python3 -B rust/reports/9ca/check.py` 核验[报告](reports/9ca/README.md)。下一步 I05 在双位点刚体体系追加多个新类型。

## 9cb 恢复点

2026-12-20，求解器 `013ea5f`，对照脚本 `3b01094`。316576 核对两轮刚体追加的 24 组原生拆分和 48 次交换。316573 通过 456 项测试，316574、316575 与 9bw、9ca 的表相同。按当时空闲资源均选用 maggard，作业已结束。运行 `python3 -B rust/reports/9cb/check.py` 核验[报告](reports/9cb/README.md)。下一步 M09 同一运行内穿越隔室与竞争结合。

## 9cc 恢复点

2026-12-20，`a0d0a57`。316577 通过 32 组原生拆分、64 次串行交换，14 条轨迹在同一步有穿越和另一组粒子的首次结合。两组坐标差在 0.000001 nm 内。316578、316579 与 9bq、9bv 表相同。按空闲资源均选用 maggard，作业已结束。运行 `python3 -B rust/reports/9cc/check.py` 核验[报告](reports/9cc/README.md)。下一步 P01 跨进程选择竞争伙伴。

## 9cd 恢复点

2026-12-20，`543853c` 和日志修正 `725803e`。316601、316602 的模式 4 覆盖 60 个不同的整目录对照，包含 448 次竞争和 162 次种群更新。#97 和 #99 已修正。316592 的 24 组球内追加通过。316590 通过 456 项测试，相关作业均已结束，当时 maggard 的空闲资源更多。运行 `python3 -B rust/reports/9cd/check.py` 核验[报告](reports/9cd/README.md)。下一步 R11 自然达到显式膜簇回退的独立对照。

## 9ce 恢复点

2026-12-20，`b8c56f1`。316600 复现 #100，修复后 316603 和 316606 的 12 组全部通过，9 组自然进入回退。316604 至 316608、316610、316611、316613 至 316624 共 19 项同版回归完成，456 项原有测试和一项新增测试通过，21 张表与归档相同。每次比较队列后均选用 maggard。运行 `python3 -B rust/reports/9ce/check.py target/pbs` 核验[报告](reports/9ce/README.md)。下一步 I06 点粒子共享标签和独立标签的串行续跑。

## 9cf 恢复点

`8dadbab` 的 316626–316629 通过[可观测量和双向续跑](reports/9cf/README.md)、458 项测试和两张原表。316625 的 C++ 追加比较已修正。

## 9cg 恢复点

`621da3f` 的 316630–316632 复核[轮换种群传输](reports/9cg/README.md)。162 轮回复共 14396 字节。保持确定性 MPI 的有序裁决。

## 9ch 恢复点

`7ed6381` 的 316633–316637 通过 [P7](reports/9ch/README.md)。见[命令](TESTING.md#point-labels-worker-updates-and-directed-mpi-rounds)。下一步按 #101 的 P8 验证三维分区和长复合物。P9–P11 及原有模型例外继续跟踪。

## 9ci 恢复点

`ec16ed5` 的 316638 通过 [P8 三维分区](reports/9ci/README.md)，316639 通过 462 项测试。见[复现命令](TESTING.md#cartesian-ownership-and-contact-snapshots)。下一步 P9 用单个位点可逆点反应在归属进程间协调，连续验证竞争、结合、迁移和解离。保留 P10、P11 和其余模型验证。

## 9cj 恢复点

`fb154b6` 的 316640–316645 通过 [P9 竞争与解离](reports/9cj/README.md)和确定性回归。见[命令](TESTING.md#distributed-point-dynamics)。P10 从种子 1 的 2 进程第 3 步迁移后拆分，同进程数及换进程数恢复，验证分片、负载和通信。P11 先记录判据再运行统计对照。

## 9ck 恢复点

`15126cb` 的 316646–316649 与 `67feda8` 的 316650–316652 见 [P10 和 #103](reports/9ck/README.md)及[命令](TESTING.md#distributed-shard-continuation-and-balance)。P11 判据已在 `d563d0b` 固定，316653 的 `f3eca3b` 首轮七项通过。继续用同版源码完成双节点扩展、统计和确定性回归。

## 9cl 恢复点

`a3235bc` 的 316654–316657 和 316659–316682 完成 [P11](reports/9cl/README.md)，共 28 个作业，464 项测试、33 项表格核对，七项预登记比较通过。见[复核命令](TESTING.md#distributed-ensemble-and-scaling)。范围限盒内自由点和单条可逆点反应。继续 I05 速率变更及 I04、R07 与种群更新的组合，后续改动需同版复核。

## 9cm 恢复点

`765c925` 的 316683–316685 通过[宏观与内禀速率交替更新](reports/9cm/README.md)及 465 项功能测试。见[复测步骤](TESTING.md#changing-rate-conventions)。下一步双位点生成、移除、状态切换和续跑。

## 9cn 恢复点

`6a78f46` 的 316703–316707 通过 467 项功能测试、宏观速率及实时迁移复测。[双位点种群对照](reports/9cn/README.md)保留常规参考的 13/24 和诊断副本的 24/24，覆盖 #104–#109。原生 v24 记录可移除单体的抽样顺序。

## 9co 恢复点

`04cb026` 的 316710 复核 316709 的 [24 次混合 MPI 回传](reports/9co/README.md)，覆盖 #110、#111。见[两阶段命令](TESTING.md#stateful-populations-and-mixed-mpi)。下一步处理双位点种群变化的串行交换，保留不能恢复身份、顺序或接触历史的限制，之后做同版回归。

## 9cp 恢复点

48f98d9 和 8a03a61 的 316712–316716 见[串行双向交换](reports/9cp/README.md)及[复核](TESTING.md#two-site-population-exchange)。468 项功能测试通过。第一步诊断参考双向各 24，第三步保留 2 例无 RX1 的拒绝。下一步 I06 独立状态反应观测量及同版回归。

## 9cq 恢复点

1139755、27813cc 的 316717–316721 通过[独立状态观测量](reports/9cq/README.md)和[并行复核](TESTING.md#observing-independent-switches)。#112 涉及单标签零时刻行。6fcf1ea 补齐离线并行包示例所需的消息与测试模块（#113）。从 316722 开始在该版本做同版回归，包括统计、扩展、归档包和跨语言对照。

## 9cr 恢复点

2026-12-21 的[同版回归](reports/9cr/README.md)使用 6fcf1ea。316722–316759 共 38 个作业，包括 36 个固定版本作业、主验证和其他输入两个逐文件比对的作业。316761 增加 75 组 Rayon 复核。全部成功。469 项功能等测试、41 张表、4096 个种子、七项统计判据、两套离线包和 23 个主模型通过。另有 66 项短程通过和 2 个预期诊断。复核用[候选命令](TESTING.md#candidate-6fcf1ea)。本地并行源码包在 target/pbs/316732.bcm11，串行、MPI、数据工具和 API 文档在 target/pbs/316733.bcm11。

后续保留 #80、#87、#105、#106 差异、旧存档身份缺失和两个输入阻因。独立分布式运行目前限盒内点模型。审查原进程存档、完整下游工具和更广的统计范围后再考虑生产替换。#98 和 #102 为重写后的独立选项。未推送或切换默认程序。

## 9cs 恢复点

316763 在 6fcf1ea 上复现 #114，密集多锚点重试改变了第 9296 步结果。bfd3eab 恢复整簇回退并把该用例加入常规测试。316764、316765 通过 69 项物理测试及 470 项常规测试，316779 的 48 组混合半径初始化与 C++ 一致。[41 个作业](reports/9cs/README.md)重新核验了并行、存档与发行包。后续采用 9ct 版本。

## 9ct 恢复点

2026-12-21。8e93d93 修复 GUI 的 Dr 默认值和隐式脂质位置（#115、#116）。316808 的真实导出暴露了 #117。f39e5a9 允许带接触参数的无反应体相模型，转移表保留零计数及空寿命。316837 完成两组 Rust 续跑，C++ 仅完成盒形对照。4d65041 的 316852 核对盒形重复末次观测、球形原生续跑、GUI 首位导出、PDB 及 375 个旋转向量。

[同版复核](reports/9ct/README.md)包括[36 个主作业](reports/9ct/jobs.tsv)和[6 个补充作业](reports/9ct/supplement.tsv)。471 项常规测试、69 项物理测试（有重合）、48 组初始化、41 张表、4096 个种子的三种布局、7 个统计判据、23 个主模型、66 项次级短程和 75 组 Rayon 对照通过。另有 2 个预期输入诊断。316809 打包串行、MPI、数据工具和 API 文档，316825 打包离线并行源码。均保留在 target/pbs 对应作业目录。

从仓库根目录按[复核命令](TESTING.md#candidate-f39e5a9)检查恢复点。保留 #80、#87、#105、#106 和旧存档身份限制。生产替换前需确认参考差异的验收口径及两个输入文件的科学参数。原 MPI 定期存档输出在基线中关闭，不从邻居消息推断完整续跑状态。现有独立分布式执行限指定盒内点模型。长期寿命研究、#98 及 #102 独立保留。默认程序未改。

## 9cu 恢复点

2026-12-21。5a6f546 修复 #118 的 PSF 标题计数，dc19810 加入跨版本分段核对。[44 个作业](reports/9cu/README.md)通过。316854 的串行、MPI、数据工具和 API 文档包与 316869 的离线并行源码包都在 target/pbs 对应目录。316853 与 316874 各跑 92 组，316888 对照 368 个 PSF，只有标题数字发生改变，92 个 200 步末态摘要一致。316860 的 36 次扩展测量复核了每个进程的绑定。316861 复现预登记统计结论。

从[候选复核命令](TESTING.md#candidate-5a6f546)和[矩阵](FEATURE_MATRIX.md)恢复。当前保留两项输入诊断、#80、#87、#105、#106 和旧存档差异。旧版进程周期文件缺少可核验的完整样本。未改变默认命令或部署。科学参数和生产兼容性决定不阻塞下列 MPI 工作。保留 #98、#102 为独立后续选项。

## 101 排期

2026-12-21 重新核对 [GitHub #101](https://github.com/LifeWorks/GROOVE/issues/101) 正文和评论。远端仍开放，五项均未勾选。按 [P7–P11 工作清单](PLAN.md#issue-101-work-list)和[复核命令](TESTING.md#issue-101-review)继续。保留 Open MPI、显式启用的分布式模式，以及串行、Rayon、确定性 MPI 和混合模式的精确对照。

1. P7–P9 已重核 316865、316864、316863 对应的归档。覆盖 42 条进程交换记录、93 个进程帧及 12 次跨区成键、迁移和解离。沿用现有实现及测试。
2. **下一项为 P10 等待时间测量。** 316862 的两个进程分别记录了 388 次 alltoall 系列调用和 69 次 allgather 系列调用，根进程收集和广播均为零。现有阻塞通信计时包含等待和序列化。分开记录等待、打包及解包，核对启用计时前后的空轮、负载重分配和迁移后分片续跑。
3. P10 完成后直接进入 P11。沿用[预登记方案](reports/9cl/protocol.md)，重做 316860、316861 的扩展和统计对照，并以同一提交复测确定性路径。双点十步结果不外推至其他规则。
4. 每阶段记录版本、PBS 作业、结果、限制及下一项。#101 的分阶段证据链接和最终关闭仍待同步。本轮仅更新本地计划与恢复记录，未改动远端 Issue。

## 9cv 恢复点

2026-12-21，求解器 `13921dc776d31ab8311ad64e7c1109415c39494c`。每次提交前查看 maggard、craven、capybara、kevlishvili、zeke 的排队和可用资源，按作业需求选择。参见[调度](TESTING.md#queue-selection)。

1. P7–P9 的 317017、317019、317020 分别复现 42 个进程轮次、93 个进程帧和 12 次跨域成键后迁移及解离。317021 串行离线续跑和 317023 的 24 条 C++ 回传通过。
2. [P10 已验证](reports/9cv/EXCHANGE.md)。317017 和 317018 比较开启与关闭交换计时的结果。395 个进程步、105 行全程统计、79 对输出逐项一致。按[验证步骤](TESTING.md#exchange-timing-controls)复查。
3. P11 使用相同提交。317022 常规测试 472 项通过。317028 的三种布局复现同一批 4096 个种子及七个区间。317027 完成双机扩展，复核 36 次启动的 84 条进程绑定。强扩展四进程单线程加速比 2.9364，双线程 2.3456。范围为自由扩散和迁移。
4. [44 个作业](reports/9cv/README.md)全部通过。按[复核命令](TESTING.md#candidate-13921dc)检查 41 张表、两组输入清单、75 组 Rayon 对照、两个离线包、92 组 200 步续跑和 368 份 PSF。317039、317047 在 zeke 启动失败，改投 317064 和 317065 通过后清理挂起任务。
5. **下一项 O04**。沿用 317026 的包和 316507 的参考，先覆盖 GUI 反应表单、实际导出和原生拆分，扩展下游工具的旧格式对照。保留 #80、#87、#105、#106、两个输入诊断及旧存档限制。#101 证据已在本地按阶段列出，未在远端发布或关闭。

## 9cw 恢复点

2026-12-21，O04 GUI 反应。作业使用实际 Tk 表单、虚拟显示和未经手改的导出文件。参考程序来自 316507。保持 [9cv](reports/9cv/README.md) 为最近整套同版基线。

1. 317066 的驱动将模型输出和源码目录同名，改用 `model-` 前缀。317068 复现 #119–#124。317084 复核旧 GUI 的 28 项差异和七个无法加载的模型。
2. `8181bf6` 修复标签、角度、下拉框、分数取整、箭头和无效选项。317074 的 50 项检查通过。#125 的分派修正 `e9e0cbb` 后，317076 的生成、删除和状态切换通过。
3. `c3f239a` 接受居中可旋转的体相单位点模板，保留转移表和变速历史。317078 的八个模型直跑与 4→10 步续跑一致，拷贝数和矩阵对照通过。初始接触模型在第一步成键。原 child 例未观察到生成。保留 C++ #7、#8 差异。
4. 317079 通过 477 项常规测试，317080 通过 69 项有重叠的物理对照。317081 和 317082 的表与 9ci、9cj 一致。
5. 317083 的 [GUI 驱动](pbs/gui_reactions.pbs) 加入快速解离及同类成键，十组模型的 110 帧坐标、末帧、拷贝数及转移表通过。删除模型的两处帧头计数、一次顺序差异和所有模型重复的末帧分别对应 #7、#8。
6. `b87c1a6` 修复 #127，317085 复核带标签的反应。独立亲本生成 #128 在 `cf7da14c8eda80d88ddab3d74c0bd76261484077` 实现。317087 的 50 项表单、17 个模型、187 帧和末帧 PDB 转换通过，亲本例新增 13 个粒子。317088 常规测试 481 项、317089 物理对照 69 项、317090 状态标签并行测试 18 组通过。
7. 317092 在对照前遇到同名目录，`afbc27c` 修正 MPI 驱动。317094 的 83 个并行段共 1,162 份文件与串行输出一致。见[9cw 报告](reports/9cw/README.md)及[复核命令](TESTING.md#gui-reaction-controls)。
8. **下一项 I04 和 R07**。保留 317083 的 convert 和 reverse 原始结果，分开检查 #126 的 C++ 计数、坐标、状态和守恒。实现单位点接触切换后核验原生和多进程续跑，再回到旧格式消费者和同版回归。

## 9cx 恢复点

2026-12-21，I04、R07。保留 316507 的盒内原程序和 311745 的球内参考。仅在作业副本中分离 #126 的物种计数和 #131 的球内位移方向，将 #130 的首条逆反应改写为两条等价单向声明进行独立比较。参见[驱动](pbs/contact_states.py)。

1. 317096 的原版球内程序未完成，采用已有的球形参考。317097 的 120 例中，C++ 仅修正计数后轨迹和存档不变，17 例计数改变，22 例拆开反应方向后有变化。Rust 在有旋转时多消耗三次高斯抽样，7 例分叉，`eb62b64` 修复 #129。
2. `f56b6ad` 增加游离点接触切换。317098 的 120 例中 107 例通过，新出现 10 个连续切换差异及 3 个球内距离差异。317099 的两个新 GUI 导出均可运行，旧参考差异保留。317100 的 483 项功能、317101 的 69 项物理对照通过。
3. `14f62fe` 通过原生 v28 和 v29 保存上一方向的相遇核编号并恢复存活权重，修复 #132。317102 的 136 例中剩 6 个不同扩散常数的质心差异及 1 个球内后续接触差异。为后者同时应用 #130、#131 的独立诊断。
4. `40a29b645f46f34ff28bdeda9ca5f2e74eb05be2` 保留接触切换前的质心，修复 #133，增加 1∶3 质量比。317104 的 17 组 GUI 回归通过。317103 的 144 组方向、几何和拆分对照通过，48 个模型种子组合发生 54 次状态改变。#126 影响计数 28 组，#130 影响方向 22 组，#131 影响位移 14 组，分别有交集。
5. 317105 的 484 项功能、317106 的 69 项物理对照和 317107 的 18 组状态标签通过。317108 的 83 个 GUI 并行段与旧表完全一致，317109 的 432 个接触并行段共 6,048 份文件与串行输出一致。317111 在 `7472ce6` 复核 9cw 和 [9cx](reports/9cx/README.md) 原始产物通过。见[命令](TESTING.md#contact-state-controls)。
6. 下一项推进 O01 的独立亲本生成、转移表和串行存档交换。保留 #126、#130、#131 的原参考差异，后续统一版本回归。

## 9cy 恢复点

2026-12-21，O01，[串行交换报告](reports/9cy/README.md)及[复核命令](TESTING.md#gui-serial-exchange)。

1. `b496e8b` 加入独立亲本生成和空转移表交换。`6db020e` 保留点对的转移表、寿命及各组计时。317114 的 486 项功能、317115 的 69 项物理通过。317116 的 153 行末次打印结果和 GSL 一致，但移除后 Rust 自己导出的文本会重编号。
2. `e4a8fdd` 修复 #134 和 #135，独立移除时加入 RX1 存活编号及可选 RO1 全局抽样顺序。27 个拆分点通过。零速率控制有 25 个粒子。另加清空后再生成的输入，第 1 步清空，第 3 步产生 ID 1。
3. `50311f7` 补充 C++ 对可选编号数据的传递。317142 实际沿用旧程序，30 组编号均不同。`e72f9ea301c96ba6a15928efeff72496864d7260` 修复 #136 构建依赖，317143 验证实际重新链接。
4. 317144 GUI 通过。317146 按 `7b6875059434d44a680b4964c3bd2d299ba35007` 驱动在第 1、4、8 步拆分，221 行打印输出和随机状态一致。153 份 Rust 快照中 71 份完全相同，80 份仅坐标末位不同，2 份旧文件缺少原编号。30 组独立续跑中 132 对编号和随机状态一致。317145 功能 489 项、317147 物理 69 项、317148 串行离线构建及续跑通过。317149 在 `9f2a336` 复核报告及原始文件通过。
5. 下一步推进 O04 旧格式轨迹读取，保留 #7、#8 原始文件及严格解析路径。后续继续 I04、I06、R07 和其余功能矩阵的局部缺口，通过同版 P0–P11 后再评估验收范围。

## 9cz 恢复点

2026-12-21，O04，[旧格式轨迹导入](reports/9cz/README.md)、[命令](DOWNSTREAM.md#legacy-xyz)和[复核](TESTING.md#legacy-xyz-matrix)。

1. 96e9f28 的 317150 通过 493 项功能测试。317151 使用驱动 31e5e6b 和 317144、317103、317146 的原文件，358 份输入、3,734 帧、41,081 条坐标全部通过逐字节、严格 CSV 及末帧 PDB 核对。
2. 按模型和完整计数行修正 73 个长度，去掉 191 个完全相同的重复尾帧。保留 #7、#8 的原始输出和严格命令行为。仍须提供匹配的观测表，不推断编号或更改存活者顺序。接触对照沿用 9cx 的限制。
3. #137 跟踪远端串行检查。c2adf12 的 317153 通过四组分区续跑和通信统计，317154 通过跨域捕获、迁移和释放，317152 发现一处测试参数需简化，已在 f541269 修正。
4. 接着做 I04、I06、R07 接触切换的观测标签、原生恢复和并行对照。完成更多局部工作后再跑同版 P0–P11。

## 9da 恢复点

2026-12-21，[串行 CI 与逐步重放](reports/9da/README.md)和[命令](TESTING.md#anchor-replay-and-serial-ci)。

1. 317156 对 9cz 的 358 份原始产物复核通过。#137 修正后 317155 通过。#138 追踪 GitHub 在第 37,792 步的跨平台差异。
2. 317158 用 3bda2f2 生成 16 份参考状态，15 个已有摘要全对，补充 72,929 步的摘要。07f9a56 的 317160 通过 582 项串行检查，16 组精确重放通过。GitHub 50864748485 通过，12 组完全一致，另 4 组共 7 个浮点值有差异，最大绝对差 7.11 × 10⁻¹⁵。后续跨平台阈值由 1e-11 收紧到 1e-13。原有事件、连接、随机数和原生读回的精确要求保持不变。
3. 下一步核对带标签的接触反应并行续跑。保留 9cv 为整套同版基线。

## 9db 恢复点

2026-12-21，I04、I06、R07，[接触净计数](reports/9db/README.md)和[命令](TESTING.md#signed-contact-observations)。

1. fc2723e 加入有符号计数，单个可逆规则反向减一，两条单向规则分别加一。v30、v31 保存按标签排序的计数。317161 通过 584 项串行测试，317165 通过 495 项发布构建测试，两组有重叠。317166 对 9da 文件复核通过，0bf1be6 的 GitHub 50865518179 通过。
2. 驱动 6dcbcc8，317163 在 317103 的 80 组接触输入上核对 42 次正向、12 次反向变化，9 组出现负值。原版直接比较 69/80，通过分方向及已有修正的对照为 80/80。11 组差异均涉及 #130。保留 #126、#131 的参考限定。
3. 317164 的 240 个确定性并行段共 3,360 个文件与串行一致，317167 原始文件复核通过。9cv 仍为整套同版回归基线。
4. 新建 #139。GUI bind 的 v26 存档追加 C 的可逆接触规则后，读取器先按子模型判断版本，导致父存档被拒绝。先修复 I05，再测多次变速、带标签续跑及 I06 生成和移除标签。

## 9dc 恢复点

2026-12-21，I05、O01，[追加与变速](reports/9dc/README.md)及[命令](TESTING.md#contact-rate-and-template-continuations)。

1. 813570a 修复 #139、#140，按原模型读取父存档并保留转移表输出间隔。317188 串行 588 项、317192 发布构建 499 项通过。317189 至 317191 共 80 组原追加和变速对照通过。ecf2d48 修复 #141，先验证 C++ 父模型，再应用原生追加。317193 串行 588 项通过。
2. 驱动 52e175c。317196 的 136 组输入、1,280 组观测、464 个转移时点全部通过。24 个 C++ 父存档的两种导入顺序逐字节一致，与原生父存档对照时 6 个完全一致，另 18 个的最大数值差 3.56 × 10⁻¹⁵。317195 识别到坐标差异传播至相遇权重，随后逐值复核，离散状态和随机字完全一致。
3. 317198 的 408 个并行段、6,056 个文件与串行一致，317202 原始产物复核通过。v32 至 v35 记录变速后的接触历史。原生接触存档仍不可导至 C++。
4. 继续 I06 的独立生成与移除标签，对照 317199 的 44 组原始输入。继而推进矩阵其余局部缺口。全量同版基线仍为 9cv。

## 9dd 恢复点

2026-12-21，I06、O01，[独立生成与移除观测](reports/9dd/README.md)和[命令](TESTING.md#independent-population-observations)。

1. b965421 通过 317201 的 590 项测试、317204 的 501 项功能测试，范围有重合。v36 和 v37 按名称记录有符号计数，v37 另存移除顺序。
2. 317199 在原版 C++ 保存 44 组、392 帧，包含 25 个负数。317203 的续跑计数表比较误报见 #142。ddd37e2 修正脚本，317206 三条交换路径各 132 组的计数、观测和随机状态均匹配。旧 C++ 父文件的末帧中 39 个完全相同，93 个差异已分类，坐标差最大约 7.11e-15。
3. 317207 的 308 个 MPI 段共 5,516 个文件与串行相同。317208 核对 28f4b68 归档及原始输出通过。
4. 继续 I06 动态点对模型的生成与移除标签，分别测普通通道和耦合解离，再检查混合状态反应。9cv 仍为最近同版 P0–P11 证据。

## 9de 恢复点

2026-12-21，I05、I06、O01，[动态生成移除](reports/9de/README.md)及[命令](TESTING.md#dynamic-population-labels)。

1. dc40815 的 317223 通过 596 项串行测试，317224 通过 507 项功能测试，两组有重合。v38 记录点对模型原布局及有符号计数，保留标签首次声明时的起点。317221 通过 #145 的两次变速间追加同名规则测试。
2. 317210 原版与 317216 临时修正副本各 96 组。#143 导致原版 8 组初始化有偏差。317217 发现 #144 的 93 个旧文件拒绝，317219 在 a6eae1b 全部恢复。317222 再用明确的生成计数恢复 20 个末帧编号。
3. 317222 调整对照的 288 个续跑点均通过。原版 264 个通过，另 24 个按 #143 明确拒绝。317227 的 288 个 MPI 段共 5,952 个文件全部逐字节匹配。317231 复核 16e8f4f 原始文件，调整对照 236 个末帧完全一致，40 个缺退休编号，12 个坐标差最大约 2.84e-14。
4. 下一步核对 317226 的双向状态计数和 cdc7820 的 317228 至 317230，再做独立状态与生成移除的组合。后续覆盖 P0–P11 和 #101，#98、#102 留在整个重写之后。

## 9df 恢复点

2026-12-21，I06、O01，[自由状态变化和解离联动](reports/9df/README.md)与[重跑命令](TESTING.md#coupled-state-labels)。

1. cdc7820 的 317228 通过串行流程 598 项，317229 通过功能测试 509 项，两者有重合。v38 可在 v26 的点对布局上保存自由变化和解离联动共用的计数。
2. 317226 的 120 个原版 C++ 输入共 1,200 次采样。按上一步的结合状态独立重建，60 组发生联动，36 组自由变化，24 组没有变化。317230 全部复现，360 个切点的双向续跑计数、标签和随机状态均一致。
3. 317232 的 360 个并行段共 7,800 个文件逐字节一致。317239 在 6a81753 复核原始输出。C++ 导入后的 288 个末态完全一致，其余 72 个仅有坐标差，最大约 1.78×10⁻¹⁵。

## 9dg 恢复点

2026-12-21，I06、O01，[独立变化与生成移除](reports/9dg/README.md)和[重跑命令](TESTING.md#mixed-independent-labels)。

1. 1af6463 的 317235 通过 599 项串行测试，317237 通过 510 项功能测试，两组有重合。317233 保留原版，317234 复用 316705 的 #105、#106 对照。48 组共 424 个采样有参考差异。317236 的 128 组与调整对照完全匹配，80 组也与原版一致。
2. 317238 的 896 个并行段共 18,560 个文件全部匹配。317250 的 #146 在 89e757a 修正，317251 通过原始文件复核。1,408 帧中 232 帧在移除时整粒子顺序不同，坐标和重复次数一致。4 组 C++ 重复末帧也有此现象，见 #148。
3. 接下来核对混合模型的双向串行存档，以及旧存档在全部移除后的计数 #147 和 #148 的下游读取。

## 9dh 恢复点

2026-12-21，O01、I06，[混合模型串行交换](reports/9dh/README.md)和[命令](TESTING.md#mixed-point-exchange)。

1. e6a8ff7 按声明顺序恢复绝对编号，按记录类别恢复相对编号，支持独立状态与生成、移除、亲本创建混用。317246 通过 600 项串行测试，317247 通过 511 项功能测试。#147 修正在 5895e8e，覆盖旧存档全部移除后再恢复。317249 和 317252 结果表一致。
2. 317257 在 6f7b40d 验证原始文件。384 个切点均可精确回读 Rust 导出。调整对照 C++ 读两种文件的轨迹、计数和随机状态均相同，Rust 读调整对照后 84 个末态精确，其余仅涉及坐标末位、旧文件缺失的编号和全局顺序，按可移除类型筛选的顺序完全一致。原版 268 个切点与调整对照一致，40 个因 #105 拒绝，76 个因 #106 分叉。

## 9di 恢复点

2026-12-21，O04，[旧版轨迹末帧](reports/9di/README.md)和[命令](TESTING.md#terminal-xyz-compaction)。

1. 3f3ebad 修正 #148。在有移除导致的旧长度时，允许末帧重排完整粒子，保留首帧的中心和位点顺序。317253 通过 601 项串行测试，317255 通过 512 项发布版功能测试，两者有重合。
2. 317256 的 2,622 份原始及续跑文件共 19,126 帧，580,857 个坐标行。317258 在 ff42e34 复核全部原始文件，旧 358 行与 9cz 归档相同。混合模型有 32 个重排的重复末帧。424f346 远端备份通过 GitHub 50880088051。
3. 下一步为 P01、P9。扩展盒内独立分布式点反应的多规则竞争、不同半径、释放及跨进程恢复。保留 P0–P11 同版回归、#101 及 07:00 CST 收尾。#98、#102 待重写全部完成后再考虑。

## 9dj 恢复点

2026-12-21，P01、P9、P10，[竞争归属及分片](reports/9dj/README.md)和[命令](TESTING.md#distributed-pair-competition)。

1. f39b636 的 317260 通过 602 项串行测试，317261 通过 513 项功能测试，两者有重合。317259 复现 317020 的单规则 16 行。多规则共用串行配对表和最大截断半径，按类型匹配结合、释放、重抽以及分片中的历史权重。固定数量下按模板编号区间恢复远端类型。
2. 317262 运行 132 组，317266 在 68f82a5 复核 3,396 帧、113 条历史。全规则四进程对照的四个种子共 80 次跨分区结合、97 次释放及 41 次二聚体迁移。规则逆序结果不变，移除 R–R 后没有该产物。

## 9dk 恢复点

2026-12-21，P11，[四点竞争](reports/9dk/README.md)和[命令](TESTING.md#distributed-competition-ensemble)。

1. 2085c6a 在采样前固定 8,192 个种子、10 步、13 项指标、容差和判据。317263 在编译时发现 #149。140a92e 修正后，317264 三种配置的每个种子数据一致，13 个区间均在预定范围内。A–R 平均占据数比串行高 0.01871，区间 [0.00618, 0.03125]。保留此偏差，不能据此推断长时程和其他密度。
2. 317265 的原有双点 4,096 个种子和 7 个区间逐字节复现 317028。317267 在 26c803b 完成归档复核。后续同版回归需同时运行两个方案及性能对照。
3. 下一项 P03、P10。分布式模式接入各进程自写的计数、直方图、观测和 CIF，验证空分区、重新分区及改变进程数后输出拼接。保留 #101 全部要求。#98、#102 在整个重写完成后考虑。

## 9dl 恢复点

2026-12-21，P03、P10，[分区输出](reports/9dl/README.md)及[命令](TESTING.md#spatial-owner-output)。

1. 84bbb84 的 317269 通过 603 项串行测试，317270 通过 514 项功能测试，范围有重合。317271 与 317259 的 16 组单规则表一致。上一版 e9b3a1f 在 GitHub 50883188199 通过。
2. f9a80a2 的 317273 验证了 60 个运行段、1,660 帧、414 张表、980 份 CIF，含 207 个空分区帧。关闭分区输出前后，304 对事件、轨迹、观测及存档文件逐字节一致。第 7 步从四进程变为两进程，26 组拼接通过。317275 在 a66f99e 上复核归档。
3. 下一项为 #150。按反应物顺序和稳定编号写各进程已提交的逐步事件。继续检查其他请求的输出、P01 和 #101，重做同版回归。07:00 CST 开始维护前收尾。

## 9dm 恢复点

2026-12-21，P03、P9、P10，[逐步日志](reports/9dm/README.md)及[命令](TESTING.md#spatial-bond-events)。

1. 4822f4e 修复 #150。317277 的 604 项串行测试和 317278 的 515 项功能测试通过，范围有重合。8eac295 已备份，GitHub 50885101335 通过。
2. 317279 运行 aff4e70 的 72 个分段，228 份日志中 99 份为空。共核对 1,185 次结合和 1,060 次解离，包含重复路径。种子 17 下第 2 步取消的解离在 5 条路径均无事件。四进程和两进程合并后按时间串接与单进程相同。317280 在 0023125 复核原始归属和重启。
3. 下一项为 #151 复合体快照、#152 随机流归档及 #153 排除未结合粒子。继续保留 #101 同版验收要求及维护安排。

## 9dn 恢复点

2026-12-21，P03、O04、P10，[复合体快照与随机流](reports/9dn/README.md)及[命令](TESTING.md#spatial-snapshots-and-streams)。

1. 48eee9a 修正 #152，使用 NRDM1 和分片保留种子、步数和粒子状态。757b64c 实现 #151 后，317281、317282 通过旧测试。与串行空数组对照时发现 #153，86b8c35 修正后仅输出已连接的二聚体。317284 通过 606 项串行测试，317286 通过 517 项功能测试，范围有重合。
2. 317283 验证 96 段、2,328 帧、762 份清单、2,238 个分片及 1,320 份 JSON，其中 670 份为空，累计 849 个已结合二聚体。第 6 步从四进程改为两进程再继续，另测同一步结束的空段。9dm 原始事件和拼接表完全复现。317287 在 8fbfb61 复核所有清单、分片和快照。
3. 下一项为 P03 逐步事件合并，支持稀疏轨迹及跨进程数拼接。继续 P01 分区反应扩展、原计划其余部分和 #101 同版验收，#98、#102 保持推迟。12 月 22 日 07:00 CST 开始维护前收尾。

## 9do 恢复点

2026-12-21，O04、P03，[事件合并](reports/9do/README.md)及[命令](TESTING.md#sparse-owner-changes)。

1. 1941a88 增加 `nerdss-data changes --ranks N DIR`。317289 通过 607 项串行测试，317290 通过 518 项功能测试，范围有重合。317291 复现分片和交换对照。521ffa2 的 GitHub 50887212495 通过。
2. 317288 跑了 96 对。每步写出共 2,328 帧，间隔七步写出共 456 帧。两者的 2,599 条事件相同，2,203 条发生在没有轨迹帧的步骤。317292 在 1b50d5e 核验逐进程文件及 9dn 的四张结果表。
3. 下一项为 P01 单位点状态在所有者上的更新、迁移、统计和变进程数恢复，再扩展配对规则。无状态 v1 存档须保持兼容。保留 P0–P11 和 #101 同版回归。

## 9dp 恢复点

2026-12-21，I06、R07、P01、P10，[独立状态归属](reports/9dp/README.md)及[命令](TESTING.md#independent-owner-states)。

1. a9d88e3 支持独立单位点状态、共享观测、迁移、分区表和 NRDM2。317293 修正 #154 后通过 11 项测试及 93 行原有 MPI 对照。317295 通过原分片回归，317296 通过 519 项功能测试。317294 在静态格式要求处失败，3a2d359 修复 #155 后，317298 通过 608 项串行测试。
2. 317299 用 266f409 独立计算 120 个运行段、2,160 帧、5,610 次变化、3,007 次归属切换。最大坐标差 2.67×10⁻¹⁵ nm 以内。285 份清单、780 个分片的状态和累计计数通过。317304 在 fc3fefe 复核原始结果。
3. 下一项为按类型与状态选择点反应，核对远端历史、反向书写的反应物和状态相关的释放。原有无状态分片仍为 v1。

## 9dq 恢复点

2026-12-21，I04、R07、P01、P10，[状态配对](reports/9dq/README.md)和[命令](TESTING.md#owner-pairs-by-state)。

1. 21b8e04 接入按双方状态选择反应的逻辑，按声明顺序记录事件和 JSON，在 v2 中保存远端相遇状态。317300 通过 609 项串行测试，317303 通过 520 项功能测试，范围有重合。317301、317302 逐字节复现 9dp 和 9dj。b365669 的 GitHub 50888533638 通过。
2. 317305 用 1e30ffd 逐步对照同版的 317302。132 段、3,396 帧、4,090 条事件、2,113 个 JSON 复合体和 1,140 个分片通过。113 条相遇历史中 77 条的对方处于其他分区。317309 在 204e7a6 复核。
3. 下一项为游离和解离联动状态变化、取消条件和累计观测。后续继续 P0–P11、#101 和同版回归。

## 9dr 恢复点

2026-12-21，I04、R07、P01、P10，[游离和解离联动](reports/9dr/README.md)和[命令](TESTING.md#owner-release-and-free-changes)。

1. bd752e3 在分区归属端判定游离和解离联动状态切换，取消冲突后再写观测。317306 通过 610 项串行测试，317307 通过 13 项分区测试及 93 行 MPI 对照，317308 通过 521 项功能测试，范围有重合。
2. 317310 用 51944c2 完成 192 段、3,456 帧。712 次游离和 387 次联动变化生效，378 次撤回和 651 次取消解离不增加累计值。直接解码 v2 分片，与分区轨迹、共享和独立标签、1,151 次结合及 1,104 次解离一致。317312 在 0e4bf05 复核。上一批 GitHub 备份核对到 204a4c9。
3. 下一项为分区上的接触状态变化、方向计数和分片续跑。保留 #101、P0–P11 的全部验收范围以及同版回归要求。

## 9ds 恢复点

2026-12-21，I04、R07、O04、P01、P10，[分区接触切换](reports/9ds/README.md)和[命令](TESTING.md#owner-contacts)。

1. 5ced99c 修复 #156，新增 observables 合并和 join observables 拼接。317314 通过 522 项功能测试。841f6ed 把接触切换加入双方投票，移动两端、保留质心、同步撤回冲突、保留旧通道。317315 通过 613 项串行测试，317316 通过 15 项分区测试和 93 行 MPI 对照，317318 通过 524 项功能测试，范围有重合。317317 逐字节复现 9dr。
2. 317320 完成 216 段，定期存档没遇到刚变化的反应通道。317321 在 15cbbe2 增加提前存档，合计 270 段、4,590 帧、486 次提议，独立公式核对 318 次状态变化、48 次撤回及 12 对结合解离。1,674 个分片含 7 条旧通道历史和 43 个负观测贡献。317325 在 5d387c4 复核原始文件。204a4c9 的 GitHub 50892109055 通过。
3. 后续按 5465d93 预先登记的 9dt 方案检查串行和分区统计，继续分区生成、移除、改变进程数续跑和全套同版验证。

## 9dt 恢复点

2026-12-21，R07、P01、P11，[接触切换统计](reports/9dt/README.md)及[重跑命令](TESTING.md#contact-state-ensemble)。

1. 5465d93 在采样前固定方案。2c98937 新增 Simulation::particle_states 及三种布局。317322 在首个样本结束前停止，生成器少算初始帧。180d75c 修复 #157，nItr 改为 11，更新次数仍为预定的 10 次，317323 的 613 项串行测试通过。
2. 317324 三种布局逐字节一致，每种布局含 24,576 行。20 个预设区间全部通过。两种可逆情形末步处于另一状态的概率差为 +0.01477 和 +0.01538，归一化位移均值差介于 −0.01421 和 −0.01147。范围限于双点、十次更新。此前的四点 A–R 偏差仍保留。317326 在 8ae9559 重算全部区间并复核 9dr–9dt。
3. 下一项为真正按空间归属处理独立生成和移除、父粒子创建、稀疏 ID 与续跑。后续继续动态点对、验收矩阵、整套同版 P0–P11 及 #101。保留 #98 和 #102 至重写后。

## 9du 恢复点

2026-12-21，R09、P01、P03、P10，[独立种群归属](reports/9du/README.md)及[重跑命令](TESTING.md#owner-population-edits)。

1. b2824c0 对独立种群模型按归属执行源、移除和父粒子生成，增加稀疏 ID 合并及第 4 版分片。#158 首次集成测试的两项计数汇总违反常规步限制，已用双向分轮交换替代。317328、317329、317330 分别通过 616 项串行、17 项分区和 527 项功能测试，范围有重合。317331、317332 重跑 16 个捕获段和 105 行集合通信对照。
2. 317333 在 9ff80ec 完成 210 段、3,906 个时间点，含 30,516 次生成、29,320 次移除和 2,796 次状态变化。独立核对 61,683 行坐标、1,407 份分片。各进程共 52,350 轮常规通信不含 all-gather。317338 在 dc5ac7a 复核原始文件。
3. 下一项为结合模型的移除和冲突恢复，随后处理带结合的父粒子生成，继续同版回归。前次备份 3f29dad 的 GitHub 50895403737 通过。

## 9dv 恢复点

2026-12-21，R09、P01、P03、P10，[结合和移除](reports/9dv/README.md)及[命令](TESTING.md#owner-removal-during-release)。

1. a8ec3a8 在游离移除后更新邻区，解离联动移除在冲突处理后生效。317335 通过 618 项串行检查，317336 通过 19 项分区测试及 93 行 MPI 对照，317337 通过 529 项功能测试，范围有重合。
2. 317339 在 13b26fe 核对 231 段、4,095 个时间点。114 次游离移除、276 次联动移除和 531 次恢复均符合独立抽样。558 次结合、537 次解离，与完整轨迹和稀疏日志一致。1,596 份分片中有 439 条负观测贡献。317341 在 741f3dd 复核原始文件。
3. 后续为结合体系新增粒子的位置冲突、跨域的新生伙伴历史，以及分区动态种群的统计和整套同版回归。

## 9dw 恢复点

2026-12-21，R09、P01、P03、P10，[结合模型的父粒子生成](reports/9dw/README.md)及[命令](TESTING.md#parent-placement-with-binding)。

1. a2cae9f 按亲本编号分配新编号。游离亲本和新生粒子当步停留，结合亲本可解离或随二聚体移动。对新生粒子并发接触按编号重试，失败时保留原有状态。317342 通过 620 项串行检查，317343 通过 21 项分区检查及 93 行 MPI 对照，317344 通过 531 项功能检查，范围有重合。
2. 317347 在 ad409f0 核对 198 段、8,832 次生成、5,558 次移除、1,954 次碰壁、2,622 次位置重试及 5,039 条涉及新生粒子的跨区接触历史。317345 重复 9du 的 210 段，全部输出一致，通信轮数增加 9,816，消息增加 11,376。317350 在 afb1d28 复核 9du 至 9dw。上次备份 f2bfc88 的 GitHub 50899639275 通过。
3. 981326f 在采样前固定三组种群统计判据。后续将放置失败信息并入已有通信，验证不同布局与每项统计，再推进分区续跑追加与变速。

## 9dx 恢复点

2026-12-21，P01、P11，[动态种群统计](reports/9dx/README.md)及[命令](TESTING.md#paired-population-statistics)。

1. 预登记 981326f。317348 在 a09ee05 运行游离亲本、结合亲本及混合模型，每组 8,192 个种子。单进程、双进程各两线程、四进程换网格三套文件相同。32 个差值区间均在预设界内且包含零。混合模型平均移除数差 −0.03723，区间 [−0.08858, +0.01412]。限单亲本十步。
2. 317349 复现 9dt 的全部逐种子表和 20 个区间，317354 在 9e4f70b 重算两批区间并核对原始作业。后续核对合并放置通知后的通信开销、全部生成记录和 P11 结果，再推进分区续跑追加与变速。

## 9dy 恢复点

2026-12-21，P01、P10、P11，[放置与编号分配](reports/9dy/README.md)及[命令](TESTING.md#population-exchange-counts)。

1. 3248d46 将首次放置失败通知并入编号分配。317355 通过 620 项串行检查，317356 通过 21 项分区测试与 93 行 MPI 对照，317360 通过 531 项功能测试，范围有重合。
2. 317357、317358、317361 的 639 段复现 9du、9dw、9dv。独立及含结合模型分别减少 11,376 和 18,294 条消息，合计减少 474,720 字节。317359 复现 9dx。317367 在 47f5f66 复核各进程通信记录。
3. 已推送 e9d5ae6。后续为分区续跑的时间表、连续变速及追加输入，再进行同版回归。

## 9dz 恢复点

2026-12-21，I05、P01、P03，[分区时间表与变速](reports/9dz/README.md)及[命令](TESTING.md#distributed-schedule-and-rate-edits)。

1. 705f627 支持分区续跑按顺序应用时间表与可逆点对变速。NRDM5 与 v5 分片保存上次完成模拟步所用速率的标识，零步保存不会覆盖。317362 通过 622 项串行检查，317363 通过 23 项分区测试和 93 行对照，317364 通过 533 项功能检查。317365、317366 复现 16 次结合运行和 105 行通信对照。
2. 317369 在 e13483e 运行 270 段。317384 在 c9cbf87 扩展到 360 段，新增种子 5 覆盖反向变化。1,928 次权重更新的最大绝对差小于 6.67×10⁻¹⁵，64 条沿用旧速率，8 条随停用退出。317396 在 7bc090a 复核 9dy、9dz。备份 e9d5ae6 的 GitHub 50901953031 通过。
3. 后续核验分区的多批追加与变速。#159 涉及追加后立即关闭反向反应并保存，#160 为串行原生路径合并应用文件的独立问题。

## 9ea 恢复点

2026-12-21，I05、P01、P03，[分区多批追加](reports/9ea/README.md)及[命令](TESTING.md#ordered-additions-and-contact-retirement)。

1. a255e9a 修复 #159。已有分片按保存时的模板读取，追加时保留旧接触所用速率，停用的反向接触退出。NRDM6 记录每一批的起始编号。317385 通过 625 项串行检查，317386 通过 26 项分区检查与 93 行对照，317387 通过 536 项功能检查。317388、317389 复现 198 段生成和 360 段变速结果。
2. 317399 使用 510b9a0 复核 288 段、1,392 个时点、3,184 个分片，独立重放 2,480 次追加和 345 次放置重试。317408 在 2c679d0 复核 9ea、9eb 原始输出。备份 44e7958 的 GitHub 50905087494 通过。

## 9eb 恢复点

2026-12-21，I05、P03，[追加与关闭接触](reports/9eb/README.md)及[命令](TESTING.md#ordered-additions-and-contact-retirement)。

1. a1bed47 修复 #160，串行原生续跑在核对父模型后统一移除已停用的接触历史。317393、317398 的 200 组串行和 600 个确定性并行段通过，含 24 组 C++ 起点。逐文件复核 8,744 个并行输出。317394、317395 通过 626 项串行和 537 项功能检查，范围有重叠。
2. 依次停用再启用同一方向仍有旧接触恢复问题，已登记 #161。后续验证多次编辑的顺序和立即存档后的结果。

## 9ec 恢复点

2026-12-21，I05、P01、P03，[关闭再启用](reports/9ec/README.md)及[命令](TESTING.md#reactivating-contact-directions)。

1. 4726652 修复 #161。只检查存档对应版本以后的改动，按文件顺序移除已关闭的反向接触，重新启用后形成的新接触仍可保留。317402、317409 完成 264 组串行对照和 792 个并行段，11,432 个并行文件一致。317403 的 460 个分区段保留 9dz 全部 360 行，2,683 次权重更新的最大绝对差小于 6.67×10⁻¹⁵。
2. 317404、317405、317406 通过 628 项串行检查、27 项分区检查和 93 行对照、539 项功能检查，范围有重合。317412 在 f05afc9 复核原始输出。下一步为 I04 和 R07 的多位点状态选择、切换与双向续跑。

## 9ed 恢复点

2026-12-21，I04、R07、O01，[三至七位点刚体](reports/9ed/README.md)及[命令](TESTING.md#rigid-bodies-with-multiple-state-conditions)。

1. 632e036 支持成键两端的多位点状态和占用条件，按名选择并按输入次序交换。#162 涉及游离状态切换后同一步结合。317413、317414 通过 632 项串行和 543 项功能检查，范围有重合。317415、317417 复现 9bt 两张 24 行表。
2. 317418 在 69d9090 运行三、四、七位点共 108 例，计数、坐标、随机序列及 324 次续跑与 316507 参考相符。123 次成键，102 次解离，48 次辅助位点切换。慢切换组激活后十步内未结合。317419 在 b84a094 核对原始文件。备份 4d8167f 的 GitHub 50908752696 通过。
3. 下一步为多位点整分子生成与选择性移除，常规参考和 #105、#106 诊断对照分别归档。

## 9ee 恢复点

2026-12-21，I04、R07、O01，[多位点生成与移除](reports/9ee/README.md)及[命令](TESTING.md#order-after-whole-body-removal)。

1. 0e4e938 将生成和移除的状态条件扩展至整个刚体。317420–423 通过 633 项串行、544 项功能检查，复现双位点和多位点固定种群结果。cf2d89b 修复 #163，存在替换可能时即使总数增长也需要 RX1 确认身份。317424–427 通过 634 项串行、545 项功能检查，复现 9cn 和 9cp 两套参考。
2. 317428、317429 在 84cb4d0 运行 96 组，普通参考 39/96，加入 #105、#106 的诊断副本 87/96。两套的 192 次原生拆分均通过。诊断副本 192 次 Rust 到 C++ 全部一致，反向 138 次通过、54 次缺失 RX1 正确拒绝。
3. 317430 的初始行次序和 317431 的移除帧次序导致比较中止。317433 在 cf3dec7 只改变初始 RX1，24 对均复现预期。#164 涉及 9 组空位复用，保留无 RX1 参考的坐标分叉。317435 在 76c429d 复核原始文件。下一步为 M09 穿越后的辅助位点及双向交换。

## 9ef 恢复点

2026-12-21，M09、R07、O01，[穿越后的辅助状态](reports/9ef/README.md)及[命令](TESTING.md#compartment-state-transfer)。

1. 317432 的坐标列和速率不适用，不计入结果。317434 在 cfef33e 确认 #165 五例目标状态未重置及 #166 串行物种编号错误。39dda4b 的 317437 修复初始对照，穿越后十例导入仍失败。317438–443 通过 635 项串行、546 项功能检查和四组既有隔室对照，保留 #87 三例边界差异。
2. 78d3d0e 限定 #167 的空标签处理，317444 的 32 组全部通过。317445–446 重现 635、546 项。0c91d71 的 317447、317448 用仅在 PBS 副本保留标签的 C++ 参考。后者加入目标侧切换，暴露 #168 绝对反应编号问题。
3. e09441a 的 317449、317450 分别使用含切换的诊断参考和无切换的常规参考。每套 8 次进入、2 次退出、22 例未穿越。全部 64 条轨迹与 192 次续跑通过。317451–452 通过 636、547 项，范围有重合。317462 在 f033a02 复核原始文件。下一步为 I05 多位点刚体分批追加。

## 9eg 恢复点

2026-12-21，I03、I05、O01，[多位点刚体追加](reports/9eg/README.md)及[命令](TESTING.md#mixed-width-assembly-additions)。

1. de230e6 支持盒内和球内固定种群从 v5、v6、v7 的父模型或中间批次依序添加不同位点数的刚体，并保留已存在的键、计时和状态。317454–457 通过 637 项串行、548 项功能检查，复现两组双位点表格。317460–461 在 f7082f1 重现相同结果。
2. 317458–459 发现 #169，C++ 忽略在键声明后新增的坐标。032c319 修正输入并在 Rust 加载阶段给出行号。317463–464 验证各 24 组，两种追加时序合计 96 次原生续跑、144 次串行交换通过，新增 E 类型共 561 次状态切换。317465、317467 通过 638、549 项，范围有重合。317473 在 11fe22f 逐帧核对了坐标、计数、转移与随机状态。
3. 下一步为 I04、R07 同一产物的多个辅助条件和速率，以及解离后状态与双向交换。

## 9eh 恢复点

2026-12-21，I04、R07、O01，[同一产物的多行速率](reports/9eh/README.md)及[命令](TESTING.md#conditional-rigid-product-rates)。

1. 317474 在 15abdbc 发现 #170。16 行逆速率与第一行差异在 1% 内，旧 Rust 仅对部分表面反应接受。b877be8 的 317475 覆盖四、七位点共 80 例和 240 次续跑，190 次结合、172 次解离。另 8 例超限，Rust 加载时拒绝。C++ 有键的 6 例在运行时拒绝，2 例因未成键而完成。317478 复现 9ed。
2. 317476、317477、317483、317484 有两处过时的拒绝预期。98e3ebc、594013f 保留两例改验通过，新增超限拒绝。317485–486 通过 639 和 550 项，范围有重合。317493 在 cf5e3a9 验证原始数据。6f4ca5d 的远端检查 50915639170 成功。
3. 继续跟踪 #171 多位点和球形条件结合前的接触信息，分别对照全程和三类续跑。

## 9ei 恢复点

2026-12-21，R02、R04、I04、O01，[结合前的接触记录](reports/9ei/README.md)及[命令](TESTING.md#encounters-after-a-competing-join)。

1. #171 的 317479 在 895fc27 有 9/40 例从第二步开始分叉。80a4da6 支持混合位点数、球形和分支复合体的先前活动度与条件重建。317487 的 40 组通过。317488–489 通过 640、551 项。317490–492 复现 9eh 和 9eg 的三张表。
2. #172 的 317494 在 02dd66f 有 40 例丢失无条件接触记录，其中 20 例轨迹仍相符。3e95835 的 317495–496 共 120 条轨迹和 360 次续跑通过。317497–498 通过 641 项串行、552 项功能测试，范围有重合。317499–501 复现 9eg 两张表及 9ca 的 96 组竞争。317502 在 da05cb1 核对原始接触记录、随机状态和坐标。
3. 下一步为 I05 固定种群刚体变速，包括同一步连续修改、停用后重新启用、按原始规则恢复未结束的接触，保留既有点模型和追加行为。

## 9ej 恢复点

2026-12-21，I05、O01，[固定种群刚体变速](reports/9ej/README.md)及[命令](TESTING.md#rigid-body-rate-changes)。

1. 1c17a2d 的远端检查 50918349756 成功。372df84 加入刚体多次变速、已有键处理和原生 v39。317504–509 通过 645 项串行、556 项功能及四张对照表。06c6b54 的 317510 核对 96 例。3d13cb1 修复 [#173](https://github.com/LifeWorks/GROOVE/issues/173)，只清除竞争结合前被停用的条件。317512–516 复现 96 例和 9ei 两张表，646 项串行、557 项功能通过。317511 的重叠条件改速不一致被正确拒绝，f951089 的 317517 改成两行一起更新，80 例通过。
2. 4f6a416 修复 [#174](https://github.com/LifeWorks/GROOVE/issues/174)。317520–521 的 196 例含 20 例重复速率表，286 个 v39 切点，392 次原生及 980 次串行续跑。317522–525 通过 647 项串行、558 项功能测试及两张 9eg 表，各测试集有重合。317526 使用 ADD_LIST 和 CPP_STAGE=0 在发布构建上复现第二步两条键。317527 用 473d740 复查原始存档、随机状态和轨迹。C++ 再次写出时可丢失 BR1，届时须按实际写入阶段恢复。
3. 继续 I05 的交错追加与变速，保留竞争结合、过渡表和新物种初始化，按每个已完成阶段验证。同版回归仍包含 P0–P11 及 #101，#98 和 #102 留待整个重写完成后处理。

## 9ek 恢复点

2026-12-21，I05、M07、R04、R06、R10，[交错追加与变速](reports/9ek/README.md)及[重跑命令](TESTING.md#interleaved-rigid-body-changes)。

1. 701ab12 的远端检查 50921812950 成功。7ef8b2e 的 317528 找到 #175，A–D 解离时 B 可与 C 结合。25736ae 修复后，317531 找到 #176。04100b2 的 317540 复核全表，立即返回 C++ 的 39/48 例匹配。5fe10ab 扩展混合位点结合的盒壁反射，317541 达到 45/48。
2. 1bdcbc7 修复 #177，球内拟结合位置距 D 的位点约 0.699 nm。第九步拒绝两次，第十步再成键。317549 立即与延后返回各 48/48，288 次原生和 336 次串行导入通过。四轮串行和功能测试见报告，317550–551 为 651 和 562 项，范围有重合。317552–556 复现历史五张表。317557 用 890d8f2 复核原始记录及三个分叉帧。
3. 下一步 I05、R08 在有限隐式膜连续追加杆状粒子，验证多阶段存档、盒内与球内模型及原有附着状态。

## 9el 恢复点

2026-12-21，I05、R08，[有限隐式膜连续追加](reports/9el/README.md)及[重跑命令](TESTING.md#repeated-surface-additions)。

1. 96501dc 的远端检查 50924163345 成功。a9a1e62 新增六项定向测试。317558 和 317559 通过 657 项串行检查及 568 项功能测试，两套范围有重合。
2. e73b2c8 的 317560 完成 72 组三批追加、216 个 v11 中间存档和 288 次原生续跑。支持从 v8、v22、v10 或已追加的 v11 进入。盒内和球内各 12 组从头运行的 C++ 对照中，计数、轨迹和每步随机状态一致。317562 用 479580e 复核原始存档，包括 18 个已附着的追加起点。
3. 下一步 I05、R08、O01，从串行母本或中间阶段导入后连续追加，验证回到 C++ 后的轨迹。诊断选项 --serial-add 的复用策略单独验证。

## 9em 恢复点

2026-12-21，I05、R08、O01，[串行交换](reports/9em/README.md)及[重跑命令](TESTING.md#serial-surface-additions)。

1. da17835 的远端检查 50925682937 成功。e4aa48b 加入 SA1 和串行母本导入。317564–565 通过 658 项串行和 569 项功能测试。317563 在球面种子 17 的第四类杆已经存在的母本上发现 [#178](https://github.com/LifeWorks/GROOVE/issues/178)。第 3 步原件和配套随机状态已存入 tests/fixtures/surface_add。
2. 502eece 修复虚拟载体投影。317567 的 24 组共 216 次导入、72 次返回及 24 次 C++ 自读通过。12 组旧球面读取器自读与读回都在第 4 步重现 #9，已保留。317568–569 通过 659 项串行、570 项功能测试，计数存在重合。317570 复现 9el 两张表，317571 用 f53091d 核对原件、192 条 SA1 标记和所有后续轨迹。
3. 继续 I05、R08，支持两种及以上杆共享有限隐式膜时的多次变速，保留已成键与仍有效的接触，验证停用重开及追加穿插。

## 9en 恢复点

2026-12-21，I05、O01、R08，[交错变速和追加](reports/9en/README.md)及[重跑命令](TESTING.md#interleaved-surface-rate-changes)。

1. d26fdd9 的远端检查 50927295824 成功。f65d878 引入原生 v40，保留活跃接触的原速率和最后追加步数。317575–576 通过 661 项串行和 572 项功能测试，范围有重合。317577–578 复现 9em 和 9ej 刚体变速表。
2. f5cd750 的 317579 含 64 组三次变速和两次追加，60 个 v40 切点，384 次原生续跑和 448 次导入通过。原版立即返回 50/64，另 14 组在第 2 步不释放已附着的 A。延后返回 64/64。已建 [#179](https://github.com/LifeWorks/GROOVE/issues/179)。7d851e6 的 317580 只在 PBS 对照副本使用零捕获极限，128 次返回全部一致。317581 用 c8640af 复核全部结果和两份参考的差异。
3. 下一步双杆同时靠近隐式膜时的接触与变速，核对两者附着后的二维行为。随后推进单种杆追加前的变速。保留 #9、#178 和 #179 各自的证据。

## 9eo 恢复点

2026-12-21，I05、R08、R11、O01，[双杆接触与变速](reports/9eo/README.md)和[命令](TESTING.md#dual-surface-captures)。

1. 11b8519 的远端检查 50928849542 成功。317582 为已停止的计时试跑，分组 317583–586 在 130a13f 上覆盖 32 例，其中 25 例完全一致。317584 退出 0，其余三组退出 1。c2180a0 修复 [#180](https://github.com/LifeWorks/GROOVE/issues/180) 的球面重试抽样。4b8f39a 修复 [#182](https://github.com/LifeWorks/GROOVE/issues/182) 的平面角度。
2. 317593 在 72538f3 上发现 [#183](https://github.com/LifeWorks/GROOVE/issues/183) 的平面键长残差导致旧存档导入失败。415cceb 已修复并保留原文件。317599 对比 32 例，计数和随机状态全部一致，逐帧严格匹配为 27/32，保留两例末位舍入、一例平面键长和两例球面锚点差异 [#181](https://github.com/LifeWorks/GROOVE/issues/181)。两次严格比较均退出 1。317607 用 df1ee7b 独立核对全部差异和 6 次成键后导入，退出 0。
3. 317602–604 复现膜模型串行交换、刚体变速和膜模型交错变速诊断三张表。下一阶段为首次追加前的变速。

## 9ep 恢复点

2026-12-21，I05、R08、O01，[单类膜杆先变速再追加](reports/9ep/README.md)和[命令](TESTING.md#surface-rates-before-adding-species)。

1. a7a2513 支持单类分子的 v8 和 v22 变速。317587–589 通过 664 项串行检查、575 项功能测试并复现 9em。f38a86d 修复 [#184](https://github.com/LifeWorks/GROOVE/issues/184) 的累计事件判定，早期允许解离时，即使目前所有解离率为零也能重新导入。
2. ad83102 的 317596 和 317597 验证 32 组、224 个阶段存档、288 次原生续跑和 384 次导入。原版遇到 #179，在第 4 步保留了 10 个本应释放的锚点，退出 1。独立诊断的 128 次返回均通过。415cceb 的 317600–601 通过 668 项串行和 579 项功能测试，两套计数有重合。317605 复现诊断表，317614 用 fa4ce9b 联合复核 9eo、9ep 原始证据，退出 0。
3. 下一步 R11，基于 9bm 和 9ce 的对照检查密集球面簇的自然碰撞回退。逐步核对串行投影和三维弦长、原生拆分、串行导入及随机流。保留 P0–P11 和 #101 的同版回归，#98、#102 继续延后。

## 9eq 恢复点

2026-12-21，R11、R08、O01，[球面簇对照](reports/9eq/README.md)和[重放命令](TESTING.md#spherical-rod-clusters)。

1. 317615–616、317618–627 分离阈值、转角和几何差异。3f47390 接通多类型杆的簇开关。a4fd390、2d79cd4、9bd10a0 和 7a842c7 分别修复 [#186](https://github.com/LifeWorks/GROOVE/issues/186) 同一对位点双计、[#188](https://github.com/LifeWorks/GROOVE/issues/188) 游离杆转角、[#189](https://github.com/LifeWorks/GROOVE/issues/189) 同一步密度和 [#190](https://github.com/LifeWorks/GROOVE/issues/190) 球面接触弧长。
2. 317633–636 为 7a842c7 的两组各 75 例。四项严格坐标检查退出 1。原始 C++ 的 19 例首帧间距冲突归入 #32，另有 [#187](https://github.com/LifeWorks/GROOVE/issues/187) 重试失败后的冲突。保留 Rust 排斥条件。仅修正 [#185](https://github.com/LifeWorks/GROOVE/issues/185) 的球壁反射后，其余 55 例的计数、逐步随机状态和回退次数均一致，34 例自然回退 284 次，坐标最大分量误差小于 7.4e-8 nm。
3. 317628–632 在 8e01eff 上通过，3888297 的 317637–638 通过 674 项串行检查和 584 项功能测试。317639–644 中六张表原样复现，317640 仍为 27/32，退出 1。四例两分支只改变球面接触的距离、权重及摘要。317645–646 关闭跟踪后仍复现严格差异。317647、317658、317659 完成原始文件核对，包括两个参考下各 300 次原生断点、300 次串行自读、56 次导入和 56 次返回。最后复核版本为 32d2891。317197 属于其他工作。
4. 下一步 R08、I05，核验四类杆在平面与球面上的混合释放、再附着和交错变速，逐步核对位点守恒和两种续跑。随后保留 P0–P11 和 #101 的同版验收范围。#98、#102 继续推迟。

## 9er 恢复点

2026-12-21，R08、O01、R11，[四种膜杆的反复解离](reports/9er/README.md)和[重放命令](TESTING.md#four-type-surface-turnover)。

1. 317660–661 发现 [#191](https://github.com/LifeWorks/GROOVE/issues/191) 平面 C++ 少写 724 次结合及 [#192](https://github.com/LifeWorks/GROOVE/issues/192) 球面重复捕获漂移。adda68e、67199db 和 b5557ba 分别启用共享载体、局部坐标变换与反射后的复合体中心。317663、317666、317669 的球面坐标由 17/24 提高到 21/24 再到 24/24。v41 和 v42 包裹 v10、v11 或 v40。旧原生文件继续按原算法恢复。
2. 730ff31 的 317670 核对 48 组的 1438 次结合、1166 次释放、966 次再结合。144 个新断点及 144 个旧 v10 断点逐字节恢复各自终态。球面 72 个返回均与 C++ 自读一致。保留 [#193](https://github.com/LifeWorks/GROOVE/issues/193) 平面第 9 步末位和 [#194](https://github.com/LifeWorks/GROOVE/issues/194) 球面 C++ 自读例外，严格比较 46/48，退出 1。
3. 317664–665 首轮通过。317671–672 为 676 项串行检查和 585 项功能测试，范围有重合。317673–674 重放 9em 和 9el。317675–676 原版仍因 #179 为 50/64 和 22/32，317677–678 独立诊断全过。317680–683 重放 9eq，其中 317683 的 24 组全部通过。修正 #185 的参考在排除 #32 和 #187 后的 55 组均与 Rust 坐标、计数和随机流一致。317668、317684、317685 生成表格，317686 用 9d4ad51 从头复核 9eq 和 9er 成功。
4. 317679 正在重放 9eo，下一步查看 `tail target/pbs/317679.bcm11/job.log`，继续 #193，随后交错切换四类杆的速率。保留 P0–P11 和 #101 的同版验收任务。#98、#102 继续推迟。

## 9es 恢复点

2026-12-21，R08、O01，[平面载体和重复捕获](reports/9es/README.md)及[重放命令](TESTING.md#planar-carrier-and-contact-replay)。

1. 317679 完成 9er 的 32 组双杆对照。球面两例末位差异消失，29 组全通过。修正后的平面重放 317706、317708 通过 15/16。保持三例返回差异，#183 见 box-1.35-1 第 4 步，#181 见 sphere-1.8-832 第 9 步和 sphere-1.8-23 第 3 步。
2. a505c61 修复 [#193](https://github.com/LifeWorks/GROOVE/issues/193)，保留平面载体最初的平移及双位点绝对坐标。317691 和 317699 核对 48 组连续运行，144 个新断点、144 个 v10 断点、144 次 C++ 导入及 144 次自读。返回与 C++ 自读 144/144 一致，对照连续运行仍有 #194，严格结果 47/48。#191 单列。
3. 317692–693 遇到旧版号断言，bef2244 修正。d87fbbe 的 317702–703 通过 677 项串行检查和 586 项功能测试，范围重合。317694–698 和 317705、317707 重放 9bm、9el、9em、9en 和 9ep，原版仍有 #179。1ecd691 的 317725 复核原始记录及旧 9eo 通过。
4. 下一步核对连续三次变速、释放和复捕，分别验证 #179 和 #194。保留 P0–P11 和 #101 的同版验收。#98 和 #102 继续推迟。

## 9et 恢复点

2026-12-21，I05、O01、R08，[四种杆的连续变速](reports/9et/README.md)和[重放命令](TESTING.md#three-surface-rate-changes)。

1. 317701、317709、317710 首次重现两类差异。59797b6 和 b29cbd0 分别加入球面中心对照和强制重编译。316507 的旧 Makefile 仍有 #136，317715、317718 经二进制摘要确认均为原版复测。317714 与 317723 一致。
2. 317716 原版 46/64，317717 只调整 [#179](https://github.com/LifeWorks/GROOVE/issues/179) 释放公式为 62/64，317722 只调整 [#194](https://github.com/LifeWorks/GROOVE/issues/194) 重启时保留复合体中心为 48/64，317723 同时调整为 64/64。仅调整各作业内的 C++ 副本。317721 另核定 48 组固定速率、144 次 C++ 返回和自读均精确通过。#191 继续单列。
3. 317726 独立重建变速后 1299 次结合、1524 次释放、1213 次重复结合。第 5 步释放前一阶段保留的 133 个位点。b102886 的 317727 核验 9er–9et 原始输出、输入和未标记存档，317728、317729 通过 678 项串行检查和 587 项功能测试，范围重合。
4. 下一步复核小容量 317733、317734，跟进 [#195](https://github.com/LifeWorks/GROOVE/issues/195) 初始放置、[#196](https://github.com/LifeWorks/GROOVE/issues/196) 无空位时的候选、[#197](https://github.com/LifeWorks/GROOVE/issues/197) 低扩散下的位移。保留 P0–P11、#101 同版验收，#98 和 #102 继续推迟。

## 9eu 恢复点

2026-12-21，R08、O01，[有限位点竞争](reports/9eu/README.md)和[重放命令](TESTING.md#limited-surface-capacity)。

1. 317731 的试验参数不兼容，317732 小样本通过。317733 的 72 组原始对照仅 15 组完全一致。317734、317736、317738、317739 逐项验证 [#196](https://github.com/LifeWorks/GROOVE/issues/196) 已满时的候选、[#197](https://github.com/LifeWorks/GROOVE/issues/197) 载体扩散、[#198](https://github.com/LifeWorks/GROOVE/issues/198) 捕获半径及核函数和 [#195](https://github.com/LifeWorks/GROOVE/issues/195) 初始放置。317739 通过 72/72。
2. 317741–742 扩大种子和解离率范围。317749–750 验证 [#199](https://github.com/LifeWorks/GROOVE/issues/199) 单杆解离阻力。317752–754 验证 [#200](https://github.com/LifeWorks/GROOVE/issues/200) 虚拟载体的放置顺序。317756–758 暴露 [#201](https://github.com/LifeWorks/GROOVE/issues/201) 串行载体读写差异。380463a 的 317759–761 全部 272 组计数、输出坐标及随机流相同，包含 161 次捕获和 62 次释放。
3. c348e87 的 317762、317763 通过 680 项串行检查和 589 项功能测试，范围重合。317768 首次要求所有交换坐标逐位一致时观察到 6.66e-16 纳米差异。317773 完整记录 314 个断点，311 个 v41 和 3 个 v42 原生恢复逐字节一致，含 49 个满载和 42 个空位回升断点。317781 复核所有原始结果、6 个固定样例及 [18 组回归](reports/9eu/regression.tsv)。保留 #179、#191 和 #194 差异。
4. 下一步比较反射偏移的运算顺序，继续单条规则模型。保留 P0–P11 和 #101 的同版验收。#98 和 #102 继续推迟。

## 9ev 恢复点

2026-12-21，R08、O01，[反射偏移的运算顺序](reports/9ev/README.md)和[重放命令](TESTING.md#limited-surface-capacity)。

1. 71a3423 的 317777–779 复核 272 个四类杆样例。317782 测量 314 个断点的直接、原生和串行双向差异。所有距离均未增加，最大值从约 3.624e-12 降至 1.121e-14 纳米。打印坐标、计数、随机流和原生续跑一致。
2. 317791、317815 复核原始输出。68 个断点及 51 个终态文件的字节内容变化，表中保留更新前后摘要。继续复核 9eq 球面簇和单条规则模型。

## 9ew 恢复点

2026-12-21，R11、P0–P6，[球面簇反射对照](reports/9ew/README.md)和[重放命令](TESTING.md#repeat-the-spherical-rod-clusters)。

1. 71a3423 的 317790、317798 使用原始 C++，317800、317801 仅在作业内调整 #185。317804 和 317815 复核 75 组球面簇。55 个无冲突样例与反射对照的打印坐标、计数、随机流和回退次数一致，最大绝对坐标差小于 1.1e-19 纳米。56 次未标记存档导入精确复现。保留 #32 初帧冲突 19 组、#187 后续回退冲突 1 组和 #185 第 8 步差异。
2. 317785、317786 通过 680 项串行检查和 589 项功能测试，范围重合。317787–788 的交换、追加和从头运行三表与 317764–765 逐字节一致。317789 重放双杆接触，见后续阶段。
3. 下一步验证单条规则的 #202–204、原生及串行重启。继续 P0–P11 和 #101 的同版验收。#98 和 #102 继续推迟。

## 9ex 恢复点

2026-12-21，R08、O01，[单规则有限位点](reports/9ex/README.md)和[重放命令](TESTING.md#single-rule-competition-and-carrier-motion)。

1. 317794 是六组试跑。317795–797 的三组基线通过 48/72、51/72 和 84/128。317802 解决 [#202](https://github.com/LifeWorks/GROOVE/issues/202) 已满时的候选，317803、317805–806 解决 [#203](https://github.com/LifeWorks/GROOVE/issues/203) 平面旋转。317807 将 #198 扩至单规则模型，初始位置对照提高到 120/128。
2. caae797 的 317808–809、317811 通过 272 组，包含 151 次捕获、46 次释放。修复 [#204](https://github.com/LifeWorks/GROOVE/issues/204) 后，最后 8 组初始方向一致。317816 验证 301 个断点，包括 58 次满载和 29 次空位回升，原生终态逐字节一致。
3. 317812、317813 通过 680 项串行检查和 589 项功能测试。317814、317817–820 保留 #179 的原版和诊断区别，交换和追加结果一致。317836 核对 11 张结果表、7 个固定样例和旧格式。146 个 v8 平面断点的载体横向位置未保存，转入 #205。

## 9ey 恢复点

2026-12-21，R08、O01，[平面单杆存档](reports/9ey/README.md)和[重放命令](TESTING.md#single-rule-competition-and-carrier-motion)。

1. a20615c 解决 [#205](https://github.com/LifeWorks/GROOVE/issues/205)。v43 保存平面非旋转双位点杆的共享载体中心和位点。旧版 v8 保持原路径。317826–828 重放 272 组，317837 和 317844 核对全部 301 个断点。146 个平面载体的最大距离差从 7.375 降至 8.882e-16 纳米。155 个 v22 断点未变。所有原生和 Rust 串行自读精确复现。
2. 317829–830 通过 682 项串行检查和 591 项功能测试。317831 和 317835 验证先变速后追加，#179 原版 22/32 和诊断 32/32，盒内 v43 在追加后进入 v41。317833、317834 的交换和追加通过。

## 9ez 恢复点

2026-12-21，P0–P6、P03，[单规则并行续跑](reports/9ez/README.md)和[重放命令](TESTING.md#single-rule-competition-and-carrier-motion)。

1. 317841、317845 分别执行 95 段，包含 Rayon、Open MPI 和混合程序。2 进程存档切换至 4 进程和 1 进程 4 线程，原生终态精确一致。317845 启用逐步坐标输出，核对 77 帧的 3,696 组坐标。317849 独立核对两次运行的 6,995 个文件。
2. 317789 保存前 16 组平面结果，317824、317825 另跑球面，收齐后停止 317789 的重复计算。32 组完整结果与 9es 对应行逐字节一致。保留 #181 和 #183 的三组返回差异。317846、317847 的 e615107 通过 684 项串行检查和 593 项功能测试，有重叠。
3. 下一步按 [#101](PLAN.md#issue-101-work-list) 扩展分布式反应和跨网格恢复。同版 P0–P11 验收保留 9cv、9dk、9dt、9dx 的冻结统计协议。#98 和 #102 继续推迟。

## 9fa 恢复点

2026-12-21，P01、P8–P10，[分布式二聚体旋转](reports/9fa/README.md)和[重放命令](TESTING.md#distributed-dimer-rotation)。

1. 11796d3 放开中心体相单点的各向同性旋转扩散，保留三维盒和点模型的适用条件。两个中心坐标保存键向量。317854、317855 的串行检查 685 项和功能检查 594 项通过，统计有重叠。
2. 317856–858 使用 3ddcdf9，各 132 段。两种转动设置共核验 13,858 次持续成键运动、102 次碰壁和 184 次跨区结合、迁移及解离。独立重建最大偏差小于 3.973e−15 nm。零转动对照与 9dj 完全一致。317860 从原始输出复核。
3. 继续单独检验旋转分布及理论均值，保留 9dk 的 A–R 偏差记录。

## 9fb 恢复点

2026-12-21，P11，[旋转扩散统计](reports/9fb/README.md)。

1. 1ad7ba2 固定统计方案。317859 用 7dda700 运行 8,192 个种子，1、2、4 进程逐行一致。4 进程第 5 步从 4×1×1 切至 2×2×1。连续成键的串行和分布式轨迹各 7,481 和 7,486 条。17 个区间全部达标。317861 用 b5a1bdf 复核 9fa、9fb 的归档和原始数据。
2. 下一步按 [#101](PLAN.md#issue-101-work-list) 接入平面中心点反应，验证面内刚体扩散、接触历史和跨网格恢复。后续同版回归保留 P0–P11 及全部冻结协议。#98 和 #102 仍推迟至重写完成后。

## 9fc 恢复点

2026-12-21，P01、P8–P10，[平面与混合点反应](reports/9fc/README.md)和[重放命令](TESTING.md#distributed-planar-and-mixed-point-pairs)。

1. 4cc3e60 共用平面相遇表和成键后扩散系数。保留面内游离扩散及混合半空间速率，要求每条混合规则恰有一个膜端。317865、317866 的串行和功能检查通过 686、595 项。
2. 1d5f977 的 317867、317868 共 264 段 6,792 帧，检查 810 条相遇历史和 96 次跨区结合、迁移及解离。317871 原始重算通过。317869 复核 9fa 和 9fb。
3. 继续按预先登记的 9fd 统计方案检查二聚体运动和解离。

## 9fd 恢复点

2026-12-21，P0、P11，[平面及半空间统计](reports/9fd/README.md)，协议 c596321。

1. 317870 在混合种子 20001 停止。c5feb87 解决 [#206](https://github.com/LifeWorks/GROOVE/issues/206) 指定坐标恰好接触的舍入误差。317874–317877 通过串行 687 项、功能 596 项及两组分区测试。
2. 317873 在 20067 第 8 步得到阈值 1.185906。08c7187 解决 [#207](https://github.com/LifeWorks/GROOVE/issues/207) 正常选择的阈值超过 1。独立概率接口和存档仍要求有效值。317884 的旧测试要求此时中止，90f1c71 分开检验必选和无效历史回滚。317885 功能 597 项，317891 串行 690 项，317892 功能 597 项，范围有重叠。
3. 317883 跑完两组各 8,192 个种子，三种布局逐行一致，27/28 达标，程序按预设规则返回 1。[#208](https://github.com/LifeWorks/GROOVE/issues/208) 混合模型中 R 的归一化游离位移平方差区间为 [−0.084770368, 0.013702615]，越出 ±0.08。317893 独立重算全部 65,536 个位移，最大偏差小于 1.69e−14。归档包括前两次失败和 66 行中间结果。317886–317888 复现 9cl、9dk、9fb 的 37 个区间。

## 9fe 恢复点

2026-12-21，P03、P10，[点粒子分区输出](reports/9fe/README.md)。

1. 8c31e49 的 317878–317881 共 304 对完整和稀疏运行。6,531 次结合解离里 5,595 次发生在稀疏轨迹采样之间。2,500 份存档清单和 4,180 份复合体文件通过。317889 复核文件。317896 复核 9fc、9fd、9fe，确认原来的 27/28 结论。
2. 下一步按 9916e6e 的 [9ff 独立方案](reports/9ff/protocol.md) 跟进 #208，留存 9fd 原判定。再推进 #101 轴向点反应和同版 P0–P11 验收。#98 和 #102 保持推迟。

## 9ff 恢复点

2026-12-21，P11，[游离点独立复验](reports/9ff/README.md)和[重放命令](TESTING.md#free-surface-displacement-diagnostic)。

1. 9916e6e 在采样前冻结独立协议。a88834b 的 317899 完成 65,536 个新种子，1、2、4 进程观测逐字节一致。21 项通过。归一化位移平方差为 0.001485586，区间 [−0.015609208, 0.018580379]。317905 解压原表重算，并核对三份原始结果。保留 #208 的 9fd 原判定 27/28。
2. 6259451 接入多轨反应。下一步核验 b9e201c 的 317906，逐步检查轴向同轨限定、跨轨重新结合和换网格续跑。P0–P11 继续保留，#98 和 #102 推迟。

## 9fg 恢复点

- 分布式轴向点与可溶点结合见 [9fg](reports/9fg/README.md)。`62594513252394385f82a1077dc4af7da790c26c` 在 317903、317904 通过 692、599 项有交集的检查。近轨在启动和续跑时均需指定 `--independent-fibers`。
- 317906 使用 `b9e201caec20c34c97c882d9ed3312522e27bac7` 完成 8 种模型、4 个种子和 11 种布局。317910 和 317912 从原始文件复核 9,056 帧、2,678 条接触历史、57 次跨区结合迁移解离和 32 次换轨。归档复验版本 `7e9a8c2f6fb937497b18210cb227e5b8b169e202`。
- [重跑命令](TESTING.md#distributed-axial-trajectories)。下一项为两种轴向点模型的 P11 统计，先登记再抽样。保留 #80 和 #208 原记录，继续 #101。

## 9fh 恢复点

1. [9fh 统计](reports/9fh/README.md)在 0dd51ee 登记。317914 的种子 30110 第 10 步中断，保留前 109 行。10f3054 修复 [#209](https://github.com/LifeWorks/GROOVE/issues/209) 一维重加权选择。317919 原方案两个模型各 32,768 个种子，三种布局逐行一致，28/28 个区间通过。317915 复跑 9fd 保留 #208 的出口 1 和 27/28 结果。
2. 317920 和 317922 通过 694 和 600 项有交集的测试。317923 复核 9fg。317924、317926 通过 64 次确定性切换和 16 次返回串行。317932 的独立脚本在混合种子 30005 漏算径向积分项，[#210](https://github.com/LifeWorks/GROOVE/issues/210) 由 f5136e3 修复。317934 独立重算全部 65,536 条分布式记录，317940 在 abf171f 重放全部证据。[重跑命令](TESTING.md#p11-axial-and-axialbulk-pairs)。
3. 保留原统计协议，重跑同版基线。下一项为轴向点的稀疏输出与日志。

## 9fi 恢复点

1. [9fi](reports/9fi/README.md) 使用 7f000ec 的 317917、317918 验证 64 对稀疏和稠密输出。1,578 条事件中 1,362 条发生在稀疏采样间。317925 在 3dfab6e 同时核对先前 304 对和新增 64 对。[重跑命令](TESTING.md#distributed-axial-output)。共同版本需包含 #209 修正。
2. 1bac506 已接入球形容器点运动和空间归属端球内生成，317929、317930 分别通过 696 和 602 项。69f9cdf 的 317935、317936 在强结合控制中未观测到自由点重试，保留此项未通过记录。91fcebe 另加低速率输入，核对 317941、317942 及 317937 输出。后续按 #101 先登记再运行球内统计，保留 P0–P11，同版复核后再做生产验收。

## 9fj 恢复点

- [球形容器](reports/9fj/README.md)的 317941、317942 保留原 264 段结果和自由点重试要求，加上低速率输入后共 352 段，9,056 帧，196 次重试，191 次跨区结合迁移解离。317937 的 80 对输出还原 2,152 次变化。317948 在 abee53b 同时复核 9fa、9fc、9fj。
- [复现命令](TESTING.md#distributed-spherical-points)。下一项为预登记近壁统计。

## 9fk 恢复点

- [近壁统计](reports/9fk/README.md) 在 7685ca2 登记。317944 在 a87f866 完成 16,384 对种子，三种布局逐行一致，20/20 个区间通过。317951 独立重算所有分布式行，结合次数和占据序列逐一相同，其他字段最大误差 2.18e−14。
- 317945 与 317946 重跑 9fh、9fd，后者保留 #208 的 27/28 判定和退出码 1。317952 在 cf468cc 通过归档检查。下一项为球内生成、移除、接触历史和续跑。

## 9fl 恢复点

- [球内动态粒子](reports/9fl/README.md) 317949、317950 在 337ee2f 运行，合计 408 段、2,739 份检查点分片。独立重建 41,837 个坐标，复验涉及新粒子的 5,467 条跨区接触历史。317954 在 cd99f4f 复核原始产物。[复现命令](TESTING.md#distributed-spherical-points)。
- 下一项为 I05 球内点分批追加，包含更改变速、接触历史、分区重排和跨格式续跑。保留 P0–P11、#101 和 #208 记录。#98、#102 待整个重写完成后再考虑。

## 9fm 恢复点

- [I05 球内追加](reports/9fm/README.md) 在 d849d1b 实现。317959、317960 分别通过 698、604 项有重叠的检查。317963 在 5c6cabb 重建 288 段球内追加，共 767 次碰撞重试，317964 的盒内表和 9ea 完全相同。
- 317965、317966 在 00a83c0 验证 32 个串行案例，两批各 12 个点与两次变速。317967 的复核脚本遗漏随机数位置，[#211](https://github.com/LifeWorks/GROOVE/issues/211) 已在 8277527 修正。317968 重建 128 个编辑断点。317969 在 baf8a25 复核全部原始文件及 448 次跨格式随机状态。[命令](TESTING.md#spherical-point-additions)。
- 正在推进平面和混合点追加。2beb7cf 的 318012 和 318013 分别通过 699、605 项检查。180a35c 的 318014、318015 验证分区，834761a 的 318016、318017 验证串行。[#213](https://github.com/LifeWorks/GROOVE/issues/213) 在 214968a 修正分区旧速率判据，318026、318027 复跑。318016 触及 45 秒参考时间限制，在 72f16a7 按种子重跑 318021–318024。318017 的种子 2 在两种次序的第 5 步分叉，已保留 C++ 末态。1a50cac 修正 [#212](https://github.com/LifeWorks/GROOVE/issues/212) 的对照投影规则，复核 318029–318031。后续继续轴向追加和 #101 同版验收。

## 9fn 恢复点

- [平面与混合点追加](reports/9fn/README.md) 已复核。318026、318027 完成 432 个分区段，固定步编辑处共 437 条历史，318014、318015 的原始 288 行保持一致。修复 #212 后 318029 的混合串行回传由 14/16 提升为 16/16，318030、318031 通过 701、606 项检查。318043 重放第 5 步的投影与随机位置。318068 在 290344f 复核原始文件和 4,776 个分片。[复现命令](TESTING.md#constrained-point-additions)。
- 318021–318024 的纯平面 C++ 回传超过 720 秒，在 2caee59 拆成每个作业一例，318053–318067 及 318069。轴向追加已在 f4b0f2e 实现，318035、318036 完成分区验证。保留 [#214](https://github.com/LifeWorks/GROOVE/issues/214) 的参考端窄盒限制。33f5fd7 修正 [#215](https://github.com/LifeWorks/GROOVE/issues/215)，下一步复核 318044–318052 和平面串行结果。

## 9fo 恢复点

- [轴向追加](reports/9fo/README.md) 在 f4b0f2e 通过 318032、318033 共 703、608 项检查，318034 重现 9fg。318035、318036 在 e5cecf6 验证 576 个分区段及 6,368 个分片。318037–318039 在参考端因窄盒退出 #214。只加宽 y 后，318041、318042 通过，318040 的轴向回传为 8/16。
- 33f5fd7 将串行网格与物理搜索半径分开 #215。318044–318047 通过 64/64 回传和 1,024 次随机状态比对。318048、318049 分别通过 705、608 项检查。318050–318052 保持 48 条独立轴轨迹、168 条换轨轨迹及 32 次跨执行模式续跑。318070 的比对脚本把不同起点混在一起，已为 [#216](https://github.com/LifeWorks/GROOVE/issues/216) 修正。318071 在 3f26796 重建，318072 在 376802d 完成复核。[命令](TESTING.md#axial-point-additions)。
- 纯平面串行验证继续跟踪 318053–318067、318069。下一步核对球内、平面、轴向多次编辑的确定性并行结果，继续 M09、I04、R07 和 #101 同版回归。

## 9fp 纯平面串行验证

- 保留 318016、318021–318024 的超时结果。2caee59 的 318053–318067 和 318069 各处理一例。原速率下的 16 个 C++ 进程均在 3,600 秒时超时，见 #222。318147 等 16 个中等速率对照和 318185 的诊断运行逐文件相符，318216 核对 944 个文件。
- 318192 的分行计算在回传时超时。318477 从 316507 的原版目标文件逐行重算 352 个半径，与 318185 的中等速率表完全一致。318478 在高条件下逐行保留进度，计算结果单独归档。

## 9fq 恢复点

- [144 组确定性并行编辑](reports/9fq/README.md) 在 f10c027 的 318074–318077 完成。3,168 段中有 1,872 段逐文件比对串行输出，共 31,696 个文件一致。另做原生和串行格式续跑比较，138 组完全相同，6 组只改变不同产物之间的键排列。各解离抽样池的键次序相同。
- 318078–318080 复现球内和轴向回传。318108 在 58861ba 汇总，318110 在 d73d4d6 从全部原始文件复验，含 14,704 次候选竞争和 416 条种群更新记录。[命令](TESTING.md#point-edit-worker-replay)。

## 9fz 恢复点

- [刚体增减、独立来源及锚点的计数](reports/9fz/README.md) 在 f59d917 核对 128 组历史，每组有三种标签配置。三组各 170 次创建、5 次移除。标签间的轨迹、计数和随机数状态一致。相对 C++ 的坐标为 381/384，3 个差异均为 both/replace/123。
- 318484 汇总，318486 用原始文件复核。384 组原生续跑、回传和导出再读通过。300 组可直接读取 C++ 存档，另外 84 组移除模型需要 RX1。[复现命令](TESTING.md#rigid-source-and-removal-observations)。

## 9fy 恢复点

- [刚体种群增减计数](reports/9fy/README.md) 从 c1e7c11 支持独立或共用标签、带符号的串行累计值。318221–318226 中，普通参考整段计数 69/96，#105、#106 诊断参考的四种方案各 96/96。完整物理比较保留 39/96 和 87/96，见 9ee 的 #164。每组的 24、30 份未带 RX1 的旧文件分别在第 1、3 步缺少 ID 历史。
- 318232 提醒单标签首行固定显示零。318233、318234 通过 ID 和末位状态复核 480 组，960 次原生续跑和 960 次带 RX1 的回读全部通过。318227、318229 各通过 716、618 项，含重叠。下一步复验无状态刚体、两种来源和多锚点模型。

## 9fx 恢复点

- [隔室两次状态切换计数](reports/9fx/README.md) 在 f3d8a71 的 318207–318209、318213–318215 跑完。#167 诊断参考通过 192 组，60 组发生穿越，14 组切在两次激活之间。318210 的普通参考通过 22/32，另 10 组穿越保留 #167。
- 318230 和 318231 按穿越步重算计数，576 次续跑通过。d4312a2 的 318211、318212 各通过 715、617 项，含重叠。接续刚体生成、移除和状态计数。

## 9fw 恢复点

- [刚体跨模式续跑](reports/9fw/README.md) 在 b8b0c72 的 318195–318198 完成。102 组含 1,614 段，1,062 段与同路径串行对照的 22,224 个文件完全一致。318201 暴露验证脚本问题 #221，84e0d5d 修复后重跑通过。318199、318200、318202–318205 与六张原表相同。
- 318217 发现跨格式续跑时已占用位点排序变化。318219 和 318228 复核所有键和自由位点顺序，6 组共 9 个粒子仅在已占用位点排序上有差异。77 组浮点字段存在舍入差别，最大绝对差 3.553e-14。下一步核对隔室状态计数和刚体增减计数。

## 9fv 恢复点

- [五次编辑的三种标签](reports/9fv/README.md) 在 a89a113 的 318186–318188 完成。144 组各含一次即时追加和一次延后追加。逐批保存的版本依次为 v39、v44、v44、v44、v44。
- 318193、318194 从物种计数重算 2,592 个样本，并复核 864 次原生续跑、1,008 次导入和 288 次回传。三个方案的物理输出均与无标签对照 318150 一致。下一步核对串行、Rayon、MPI 和混合执行之间的切换。

## 9fu 恢复点

- [刚体切换计数](reports/9fu/README.md) 在 d916b61 引入原生 v44，记录自由和解离联动切换累计值。串行交换时从共享标签总数扣除现存键数。318175、318176、318179–318184 的 768 组和 2,304 次续跑均通过，包括 192 组沿用原有 v5 的仅成键标签。
- 318177、318178 各通过 714、616 项，含重叠。318190 和 318191 根据物种数重算 8,256 个初始运行样本，核对 1,152 次切换与 29 种输出。下一步按 9ek 顺序复查 318186–318188 的多批追加计数和确定性工作进程。

## 9ft 恢复点

- [交错切换与成键](reports/9ft/README.md) 在 318131–318133、318136–318137 复现 [#220](https://github.com/LifeWorks/GROOVE/issues/220) 的 160 次导入失败。318134 的双切换测试预期已按连续两步修正。de0aadb 恢复输入次序，同时保留执行时的位点次序。318139–318143 的 160 组和 480 次续跑均通过，沿用 #167 诊断参考。
- 318157、318159、318162、318165 用常规参考 316507 源自 #88 修复，核对 96 组自由与催化切换和 288 次续跑。318144、318145 分别通过 712、614 项检查，含重叠。318146、318148、318150、318152 复现 484 组。318170 汇总编号，318172 遇到尚未结束的 318145，待其成功后由 318173 复核。下一步验证刚体状态计数。

## 9fs 恢复点

- [小型隔室模板](reports/9fs/README.md) 涵盖 5 种形状、4 种方向设置、2 种初始化和 6 个种子。318115 为 187/240。8bb69b9 修复 [#218](https://github.com/LifeWorks/GROOVE/issues/218) 的单体半径后，318118 为 235/240。b2a26bd 修复 [#219](https://github.com/LifeWorks/GROOVE/issues/219) 的深穿越反射后，318119 为 240/240，含 93 次进入、116 次离开和 720 次续跑。
- 318130 和 318135 用原始轨迹复核，5 个首个分叉点重算误差小于 0.000002 nm。318120、318121 分别通过 711、613 项，含重叠。318122、318123、318127–318129 的五张表与旧版一致，保留 #87 和 #167。318131–318134 转查 [#220](https://github.com/LifeWorks/GROOVE/issues/220) 的交错状态切换编号。9fp 长作业单独跟踪。

## 9fr 恢复点

- [隔室穿越次序](reports/9fr/README.md) 在 38934f9 放开无成键反应限制，支持省略 overlapSepLimit。318082–318087 含 64 个穿越写在末尾时的导入失败。429a0cd 修复 [#217](https://github.com/LifeWorks/GROOVE/issues/217) 的反应编号。318098–318106 核对 288 条轨迹、90 次穿越、864 次续跑，其中原版 128 条，#167 诊断版 160 条。318111 在 e0df520 完成原始文件复核。
- 318088、318089、318107 和 318109 的两次回归各通过 707、610 项检查。318090、318093–318095 重现 #87 的原判定。[复现命令](TESTING.md#compartment-transfer-position)。下一步在 172e1ca 和 1bc0158 核对单点、单臂和双位点隔室模型，跟进 318112–318115，完成 9fp 后继续 P0–P11 和 #101。
