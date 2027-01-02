# GitHub issue resolution audit

## GROOVE 1.2

[Issue #756](https://github.com/LifeWorks/GROOVE/issues/756#issuecomment-8309526121) · The hosted Ubuntu runner rejected the test double's invocation name. A [dedicated argument recorder](https://github.com/LifeWorks/GROOVE/commit/a7f538b652394af21053835cdbde7027d4813fe3) preserves all original route assertions. The [failure and verified correction](reports/release-120/) include the original workflow and the post-fix dispatch results. Closed on main before tagging. The release products remain unchanged.

[Issue #755](https://github.com/LifeWorks/GROOVE/issues/755#issuecomment-8300901690) · The implicit primary writer could create a new directory inside its source study. Both writers now retain the source root for destination validation, without changing the stored report format. See Verified [at 833b38d9](https://github.com/LifeWorks/GROOVE/commit/833b38d91ad1e2b6cc1e88043d544b2d21029eeb) on `feature/multi-column-review`. [PBS 384530](reports/review12/384530.log.txt). Closed before integration and release.

[Issue #754](https://github.com/LifeWorks/GROOVE/issues/754#issuecomment-8300470239) · The Studio callback needed the row from the current tab while transferring the accepted comparison to background export. Resolve the optional row before constructing the export callback. Verified [at 9e23ffdf](https://github.com/LifeWorks/GROOVE/commit/9e23ffdfbbbe5344abf3c2629da61f5595b5fb9f) on `feature/multi-column-review`. [PBS 384504](reports/review12/384504.log.txt) · [PBS 384507](reports/review12/384507.log.txt) · [PBS 384511](reports/review12/384511.log.txt). Closed before integration and release.

[Issue #753](https://github.com/LifeWorks/GROOVE/issues/753#issuecomment-8300253385) · The text conflated unoccupied sites with isolated molecules. Separate the two balances for this example and show the underlying histogram query. Verified [at 838d60da](https://github.com/LifeWorks/GROOVE/commit/838d60da953f332fcfdaadce73a677988263214d) on `feature/multi-column-review`. [PBS 384464](reports/review12/384464.log.txt) · [PBS 384491](reports/review12/384491.log.txt). Closed before integration and release.

<!-- experiments11 -->
## GROOVE 1.1

[Issue #735](https://github.com/LifeWorks/GROOVE/issues/735#issuecomment-8245686403) tracked the child receipt build failure at 41615152. [PBS 382136](reports/experiments11/382136.log.txt) retained the diagnostic. [PBS 382137](reports/experiments11/382137.log.txt) verified 349f4bb9 including writer exclusion, live child PID, cancellation and recovery. The fix is on feature/scientific-experiments, pending integration and release. The laptop handles [#734](https://github.com/LifeWorks/GROOVE/issues/734) independently. Keep the 1.0 dispositions.

[Issue #736](https://github.com/LifeWorks/GROOVE/issues/736#issuecomment-8245913973) · Experiment status marks a lost attempt as running while an unrelated task holds the writer lock. Match requests to the live execution ID. Verified at d34bb780 on feature/scientific-experiments. [PBS 382178](reports/experiments11/382178.log.txt) · [PBS 382179](reports/experiments11/382179.log.txt). Closed before merge or release.

[Issue #739](https://github.com/LifeWorks/GROOVE/issues/739#issuecomment-8246187707) · Experiment reader PBS source export omits Python wheel symlink targets. Include and verify LICENSE and gui.py before invoking maturin. Verified at 448ca822 on feature/scientific-experiments. [PBS 382188](reports/experiments11/382188.log.txt) · [PBS 382192](reports/experiments11/382192.log.txt). Closed before merge or release.

[Issue #737](https://github.com/LifeWorks/GROOVE/issues/737#issuecomment-8246265068) · Studio experiment preview wraps task seeds and renders an unreadable parameter separator. Use aligned task and seed columns with simple separators and scrolling for long previews. Verified at 0b67e972 on feature/scientific-experiments. [PBS 382186](reports/experiments11/382186.log.txt) · [PBS 382193](reports/experiments11/382193.log.txt). Closed before merge or release.

[Issue #738](https://github.com/LifeWorks/GROOVE/issues/738#issuecomment-8246266881) · Saving the plan during an active Studio experiment can replace the solver coordinator. Gate experiment edits and save actions while the coordinator is active. Retain control until the terminal receipt arrives. Verified at e0e05d5a on feature/scientific-experiments. [PBS 382191](reports/experiments11/382191.log.txt) · [PBS 382193](reports/experiments11/382193.log.txt). Closed before merge or release.

[Issue #740](https://github.com/LifeWorks/GROOVE/issues/740#issuecomment-8246330876) · Experiment comparison ignores unassigned task trees alongside the frozen replicas. Reconcile every task directory with the frozen set before scheduling or reporting. Identify the offending entry and preserve its contents. Verified at b33a5b0c on feature/scientific-experiments. [PBS 382197](reports/experiments11/382197.log.txt) · [PBS 382198](reports/experiments11/382198.log.txt). Closed before merge or release.

[Issue #741](https://github.com/LifeWorks/GROOVE/issues/741#issuecomment-8246332475) · Experiment status trusts a terminal label that conflicts with the attempted endpoint. Validate successful outcomes against the absolute endpoint, exit status and count record. Check other terminal labels against their failure or cancellation evidence. Verified at b33a5b0c on feature/scientific-experiments. [PBS 382197](reports/experiments11/382197.log.txt) · [PBS 382198](reports/experiments11/382198.log.txt). Closed before merge or release.

[Issue #742](https://github.com/LifeWorks/GROOVE/issues/742#issuecomment-8246374509) · Experiment PID tracking changes the recorded fields for ordinary CLI batch jobs. Write the additional field only when a supervised child exists. Preserve the 1.0.0 batch field set and the recorded PID for experiment recovery. Verified at 492d3523 on feature/scientific-experiments. [PBS 382201](reports/experiments11/382201.log.txt). Closed before merge or release.

[Issue #743](https://github.com/LifeWorks/GROOVE/issues/743#issuecomment-8246847492) · The Studio installation guide selects a 1.0.0 archive from the 1.1.0 candidate manifest. Corrected the desktop archive selector and added a preflight check against the declared version and the distinct source archive name. Verified at ee2ac44c on feature/scientific-experiments. [PBS 382207](reports/experiments11/382207.log.txt) · [PBS 382231](reports/experiments11/382231.log.txt) · [PBS 382232](reports/experiments11/382232.log.txt) · [PBS 382247](reports/experiments11/382247.log.txt). Closed before merge or release.
<!-- end experiments11 -->

<!-- stable10 -->
## GROOVE 1.0 · release preparation

[PBS 381541](reports/stable10/jobs/381541.log.txt) matched all 21 open GitHub records to the release ledger. Five were confirmed upstream reports, five were validation issues, ten lacked definitive evidence and one was deferred work. No inherited item was closed in this review.

[#726](https://github.com/LifeWorks/GROOVE/issues/726#issuecomment-8241919169) covered three missing characters on the new welcome page. [PBS 381567 and 381584](reports/stable10/first-run/) retain both images and the successful numerical readback. The fix is on `feature/stable-platform`.

[#727](https://github.com/LifeWorks/GROOVE/issues/727#issuecomment-8242332877) fixed the stale comparison paths. [PBS 381747](reports/stable10/jobs/381747.log.txt) reproduced the original failure, then checked the five matching results and ten native exports. At freeze the 726 GitHub states matched this ledger. The [21 open records](reports/stable10/open.tsv) remain unchanged.

[#728](https://github.com/LifeWorks/GROOVE/issues/728#issuecomment-8242602502) corrected the private installation used by the CLI routing test. [#729](https://github.com/LifeWorks/GROOVE/issues/729#issuecomment-8242604226) corrected the suite count used to resume qualification. The [recovery record](reports/stable10/regression/) preserves PBS 381774, 381811 and 381828. Both fixes are verified on `feature/stable-platform` and await integration. After closure the 728 states agreed with GitHub, with 707 closed and the same 21 inherited records open.

The [Windows readback](reports/stable10/windows/) qualified the original unsigned preview. [#730](https://github.com/LifeWorks/GROOVE/issues/730#issuecomment-8242924589) added an independent input control. [#731](https://github.com/LifeWorks/GROOVE/issues/731#issuecomment-8242926155) corrected the workflow parser failure. [#733](https://github.com/LifeWorks/GROOVE/issues/733#issuecomment-8242927806) verified that two Windows path spellings identify the same run file and excluded a byte-identical copy. PBS 381926 and 381988 preserved both failures and successful checks.

[#732](https://github.com/LifeWorks/GROOVE/issues/732#issuecomment-8242841247) corrected the integration target in the [test inventory](reports/stable10/delivery/serial-checks.tsv). PBS 381950 matched the original test identities and all 44 workflow records after 381942 stopped on the wrong test path.

All eight items from #726 through #733 have closure comments on the development branch. The [final state snapshot](reports/stable10/issue-states.tsv) covers 732 issues, 711 closed and 21 open. One correction affects the product welcome text. The seven validation corrections leave the installed programs unchanged.
<!-- end stable10 -->

<!-- modeling09 -->
## Modeling independence · GROOVE 0.9.0

On `feature/modeling-independence`, [#721](https://github.com/LifeWorks/GROOVE/issues/721#issuecomment-8227959034) restored shared pointer handling after [379480](reports/studio09/jobs/379480.log.txt). [379486](reports/studio09/editor/) exercised two real viewports. [#722](https://github.com/LifeWorks/GROOVE/issues/722#issuecomment-8228030755) corrected the new file chooser's path conversion after [379487](reports/studio09/jobs/379487.log.txt). [379488](reports/studio09/jobs/379488.log.txt) matched the GUI and CLI simulations. Both fixes were pushed and verified before closing. They await integration and release.

[#723](https://github.com/LifeWorks/GROOVE/issues/723#issuecomment-8228343936) tracked the build host's missing Python runtime in [379504](reports/studio09/jobs/379504.log.txt). [379505](reports/studio09/jobs/379505.log.txt) verified the one-command environment change, source comparison, driver review and 11 prior artifacts. The issue was closed on the feature branch.

[#724](https://github.com/LifeWorks/GROOVE/issues/724#issuecomment-8228602009) explains the missing Apple package notices. [379511](reports/studio09/jobs/379511.log.txt) stopped on block2. [379513](reports/studio09/jobs/379513.log.txt) validated all four [target inventories](reports/studio09/preflight/) with the pinned source lists. The packaging fix is closed on the development branch.

[#725](https://github.com/LifeWorks/GROOVE/issues/725#issuecomment-8228656261) tracked the public stub checker. [379515](reports/studio09/jobs/379515.log.txt) demonstrated the [old assertion](reports/studio09/jobs/379515.original.log.txt) on the 379503 wheel and verified every name with class definitions included. Closed after the repair and evidence reached the branch.
<!-- end modeling09 -->

<!-- native08 -->
## Native 3D · GROOVE 0.8.0

[#707](https://github.com/LifeWorks/GROOVE/issues/707#issuecomment-8211003708) corrects reading adjacent native PDB columns. [#708](https://github.com/LifeWorks/GROOVE/issues/708#issuecomment-8211005299) separates the comparison targets. The [initial run](reports/studio08/jobs/379228.log.txt) could not establish a fix. [The separate v0.7.0 build](reports/studio08/jobs/379229.before.log.txt) failed on the native writer output, and [the current build](reports/studio08/jobs/379229.log.txt) passed all four checks. Both fixes were pushed and verified on `feature/native-3d`.

[#709](https://github.com/LifeWorks/GROOVE/issues/709#issuecomment-8211435763) restored the locked offline Studio build. [379239](reports/studio08/jobs/379239.log.txt) reproduced the stale graph. [379240](reports/studio08/jobs/379240.log.txt) captured Cargo resolution, [379241](reports/studio08/jobs/379241.log.txt) tested the default window and [379242](reports/studio08/jobs/379242.log.txt) tested the optional presenter. Closed on the development branch.

The [window and readback tests](reports/studio08/window/) cover [#710](https://github.com/LifeWorks/GROOVE/issues/710#issuecomment-8211639697) (projected row), [#711](https://github.com/LifeWorks/GROOVE/issues/711#issuecomment-8211641156) (site label) and [#712](https://github.com/LifeWorks/GROOVE/issues/712#issuecomment-8211642722) (Escape in a menu). [379251](reports/studio08/jobs/379251.log.txt) covers [#713](https://github.com/LifeWorks/GROOVE/issues/713#issuecomment-8211670502) (export status follows the saved view). [The scheduling record](reports/studio08/scheduling/) and [strict PBS checks](reports/studio08/jobs/379250.log.txt) cover [#714](https://github.com/LifeWorks/GROOVE/issues/714#issuecomment-8211671949) (branch CI) and [#715](https://github.com/LifeWorks/GROOVE/issues/715#issuecomment-8211644414) (test fixture import). [379252](reports/studio08/jobs/379252.log.txt) covers [#716](https://github.com/LifeWorks/GROOVE/issues/716#issuecomment-8211756531) (standalone PDB). All seven were closed after reviewing the pushed fixes. The evidence and each closure comment remain linked from the [ledger](ISSUE_RESOLUTION_AUDIT.tsv).

[#717](https://github.com/LifeWorks/GROOVE/issues/717#issuecomment-8212046413) keeps an incomplete linked history in iteration units. [379259](reports/studio08/jobs/379259.log.txt) retains both displays and both exports. [#718](https://github.com/LifeWorks/GROOVE/issues/718#issuecomment-8212073151) corrects CRYST1 dimensions. [379260](reports/studio08/jobs/379260.log.txt) reproduces the original [wrong box](reports/studio08/jobs/379260.before.log.txt) and reads the actual writer output with and without a matching deck. All twelve issues from #707 through #718 were resolved on the development branch. No release action is implied.
[#719](https://github.com/LifeWorks/GROOVE/issues/719#issuecomment-8212466440) separates the Qt automatic-stream test from the fixed contact fixture. [379271](reports/studio08/jobs/379271.log.txt) retains the failure. [379273](reports/studio08/jobs/379273.log.txt) rebuilt the source with the test-only fix. [379274](reports/studio08/qt/) reproduced the rejection on both solvers and verified 24 replay files across both Qt profiles.

[#720](https://github.com/LifeWorks/GROOVE/issues/720#issuecomment-8212716635) separates suite totals from individual results. [379278](reports/studio08/jobs/379278.log.txt) retained the first reporting failure. [379279](reports/studio08/jobs/379279.log.txt) reconciled the existing raw regression output and the original desktop captures.

The [readback of all 14 branch issues](reports/studio08/issues.tsv) confirms eight implementation fixes and six validation fixes. Each issue has one English resolution with a link to the pushed commit and the release status. GitHub still has 21 open issues. None blocks this candidate.
<!-- end native08 -->

## Native Studio 0.7.0 · ARM64 display dependencies

[#706](https://github.com/LifeWorks/GROOVE/issues/706#issuecomment-8202411240)
[The two hosted display records](reports/studio07/platforms/arm-display/) preserve the initial library failure and the successful first frame from the frozen product source. PBS 378837 records the separate x86-64 control.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · Rapid count changes

[#705](https://github.com/LifeWorks/GROOVE/issues/705#issuecomment-8201915670)
[Original and corrected frames](reports/studio07/reversals/), coordinate checks and 12 unchanged export files qualified the chart fix.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · Desktop timing summary

[#704](https://github.com/LifeWorks/GROOVE/issues/704#issuecomment-8201782650)
[Measurements 378814 and independent verification 378820](reports/studio07/performance/) include all observations. The failed aggregation and 378819 delimiter check are preserved.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · Source, upgrade and vector controls

[#701](https://github.com/LifeWorks/GROOVE/issues/701#issuecomment-8201710975), [#702](https://github.com/LifeWorks/GROOVE/issues/702#issuecomment-8201713173), [#703](https://github.com/LifeWorks/GROOVE/issues/703#issuecomment-8201715193)
[PBS 378811, 378813, 378815 and 378816](reports/studio07/preflight/) record the original vector failure and all three fixes with direct checks.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · Automatic seed initialization

[#700](https://github.com/LifeWorks/GROOVE/issues/700#issuecomment-8201491079)
[PBS 378791 and 378794](reports/studio07/placement/) retain the initial rejection, released control and exact replays. The fixed-coordinate and automatic-seed tests now have separate conditions.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · Offline guides

[#699](https://github.com/LifeWorks/GROOVE/issues/699#issuecomment-8201335440)
[PBS 378790](reports/studio07/jobs/378790.log.txt) verified both deployment layouts after the syntax failure in PBS 378789. The solver and native checks enforce the same source version.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · Rendered welcome screen

[#698](https://github.com/LifeWorks/GROOVE/issues/698#issuecomment-8200830478)
The display probe now reads the locked image API. [PBS 378779](reports/studio07/jobs/378779.log.txt) passed the release build with strict warnings, command routing, headless diagnostics and a real OpenGL frame after two recorded build failures.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · keyboard and modal input

[#695](https://github.com/LifeWorks/GROOVE/issues/695#issuecomment-8200598499), [#696](https://github.com/LifeWorks/GROOVE/issues/696#issuecomment-8200600536), [#697](https://github.com/LifeWorks/GROOVE/issues/697#issuecomment-8200602438)
The [dialog evidence](reports/studio07/dialog/README.md) retains the failures from 378765 and 378767–378769 alongside the successful XTest session and seven tests in 378770.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · saved-run analysis

[#694](https://github.com/LifeWorks/GROOVE/issues/694#issuecomment-8200361145)
PBS 378762 checked [the unmodified exports from 378759](reports/studio07/analysis/README.md). The corrected comparison counts whole complexes and checks both free-site balances.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · viewer title

[#693](https://github.com/LifeWorks/GROOVE/issues/693#issuecomment-8200190478)
passed the unchanged [external interaction](reports/studio07/viewer/) on PBS 378757.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · run management and validation

[#689](https://github.com/LifeWorks/GROOVE/issues/689#issuecomment-8199893720), [#690](https://github.com/LifeWorks/GROOVE/issues/690#issuecomment-8199895997), [#691](https://github.com/LifeWorks/GROOVE/issues/691#issuecomment-8199897896), [#692](https://github.com/LifeWorks/GROOVE/issues/692#issuecomment-8199900280)
cover two application fixes and two test-driver corrections. [PBS 378742](reports/studio07/run/) completed all cases on f2e61cfd. Evidence was pushed at 93d1ab36.
English evidence, labels and completed states were verified on GitHub after push.

## Native Studio 0.7.0 · editor readback

[Save Copy](https://github.com/LifeWorks/GROOVE/issues/686#issuecomment-8199441821),
[activity contrast](https://github.com/LifeWorks/GROOVE/issues/687#issuecomment-8199443867)
and [control labels](https://github.com/LifeWorks/GROOVE/issues/688#issuecomment-8199445949)
were reproduced on PBS 378725, fixed in 06c35b62, and verified by
[external XTest](reports/studio07/editor/) on 378727. The three
separate comments, labels and completed states were read back after
push. The fixes remain on `feature/native-studio`.

## Studio 0.6.0 · hosted verification

[#685](https://github.com/LifeWorks/GROOVE/issues/685#issuecomment-8196403900)
closed after [PBS 378609](reports/studio06/issue-check/), followed by
[the live readback](reports/studio06/issue-check/posted.txt) with the
resolution posted and the issue still open. The native-only path
requires the [host receipt](reports/maintenance/hosted/681.json) plus
the original job, branch fix, artifact and isolated probe records.
Keep the `pbs_jobs` value for #681 empty. Its evidence is from Windows.
The issue check and all other local work keep their PBS IDs.

## Studio 0.6.0 · installed release links

[#678](https://github.com/LifeWorks/GROOVE/issues/678#issuecomment-8196266579)
closed on the development branch after [the old archive and four
controls](reports/studio06/guides/) and [the frozen packages](reports/studio06/delivery/)
confirmed both rejection and correct installation. The earlier published
files retain their original digests. Findings #678 through #684 each have
a distinct resolution and verification record.

## Studio 0.6.0 · study requirements

[#684](https://github.com/LifeWorks/GROOVE/issues/684#issuecomment-8196184344)
closed after [the installed check](reports/studio06/study-driver/) on
PBS 378601. The optional study driver needs the Linux Python 3.9+
standard library. Native batch works with an empty search path.
Only the separate dependency report changed in 2d488a40.

## Studio 0.6.0 · paired comparison inventory

[#683](https://github.com/LifeWorks/GROOVE/issues/683#issuecomment-8195576646)
closed on the feature branch after 89e8fca2 and [PBS 378581 and
378582](reports/studio06/performance/). The controlled source exports
include both Tk modules and all 112 measurements are present. [#678](https://github.com/LifeWorks/GROOVE/issues/678)
still needs readback of each final package after the [378584 preflight](reports/studio06/guides/).

## Studio 0.6.0 · executable inventory

[#682](https://github.com/LifeWorks/GROOVE/issues/682#issuecomment-8194855620)
closed at 93391f0b after [PBS 378573 and 378574](reports/studio06/doctor/).
The standard wrapper has no runtime version and both Open MPI releases
have their actual versions. No cluster settings changed.

## Studio 0.6.0 · Windows wheel checks

[#681](https://github.com/LifeWorks/GROOVE/issues/681#issuecomment-8194379625)
closed after [the native CP1252 failure and isolated retry](reports/studio06/windows/).
The branch fix at a1aa089f preserves build logs and tool status. Two
independent Windows installations exercised the same MSVC wheel.

## Studio 0.6.0 · movie time labels

[#680](https://github.com/LifeWorks/GROOVE/issues/680#issuecomment-8193876406)
closed on the feature branch. [The original and corrected images](reports/studio06/media/)
explain the difference between a valid string and a legible overlay.

## Studio 0.6.0 · validation archive

[#679](https://github.com/LifeWorks/GROOVE/issues/679#issuecomment-8193647266)
closed with [378510 and 378511](reports/studio06/versions/). The fix
and both outcomes are on `feature/studio-independence`. Keep #678 open
until all packaged guides are checked.

## Studio 0.6.0 · archive instructions

[#678](https://github.com/LifeWorks/GROOVE/issues/678) tracks the stale
active download targets in the 0.5.0 archive. The [audit](STUDIO_DEPENDENCY_AUDIT.md)
found this separately from the missing-page report #651. Require a negative
control and readback of each new archive before closing.

## 29 December 2026 · GROOVE 0.5.0 release candidate

[The live reconciliation](reports/io05/delivery/live-issues.txt) covered
676 issue states and 667 reviewed sets of comments and labels. The ledger
checks 2,763 source and report locations at their recorded commits. It
contains 598 completed resolutions, 57 closed as not planned and 21 open
issues. The remaining five upstream issues, five verification records,
ten reserved or insufficiently documented issues and one enhancement
do not gate this candidate. Preserve their dispositions.

The [integration index](reports/io05/delivery/issues.tsv) links #652 and
#653 from the preceding analysis work and the 24 issues opened during the
integration (#654 through #677). These 24 include 19 verified application
corrections and five verified validation fixes. Each has its own original
report and English resolution. The latest [#677](https://github.com/LifeWorks/GROOVE/issues/677#issuecomment-8181303967)
records the [compile failure](reports/io05/initial/) and the
[focused recovery](reports/io05/batch-api/). The [0.5.0 release](releases/v0.5.0.md) includes the verified changes from
`feature/ionerdss`. A GROOVE
compatibility correction makes no claim about the state of an upstream
repository.

## 29 December 2026 · Independent Python profiles

[#676](https://github.com/LifeWorks/GROOVE/issues/676#issuecomment-8180743841)
closed on the development branch. [PBS 378420 and 378422](reports/io05/extras/)
exercise the two missing dependencies and each separate installation.

## 29 December 2026 · Identical conversion inputs

[The converter controls and whole-document comparisons](reports/io05/timing/README.md)
support the [#675 resolution](https://github.com/LifeWorks/GROOVE/issues/675#issuecomment-8180544453).
The failure came from different output names in a comparison job. No
export format changed.

## 29 December 2026 · Untracked histories and integer timestamps

[The reader acceptance](reports/io05/schedules/README.md) includes all
1,944 archived segments. The original failures and focused checks support
the feature branch closures of [#673](https://github.com/LifeWorks/GROOVE/issues/673#issuecomment-8180426004)
and [#674](https://github.com/LifeWorks/GROOVE/issues/674#issuecomment-8180429545).
Neither change affects simulation output.

## 29 December 2026 · Interactive acceptance

The [installed desktop controls](reports/io05/desktop/README.md) and
[documentation build](reports/io05/rustdoc/README.md) now cover
[#669](https://github.com/LifeWorks/GROOVE/issues/669#issuecomment-8180040797),
[#671](https://github.com/LifeWorks/GROOVE/issues/671#issuecomment-8179790577)
and [#672](https://github.com/LifeWorks/GROOVE/issues/672#issuecomment-8180044356).
[CI 52483852495](https://github.com/LifeWorks/GROOVE/actions/runs/52483852495)
passed after the public documentation correction. The three issues are
closed on feature/ionerdss. The editor uses the existing #115 correction.

## 29 December 2026 · Rendering and command help

The [two viewers, GIF, H.264 and exchange readbacks](reports/io05/visuals/)
support the development-branch closures for
[#666](https://github.com/LifeWorks/GROOVE/issues/666#issuecomment-8179706990),
[#667](https://github.com/LifeWorks/GROOVE/issues/667#issuecomment-8179709938)
and [#668](https://github.com/LifeWorks/GROOVE/issues/668#issuecomment-8179713178).
The [historical help regression](reports/io05/synopsis/) passed PBS and
the test steps on GitHub for
[#670](https://github.com/LifeWorks/GROOVE/issues/670#issuecomment-8179762907).
Tracked separately are Qt playback #669 and documentation #671.

## 29 December 2026 · System record compatibility

The [file handoff tests](reports/io05/objects/README.md) verified
[#663](https://github.com/LifeWorks/GROOVE/issues/663#issuecomment-8179326579),
[#664](https://github.com/LifeWorks/GROOVE/issues/664#issuecomment-8179329661)
and [#665](https://github.com/LifeWorks/GROOVE/issues/665#issuecomment-8179332707).
All closed for the development branch. [#666](https://github.com/LifeWorks/GROOVE/issues/666)
tracks a separate movie label discrepancy.

## 29 December 2026 · Numerical integration

The recorded controls and [installed adapter checks](reports/io05/numerical/README.md)
close the GROOVE scope of [#660](https://github.com/LifeWorks/GROOVE/issues/660#issuecomment-8179088358),
[#661](https://github.com/LifeWorks/GROOVE/issues/661#issuecomment-8179091527)
and [#662](https://github.com/LifeWorks/GROOVE/issues/662#issuecomment-8179094690).
The frozen upstream wheel retains its original behavior. The model file
review follows separately.

## 29 December 2026 · Command help

[The validation correction for #659](https://github.com/LifeWorks/GROOVE/issues/659#issuecomment-8178827535)
closed after [PBS 378370](reports/io05/cli/README.md) verified both shells.
658 records, 580 completed, 57 retired and 21 open. No known issue gate.

## 29 December 2026 · Batch and legacy replay

[#654](https://github.com/LifeWorks/GROOVE/issues/654#issuecomment-8178562847) and
[#658](https://github.com/LifeWorks/GROOVE/issues/658#issuecomment-8178565866)
closed after [the scheduler and replay checks](reports/io05/batch/README.md).
657 records, 579 completed, 57 retired, 21 open and no known issue gate.
The [feature checklist](IONERDSS_REMAINING_WORK.md) remains mandatory.

## 29 December 2026 · Workspace corrections

[The installed Python tests](reports/io05/workspace/README.md) close the GROOVE side
of [#655](https://github.com/LifeWorks/GROOVE/issues/655#issuecomment-8178304069)
and [#657](https://github.com/LifeWorks/GROOVE/issues/657#issuecomment-8178307402).
656 entries, 22 open, one delivery issue #654. Feature acceptance is tracked separately.

## 29 December 2026 · Integration analysis

[Validation #656](https://github.com/LifeWorks/GROOVE/issues/656#issuecomment-8178089556)
is closed on `feature/ionerdss` following [378354](reports/io05/analysis/README.md).
[The sphere correction](reports/io05/geometry-ref/README.md) and replica
isolation remain open as #655 and #654. The ledger now records 655 issues,
23 open, two delivery gates.

## 29 December 2026 · ioNERDSS launch review

The [audit ledger](ISSUE_RESOLUTION_AUDIT.tsv) now has 653 issues, including
[the replica gate](https://github.com/LifeWorks/GROOVE/issues/654#issuecomment-8177446797).
[378339](reports/io05/audit/378339.log.txt) reproduces the same initial
stream for two indices. At entry 22 issues remain open and #654 is the
only new delivery gate. Earlier counts below describe their original dates.

**28 December 2026 UTC · GROOVE** — [Current ledger](ISSUE_RESOLUTION_AUDIT.tsv)
and [release reconciliation through #649](reports/maintenance/performance-649.txt).
The [review of #650](https://github.com/LifeWorks/GROOVE/issues/650#issuecomment-8159060505)
covers CLI validation on `feature/research-workflow`. [377708](reports/workflow/377708.log.txt)
retains the failed assertion. [377709](reports/workflow/377709.log.txt) confirms
three passing tests and [12 matching outputs](reports/workflow/377709.commands.tsv).
[Issue #651](https://github.com/LifeWorks/GROOVE/issues/651#issuecomment-8159777460)
covers the missing installation and PBS pages in the first preview package.
[The extracted archive checks](reports/workflow/README.md#packaged-guides)
passed on the corrected serial and Open MPI 5 packages. Both fixes shipped in [v0.4.1](releases/v0.4.1.md). [GitHub readback](reports/maintenance/workflow-651.txt)
covers the ledger through #651.
On `feature/ionerdss`, [#652](https://github.com/LifeWorks/GROOVE/issues/652#issuecomment-8161021171)
tracks the per-type reader and [#653](https://github.com/LifeWorks/GROOVE/issues/653#issuecomment-8160914706)
the missing inventory example in the targeted export. [PBS records](reports/ionerdss/README.md)
retain the original differences and the corrected checks. These two changes are separate from v0.4.1.

Of the 652 issues in the audit, **574 were completed**, **57 were closed
as not planned** and **21 remain open**. The [1.4 increment](UPSTREAM_TRACKING.tsv)
has no open delivery gates. The [readback through #653](reports/maintenance/ionerdss-653.txt) covered
652 states, 643 sets of review comments and labels, and 2,697 distinct source and evidence paths
at their recorded commits. On `feature/parallel-performance`, [#643](https://github.com/LifeWorks/GROOVE/issues/643) records the UCX installation check and [#644](https://github.com/LifeWorks/GROOVE/issues/644) the [serial driver preparation](reports/9ags/insertion.txt).
[#645](https://github.com/LifeWorks/GROOVE/issues/645) separates inter-rank agreement from CLI and worker errors. [377243](reports/9agw/377243.aborts.tsv) verified the corrected driver across five stacks.
[#646](https://github.com/LifeWorks/GROOVE/issues/646) fixes the root for the example export. [377268](reports/9agx/README.md) passed both documented two-host runs.
[#647](https://github.com/LifeWorks/GROOVE/issues/647) and [#648](https://github.com/LifeWorks/GROOVE/issues/648) cover serial command diagnostics and upgrade archive discovery. [377352](reports/9ahb/README.md) exercised both generations of the executable. [#649](https://github.com/LifeWorks/GROOVE/issues/649) fixed the historical branch assumption. [Six original GitHub comments](reports/maintenance/branch-649.txt) and [15 checks in 377356](reports/9ahb/377356.log.txt) verified the correction.
[Issue #640](https://github.com/LifeWorks/GROOVE/issues/640) was resolved on `feature/openmpi5` with [verified CPU placement](reports/9agn/README.md).
The [#640 readback](reports/maintenance/mpi-640-final.txt) precedes the [maggard diagnostic](reports/9agp/README.md). [#641](https://github.com/LifeWorks/GROOVE/issues/641) tracks the default launch timeout on n100 and n097. The alternative launcher now forwards the same settings to each worker ([#642](https://github.com/LifeWorks/GROOVE/issues/642#issuecomment-8139824985)).
The 0.1.0 acceptance remains separate. The [original delivery snapshot](reports/9abu/README.md)
records the earlier 496 completed and 76 open. The subsequent
[maintenance decisions](reports/legacy-cpp/closures.tsv) account for
57 closures. [Subsequent readbacks](reports/maintenance/remote.tsv)
record the [#574 and #575 corrections](reports/9ace/README.md),
the [#529 and #576 sample and restart repairs](reports/9acg/README.md),
the [#577 historical mapping checks](reports/9ach/template.md),
the [#578 and #579 portable MPI corrections](reports/9aci/build.md),
the [#580 placement fix and #98 evaluation](reports/9aci/README.md)
and the [#102 CUDA decision](reports/9acj/README.md).
The original audit, comments and test results remain available.

| Class | Basis | Total | Reviewed | Completed | Not planned | Open |
|---|---|---:|---:|---:|---:|---:|
| A | Fixed and verified | 345 | 345 | 345 | 0 | 0 |
| B | Fixed, pending verification | 0 | 0 | 0 | 0 | 0 |
| C | Unresolved Rust bug | 0 | 0 | 0 | 0 | 0 |
| D | C++ upstream issue | 63 | 63 | 1 | 57 | 5 |
| E | Test infrastructure or validation | 221 | 221 | 216 | 0 | 5 |
| F | Enhancement or scheduled work | 13 | 13 | 12 | 0 | 1 |
| G | Duplicate or superseded | 0 | 0 | 0 | 0 | 0 |
| H | Insufficient evidence | 10 | 1 | 0 | 0 | 10 |

The opening set of 458 has 391 completed, 51 not planned and 16 open.
The 194 later issues have 183 completed, 6 not planned and 5 open.
The [functional audit](FEATURE_PARITY_AUDIT.md) uses its own A–E scale.

## Delivery impact

- Completed items include 345 verified fixes, 216 test or infrastructure corrections, 1 shared input repair and 12 enhancements. These include the [#98 portable MPI evaluation](reports/9aci/README.md) and the [#101 distributed checklist](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530). See [the original closure](reports/9abu/close-101.json) and [P0–P11 evidence](reports/9aca/README.md).
- Active development of the [C++ simulator](../docs/legacy-cpp.md)
  ended after the Rust merge. The 57 records tagged `legacy-cpp` retain
  class D, the original review, source revisions and evidence. Their
  GitHub reason is `NOT_PLANNED`. They add zero verified fixes.
- The [0.1.0 reconciliation](reports/maintenance/reconciliation.txt) checked
  all 579 states, 570 sets of review comments and labels, and 2,286
  distinct source and evidence paths at their recorded commits.
  Nine reserved H records remain outside the review. No conclusion of
  correctness is drawn from them.
- Of the 56 issues from #581 through #636, 30 verified fixes, 13 verification
  corrections and ten new capabilities were completed. Three upstream
  differences remain open. See the [corrected candidate](reports/9adv/README.md),
  [combined run](reports/9adw/README.md), [distribution](reports/9adx/README.md),
  [timing correction](reports/9adz/README.md) and the
  [register correction](reports/maintenance/register-020.md).
- After the [0.2.0 readback](reports/maintenance/upstream-020-final.txt), [#637](https://github.com/LifeWorks/GROOVE/issues/637#issuecomment-8131386130) fixed the rsmpi test driver on `rust-rewrite`. The original merged console in 376513 lost complete records. [376517 and 376518](reports/9aev/README.md) recovered all 80 records from individual rank logs on Open MPI and MPICH. The simulation output was unchanged.
- Following the [#637 readback](reports/maintenance/rsmpi-637-final.txt), [#638](https://github.com/LifeWorks/GROOVE/issues/638#issuecomment-8138125050) removed an unused type alias from the compact site search on `rust-rewrite`. [376994](reports/9afn/README.md) stopped before timing. [376996](reports/9afo/README.md) passed the original Clippy settings, 271 targeted tests and all 42 output comparisons.
- Following the [#638 readback](reports/maintenance/compact-638-final.txt), [#639](https://github.com/LifeWorks/GROOVE/issues/639#issuecomment-8138356917) corrected the legacy assembly reader for grouped site histories on `rust-rewrite`. [377023](reports/9afr/README.md) caught both missing conversions during compilation. [377027](reports/9afs/README.md) passed the build, 273 targeted tests including ID remapping, strict Clippy and 42 output checks.
- [GROOVE 0.3.0](releases/v0.3.0.md) incorporates the fixes for #637, #638 and #639. [377070–377074](reports/9agk/README.md) verify the package build, including the separate MPI rank logs.
- The twelve reviewed open issues below remain distinct from those
  nine. See [maintenance priorities](REMAINING_WORK.md) and the
  [original acceptance criteria](DEFINITION_OF_DONE.md).

## Remaining reviewed exceptions

| Issue | Reason to keep open | Required evidence |
|---|---|---|
| [#102](https://github.com/LifeWorks/GROOVE/issues/102#issuecomment-8116671897) | F. G0–G2 complete. The largest warm run saved 14.1% on one GPU. Setup absorbed that gain for a single run. | Defer G3–G9 until an actual workload justifies further work. Multi-GPU and ensemble results remain unknown. |
| [#459](https://github.com/LifeWorks/GROOVE/issues/459) | D. Three old archives omit fields needed by modern readers. | Recover an authoritative reader or source for the missing data before conversion. |
| [#530](https://github.com/LifeWorks/GROOVE/issues/530) | D. The parent macro file still has conflicting release rates. | Resolve model intent, preserve the original and test the corrected input with an occupied product. |
| [#608](https://github.com/LifeWorks/GROOVE/issues/608) | D. Supplied coordinates can leave a rigid body outside the reflecting box in upstream 1.4. [376159](reports/9acw/README.md) | An upstream build must retain the 16 valid centers, reject both external ones and keep all rigid sites within the box. |
| [#615](https://github.com/LifeWorks/GROOVE/issues/615) | D. A forward list containing only bimolecular state changes gives the upstream grid zero search radius. [376172](reports/9ada/README.md) | Check the same box and sphere controls after upstream includes the missing reaction reach. |
| [#631](https://github.com/LifeWorks/GROOVE/issues/631) | D. Subtraction in upstream `dissociate2D` loses precision for a tiny release. [376237](reports/9adn/README.md) and [376269](reports/9adw/README.md) | Compare a future upstream correction with the independent 80-digit reference and the original area threshold. Retain the stable Rust result. |
| [#232](https://github.com/LifeWorks/GROOVE/issues/232) | H. Three-site selective removal lacks a complete stock sphere history. | A complete original reference on the same input or a demonstrated upstream failure. The validated Rust continuations are a separate result. |
| [#246](https://github.com/LifeWorks/GROOVE/issues/246) | E. One MPI launcher reported an abnormal exit after writing the rows. | Establish the launch cause or a durable correction. Accept only clean launches with successful postprocessing. |
| [#247](https://github.com/LifeWorks/GROOVE/issues/247) | E. Individual commands timed out before the PBS limits. | Establish the cause and keep the original logs and completed replacements. |
| [#403](https://github.com/LifeWorks/GROOVE/issues/403) | E. The missing-log reviewer was fixed, the reason 349454 did not start remains unknown. | Scheduler evidence explaining exit −2. |
| [#452](https://github.com/LifeWorks/GROOVE/issues/452) | E. The optional combined diagnostic stopped at 19 of 32 variants. | Keep the partial panel out of the verdict. The required claims use stock controls and the isolated panels. |
| [#641](https://github.com/LifeWorks/GROOVE/issues/641) | E. The PBS-integrated MPI launcher timed out on n100 and n097. | Confirm the site cause and a clean native launch on the affected pair. See the [bounded diagnostic](reports/9agp/README.md) and the [verified two-host alternatives](reports/9aha/README.md). |

## Reading and resuming the audit

The [original readback](reports/9abu/remote.tsv) is immutable. The
[maintenance table](reports/legacy-cpp/closures.tsv) supplements it by
issue number. Later changes are stored in [a separate file](reports/maintenance/remote.tsv).
For each new structured resolution, add the actual development branch to the [branch register](reports/maintenance/branches.tsv). The single `- Branch:` field in the note must match it. Preserve earlier disclosures and use `--git` with the published ref to verify commit reachability.

The [read-only verifier](tools/issue_resolution.py)
combines them and compares the result with the ledger and optionally
GitHub. Each `not-planned` entry keeps its earlier audit comment in
`resolution_url`. The separate `maintenance_url` records the English
notice with links to that comment, the evidence and the archived source.
An issue-specific `groove-legacy-cpp-` marker identifies that notice.
Do not add it again. A maintenance closure has no verified-fix marker.

The other `resolution_stage` values are `reserved`, `review-note`,
`resolution-posted` and `closed`. A published resolution can precede a
state change. Count the closure only after GitHub confirms it. Earlier
comments about the pre-merge status describe the time they were posted.

1. The initial `gh issue list --repo LifeWorks/GROOVE --state all --limit 600 --json number,title,url,state,updatedAt` returned 458 open records. GitHub CLI GraphQL reads added labels, issue text, comments and linked timeline events in small groups. Reserved records are retained for tracking only. The initial snapshot of 452 detailed records contains 75 comments across 64 issues and 1,169 timeline events, including 824 commit references. #101 and #222 required extra pages. The ledger retains counts and the referenced commit IDs separately from reviewed fix IDs.
2. The local read cache is `target/issue-audit/20261226/`. The issue number, original title, URL and initial timestamp in the TSV allow recovery if that cache is unavailable. For a queued row, use `gh issue view NUMBER --repo LifeWorks/GROOVE --json number,title,body,comments,labels,state,updatedAt,url`. Check the quota with `gh api rate_limit`. Read timeline links with `gh api --paginate repos/LifeWorks/GROOVE/issues/NUMBER/timeline` and compare `git log rust-rewrite --grep='#NUMBER\b'` with actual code. Use [366126](reports/9wq/README.md) to locate source and report candidates. No network operations run in the indexing job.
3. Check the original symptom and requested result against the current functions, the relevant change, inputs, receipt, outcome, direct regression and any later contradictions. Inspect [status](STATUS.md), [plan](PLAN.md), [matrix](FEATURE_MATRIX.md), the feature audit and the remaining tasks. Preserve all historical failures. A commit reference or passing unrelated suite cannot justify a closure. Run only a necessary focused check on PBS.
4. The original rewrite checked fix ancestry against `refs/heads/rust-rewrite`. For maintenance, verify that the correct revision is published and record its branch. Leave an English comment with the cause, change, branch, immutable commit and report links, relevant jobs, limitations and release status. Verify the comment before closing, then read the label, state and comment URL back from GitHub. Preserve existing labels. On recovery, first check `resolution_url`, the current comments and the unique `groove-review-` marker. Resume an interrupted close without posting twice. The URL and the recorded effective timestamp identify a completed action.
5. Track each new Rust defect separately after a duplicate search. Reference its issue in the fix commit, verify the published revision and document the result before closing it. B, C and H remain open. E closes only for verified corrections. G requires a primary issue covering the whole original report. Keep the maintenance decision separate from technical acceptance.

The TSV records paths relative to `rust/`. A leading `../` refers to the repository root. Space-separated commit IDs, sources and report paths belong to that issue only. A dash indicates absent data. `evidence_revision` pins the report tree and `fix_commit` pins the actual correction. For #60–#66, `title` is the English translation applied on GitHub and `original_title` preserves the previous title. The body, comments, labels and state were checked before and after the title change. For unchanged titles the original is in `title`. `checked_at` records the latest confirmed GitHub update time.
