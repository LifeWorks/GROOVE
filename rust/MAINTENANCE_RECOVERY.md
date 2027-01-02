# Kodiak 维护前保存与维护后恢复指南

## GROOVE 1.2.0 · Linux x86-64 release

[Public downloads](https://github.com/LifeWorks/GROOVE/releases/tag/v1.2.0) · [Read-only review](../docs/experiment-review.md) · [Release notes](releases/v1.2.0.md) · [Distribution record](reports/release-120/)

The release integrates [the accepted branch](https://github.com/LifeWorks/GROOVE/commit/056060bc397df3fa588d53473718ec58238e0bad) and distributes all eight original products from `4109a8ec2c2420a5204c9c2671dd09a466578719`. [PBS 384544](reports/review12/384544.log.txt) assembled the files and [384545](reports/review12/384545.log.txt) verified the installed distribution. Apple Silicon remains Preview with [#744](https://github.com/LifeWorks/GROOVE/issues/744) open. The [#756 test fixture correction](reports/release-120/#hosted-release-check) passed on the original failing platform. The candidate notes below record the earlier state before release authorization.

Release checkout on Kodiak is `target/worktrees/release120` under the original GROOVE directory. The sibling `review12` keeps all qualification data. Use the [download verification guide](reports/release-120/) and compare the tag to the distribution record. Resolve the exact release revision with `git rev-parse 'v1.2.0^{commit}'`. The local release storage is `target/ship120/` in the release checkout. Leave the existing user installation and previous releases intact.

<!-- progress -->
## Candidate history · 100/100 verified

[Candidate accepted on Linux x86-64](MULTI_COLUMN_REVIEW_ACCEPTANCE.md). All 24 PBS receipts are final. The 14 jobs on the frozen product passed. The one development failure (384504) was corrected in 9e23ffdf. Issues #753, #754 and #755 are closed. Apple Silicon stays Preview with #744 open. Stop here pending explicit maintainer authorization.

Remaining gates — none. Combined regression 1/1 complete. Frozen build `4109a8ec2c2420a5204c9c2671dd09a466578719`. No Actions, release, tag or merge.

[Scope](MULTI_COLUMN_REVIEW_PLAN.md) · [Matrix](MULTI_COLUMN_REVIEW_MATRIX.tsv) · [Evidence and inputs](reports/review12/) · [Jobs](reports/review12/jobs.tsv)

Use `feature/multi-column-review` from the GROOVE-main repository, based on v1.1.0 (8fa6594f). The preceding evidence commit `9fc2cf927441054a11a36242d38c38c23ddfb427` was verified on the remote. Resolve the current evidence commit and remote directly below. Read the latest acceptance entry first. Older release instructions below are historical.

    cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/review12
    git status -sb
    git log -1 --format='%H %s'
    git log -1 --format='%H %s' -- rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md
    git ls-remote origin refs/heads/feature/multi-column-review refs/heads/main
    cat rust/reports/review12/jobs.tsv
    cat target/verify12/jobs.tsv
    qstat -u fengs

Rust 1.100.0, existing locked offline crates, Linux X11/Xvfb (378390), CPython 3.12.8 and the 381768 offline wheelhouse. Old package and Mac worktrees stay read-only. See `target/pbs/<id>.bcm11/job.log` and the selected input paths in the evidence index. Only use private study copies. No new study. No engine, sampler, MPI defaults or #744 work. No outstanding jobs or further qualification. The eight Linux files and SHA256SUMS remain at `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/review12/target/pbs/384544.bcm11/packages/`. Read `rust/MULTI_COLUMN_REVIEW_ACCEPTANCE.md` and the files `README.md`, `artifacts.tsv` and `delivery.tsv` in `rust/reports/review12/`. The 1.1.0 reference study is at `../experiments11/target/pbs/382242.bcm11/study`. Reference tables and digests are in `rust/reports/review12/reference/`. Installed screenshots, executed notebooks, outputs and regression logs are in `rust/reports/review12/qualification/`. R1–R6, B1–B9 and the 44 previous contracts are frozen. One combined round used, no performance or additional model campaign. Do not rerun, publish or replace the existing installation. Wait for the maintainer.
<!-- end progress -->

## GROOVE 1.1.0 · Linux x86-64 release

[Downloads](https://github.com/LifeWorks/GROOVE/releases/tag/v1.1.0) · [Notes](releases/v1.1.0.md) · [Eight artifacts](reports/experiments11/artifacts.tsv) · [PBS 383646](reports/release-110/)

The release uses the original `ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37` products qualified at `15a8e81b057f944b90cfdd9cdd6815388b1ab0b9`. The release check verified each file, the unpacked tools, the frozen plan and offline Python reader. The independent Apple Silicon integration remains a restricted Preview with no Mac files in this release. [#744](https://github.com/LifeWorks/GROOVE/issues/744) remains open. The default mathematics and checkpoint format are unchanged. Earlier candidate notes below describe the state before the release decision.

Release checkout on Kodiak is `target/worktrees/release110` under the preserved GROOVE tree. Keep the sibling `experiments11` candidate and `experiments11-apple` integration separate. The original products are in `../experiments11/target/pbs/382247.bcm11/packages`. The expanded release check is in `target/pbs/383646.bcm11`. With the tag and nine downloaded assets, use the [readback instructions](reports/release-110/). Resolve the exact release with `git rev-parse 'v1.1.0^{commit}'`. Do not rerun the candidate jobs to recover a release.

<!-- experiments11 -->
## GROOVE 1.1 · Ready for maintainer review

[Scope](EXPERIMENTS_PLAN.md) · [Matrix](EXPERIMENTS_MATRIX.tsv) · [Working records](reports/experiments11/)

**Stop at the unpublished candidate.** [Final report](EXPERIMENTS_ACCEPTANCE.md) · [Installed workflow](reports/experiments11/qualification/) · [44 retained contracts](reports/experiments11/compatibility.tsv) · [43 terminal jobs](reports/experiments11/jobs.tsv) · [Eight files](reports/experiments11/artifacts.tsv) · [SHA256SUMS](reports/experiments11/SHA256SUMS)

The 16 decisions comprise one audit, E1–E6, C1–C3, Q1–Q3 and D1–D3. The only integrated regression ran in PBS 382208 on 2c41dd50205d7f66e973a9295e2f90760b69b0f3. Build ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37 corrected only the guide and preflight after #743. PBS 382231–382237, 382242, 382247 and 382251–382253 qualified the corrected set. Evidence commit 4961ac9c8377aa5c669618a122e82094a41a62d6 precedes this final reporting commit. Resolve the reporting SHA with git log -1 --format=%H -- rust/EXPERIMENTS_ACCEPTANCE.md. No further development, validation or scheduler action is pending. No performance round or new platform build. No GitHub Actions runs on this branch. Issues #735–743 were resolved before merge or release. The separate laptop work stays independent. Await explicit publication and merge authorization.

Use feature/scientific-experiments in the worktree below. The branch tip includes documentation and is resolved by git. For the initial work the parent repository was GROOVE-main, baseline v1.0.0 at 8543a7b2. Preserve all old worktrees. Rust 1.100.0, existing offline Cargo caches, installed 382045 binary, 378390 X11 libraries and the existing offline Python environments are available. Select the six eligible queues using rust/tools/native_submit.py. Only submit stages still missing at the selected revision. All builds, simulations, GUI checks and packaging run under PBS. No new hosted platform run. Apple Silicon belongs to the laptop. No merge, tag or publication.

    cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/experiments11
    git status -sb
    git log -1 --format='%H %s'
    git ls-remote origin refs/heads/main refs/heads/feature/scientific-experiments
    cat rust/EXPERIMENTS_MATRIX.tsv target/verify11/jobs.tsv
    qstat -u "$USER"
    for log in target/pbs/*.bcm11/job.log; do echo "$log"; tail -3 "$log"; done
    gh issue list -R LifeWorks/GROOVE --state open

All verification steps already have terminal results. Do not rerun them on recovery. The following commands are read-only. Start in the worktree above.

    git branch --show-current
    git log -1 --format='%H %s' -- rust/EXPERIMENTS_ACCEPTANCE.md
    git diff --name-only ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37 HEAD
    git diff --stat v1.0.0 origin/main
    git ls-remote origin refs/heads/main refs/heads/feature/scientific-experiments 'refs/tags/v1.0.0*' 'refs/tags/v1.1.0*'
    cat rust/EXPERIMENTS_ACCEPTANCE.md
    cat rust/reports/experiments11/jobs.tsv
    cat target/pbs/382247.bcm11/revision.txt
    cmp rust/reports/experiments11/SHA256SUMS target/pbs/382247.bcm11/packages/SHA256SUMS
    ls -lh target/verify11/candidate-110/packages/
    cat target/pbs/382252.bcm11/cases.tsv target/pbs/382253.bcm11/identities.tsv

[The verified candidate](reports/experiments11/artifacts.tsv) is at target/pbs/382247.bcm11/packages. The candidate-110 convenience link points to this collection. Keep the private wheel cache at target/pbs/382237.bcm11/wheelhouse out of any publication. Keep all reports separate from the product revision. Preserve target/pbs-logs, target/verify11/sched-* and target/pbs/<number>.bcm11 with job.log, scheduler.txt and the raw data. Two pre-launch holds have scheduler records only. [The evidence index](reports/experiments11/README.md) lists every diagnostic and replacement. The installed workflow lives at target/pbs/382232.bcm11/installed/experiments with [screenshots](reports/experiments11/qualification/desktop/screens/) and [X11 events](reports/experiments11/qualification/desktop/interaction/). The standalone [PBS export](reports/experiments11/qualification/review/) comes from 382242. Review [the notebook](reports/experiments11/qualification/executed-experiments.ipynb) and [direct controls](reports/experiments11/controls/) without rerunning a solver.

Frozen plan 4143365cf4542701 covers three off-rates, three independent seeds per rate, a maximum of two local children and the five saved rows of A(c). There is no scheduler service or second study. The original 44 scientific contracts remain in force. Linux x86-64 is the only newly packaged target. The last remote check found v1.0.0 main at 8543a7b24c219a1021c281feb07985037ee980db and no open PR. The live remote references take precedence over a cached origin/main. If main changes, review the intervening changes and their actual effects before any authorized integration. Leave #734 and the laptop work alone. No changes of default GUI, backend, registry, tag or release are authorized. Older sections below are historical.
<!-- end experiments11 -->

<!-- stable10 -->
## GROOVE 1.0.0 · Stable Integrated Scientific Simulation Platform

[Release plan](STABLE_RELEASE_PLAN.md) · [Job ledger](reports/stable10/jobs/index.tsv)

The maintainer approved the fast-forward of `main` from `v0.9.0` through `feature/stable-platform`, the annotated `v1.0.0` tag and the [GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0). [PBS 382045](reports/release-100/) verified the [release instructions](https://github.com/LifeWorks/GROOVE/commit/61627bc4b625f7e94664e3529f1fb02973629fc4), 15 named assets, serial restart, installed desktop, first project in Bash and Fish and the offline Python installation. The [release notes](releases/v1.0.0.md) link to the two manifests. No registry distribution is part of this release.

[Acceptance report](STABLE_RELEASE_ACCEPTANCE.md) · [Installed example](reports/stable10/delivery/) · [Platform limits](reports/stable10/platforms/) · [Six results](reports/stable10/tasks.tsv)

The [qualified revision](https://github.com/LifeWorks/GROOVE/commit/e1dc77c73f99bf0f37f55824c86ce49d2b993fa3) preserves program build `1820bcf9a368aedaa2b65562fa4afd32ddc14c53`. Six scoped gates total 100/100 engineering points. [381950](reports/stable10/jobs/381950.log.txt) reconciled the 44 inherited workflows, 173 historical points, 1,130 passing tests and 63 original ignores. [381813](reports/stable10/jobs/381813.log.txt) matched the 20-million-iteration continuous and upgraded controls, including all 40,001 samples. The [single regression](reports/stable10/regression/) continued after two tooling failures. #726–733 are closed. [381998](reports/stable10/jobs/381998.log.txt) matched 732 GitHub records with no open delivery blocker. No performance study was added.

Linux x86-64 is the full desktop target. [Actions 52889875456](https://github.com/LifeWorks/GROOVE/actions/runs/52889875456/attempts/2) retained three hosted builds. Apple Silicon received no runner on either attempt and the run concluded with a failure. Keep that platform unqualified. Windows and Linux ARM64 remain unsigned previews. [Windows recovery](reports/stable10/windows/) verified the original ZIP and provenance. [382003](reports/stable10/jobs/382003.log.txt) and [382004](reports/stable10/jobs/382004.log.txt) verified 11 primary files and two previews. Preserve both groups separately.

[PBS 382005](reports/stable10/jobs/382005.log.txt) checked [the qualification report](https://github.com/LifeWorks/GROOVE/commit/876f63c33a129db163616751dc782487a6f375fe), 326 local references, installed captures and both manifests. The product build identifies the distributed binaries. The annotated tag identifies the complete repository including release records. The main worktree is `/data/fengs/workspace/BioJazz/GROOVE-main`. The release worktree and handoff remain in place.

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/stable10
git status -sb
git rev-parse HEAD 'v1.0.0^{commit}'
git log -3 --oneline
git ls-remote origin refs/heads/main refs/heads/feature/stable-platform refs/tags/v1.0.0 'refs/tags/v1.0.0^{}'
gh release view v1.0.0 -R LifeWorks/GROOVE --json url,isDraft,isPrerelease,publishedAt,targetCommitish
cat rust/reports/release-100/index.tsv
grep -E 'release|public' target/verify10/jobs.tsv |tail -4
cat rust/reports/stable10/tasks.tsv
cat rust/reports/stable10/jobs/index.tsv
cat target/verify10/release-100/BUILD.txt
ls -l target/verify10/release-100/packages target/verify10/release-100/previews
gh run view 52889875456 -R LifeWorks/GROOVE --json headSha,status,attempt,conclusion
qstat -u fengs
```

The public readback uses `target/verify10/release-100/public/` with separate receipts in `target/verify10/release-100/receipts/`. Check `target/verify10/jobs.tsv` for the `public` job ID and `target/pbs/<id>.bcm11/job.log` for its result. The handoff directory is `target/verify10/release-100`. Use [inventory.tsv](reports/stable10/delivery/inventory.tsv) with [packages/SHA256SUMS](reports/stable10/delivery/SHA256SUMS), and [previews.tsv](reports/stable10/delivery/previews.tsv) with [previews/preview-SHA256SUMS](reports/stable10/delivery/preview-SHA256SUMS). [BUILD.txt](reports/stable10/delivery/BUILD.txt) and [physical jobs](reports/stable10/delivery/platform-jobs.tsv) identify their sources. PBS 382003 retains the independent original package collection. Do not recreate the program packages or repeat a successful run.

Use `target/pbs/<id>.bcm11/job.log`, `scheduler.txt`, `target/pbs-logs/` and `target/verify10/jobs.tsv` for original records. `target/verify10/hosted/*.zip` holds the exact uploaded artifacts. Attempt logs and JSON receipts are under `target/verify10/52889875456-*`. The Windows verification folders are `target/verify10/verify-win-52892243349-1` and `target/verify10/verify-win-52892693038-1`. The [desktop captures](reports/stable10/delivery/captures.tsv) and [original failures](reports/stable10/regression/) are preserved. The Windows-only readback is complete. The Apple Silicon retry allowance is exhausted.

The [runbook](RELEASE_MAINTENANCE.md) covers the seven crates, locked dependencies, Rust 1.100.0, offline Python 3.12 environment, X11, OpenGL, MPI runtime selection and evidence collection. Keep the neighboring `studio09` public readback and PBS 379536 install, `studio08` trajectory and `ionerdss05` environment intact. Kodiak build and verification commands run under PBS only. The qualification and installed release checks are complete. Avoid resubmitting them.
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

Branch `feature/modeling-independence`, checkout `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio09`. The main checkout is `/data/fengs/workspace/BioJazz/GROOVE-main`. Historical release sections follow the current work. This checkout uses the sibling studio08 evidence for the 0.8.0 upgrade. Preserve its `target/pbs/379282.bcm11/packages` and `379271.bcm11/serial` plus the older io05 reference directories. Local frozen artifacts are in `target/pbs/379816.bcm11/packages` and `target/pbs/379816.bcm11/previews`. Each directory has a distinct SHA256SUMS. The deterministic readbacks are complete. The primary set comes from PBS 379535 (379516–379518, 379520, 379522 and 379528) and individual hosted jobs 163474160975, 163474161029 and 163474161051. PBS 379519 missed the host Python 3.11 binary. Use 379528 for the accepted wheel and offline dependency cache. `target/verify09` holds the original scheduler snapshots, both attempts, the Actions log archive and `platform-final-52800430286`. The hosted Apple ARM job 163474161123 never ran. No resubmission is needed. [Issues #721–#725](ISSUE_RESOLUTION_AUDIT.md) were closed with English evidence. PBS 379523 recorded zero open delivery gates. No change to the simulation or MPI defaults, no performance comparisons or optimization rounds. Qt, Tk and the optional 2.2.5 provider remain available.

The complete upload directory is `target/pbs/381450.bcm11/ship`. Preserve the download receipts and public copies under `target/verify09/release-090`. The `public` row in `target/verify09/jobs.tsv` identifies the public verification job. Use the following read-only commands for the release and original evidence. The delivery run took place in the independent worktree. For verification, use the frozen product and the two recorded manifests. Do not rebuild the original set from the later documentation commits.

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio09
git rev-parse HEAD 'v0.9.0^{commit}'
git ls-remote origin refs/heads/main 'refs/tags/v0.9.0^{}'
gh release view v0.9.0 --repo LifeWorks/GROOVE --json tagName,url,publishedAt,assets
cat target/pbs/381450.bcm11/job.log
git log -1 --format='%H %s' -- rust/reports/studio09/delivery/inventory.tsv
git diff --exit-code 1a198898c21f0072fab608300b949dd09aff6cab HEAD -- rust/src rust/studio rust/python rust/mpi rust/hybrid rust/rsmpi rust/rayon
cat rust/reports/studio09/{tasks.tsv,jobs/index.tsv}
cat target/pbs/379816.bcm11/{inventory.tsv,previews.tsv,job.log}
gh run view 52800430286 --repo LifeWorks/GROOVE --json headSha,attempt,conclusion,jobs
```

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio09
git status -sb
git log -4 --oneline
git diff --stat v0.8.0...HEAD
test ! -e target/verify09/jobs.tsv || cat target/verify09/jobs.tsv
qstat -u fengs
```

Use Kodiak PBS with a current queue and node check for every build and test. `rust/pbs/modeling.pbs` takes `REVISION` and `STAGE` and writes `target/pbs/<job-id>/job.log`. Rust, the offline crate cache, X11 runtime from PBS 378390, Xvfb and software OpenGL match the previous release. No optimization or performance rounds.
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

### Locate the release and verify the handoff

The release worktree is `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio08`. The main checkout is `/data/fengs/workspace/BioJazz/GROOVE-main`. The release guide is pinned at `cf34629d4675f5f6077db79c1a144c2be2d03afc`. The acceptance record is `af0929d6b746f7a8c8100959affc042efbf09cec`. Use the tag to identify the final release commit even after later work on `main`.

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio08
git status -sb
git rev-parse 'v0.8.0^{commit}'
git ls-remote origin refs/heads/main refs/heads/feature/native-3d 'refs/tags/v0.8.0^{}'
gh release view v0.8.0 --repo LifeWorks/GROOVE --json url,isDraft,isPrerelease,publishedAt,assets
git diff --exit-code 82a8ae85d59492c76e10b37d047ba4780408b8bd v0.8.0 -- rust/src rust/studio rust/python/src rust/python/python rust/mpi rust/rsmpi rust/hybrid rust/rayon
cat rust/reports/studio08/delivery/inventory.tsv
cat rust/reports/release-080/receipts.txt
cat target/verify08/jobs.tsv
qstat -u fengs
```

The original files remain in `target/pbs/379282.bcm11/packages/`. The [release verifier](reports/release-080/verify.pbs) uses the published manifest and the approved inventory. Publication receipts are kept separately from the original 45 candidate jobs. Look in `target/verify08/release-080/` for the GitHub API snapshots and the downloaded `public/` set. Use the `public` line of `target/verify08/jobs.tsv` to locate its PBS result. A missing receipt alone does not imply that a tag or release is missing. Check the remote state before taking any action. Do not replace published files.

The [image ledger](reports/studio08/delivery/captures.tsv) points to the installed run in `target/pbs/379261.bcm11/`. The large input is `target/pbs/379243.bcm11/saved/1/DATA/trajectory.xyz`. Preserve original job folders under `target/pbs/`, scheduler logs under `target/pbs-logs/`, platform records under `target/verify08/` and all other worktrees. Linux graphics require X11, XKB, XCB and OpenGL. Tests used Xvfb, Mesa and XTest. Kodiak builds, simulations and graphical verification use PBS and live availability across the six approved queues.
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

### Verify the release without changing either checkout

```bash
cd /data/fengs/workspace/BioJazz/GROOVE-main
git status -sb
git rev-parse 'v0.7.0^{commit}' main origin/main
git merge-base --is-ancestor 9a1c17c726b7d7aeab192ebf62292dd839124ef9 v0.7.0
gh release view v0.7.0 --repo LifeWorks/GROOVE --json tagName,url,isDraft,isPrerelease,assets
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio07
git status -sb
cat target/pbs/379215.bcm11/scheduler.txt
cmp rust/reports/studio07/handoff/SHA256SUMS target/pbs/378876.bcm11/packages/SHA256SUMS
```

The tag and main point to the same commit at publication. Preserve the
original feature checkout, `target/pbs/378876.bcm11/packages/` and
`target/pbs/379215.bcm11/`. The [scheduler receipt](reports/release-070/receipts.txt)
records a successful release check. No further PBS or hosted runs are due.
The candidate history below retains the GUI captures, platform limits,
issue dispositions, setup and performance budget.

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

### Resume the workstation

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/studio07
git status --short --branch
git log -1 --format='%H %s'
git worktree list
git ls-remote origin refs/heads/feature/native-studio
gh issue list --repo LifeWorks/GROOVE --state open
gh run list --branch feature/native-studio --limit 8
qstat -u fengs
qstat -Q zeke maggard rose craven capybara kevlishvili
pbsnodes -av -F json
ls -lt target/pbs target/pbs-logs
cat rust/NATIVE_STUDIO_REMAINING_WORK.md
```

Use the Kodiak Rust toolchain (1.95+), local offline Cargo registry,
Xvfb, XTest, ImageMagick and Mesa software GL for graphical jobs.
The prior X11 library is `../ionerdss05/target/pbs/378390.bcm11/x11/lib`.
Batch logs and job snapshots live in `target/pbs/<job-id>/`. Keep
`target/pbs-logs/` and `rust/reports/studio07/` including screenshots.
Verify recent host starts and resources across all six queues. Only PBS
may build, run, simulate, test the GUI, measure or package on Kodiak.
External jobs are limited to free standard non-Kodiak platforms.
No host configuration updates. Keep failures and work from committed
revisions. All eleven steps are closed.

### Identify the exact checkpoint without rebuilding

This section supersedes the older worktree entries below. Use the
published v0.6.0 base, the pinned 0.7.0 build and the saved checkpoint
subject to identify the last evidence commit even if the branch later
moves. From the worktree above use the following read-only commands.

```bash
git log -1 --format='%H %s' --grep='^Conclude the GROOVE 0.7.0 native Studio candidate$' feature/native-studio
git show -s --format='%H %s' 9a1c17c726b7d7aeab192ebf62292dd839124ef9 8cc87edcad486fe263786a238f20cba52ba7808e
cat rust/reports/studio07/jobs/378878.log.txt
cat rust/reports/studio07/handoff/requirements.tsv
cat rust/reports/studio07/handoff/SHA256SUMS
ls -l target/pbs/378876.bcm11/packages/
ls -l rust/reports/studio07/delivery/desktop/screens/
gh run view 52628302765 --repo LifeWorks/GROOVE --json status,conclusion,attempt
gh run view 52629984455 --repo LifeWorks/GROOVE --json status,conclusion,attempt
```

The private files remain on Kodiak. The [handoff inventory](reports/studio07/handoff/)
names every payload and its corresponding run. The SHA-256 of the manifest
is `0ec87238ee625f3fe895f01e1edb4e8d740b262578a09362447c9ec28dc40978`.
Keep `target/pbs/378837.bcm11/installed/` for the full session and
`target/verify07/` for the original host artifacts and scheduler
snapshots. The [raw timing table](reports/studio07/performance/raw.tsv)
and [retained exceptions](reports/studio07/exceptions.md) identify the
earlier results. No scientific, build, benchmark or external job should
be resumed for the completed candidate.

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

Use the tag for the release revision and the inventory for the build.
These read-only checks work in the dedicated main checkout.

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE-main"
git status -sb
git rev-parse 'v0.6.0^{commit}' main origin/main
git merge-base --is-ancestor 7297914a8bfac894e67f688dfe9dbdd3e2a4751e v0.6.0
gh release view v0.6.0 --repo LifeWorks/GROOVE --json tagName,url,isDraft,isPrerelease,assets
```

The Studio checkout remains at
`~/workspace/BioJazz/GROOVE/target/worktrees/studio06`. Keep the
[original jobs](reports/studio06/delivery/) and the private third-party
Python cache there. The original distribution is in
`target/pbs/378663.bcm11/packages`. Compare it with the
[recorded checksums](reports/studio06/handoff/SHA256SUMS).
[The final guide check](reports/release-060/) used revision
`1feac430310cf5030d6aef5cf45b16466b44c185`.
PBS 378683 was held before script execution and withdrawn. The same
check completed as 378685 on zeke. All release jobs have ended.
[Actions 52588745551](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551)
qualified three hosted wheels. Neither Apple Silicon attempt received a
runner. No retry, additional regression or registry publication is pending.
Keep the original working directory and its separate edits intact.

The entries below record earlier checkpoints.

## 0.6.0 · Candidate ready for maintainer review

[Final report](STUDIO_FINAL_ACCEPTANCE_REPORT.md) at `fac228778be434bf5c0164347c99c40c20fd4a9d`. Frozen build `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. All [100 estimated points](STUDIO_REMAINING_WORK.md) and [44 earlier contracts](reports/studio06/delivery/contracts.tsv) have supporting evidence. [The inventory](reports/studio06/handoff/inventory.tsv) has 11 private files verified in PBS 378663.

Stop here. No active development task remains for this candidate. Await the maintainer’s decision about merging and publishing. No additional build, hosted retry, performance trial or next-version development is scheduled.

Last commit before this checkpoint `fac228778be434bf5c0164347c99c40c20fd4a9d`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

Worktree `feature/studio-independence` in GROOVE-main. All Studio PBS jobs have finished. [Actions 52588745551](reports/studio06/platform-final/) finished with a capacity failure on both arm64 Mac attempts. No Apple Silicon wheel is qualified. Four other platforms passed. [All eight reported issues](reports/studio06/issue-check/studio-issues.tsv) are closed with no open delivery issue. The [44 contracts](reports/studio06/delivery/contracts.tsv) retain their original tests. M09 and M10 are unverified and unchanged.

Four Rust directions, one GUI prototype and four UI alternatives evaluated. One performance round on six workload families and one unified regression. Additional experiments are out of scope.

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE/target/worktrees/studio06"
test "$(git branch --show-current)" = feature/studio-independence
git status -sb
git rev-parse HEAD 'v0.5.0^{commit}' origin/feature/studio-independence
git merge-base --is-ancestor v0.5.0 HEAD
git merge-base --is-ancestor 7297914a8bfac894e67f688dfe9dbdd3e2a4751e HEAD
cmp target/pbs/378663.bcm11/packages/SHA256SUMS rust/reports/studio06/handoff/SHA256SUMS
cmp target/pbs/378663.bcm11/inventory.tsv rust/reports/studio06/handoff/inventory.tsv
tail -n 4 target/pbs/378663.bcm11/job.log
cat rust/STUDIO_REMAINING_WORK.md
```

The product, assessment and current branch head are intentionally distinct.
The final log-only checkpoint is the output of `git rev-parse HEAD` on
the development branch. Never rebuild or overwrite the staged files to
match a report commit. Check the [manifest](reports/studio06/handoff/SHA256SUMS)
and [runtime requirements](reports/studio06/handoff/requirements.tsv).

* [Build and integration receipts](reports/studio06/delivery/) cover
  378593–378600, 378602, 378603, 378607 and 378608. Keep job directories in
  `target/pbs` and the two temporary guide homes under `target/verify06`.
  PBS 378601 and 378609 checked the study driver and issue checker.
* The candidate set is `target/pbs/378663.bcm11/packages`. Keep
  `target/pbs/378597.bcm11/wheelhouse` private. The [hosted logs](reports/studio06/platform-final/)
  and original binaries are in `target/verify06/platform-final-52588745551`.
  Previous control environments remain under `../ionerdss05/target/pbs`.
* See [native installation](../docs/getting-started.md),
  [platform choices](PLATFORM_SUPPORT_MATRIX.md), [Python](../docs/python-installation.md)
  and [desktop](../docs/studio.md). The tested full analysis path is
  Linux x86-64, CPython 3.12.8 and the recorded wheelhouse. Match the
  optional MPI bundles with 4.1.8 or 5.0.8. Rust 1.100.0 and maturin
  1.17.3 are build inputs. Ordinary serial runs need neither.

All entries below are historical. The main branch and latest official release remain v0.5.0 at this checkpoint.

## 0.6.0 · Verified package inventory

[PBS 378663](reports/studio06/handoff/) verified all 11 candidate files, 128,646,946 bytes, at `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. [Five target decisions](PLATFORM_SUPPORT_MATRIX.md) retain four qualified platforms. No unverified Mac arm64 artifact is included.

S10 brings the validated weight to 94/100. Complete S11 and stop at the decision gate. Do not rebuild the candidate or retry the hosted run.

Last commit before this checkpoint `818bd6785264ec4b8b6123eb7f5c9c0930a87815`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

[Actions 52588745551](reports/studio06/platform-final/) is complete with the aggregate failure from an unassigned macOS arm64 runner, including the last attempt 162736086798. All 11 delivered files have installed evidence. No candidate PBS job remains active. All eight new issue reviews are closed.

One integrated regression. One paired comparison. Four native directions and one prototype. No pending experiment.

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE/target/worktrees/studio06"
test "$(git branch --show-current)" = feature/studio-independence
git status -sb
git rev-parse HEAD 'v0.5.0^{commit}' origin/feature/studio-independence
git merge-base --is-ancestor v0.5.0 HEAD
git merge-base --is-ancestor 7297914a8bfac894e67f688dfe9dbdd3e2a4751e HEAD
cmp target/pbs/378663.bcm11/packages/SHA256SUMS rust/reports/studio06/handoff/SHA256SUMS
cmp target/pbs/378663.bcm11/inventory.tsv rust/reports/studio06/handoff/inventory.tsv
tail -n 4 target/pbs/378663.bcm11/job.log
cat rust/STUDIO_REMAINING_WORK.md
```

## 0.6.0 · Installed candidate verified on Kodiak

Product revision `7297914a8bfac894e67f688dfe9dbdd3e2a4751e`, [Linux readback](reports/studio06/delivery/), [44 historical contracts](reports/studio06/delivery/contracts.tsv), [hosted wheel records](reports/studio06/platform-final/) and [live issue review](reports/studio06/issue-check/). The 0.5.0-to-0.6.0 checkpoint and joined count table matched uninterrupted operation.

Finish the current native run, then run [the local collector](pbs/studio_candidates.pbs) once with the frozen product SHA. Keep the candidate private. Finish S10 and S11 after verifying the combined inventory.

Last commit before this checkpoint `083de6c6f358cff36ed4e7ba9d76fe2966576ac1`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

All Kodiak candidate builders 378593–378598, default tests 378599, staging 378600, readback 378602, studies 378603, guide jobs 378607–378608 and review checks 378601 and 378609 succeeded. Actions 52588745551 passed Windows, Linux ARM64 and Intel Mac. Apple Silicon was queued at this checkpoint. All eight issues #678 through #685 are closed, most recent live review at 083de6c6.

Hosted run 52588745551 had one [unassigned job](reports/studio06/platform-final/attempt-1.json).
Only the unstarted Apple Silicon job was retried at the same commit.
Follow job 162736086798. Do not request another run. Retain the three
other wheels already installed from attempt 1. Never substitute an
Intel build on the arm64 target. All local checks are complete.

Four native directions and one GUI prototype. One performance round and one complete candidate regression. Preserve all results and perform no additional suite or benchmark.

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE/target/worktrees/studio06"
git status -sb
git rev-parse HEAD
cat rust/STUDIO_REMAINING_WORK.md
tail -16 target/verify06/jobs.tsv
gh run view 52588745551 --repo LifeWorks/GROOVE --json createdAt,updatedAt,headSha,status,conclusion,url,jobs
```

Preserve the earlier staging areas under `target/pbs` and hosted records in `target/verify06`. The final collector needs `COLLECTION_JOB=378600.bcm11`, `INTEGRATION_JOB=378602.bcm11`, `CHECK_JOB=378599.bcm11`, `STUDY_JOB=378603.bcm11`, `ACTIONS_RUN=52588745551` and `REVISION=7297914a8bfac894e67f688dfe9dbdd3e2a4751e`. Check for an existing handoff in the job file first. Follow the [recovery instructions](#studio-060-recovery).

## 0.6.0 · Native platform qualification

[S05](PLATFORM_SUPPORT_MATRIX.md) has four installed pilot hosts and one documented service limitation. [Offline viewer](reports/studio06/viewer-package/), [Linux release wheel](reports/studio06/wheel-package/) and [upgrade](reports/studio06/upgrade/) rehearsals passed. Total verified weight is 84/100.

Freeze the product for S10. Build and exercise the archives once. Include only wheels with installed tests at the frozen revision. S11 needs actual candidate records and an issue review.

Last commit before this checkpoint `7980ffd9fc1188ef8358530b65bb516d1a376411`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

PBS 378585–378587 completed. Four platform pilot runs ended. Actions 52584111296 qualified Intel Mac. The arm64 attempts 52575373911 and 52580303681 never received a runner. Keep #678 open through the package checks. Issues #679 through #683 are closed.

Four native directions. One viewer prototype. One performance comparison. Integrated regression 0/1.

```bash
git status -sb
git log -3 --oneline
cat rust/STUDIO_REMAINING_WORK.md
tail -12 target/verify06/jobs.tsv
gh run list --repo LifeWorks/GROOVE --branch feature/studio-independence --limit 5
```

See [recovery](#studio-060-recovery) for the isolated worktree, PBS roots and preserved hardware evidence.

## 0.6.0 · Paired installations and active guides

[S09](STUDIO_PERFORMANCE_REPORT.md) passes. PBS 378582 retained 112 trials in one comparison. Desktop dependency count fell to 16 and movie to two. Saved tables match the control and directory summary. The work register is 72/100 with S05 remaining in qualification.

S10 and S11 are preparing the same-commit freeze. [378584](reports/studio06/guides/) reproduced #678 in the original 0.5.0 archive. Require verified readback of the actual candidates before closing it.

Last commit before this checkpoint `efba7e62116af4d8e289fec508ff21f2f6f60d42`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

378576 never started. 378581 exposed #683 before timing. 378582 succeeded. The hosted pilots cover Linux ARM and Windows. No runner was assigned to either Apple job in 52575373911. Follow standard retries 52580303681 and 52584111296.

Native scope 4/4. One viewer prototype. One complete paired run of two allowed. Integrated regression 0/1.

```bash
git status -sb
git log -3 --oneline
cat rust/STUDIO_REMAINING_WORK.md
gh run view 52580303681 --repo LifeWorks/GROOVE
gh run view 52584111296 --repo LifeWorks/GROOVE
cat target/pbs/378582.bcm11/summary.tsv
```

Continue with release builders in `rust/pbs`. Keep the 378445 control
packages from the adjacent ionerdss05 worktree. See [Studio recovery](#studio-060-recovery).

## 0.6.0 · Desktop choice and diagnostics

S07 and S08 bring accepted work to 66/100. [Desktop evidence](reports/studio06/desktop/), [Rust explorer](reports/studio06/native/) and [doctor](reports/studio06/doctor/) use isolated jobs. #681 and #682 closed after verification on this branch. [Scope](STUDIO_GUI_DECISION.md) retains Qt, Tk and the native results preview. The independent operation count is 27/36.

Complete S05 as native hosts permit, run S09 with the six frozen families and fix #678 before the package freeze. No changes to main or release metadata on the server.

Last commit before this checkpoint `22bde55851277e76c8fb80af6556fe7cc76b2c8e`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

PBS 378570–378574 finished with zero exit. 378573 exposed #682 during output review. 378574 has the corrected record. Track GitHub Actions 52575373911 for Intel and 52580303681 for ARM after the first job was cancelled for lack of capacity.

Four native directions used. R1 and R3 each have one correction, R2 and R4 one implementation each. One GUI prototype. Timing 0/2, integrated candidate 0/1.

```bash
git status -sb
git log -3 --oneline
gh run view 52575373911 --repo LifeWorks/GROOVE
gh run view 52580303681 --repo LifeWorks/GROOVE
cat rust/STUDIO_REMAINING_WORK.md
```

Current scripts are `rust/pbs/studio.pbs` and `rust/pbs/studio_native.pbs`. Reuse `target/pbs/378571.bcm11/bin/groove-studio`, `378572.bcm11/desktop` and `378568.bcm11/base` for pilot support. See [Studio recovery](#studio-060-recovery) and the receipts in `rust/reports/studio06`.

## 0.6.0 · Static migration

S06 passes on [13 tagged notebooks and the paired examples](reports/studio06/migration/). Project conversion writes only new files. The [Windows pilot](reports/studio06/windows/) passed after #681. The accepted weight is 48/100 with S05 in progress.

Continue S07 and the single egui prototype. Keep tracking the two macOS jobs for S05. The Windows-only retry succeeded. The initial run retains a Windows failure. #678 still requires installed archive review.

Last commit before this checkpoint `f488ce1391873881100047efe47e59bed2266f2b`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

PBS 378568 passed at c6857d0f. [First platforms](https://github.com/LifeWorks/GROOVE/actions/runs/52575373911) and [Windows retry](https://github.com/LifeWorks/GROOVE/actions/runs/52576739393). See [the current register](STUDIO_REMAINING_WORK.md).

R1 one and one correction, R2 one, R3/R4 pending. Timing 0/2, integrated candidate 0/1.

```bash
git status -sb
gh run view 52575373911 --repo LifeWorks/GROOVE
qstat -xf 378568.bcm11
tail -12 target/pbs/378568.bcm11/job.log
```

See [the Studio recovery instructions](#studio-060-recovery).

## 0.6.0 · Independent installations

S04 passes at 32/100. [Installed environments](reports/studio06/profiles/) exercise model edits, explicit replicas, continuation, plots and a real notebook kernel. The compatible full install preserves the 16 original exports. [Package counts](PYTHON_DEPENDENCY_REPORT.md) and [independent operations](STUDIO_INDEPENDENCE_REPORT.md) use separate denominators.

Next, qualify native platforms in S05, then continue the static migration assistant in S06.

Last commit before this checkpoint `43c756b04d5714e9ca81e4c1931b72f445e1e510`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

PBS 378516 and 378517 exited successfully. Check [native wheel run 52575373911](https://github.com/LifeWorks/GROOVE/actions/runs/52575373911) at 43c756b0. #678 remains open for package guides.

R1 one implementation and one label correction. R2 one. R3 and R4 pending. Timing 0/2, integrated candidate 0/1.

See [the Studio recovery instructions](#studio-060-recovery) and [the current register](STUDIO_REMAINING_WORK.md).

## 0.6.0 · Independent movies and exchange

S02 and S03 reached 26/100 including the baseline. [Independent media](reports/studio06/media/) require two and 31 third-party wheels respectively, down from 52 and 64. Four of 16 original names now have independent paths. Twelve require compatibility.

Test S04 and S05, then S06. The native egui feasibility study counts as the fourth project under S07. [#678](https://github.com/LifeWorks/GROOVE/issues/678) remains open.

Last commit before this checkpoint `74623c5d7f558475fd6bd0e60cc7a0b04500c4f9`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

PBS 378510 failed before building the wheel. [378511](reports/studio06/versions/) verified #679. PBS 378513, 378514 and 378515 passed. #680 uses the last job for a label correction. No platform builds started.

R1 one implementation plus the glyph correction, R2 one implementation, R3 and R4 pending. No timing rounds or final regression yet.

See [the Studio recovery instructions](#studio-060-recovery) and [the current register](STUDIO_REMAINING_WORK.md).

## 0.6.0 · Dependency freeze

The [release audit](STUDIO_DEPENDENCY_AUDIT.md) and PBS 378506 established 24 independent operations out of 36, two independent public names out of 16 and nine installation profiles. S01 is complete at 8/100 new points.

Next implement S02 and S03 and retain the optional provider identities.

Last commit before this checkpoint `5a41e07e026506c4230e843d0f038e2e330e4faf`. Use `git rev-parse HEAD` for the exact checkpoint after recording it.

[PBS 378506](reports/studio06/audit/) finished successfully. #678 is open. No platform workflow has run.

Native projects 0/3 planned, GUI prototypes 0, performance rounds 0/2, integrated candidate checks 0/1.

See [the Studio recovery instructions](#studio-060-recovery) and [the current register](STUDIO_REMAINING_WORK.md).

## Studio 0.6.0 recovery

Use the new worktree of the GROOVE-main repository. Preserve the outer
rust-rewrite checkout, published 0.5.0 checkout and all their outputs.
The [plan](STUDIO_INDEPENDENCE_PLAN.md) records the ceilings. The
[current gates](STUDIO_REMAINING_WORK.md) link each result.

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE/target/worktrees/studio06"
test "$(git branch --show-current)" = feature/studio-independence
git status -sb
git log -3 --oneline
git rev-parse HEAD 'v0.5.0^{commit}' origin/feature/studio-independence
git merge-base --is-ancestor v0.5.0 HEAD
cat rust/STUDIO_REMAINING_WORK.md
cat target/verify06/jobs.tsv
qstat -Q
qstat -u "$USER"
gh run list --repo LifeWorks/GROOVE --branch feature/studio-independence --limit 6
gh issue list --repo LifeWorks/GROOVE --state open --limit 100
```

Run from this directory on Kodiak. Use `target/pbs/<job>.bcm11` for raw
results, `target/pbs-logs` for scheduler output and `target/verify06` for
submission inputs. Select a free queue under [the PBS rules](TESTING.md#queue-selection).
The previous sibling `ionerdss05/target/pbs` holds 378346's vendor,
378443's wheelhouse, 378445's six release files and 378446's installed
release. Use CPython 3.12.8 in `/usr/local/python/3.12.8` with its lib
path in job environments. Keep the reference checkout at
`$HOME/workspace/BioJazz/ioNERDSS` and select `v2.2.5` explicitly.
Build and run only through PBS with versioned source exports. Keep the
serial solver, legacy executables and MPI defaults. Do not merge, tag,
publish, register a package or start another release.

## 2026-12-29 · v0.5.0 发布交接

用户已批准将 `feature/ionerdss` 合并到 `main`，以 `v0.5.0` 发布，并将整合的建模、分析和可视化工具命名为 [GROOVE Studio](../docs/README.md#groove-studio)。上游 ioNERDSS 保留项目名。以下旧记录中的等待授权状态已经解除。没有下一版本开发任务。

在 Kodiak 核对本地与远端状态。正式标签包含验收报告和发布文档。程序构建提交为 `0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a`。使用标签解析出完整发布提交。

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE-main"
git status -sb
git rev-parse 'v0.5.0^{commit}' main origin/main
gh release view v0.5.0 --repo LifeWorks/GROOVE --json name,url,isDraft,isPrerelease,assets
python3 -B rust/tools/io_coverage.py --git --final
```

[发行文件和摘要](reports/io05/delivery/README.md)对应独立工作树 `~/workspace/BioJazz/GROOVE/target/worktrees/ionerdss05/target/pbs/378445.bcm11/packages/`。[发布核验](reports/release-050/)对应同一工作树的 `target/pbs/378503.bcm11/`。该作业已结束，退出状态为 0。保留原有工作树、历史输出和单独存放的依赖缓存。正式分发仅包含六个文件和 SHA256SUMS，不上传依赖缓存。

## 2026-12-29 · v0.5.0 Acceptance complete

活动分支 `feature/ionerdss`，最新证据提交 `177d31639aa8a1bfbe2c39bd1040fe8684825de2`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

**停在候选交付点。** 全部 44 个必选工作流已通过，当前无后续开发或重跑任务。不要合并、创建标签或发布。正式版本仍为 v0.4.1。最后一个修改程序的提交为 `0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a`，最终安装证据为 `1dbdfa963c4caaec3cafcf7b5417f9cd2e1d5ffa`。之后仅更新文档和验收记录。请保留本工作树和其 `target/pbs`，不要清理原 GROOVE 工作目录。

从 Kodiak 登录节点只读复核，以下步骤不会启动模拟。

```bash
cd -P "$HOME/workspace/BioJazz/GROOVE/target/worktrees/ionerdss05"
git status -sb
git rev-parse HEAD origin/feature/ionerdss
git log -3 --oneline
git diff --exit-code 0e86fd99 HEAD -- rust/src rust/python rust/mpi rust/rsmpi rust/hybrid rust/rayon rust/tests rust/tools rust/pbs gui.py Cargo.toml Cargo.lock rust/Cargo.toml
python3 -B rust/tools/io_coverage.py --git --final
python3 -B rust/tools/issue_resolution.py --git HEAD
cmp rust/reports/io05/delivery/SHA256SUMS target/pbs/378445.bcm11/packages/SHA256SUMS
cat rust/reports/io05/delivery/receipts.tsv
qstat -u "$USER"
```

- [完整验收结论](IONERDSS_FINAL_ACCEPTANCE_REPORT.md)和[作业索引](reports/io05/delivery/jobs.tsv)可离线阅读。最后八个候选作业全部结束，退出为 0。首轮 378435 的 #677 已通过 378436 和 378437 验证并关闭。已保留初次失败与旧候选包记录。
- `target/pbs/378445.bcm11/packages` 内为六个候选文件和 SHA256SUMS。378446 安装前后均执行了 `sha256sum -c --strict SHA256SUMS`。378447 验证独立 study 安装及四组续跑。378443 的 `wheelhouse` 仅供本地 CPython 3.12.8、Linux x86-64 使用。单独保留 OVITO 378368、PyMOL 378369、显示库 378390 以及 378345、378346、378389 的离线依赖。各并行包按所标 Open MPI 4.1.8 或 5.0.8 加载运行环境。
- 如本地路径迁移，先查看下方“开发入口”的工作树说明。核对 [TESTING](TESTING.md#reproducing-the-candidate-checks) 和 [历史参数](reports/io05/delivery/jobs.tsv)。Git 仅保存源码、报告、校验值和可移植日志，候选文件与第三方缓存留在 Kodiak。确需重建时使用原构建提交，按六队列实时空闲情况选择，在 PBS 内执行。
- #652 至 #677 均已关闭。[状态核对](reports/io05/delivery/live-issues.txt)显示 21 条其他开放项，无关键阻塞。M09 和 M10 仍为未验证的可选工作流。14 个上游顶层名称需要 ioNERDSS 2.2.5。后续是否合并及正式发布由用户决定。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Installed candidates

活动分支 `feature/ionerdss`，最新证据提交 `1dbdfa963c4caaec3cafcf7b5417f9cd2e1d5ffa`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

当前没有运行中的项目作业。已提交[完整作业索引](reports/io05/delivery/jobs.tsv)、[清单](reports/io05/delivery/SHA256SUMS)和[故障记录](reports/io05/delivery/README.md)。构建提交为 `0e86fd99dfa65f6c8f897e53a5e803dfd5373e8a`。用 `git diff 0e86fd99 HEAD -- rust/src rust/python rust/pbs rust/tools` 核对实现没有再变。后续只核对报告和 P08，不要再做定时回归或发布。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Candidate scope freeze

活动分支 `feature/ionerdss`，最新证据提交 `c7a97192dd15934354b40e4f58e5063c671c62c1`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

预检全部结束，暂无运行中作业。#676 已关闭。`git log --oneline -6` 和 `cat target/verify05/jobs.tsv` 查看冻结点与提交历史。`bash rust/pbs/check_output.sh` 检查脚本。终验须固定完整 REVISION，提交 package.pbs 三个模式、thread_package.pbs、groove_commands.pbs、release_check.pbs、io05_python_package.pbs。五个包作业通过后由 io05_collect.pbs 合并摘要，io05_accept.pbs 和 study_check.pbs 进行安装回读。准确参数见 `rust/TESTING.md`。不重跑两轮性能对照。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 P06 completed

活动分支 `feature/ionerdss`，最新证据提交 `d8ff7a720463ddfc3cac7c4f6802628fdcbe26dc`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

本阶段作业均已结束。`cat rust/IONERDSS_PERFORMANCE_REPORT.md` 查看原始表及失败记录 #675。后续检查 P04/P05 离线打包和 P08 最终验收。保留 target/pbs/378345.bcm11、378346、378389、378390 中的本地依赖，编译和验证仍须通过 PBS。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Saved directory acceptance

活动分支 `feature/ionerdss`，最新证据提交 `10eb6e2fc2b28cecd502a2341aa05e5b546cae56`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

无进行中的读取作业。`cat rust/reports/io05/schedules/README.md` 查看 A09，#673、#674 已关闭。378410 在 n045 没有启动，378411 已替代。计时用已核对源码的 378408 环境。保留每次运行及 378413 首轮中断记录。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Interactive acceptance

活动分支 `feature/ionerdss`，最新证据提交 `582c639ad45909c69e6d6d9f37b3185b55edd970`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

PBS 378390、378392、378397、378398、378400、378403 均结束，记录见 `rust/reports/io05/desktop/`。378401 和 378402 是已退出的历史文件目录盘点，不计性能轮次。通过 `cat target/pbs/378402.bcm11/job.log` 确认历史数据规模。下一步 P06、离线部署、文档和候选验收。在当前工作树 `git log -1 --oneline` 后查 `python3 -B rust/tools/io_coverage.py --git` 和 `qstat -u fengs`。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Trajectory playback and exchange

活动分支 `feature/ionerdss`，最新证据提交 `4e8fed809396780bd81965b583eff21b51de8d2b`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

当前工作树 `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/ionerdss05`。378384–378393 涉及的视图和交互探针均已退出，原始目录 `target/pbs/<ID>.bcm11`。后续 GUI 测试需 378390 的 x11/lib、378345 的独立环境。`cat target/pbs/378392.bcm11/job.log` 可重看上游证据。Tk 问题与 #115 相同，优先使用已有 `gui.py`。Qt 需修正 #669。通过 `git status -sb` 和 `python3 -B rust/tools/io_coverage.py --git` 恢复。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Model files

活动分支 `feature/ionerdss`，最新证据提交 `e12de052e9b986840e4af666f330654593822dab`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

对象工作流已用 `STAGE=pyobjects` 通过，安装在 `target/pbs/378383.bcm11/python`。#663–665 仅在本分支有处理。378384 的 `session` 来自 `target/pbs/378370.bcm11/bash/replicas/1`。用 378385 的 Xvfb 设置恢复 OVITO。#666 待处理。剩余 V04–V07、P04–P06、P08，尚未开始性能对照和最终回归。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Numerical workflows

活动分支 `feature/ionerdss`，最新证据提交 `577577f8713ad72b86a8a90394e614c7fef80da5`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

378375 原版失败、378376 原版完整更新控制和 378378 安装验证都已结束。原始结果存于 `target/pbs/<job>.bcm11`。378379 生成 `cube.json` 和 `local.json`，保留原始输入并修复 #663、#664。下一步验证注册表恢复及导出文件。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Notebook

活动分支 `feature/ionerdss`，最新证据提交 `b2ef59e2bc0427d9324c691645de76f49a5ca3c8`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

378373 原始文件 `target/pbs/378373.bcm11/executed.ipynb`。378375 的原版错误和 378376 完整更新对照保留在各自 `case.py`、`job.log`。三个验证作业均已结束。下一步写 N01–N03 测试，关闭 #660–662 前保留原始失败及独立数学依据。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 CLI and Python boundary

活动分支 `feature/ionerdss`，最新证据提交 `119969a6dbc9b33d95d3df18df711ea57cc7638c`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

已确认 378367 失败的 #659 经 378370 解决，378368 和 378369 分别提供独立 OVITO 和 PyMOL 环境，378372 验证 Python 入口。这些 PBS 均已结束。原始数据在 `target/pbs/<job>.bcm11`。按 [命令](../docs/cli-reference.md) 及 `rust/pbs/io05.pbs` 的 `cli`、`pyapi` 阶段恢复。只改测试时可以传 `REUSE_PYTHON_JOB=378372.bcm11`，驱动会核对源码。下一项是 P03，随后进行可选对象、数值、图形实际验证。跟踪 #652–659 和 [Issue 台账](ISSUE_RESOLUTION_AUDIT.md)。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Independent runs

活动分支 `feature/ionerdss`，最新证据提交 `bc205d5f2b2919ec680a94cf6afc1f3a61ae0026`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

截至 378366 的所有本轮作业已结束。[执行和校验记录](reports/io05/batch/README.md)含 378362 发现的差异、378363–378364 修正验证及 378365–378366 的两段结果。最新问题台账无已知开放阻塞。`STAGE=batch` 和 `STAGE=pybatch` 分别选择本次检查，后者依赖 377788 的正式包或 `GROOVE_TEST_SERIAL` 指定的包。下一步 V02、P01，再按冻结清单处理可选接口。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Workspace editing

活动分支 `feature/ionerdss`，最新证据提交 `92a7969ebc71cc78de4e08e51622e75b410d88b3`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

截至 378359 的本次作业已结束。378353 和 378357 保留上游问题，378356、378359 通过[模型编辑和字典验收](reports/io05/workspace/README.md)。待处理 #654 和 X03–X07。`rust/pbs/io05.pbs` 可用 `STAGE=model` 或 `STAGE=pymodel` 针对性复验。Python 解释器、PBS 驱动和依赖见分析及环境小节。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 Analysis interfaces

活动分支 `feature/ionerdss`，最新证据提交 `d614f81f1c23f7dcd4a2fe85dae54415d0a0ae8d`。文档更新后的分支顶端用 `git rev-parse HEAD origin/feature/ionerdss` 查询。

378348、378352 失败原因和后续通过记录见[读取器](reports/io05/readers/README.md)与[分析](reports/io05/analysis/README.md)。其余截至 378354 的本轮作业都已结束。原始目录为 `target/pbs/<job>.bcm11`。#656 已关闭。继续 M02/M03 与 #655，再处理 #654。依赖目录见下节。在六队列实时查询之后，单独复查分析时可用 `qsub -q "$queue" -o target/pbs-logs/ -v REVISION=$(git rev-parse HEAD),STAGE=pyanalysis rust/pbs/io05.pbs`。无需重新生成历史结果。

[剩余工作](IONERDSS_REMAINING_WORK.md) · [证据矩阵](IONERDSS_FEATURE_MATRIX.tsv) · [工作树和基础命令](#2026-12-29--groove-050-开发入口)。

## 2026-12-29 · v0.5.0 可选构建环境

工程工作树与恢复命令见下节。[378345 和 378346](reports/io05/environment/README.md)
保留独立 Python 环境、wheel 目录和 PyO3 本地依赖。审计快照 5525893a。当前继续 Rust 读取器与接口集成，不能把探针当作候选包。

## 2026-12-29 · GROOVE 0.5.0 开发入口

[验收清单](IONERDSS_REMAINING_WORK.md)和[开发阶段](IONERDSS_MIGRATION_PLAN.md)为本轮依据。活动分支为 `feature/ionerdss`，以 895ab88a 接续，审计证据为 397ca98d。GROOVE-main 的独立工作树位于原工作目录已忽略的 `target/worktrees/ionerdss05`，原有修改和计算目录均保留。未授权合并、打标签或发布。

```bash
cd ~/workspace/BioJazz/GROOVE/target/worktrees/ionerdss05
git status -sb
git log -1 --oneline
git rev-parse HEAD origin/feature/ionerdss
python3 -B rust/tools/io_coverage.py --git
python3 -B rust/tools/issue_resolution.py
cat target/verify05/jobs.tsv
qstat -u "$USER"
```

若该工作树已不存在，在 `~/workspace/BioJazz/GROOVE-main` 中先查 `git worktree list` 和 `git fetch --no-tags origin feature/ionerdss`，再用 `git worktree add ../GROOVE-io-dev feature/ionerdss` 建立新路径。仅当本地分支不存在时用 `git branch --track feature/ionerdss origin/feature/ionerdss`。不要覆盖未提交修改。

上游独立参考为 `~/workspace/BioJazz/ioNERDSS` 的 v2.2.5。历史作业 377787、377792、377798、377799、377808 在 `~/workspace/BioJazz/GROOVE-main/target/pbs`。新作业按当前工作树的 `target/pbs/<id>.bcm11/job.log` 留存，核对当前作业状态后再提交。初始两项 378337 和 378339 均成功，后者证明 [#654](https://github.com/LifeWorks/GROOVE/issues/654) 需要修复。下一步按 [P0 清单](IONERDSS_REMAINING_WORK.md)共享读取器、开发接口和重复实验管理。

## 2026-12-28 · ioNERDSS 独立开发

正式版为 [v0.4.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.1)，提交 `ad7fbb332f5481da308f79bd25c9ea7147220a04`。GitHub 正式附件通过 377788 验证，本地安装和双进程示例通过 377789、377790。保留旧安装和旧研究。`feature/ionerdss` 从正式标签开始，先读[范围与版本固定方法](IONERDSS.md)。对照用 Python 包目录在 `v2.2.5` 与 `d2149a42` 完全一致。历史对照环境在 `target/pbs/377787.bcm11/python`，原始样本在 `target/pbs/377792.bcm11/{one,two}/DATA`。保留[输入摘要](reports/ionerdss/377792.files.sha256)和[调度回执](reports/ionerdss/reference.tsv)。

[对照记录](reports/ionerdss/README.md)包含失败的 377795、修复通过的 377796、完整数值对照 377798 与跨语言示例 377799。`#652` 和 `#653` 均已关闭。下列命令在独立的 GROOVE 仓库查看已提交的工作，无需切换 `main`。

```bash
git fetch --no-tags origin main feature/ionerdss
git merge-base --is-ancestor v0.4.1 origin/feature/ionerdss
git log -1 --oneline origin/feature/ionerdss
git show origin/feature/ionerdss:rust/IONERDSS.md
git show origin/feature/ionerdss:rust/reports/ionerdss/receipts.tsv
```

如需复现，请参阅[专项验证说明](TESTING.md#ionerdss-analysis)。当前开发版的 `nerdss-data` 由 [2562af7e](https://github.com/LifeWorks/GROOVE/commit/2562af7efccec5d5a0d782b58308419f842b96e6) 构建。用 `nerdss-data transitions --help` 识别功能，版本号仍沿用 0.4.1。原有研究仍固定其记录的程序目录。建模、结构验证、其他求解器和渲染等接口见[范围清单](IONERDSS.md#scope-by-public-entry-point)。该分支未获合并或发行授权。

## 0.4.1 · 科研工作流发布与恢复（2026-12-28 UTC）

维护者授权将 `feature/research-workflow` 快进合入 `main` 并发布 [v0.4.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.1)。[构建提交](https://github.com/LifeWorks/GROOVE/commit/d6493a2a1a0cb7f150a77594b10125b3aa224341)固定四个包的源码。正式标签补充下载地址与验收记录。[377753–377758、377760、377767](reports/release-041/README.md) 通过，包括跨版本续跑。以下命令在独立仓库核对标签和远端附件，不切换工作树。

```bash
git fetch --no-tags origin main refs/tags/v0.4.1:refs/tags/v0.4.1
git rev-parse 'v0.4.1^{commit}'
git merge-base --is-ancestor v0.4.1 origin/main
git show v0.4.1:rust/reports/release-041/README.md
gh release view v0.4.1 --repo LifeWorks/GROOVE --json isDraft,isPrerelease,publishedAt,assets
```

在[安装指南](../docs/getting-started.md)选择与本机运行环境一致的包，核对 [SHA256SUMS](reports/release-041/SHA256SUMS)。需要复核下载时，按[验收步骤](reports/release-041/README.md#reproduce)提交 `verify.pbs`。将 `REVISION` 设为 `git rev-parse 'v0.4.1^{commit}'` 的结果。

保留旧安装和每个研究的完整目录。在计算节点运行 `groove-study status "$study" --verify`，核对 `history.json` 以及最后成功的存档后，按[分段提交步骤](../docs/studies.md#submit-separate-pbs-jobs)继续。不要重跑已完成的示例。以下记录保留开发期间的版本和环境信息。

## 2026-12-28 · 正式版以后的科研工作流

本轮在 `feature/research-workflow` 上完成。该分支包含 `docs/getting-started`，首次双作业示例使用 [2a53c27743e3](https://github.com/LifeWorks/GROOVE/commit/2a53c27743e35695a2223ca44bb1d718ad787984) 构建。补齐指南的预览版使用 [a969d4aa13df](https://github.com/LifeWorks/GROOVE/commit/a969d4aa13df0a98b8b34d9e2d35fcd0ba2ad94f)，[校验值和作业回执](reports/workflow/README.md#packaged-guides)已保存。保留旧安装供原研究使用。`main` 和 `v0.4.0` 的发布基线为 `1989a226ce15fdeaf133b5e4a6965e3f6aa4638c`。正式下载不含新工具。未合并或重新发布。

在独立开发仓库查看分支及[已保存的验证结果](reports/workflow/README.md)。保留原始工作树、独立修改、所有历史作业和研究目录。下列命令不会切换工作树。

```bash
git fetch --no-tags origin main docs/getting-started feature/research-workflow
branch=origin/feature/research-workflow
git log -1 --oneline "$branch"
git merge-base --is-ancestor a969d4aa13df0a98b8b34d9e2d35fcd0ba2ad94f "$branch"
git show "$branch:rust/reports/workflow/README.md"
git show "$branch:docs/studies.md"
```

已安装预览版的项目可用 `groove-study status "$study" --json` 查看状态。在计算节点加 `--verify` 核对输入、程序与最近的成功存档。保留整个研究目录和原程序路径。`history.json` 记录了每次尝试的 PBS 作业号和运行参数。按[分段模板](../docs/studies.md#submit-separate-pbs-jobs)提交续跑，目标步数为绝对值，失败目录留存。对已结束的示例无需继续提交。正式版恢复说明见下。

## 0.4.0 · 正式发布与恢复（2026-12-28 UTC）

[v0.4.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0) 已获维护者授权合入 `main` 并发布。保留外层 `rust-rewrite` 上的独立修改。正式版采用 `groove`，默认 MPI 适配器为 rsmpi，Kodiak 未预选安装时默认 Open MPI 5.0.8。保留[命令别名、Open MPI 4 及原生回退](MPI_COMPATIBILITY.md#command-names)。本轮结束，无待完成的计算任务。无需重新提交打包、综合回归或计时任务。未授权删除原生后端或开启下一轮开发。

| 标识 | 用途 |
|---|---|
| [`v0.4.0`](https://github.com/LifeWorks/GROOVE/tree/v0.4.0) | 正式版本，包含 [82d17984](https://github.com/LifeWorks/GROOVE/commit/82d17984fbc91514daf97fc1b5dee668938e6c74) 验收点和正式发布说明 |
| `9d047caa4739c48b9f0135a1fbdb0d12a25dfd23` | [当前四个包的源版本](reports/9aha/README.md)和[校验清单](reports/9aha/SHA256SUMS) |
| `7f78c8b4a8d846558120024956f758a57a845dde` | [377352](reports/9ahb/377352.log.txt) 验证旧程序到新命令的续跑和诊断 |
| `37bbb0926491743c721e859d244da46d13aa8f43` | [377356](reports/9ahb/377356.log.txt) 已复核此提交中的证据与分发包 |
| `ac96c0bf57715d02dadfe682c0d1fa4980e4877a` | [最终 PBS 回执](reports/9ahb/README.md)，随后只有审计记录与文档更新 |

在 Kodiak 上查看分支及已保存证据。包内逐文件复核已经由 [PBS 完成](pbs/groove_receipt.pbs)，无需在登录节点解包。

```bash
set -eu
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/performance
test "$(git branch --show-current)" = feature/parallel-performance
git status --short --branch
git rev-parse HEAD origin/main origin/feature/parallel-performance 'v0.4.0^{commit}'
git merge-base --is-ancestor 'v0.4.0^{commit}' origin/main
gh release view v0.4.0 --repo LifeWorks/GROOVE --json url,tagName,isDraft,isPrerelease,assets
git ls-remote origin refs/heads/main refs/heads/feature/parallel-performance 'refs/tags/v0.4.0*'
git merge-base --is-ancestor ac96c0bf57715d02dadfe682c0d1fa4980e4877a HEAD
git diff --exit-code 9d047caa4739c48b9f0135a1fbdb0d12a25dfd23 HEAD -- Cargo.toml Cargo.lock rust/{Cargo.toml,src,mpi/src,hybrid/src,rayon/src,rsmpi/src}
dist=/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/9d047caa4739
cmp rust/reports/9aha/SHA256SUMS "$dist/SHA256SUMS"
python3 -B rust/reports/9aha/check.py
python3 -B rust/tools/issue_resolution.py --git origin/feature/parallel-performance
cat rust/reports/{9agz,9aha,9ahb}/receipts.tsv
```

[部署回执](reports/9aha/README.md)列出了源包、匹配的运行环境和 11 个作业的结果。旧包保留在 `target/post-rewrite/8031d65bfe19`。正式包已上传至 [GitHub Releases](https://github.com/LifeWorks/GROOVE/releases/tag/v0.4.0)。若本地目录不存在，先在新目录运行 `gh release download v0.4.0 --repo LifeWorks/GROOVE`，再对照 [SHA256SUMS](reports/9aha/SHA256SUMS) 运行 `sha256sum --check --strict SHA256SUMS`。发布核对资料保存在 `/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/release-v0.4.0`。查看[最新审计记录](ISSUE_RESOLUTION_AUDIT.md)和[剩余限制](REMAINING_WORK.md)。以下均为历史记录。

## 0.4.0 · 首轮候选归档

截至 2026-12-28，维护者已授权的 [0.3.1 正式版](reports/9agr/v0.3.1.txt) 在 main。0.4.0 仅在 `feature/parallel-performance`。外层 `rust-rewrite` 工作树保留独立修改，不要在外层切换分支或整理这些文件。下方“数据冻结”等旧条目是历史记录，**无需再提交任何性能、综合回归或打包作业**。

| 标识 | 位置或用途 |
|---|---|
| `8b817a1d23339aba301298cb9468bb51ce942ab7` | [正式计时版本](reports/9agu/README.md) |
| `8031d65bfe19c26cb4f5c0113f0c8ca4456de72b` | [四个包的唯一源码](reports/9agx/README.md) |
| `06ccdacaa52f1a488a30b2c34c72473dc9ff2496` | [377325 读取的证据](reports/9agy/377325.log.txt) |
| `origin/feature/parallel-performance` | 包含最终回执与本记录。用下面的命令获取分支提交。 |

在 Kodiak 的 Bash 中复核以下记录。仅在已获分配的计算节点上执行包内逐文件检查。已保存[同等复核的通过回执](reports/9agy/README.md)。

```bash
set -eu
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/performance
test "$(git branch --show-current)" = feature/parallel-performance
git status --short --branch
git rev-parse HEAD origin/feature/parallel-performance
git ls-remote origin refs/heads/main refs/heads/feature/parallel-performance
git merge-base --is-ancestor 06ccdacaa52f1a488a30b2c34c72473dc9ff2496 HEAD
git diff --exit-code 8031d65bfe19c26cb4f5c0113f0c8ca4456de72b HEAD -- Cargo.toml Cargo.lock rust/src rust/{mpi,hybrid,rayon,rsmpi}/src
python3 -B rust/reports/9agv/analyze.py
python3 -B rust/reports/9agw/check.py
python3 -B rust/reports/9agx/check.py
dist=/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/8031d65bfe19
cmp rust/reports/9agx/SHA256SUMS "$dist/SHA256SUMS"
(cd "$dist" && sha256sum --strict --check SHA256SUMS)
if [[ -n ${PBS_JOBID:-} ]]; then
    python3 -B rust/reports/9agx/check.py --archives "$dist"
fi
```

[计时原始数据](reports/9agv/README.md)、[回归](reports/9agw/README.md)、[部署](reports/9agx/README.md)和[总回执](reports/9agy/README.md)都随分支推送。完整原始目录位于此工作树 `target/pbs/<作业号>.bcm11/`，PBS 外层输出在 `target/pbs-logs/`。377057 的输入保存在外层 `target/pbs/377057.bcm11/`。候选包仅位于上面的 `dist` 目录和各自的原始作业目录，未上传为正式发布附件。

已归档 38 个作业和 4 个非零退出。[#641](https://github.com/LifeWorks/GROOVE/issues/641) 仍跟踪 n097 与 n100 的 MPI 启动问题。[当前审计](reports/maintenance/performance-646.txt)没有开放的交付阻塞项。见[性能报告](PERFORMANCE_OPTIMIZATION_REPORT.md)、[配置指南](MPI_TUNING_GUIDE.md)及[方案 B](MPI_BACKEND_DECISION.md)。后续合并、创建版本标签或发布均等待维护者授权。不得自行变更默认后端、删除原生实现或进入下一版本。

## 0.4.0 · 数据冻结

377257 已结束，[全部性能作业](reports/9agv/receipts.tsv)退出 0。不要再提交性能或整体验证。复核 `python3 -B rust/reports/9agv/analyze.py` 与 `python3 -B rust/reports/9agw/check.py`。包任务见 [9agx](reports/9agx/queue.tsv)，已提交的先查 PBS，避免重复。以提交记录中的完整 REVISION 为候选标识。候选只放在 Kodiak 本地 `target/post-rewrite/<提交前12位>/`。核对提交与远端，禁止自动合并、打标签、发布或更换默认后端。

## 0.4.0 · 377257 运行中

377231 已通过，详见[长程对照](PARALLEL_SCALING_REPORT.md)。后续仅待 377257 的 42 种布局，共 168 次启动。执行 `qstat -xf 377257`，也可看 `tail -n 4 target/pbs/377257.bcm11/job.log` 和 `wc -l target/pbs/377257.bcm11/runs.tsv`。保留所有原始数据。成功后归档各 TSV、程序摘要、硬件与网络记录、模型和最终日志到 [9agv](reports/9agv/README.md) 的 377257 前缀，刷新回执。运行 `python3 -B rust/reports/9agv/analyze.py --write` 生成表图，再去掉参数复核。更新各报告并从同一提交构建候选包。部署后由 [perf_receipt.pbs](pbs/perf_receipt.pbs) 回读完整性。不得重跑已通过的综合验证或自动发布。

## 0.4.0 · 文档启动检查完成

从专用工作树 `target/worktrees/performance` 的 `feature/parallel-performance` 继续，保留外层工作树。先查 377231 与 377257，见下节。[377268](reports/9agx/README.md) 已通过，勿再运行 377266。最终候选应从同一个提交构建三个二进制包与并行源码，在 4 和 5 下比对源码包，再用 [rsmpi_deploy.pbs](pbs/rsmpi_deploy.pbs) 在 ompi4、ompi5、mpich 下从压缩包全新安装，`SOURCE_JOB` 含 `.bcm11` 后缀。仅保留本地候选与 Git 证据。

## 0.4.0 · 扩展排期

[9agv](reports/9agv/README.md) 的 377230、377233、377234 已完成。377231 为长程 A。377257 通过 `afterok:377231.bcm11` 等待该作业释放重叠节点，计划使用 n050、n051、n049、n048 上的 Open MPI 5 + UCX。依赖等待和 [377225](reports/9agu/377225.held.txt) 的系统挂起原因不同。执行 `qstat -xf 377231 377257`，检查 `target/pbs/<job>.bcm11/job.log` 和运行行数。以[原始提交参数](reports/9agv/scheduling/submissions.tsv)为记录，勿重复提交。生产求解器 8b817a1d，额外示例仅共享 P11 试验。待完成离线安装、归档与整体验收报告。

## 0.4.0 · 已完成功能矩阵

先读 [STATUS](STATUS.md)、[MPI 功能矩阵](MPI_BACKEND_FEATURE_MATRIX.md)及 [9agw](reports/9agw/README.md)。377239 的前 43 次运行和 377241 的统计判定已有完整证据。377239 最后一个验证脚本问题由 377243 单独重验解决，勿再提交整轮。执行 `git diff --exit-code 8b817a1d -- rust/src rust/mpi/src rust/rsmpi/src rust/hybrid/src rust/rayon/src` 验证生产代码仍对应性能构建。读取 [9agv](reports/9agv/queue.tsv) 检查性能作业。

## 0.4.0 · 恢复联合比较

在下方专用工作树确认 `git branch --show-current` 为 `feature/parallel-performance`。已选择三项改动，详见 [9agt](reports/9agt/README.md)。[9agu](reports/9agu/README.md) 在 8b817a1d 构建 377229、377224、377227。不要重投 377225。驱动 6196b605 从一次预热、三次正式运行的[共用清单](pbs/perf_plan.py)生成每批 `plan.tsv`。执行 `cat rust/reports/9agv/queue.tsv`、`qstat -u fengs`、`for n in 377230 377231 377233 377234; do tail -3 target/pbs/$n.bcm11/job.log; done`。保留原始结果。377230 是 D 类传输筛选，377231、377233、377234 依次为 A、B、C。待筛选后提交一次同构扩展与混合并行对照。离线和验收工作使用同一求解器。旧版构建位于相邻 `../openmpi5/target/pbs`，C++ 在 `../../pbs`。

## 0.4.0 · 性能与后端联合审计

在专用目录 `/data/fengs/workspace/BioJazz/GROOVE/target/worktrees/performance` 操作。执行 `git status -sb`、`git log -3 --oneline`、`git merge-base --is-ancestor v0.3.1 HEAD`、`qstat -u fengs`。确认当前分支为 `feature/parallel-performance`。从[范围与停止条件](PARALLEL_OPTIMIZATION_PLAN.md)、[部署证据](reports/9agr/README.md)和 STATUS 顶部恢复。v0.3.1 已获授权正式发布并通过下载复核。保留原工作树、Open MPI 开发工作树及所有 `target/pbs` 原始记录。不要合并或发布 0.4.0，不切换默认后端，不删除原生实现。

## 0.3.1 · 正式发布与下载验证

[正式版 v0.3.1](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.1) 采用 `feature/openmpi5` 快进合入 `main` 的附注标签。该开发分支从 v0.3.0 创建，使用专用工作树。原目录保持 `rust-rewrite`，保留 382 项独立修改。请在下列专用目录核对证据。新克隆可直接检出远端 `feature/openmpi5` 并在克隆根目录执行 Git 与报告检查。无须聊天历史，也无待继续的 PBS 作业。

```bash
cd /data/fengs/workspace/BioJazz/GROOVE/target/worktrees/openmpi5
git status -sb
git log -3 --oneline
git ls-remote origin refs/heads/main refs/heads/feature/openmpi5 'refs/tags/v0.3.0^{}' 'refs/tags/v0.3.1^{}'
git rev-parse 'v0.3.1^{commit}'
git merge-base --is-ancestor v0.3.1 origin/main
git rev-parse HEAD
git merge-base --is-ancestor v0.3.0 HEAD
build=87ceb397f9e5754ccc2fbaf519a85d7d76ee469e
git diff --exit-code "$build" HEAD -- Cargo.toml Cargo.lock 'rust/**/Cargo.*' 'rust/**/*.rs' rust/pbs rust/mpi/openmpi.sh
bash rust/mpi/check_selection.sh
python3 -B rust/reports/9agn/check.py
python3 -B rust/reports/9ago/check.py
python3 -B rust/reports/9agq/check.py
python3 -B rust/tools/issue_resolution.py --git origin/feature/openmpi5
```

[正式构建与发布清单](releases/v0.3.1.md)使用 `87ceb397f9e5754ccc2fbaf519a85d7d76ee469e`，后续提交仅整理证据与说明。使用 `git rev-parse v0.3.1^{commit}` 定位发布记录。可使用 `gh release download v0.3.1 --repo LifeWorks/GROOVE --dir "$archives"` 下载至全新目录，再执行下方两项校验。原始作业结果保存在此工作树的 `target/pbs/<ID>.bcm11`，调度日志位于 `target/pbs-logs`。377152 输入复用原工作树的 377057 存档。

```bash
archives=/data/fengs/workspace/BioJazz/GROOVE/target/post-rewrite/87ceb397f9e5
(cd "$archives" && sha256sum --strict --check SHA256SUMS)
python3 -B rust/reports/9agq/check.py --archives "$archives"
```

恢复文件时，依次从 377152、377150、377148 和 377149 的作业目录复制各自唯一的 `*.tar.gz`，再从 `rust/reports/9agq/SHA256SUMS` 复制外部校验表。377151 的离线源码包与 377149 完全相同。不要从后续文档提交重建候选包。见 [7 项分发与示例回执](reports/9agq/receipts.tsv)及[兼容性操作说明](MPI_COMPATIBILITY.md)。

[构建 9916c351](reports/9agm/README.md) 和驱动 fc317c2e 的 [377116](reports/9agn/README.md)、[377122](reports/9ago/README.md) 与候选使用相同的 Rust 代码和依赖。保留 4.1.8 默认版本。#640 和 #642 已关闭。#641 记录 [377103、377126 的超时与 377134、377136 备用启动对照](reports/9agp/README.md)。不重跑已通过矩阵。以后若另有获批的任务，按 `qstat -Q zeke maggard rose craven capybara kevlishvili`、`pbsnodes -av -F json` 实时选择队列，保留 `-o target/pbs-logs/` 与作业独立目录。本次授权仅覆盖 v0.3.1。

## 2026-12-28 UTC · GROOVE 0.3.0

[正式版](https://github.com/LifeWorks/GROOVE/releases/tag/v0.3.0)基于 `rust-rewrite` 快进合入 `main` 的提交。程序源自 `2d0def16`，包由 [666a5f32](https://github.com/LifeWorks/GROOVE/commit/666a5f326b9992c4dff231b829eb34122cac1f21) 构建。版本标签增加[发布说明](releases/v0.3.0.md)、[归档证据](reports/9agk/README.md)和维护文档。五个发布作业 377070–377074 均成功。没有待续跑的发布或调优作业。工作区原有独立修改与发布分开保留。此前的开发记录描述合入前的状态。

在完整仓库根目录核对精确提交号和远端备份。新克隆需有 `v0.3.0` 标签。

```bash
git rev-parse 'v0.3.0^{commit}'
git ls-remote origin refs/heads/main refs/heads/rust-rewrite 'refs/tags/v0.3.0^{}'
git diff --exit-code 666a5f326b9992c4dff231b829eb34122cac1f21 v0.3.0 -- Cargo.toml Cargo.lock rust/src rust/tests rust/pbs rust/tools 'rust/**/Cargo.*' rust/Cargo.toml
python3 -B rust/reports/9agi/check.py
python3 -B rust/reports/9agj/check.py
python3 -B rust/reports/9agk/check.py
```

原件在 `target/post-rewrite/666a5f326b99/`。如本地文件已过期，从 GitHub [下载并核验三个包](reports/9agk/README.md#verify)。新模型先核对[功能边界](FEATURE_PARITY_AUDIT.md)。后续上游审查仍从 [64827a11](UPSTREAM_STATUS.md) 开始。

## 2026-12-28 UTC · 本轮优化已结束，无待续跑作业

在 `rust-rewrite` 保留求解器 [2d0def16](https://github.com/LifeWorks/GROOVE/commit/2d0def1663029a685d517b34128f9b92e81082f1)。本轮开始于 `8fb33ad5874a210c585d7078c44b7a10a8f364d9`，[376869](reports/9afj/README.md) 提供起点程序的校验值，四个程序的本轮计时均来自 377057。本轮没有安排后续优化。当前工作目录另有一批独立修改，不属于这次提交。

- [功能证据 45ddc848](https://github.com/LifeWorks/GROOVE/commit/45ddc848db01c7792a58be247e8a859c851a8e0a) 保存[七个作业](reports/9agi/receipts.tsv)的测试、续跑、数值和并行结果。默认、扩展、可选测试分别通过 1,075、63 和 16 项。P11 的 1、2、4 进程结果均复现 8,192 行基准。
- [计时证据 bd346fef](https://github.com/LifeWorks/GROOVE/commit/bd346fef7176881cc97a734b6727ab7a5cdb6c76) 保存[377057](reports/9agj/README.md)的四版本同核计时、各次观测值和 630 项输出比对。催化耗时从 6.5510 秒降至 4.5495 秒。
- 本轮所有作业已完成。[376994](reports/9afn/README.md) 和 [377023](reports/9afr/README.md) 均在构建阶段退出，修复和复测见 [#638、#639 的审计记录](ISSUE_RESOLUTION_AUDIT.md)。[剩余记录](REMAINING_WORK.md)保留已知限制和上游差异。默认分支与发布版均未更改。

以下命令在仓库根目录核对最新提交、备份和证据。最后两条命令只读取归档结果，无需重新跑模拟。

```bash
git branch --show-current
git status --short
git log -1 --oneline
git ls-remote origin refs/heads/rust-rewrite refs/heads/main 'refs/tags/v0.2.0^{}'
git diff --stat 2d0def1663029a685d517b34128f9b92e81082f1 HEAD -- Cargo.toml Cargo.lock rust/src rust/tests rust/pbs rust/tools
python3 -B rust/reports/9agi/check.py
python3 -B rust/reports/9agj/check.py
```

[逐项复核](TESTING.md#development-checks-after-020)包含前后计时和文件摘要。未来如需独立复测，按[实时资源](TESTING.md#queue-selection)选择 PBS 队列，参照[功能作业](reports/9agi/queue.tsv)和[计时作业](reports/9agj/queue.tsv)，将新证据另存。

## 2026-12-28 UTC · 位点搜索和催化反应第二轮优化已结束

工作分支为 `rust-rewrite`。以下记录优先于下方历史交接。默认分支 `main` 和发布版 `v0.2.0` 仍对应 `6139f18217fd2c162c96b1689edbff50105455f8`。保留本地独立修改。没有需要续投的作业。

| 项目 | 恢复依据 |
|---|---|
| 版本 | 本轮从 `d9d617fb8c992ce424a3c7ce5719beea11ce0128` 开始。冻结提交为 [e77683dd](https://github.com/LifeWorks/GROOVE/commit/e77683dd06d4b61d26679fd2dbddddfe0cada682)。其求解器与 [376848](reports/9afe/README.md) 的二进制摘要一致，另外保留了对列表末尾反应物访问顺序的测试。 |
| 过程 | [376811](reports/9aew/README.md) 为起点。376820、376829、376831、376835、376838、376842、376848 的改动已保留。376814 和 376853 的两项索引试验已撤回。全部记录见[改动清单](reports/9afj/README.md#retained-changes)。 |
| 功能 | [c5fdc68b](https://github.com/LifeWorks/GROOVE/commit/c5fdc68b5e32b32d6a9315d36062caca74baf6f3) 保存 [376862–376868](reports/9afi/receipts.tsv)。默认 1,067 项、扩展 63 项、可选 15 项、13 组兼容性和独立数值检查均通过。P11 原始数据与 17 个区间保持一致，8 份进程日志齐全。 |
| 性能 | [304b5de0](https://github.com/LifeWorks/GROOVE/commit/304b5de004c99d467c5422d29de786b9717f45ca) 保存 [376869](reports/9afj/README.md)。60 次运行共比对 630 份 Rust 文件。催化中位耗时下降 19.10%，仍为优化版 C++ 的 1.425 倍。 |
| 后续 | 本轮 18 项 PBS 作业全部结束，退出码均为 0。GitHub 仍有 20 项开放，交付阻塞为 0。见[已知限制](REMAINING_WORK.md)和[上游跟进起点](UPSTREAM_STATUS.md)。本轮改动尚未合并或发布。 |

在仓库根目录执行以下命令，核实当前分支、最新提交、远端备份和已归档结果。结果复核仅需仓库文件和 Python 3，核对远端提交需要网络。后续开发可能已更改求解器，先核对下方差异。

```bash
git branch --show-current
git status --short
git log -1 --oneline
git ls-remote origin refs/heads/rust-rewrite refs/heads/main 'refs/tags/v0.2.0^{}'
git diff --stat e77683dd06d4b61d26679fd2dbddddfe0cada682 HEAD -- Cargo.toml Cargo.lock rust/src rust/tests rust/pbs rust/tools
python3 -B rust/reports/9afi/check.py
python3 -B rust/reports/9afj/check.py
```

[逐项复核](TESTING.md#development-checks-after-020)包含九项比较的计时和文件摘要。重跑只在有新技术原因时进行。先检查[队列](TESTING.md#queue-selection)，沿用[功能作业变量](reports/9afi/queue.tsv)和[计时作业变量](reports/9afj/queue.tsv)，分别保存新证据。四版本计时的起点摘要来自 `START_REPORT=9aeu/376516`。

## 2026-12-27 UTC · 催化反应优化与 #637 验证已结束

当前工作分支为 `rust-rewrite`。本轮求解器、PBS 修复、证据和文档仅供开发分支使用。正式版 `main` 和 `v0.2.0` 保持在 `6139f18217fd2c162c96b1689edbff50105455f8`。已有本地 PBS 修改和未跟踪文件独立保留。以下信息优先于下方各次历史交接。

| 项目 | 恢复依据 |
|---|---|
| 求解器 | 本轮从 `734566d319de80daf72be61a80099e79661b5ad7` 开始。[dcbc1e3f](https://github.com/LifeWorks/GROOVE/commit/dcbc1e3f59550130d8e1c85190c8021e0f190085) 固定本轮求解器。后续 [44de20b2](https://github.com/LifeWorks/GROOVE/commit/44de20b23b9d5e96f473b5e842466612dea64e83) 仅更改 rsmpi 验证工具。 |
| 诊断与成对计时 | [376472](reports/9aem/README.md) 为起点。376475、376481、376491、376496、376497、376500 的输出和计时记录均在 `rust/reports/9aen` 至 `9aes`。 |
| 功能与并行 | [fc6e31b5](https://github.com/LifeWorks/GROOVE/commit/fc6e31b5ee0e66daeca44e08e4a112a2b2b50d11) 保存 [376509–376515](reports/9aet/receipts.tsv) 和 [376517、376518](reports/9aev/receipts.tsv)。默认 1,058 项、扩展 63 项和 13 组兼容性通过。376513 的原始日志不完整。复验覆盖 80 条独立记录并关闭 [#637](https://github.com/LifeWorks/GROOVE/issues/637#issuecomment-8131386130)。 |
| 性能 | [a92360eb](https://github.com/LifeWorks/GROOVE/commit/a92360ebc0ee01104378d4fd62fab67177e09ff9) 保存 [376516](reports/9aeu/README.md) 的 60 次运行和 630 次 Rust 文件比对。催化中位耗时减少 22.97%，仍为优化版 C++ 的 1.867 倍。 |
| 未结事项 | 全部 17 份 PBS 回执均为 F、退出码 0，无需重投。[审计](ISSUE_RESOLUTION_AUDIT.md) 中仍有 20 项开放，交付阻塞为 0。保留[历史验证和性能限制](REMAINING_WORK.md)。追踪上游时从 [64827a11](UPSTREAM_STATUS.md) 开始。 |

在仓库根目录执行。前四条命令打印当前分支、本地改动、最新提交和最近同步的远端分支。检查命令只读取 Git 文件，不需要集群作业目录。若分支已有后续开发，先对照新记录再判断差异。

```bash
git branch --show-current
git status --short
git log -1 --format='%H %s'
git rev-parse origin/rust-rewrite
git diff --exit-code dcbc1e3f59550130d8e1c85190c8021e0f190085 HEAD -- Cargo.toml Cargo.lock rust/{Cargo.toml,src,tests,examples,rayon,mpi,hybrid,rsmpi,cuda}
python3 -B rust/reports/9aet/check.py
python3 -B rust/reports/9aeu/check.py
python3 -B rust/tools/issue_resolution.py --git HEAD
```

[测试指南](TESTING.md#development-checks-after-020)提供成对计时复核、原始清单与作业记录。新重计算按[实时队列状态](TESTING.md#queue-selection)选择五个队列之一，调度日志保存在 `target/pbs-logs/`，计算结果保存在 `target/pbs/$PBS_JOBID/`。

## 2026-12-27 UTC · 发布后测试与优化的恢复起点

开发在 `rust-rewrite`。正式版 `main` 和 `v0.2.0` 仍指向 `6139f18217fd2c162c96b1689edbff50105455f8`。本轮没有合并或发布。19 份 PBS 回执均为正常退出。已从 Git 导出的文件独立复核测试清单、七轮优化对照和最终计时。保留独立的本地 PBS 修改和已有作业目录。以下记录优先于下方历史排期。

| 项目 | 恢复依据 |
|---|---|
| 验证版本 | `c5f7c18af13e46d4746848a86eda50d43c53bbb5`，求解器与 `186746de8e4349bf0f4cbd02d4e4da4ab1ffb1bc` 一致。[376459](reports/9aej/README.md) 的额外速率缓存已撤回。 |
| 测试证据 | [46638b5b](https://github.com/LifeWorks/GROOVE/commit/46638b5b8934b4a14bacbb743a05b5b9ea77b7c1) 保存[七项回执](reports/9aek/receipts.tsv)。376461–376464、376466–376468 全部正常结束。默认 1,054 项和扩展 63 项均通过。13 组兼容性、独立数值、安装与续跑、并行和 P11 检查均已结束。 |
| 性能证据 | [479c316c](https://github.com/LifeWorks/GROOVE/commit/479c316c950b5432cdbd38f3587b6b3952c532b3) 保存 [376469 的三方计时](reports/9ael/README.md)及其[回执](reports/9ael/receipts.tsv)。336 次文件比对通过。与正式版相比三例耗时均下降。催化例耗时仍是优化版 C++ 的 2.419 倍。 |
| 未结事项 | 本轮没有需要续投的作业。[四个历史验证问题](reports/9aeg/README.md)继续开放，[剩余事项](REMAINING_WORK.md)注明触发条件。未来上游变动从 [64827a11](UPSTREAM_STATUS.md) 开始对照。 |

在仓库根目录执行下列命令，先确认分支和本地状态。当前提交和远端跟踪分支可用下方命令对照。求解器差异为空时可直接复用这轮证据。若已有更新，先核对差异再确定受影响范围。复核脚本只读取仓库中的文件。

```bash
git status --short --branch
git log -1 --format=%H
git rev-parse origin/rust-rewrite
candidate=c5f7c18af13e46d4746848a86eda50d43c53bbb5
git merge-base --is-ancestor 479c316c950b5432cdbd38f3587b6b3952c532b3 HEAD
git diff --exit-code "$candidate" HEAD -- Cargo.toml Cargo.lock rust/{Cargo.toml,src,tests,examples,rayon,mpi,hybrid,rsmpi,cuda}
python3 -B rust/reports/9aek/check.py
python3 -B rust/reports/9ael/check.py
```

[测试指南](TESTING.md#development-checks-after-020)列出分项复核命令。原始作业位于 `target/pbs/<job>.bcm11/`，调度输出位于 `target/pbs-logs/`。确有必要重算时，按报告中的请求和参考输入选择实时可用的队列。旧作业目录过期时先按报告重建对应输入。

## 2026-12-27 UTC · 恢复 0.2.0 上游跟进工作

**正式版本**　[0.2.0 验收](FINAL_ACCEPTANCE_REPORT.md)通过后，仓库所有者批准 `main` 从 `375b942d` 快进并发布 [v0.2.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.2.0)。保留 `rust-rewrite` 分支、0.1.0 草稿和 `legacy-cpp-final` 归档。下面各批次的旧待办以此节为准。

| 项目 | 版本或位置 |
|---|---|
| 正式版本 | 以 `git rev-parse 'v0.2.0^{commit}'` 获取发布提交，包含交接提交 `81d036d90cc00ea3300fdc10b29eaa6aede72699` 和[发布说明](releases/v0.2.0.md) |
| 验收求解器与打包源码 | `eccdb633ed0b7a7b124c8da425595e59d02984ee` |
| #635 计时脚本修正 | `96f2ac27b4bcc26e44c8689d4d50dcba60eceb4b`，沿用相同的可执行文件 |
| 验收证据提交 | `fb985a5e9a69681275497b104e63ba7cac72a089`，后续审计记录和交接文档以 `git rev-parse origin/rust-rewrite` 为准 |
| #636 审计工具修正 | `a31db872c20f71150a56e7cafc6e182d43f8cec6`，后续复验独立于[原始关闭证据](reports/maintenance/register-020.md) |
| 上游截点 | [8 个分支及标签](reports/9adw/upstream-refs.txt)，[已审查分支](UPSTREAM_STATUS.md) |
| 作业 | 已全部结束。本轮无须重新提交。保留本地 `target/pbs/` 和 `target/pbs-logs/`，Git 内复核使用下列报告 |
| 本地包 | Kodiak 仓库内 `target/post-rewrite/eccdb633ed0b/`，三份包、校验值及发布说明草稿。Git 内保存[清单与重建命令](reports/9adx/README.md) |

### 复核正式版

在完整克隆的仓库根目录执行。第一组命令读取标签并对照求解器及构建清单。第二组在 `target/` 下新建目录，下载三份包及校验文件，核对归档与验收版本。无需重新模拟。

```bash
git fetch --no-tags origin refs/heads/main:refs/remotes/origin/main refs/tags/v0.2.0:refs/tags/v0.2.0
release=$(git rev-parse 'v0.2.0^{commit}')
git merge-base --is-ancestor 81d036d90cc00ea3300fdc10b29eaa6aede72699 "$release"
git merge-base --is-ancestor "$release" origin/main
git diff --exit-code eccdb633ed0b7a7b124c8da425595e59d02984ee "$release" -- Cargo.toml Cargo.lock ':(glob)rust/**/*.rs' ':(glob)rust/**/Cargo.toml' ':(glob)rust/**/Cargo.lock'
```

```bash
mkdir -p target
out=$(mktemp -d target/review-v0.2.0.XXXXXX)
gh release download v0.2.0 --repo LifeWorks/GROOVE --dir "$out"
cmp "$out/SHA256SUMS" rust/reports/9adx/SHA256SUMS
(cd "$out" && sha256sum --check --strict SHA256SUMS)
python3 -B rust/reports/9adx/check.py --archives "$out"
```

### 从仓库复核

在完整克隆的根目录执行。若当前工作树另有改动，保留原状并在独立的干净克隆内切换分支。原工作目录另有独立 PBS 修改，提交时只选择本次任务的文件。先核对远端地址。

```bash
git status --short --branch
git remote -v
git fetch --no-tags origin
git switch rust-rewrite
git rev-parse HEAD origin/rust-rewrite
git merge-base --is-ancestor a31db872c20f71150a56e7cafc6e182d43f8cec6 HEAD
git remote get-url upstream || git remote add --no-tags upstream https://github.com/JohnsonBiophysicsLab/NERDSS.git
git fetch --no-tags upstream
python3 -B rust/tools/upstream.py --check-git
python3 -B rust/tools/test_issue_resolution.py
python3 -B rust/tools/feature_matrix.py --check
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
python3 -B rust/reports/9adw/check.py
python3 -B rust/reports/9adx/check.py
python3 -B rust/reports/9adz/check.py
if test -d target/post-rewrite/eccdb633ed0b; then
    python3 -B rust/reports/9adx/check.py --archives target/post-rewrite/eccdb633ed0b
fi
```

如果本地与远端提交不同，先检查差异。只有报告的克隆可用 `python3 -B rust/tools/upstream.py --check` 核对登记文件。核对记录和复跑模拟分开进行。

- [376267、376269](reports/9adw/README.md) 通过 13 组检查、33 条导入路径、17 项互换及两项独立数值对照。首次 376255 的两个失败及[修复](reports/9adv/README.md)均保留。[开发与复验索引](reports/9adw/history.md)列出 34 次非零退出和相应的后续检查。
- [376268、376270–376273](reports/9adx/README.md) 默认 1,046 项通过、63 项忽略，覆盖构建、安装、续跑与包检查。可选测试另列。串行程序在安装、两份二进制包、兼容性与速度测试中的摘要一致。
- [376277](reports/9adz/README.md) 修正早期等待偏差，使用 [376274](reports/9ady/README.md) 和 [376250](reports/9adp/README.md) 的原程序与输入。#633、#634、#635 均已关闭。
- [审计](ISSUE_RESOLUTION_AUDIT.md)与[回读](reports/maintenance/upstream-020-final.txt)记录 635 条，20 条开放，0 项交付阻因。#608、#615、#631 保留上游差异。早期已确认的缺陷以[原始证据](FEATURE_PARITY_AUDIT.md)为准。

### 下次增量复核

```bash
git ls-remote --symref upstream HEAD 'refs/heads/*' 'refs/tags/*'
old=64827a11f86a2fa13a4e40499dbbb7d33f4d6f41
tip=$(git rev-parse upstream/nerdss-optimized-1.4)
git merge-base --is-ancestor "$old" "$tip" &&
    python3 -B rust/tools/upstream.py --range "$old" "$tip"
```

本次复核只输出表头。按[跟进流程](UPSTREAM.md)检查新增分支、独立提交与上游修正。保留 43 组登记和原有阈值。只有真实的改动或缺陷才触发相应的验证。新问题先查重，使用英文建立独立 Issue。所有重计算经 PBS 提交，按[当前资源和积压](TESTING.md#queue-selection)从五个队列中选择，输出放入 `target/`。

## 0.2.0 · 9adv

[验证证据](reports/9adv/README.md)对应第一次候选 376255 的 #633 与 #634。完整保留 9ads、9adt、9adu 三批。第二候选 eccdb633 运行 9adw、9adx、9ady，先读对应的 queue.tsv 和 target/pbs/ 作业日志。

## 0.2.0 · 9adr

[验证证据](reports/9adr/README.md)包括 376251 的分步计时和 376254 的 108 项通过，42 个文件逐字节一致。43 组均有结论。冻结 0.2.0，复核 1.4 控制、安装、并行、包和三例计时。保留 #608、#615、#631 原版问题。

## 0.2.0 · 9adp

[验证证据](reports/9adp/README.md)保留 376243 的原文件和 376250 的 8 份计数。按同一组输入做耗时分解，核对所有输出后再决定优化。

## 0.2.0 · 9ado

[验证证据](reports/9ado/README.md)覆盖 376238 的 14 组积分两端、选定面积及 2712 个表值。保留 #631 的原始差异和高精度证据。进入有限 CPU 对照。

## 0.2.0 · 9adn

[验证证据](reports/9adn/README.md)保留 376234 原错误。376237 核对 2712 个反应表样本和独立高精度解离公式。#631 保留上游极小概率相减误差，#630 独立验证两个积分端点。

## 0.2.0 · 9adl

[验证证据](reports/9adl/README.md)记录 376226 原游标 81 对 79。376227 已一致为 79，完整状态和续跑同时通过。剩余平面积分、有限实测与同版候选验收。

## 0.2.0 · 9adk

[验证证据](reports/9adk/README.md)覆盖 376220，保留 376219 的原始失败。优化模式按两侧粒子和位点去重，阈值为严格大于 30。#628 检查穿越对后续访问的影响。

## 0.2.0 · 9adj

[验证证据](reports/9adj/README.md)保留 376216 原失败。376217 验证当前阈值，三条键仅在 1.1 nm 的合法情况下增加为四条。#627 核对多臂接触。

## 0.2.0 · 9adi

[验证证据](reports/9adi/README.md)覆盖 376215 的原始 8000 步输入与 11 项专项验证。#626 的复现作业为 376216。候选验收时再运行受成环改动影响的同一模型。

## 0.2.0 · 9adh

[验证证据](reports/9adh/README.md)覆盖 376214。原版两进程各自读取带编号的随机数文件。Rust 接受全局存档，以主进程对应的随机数流接续，在第 8 步再切分后与串行终点逐字节一致。继续球面和键审查。

## 0.2.0 · 9adg

[验证证据](reports/9adg/README.md)覆盖 376213 的可逆状态周期、双进程汇总和第 500 步续跑。376212 在 Python 3.9 读取矩阵时中断，保留原记录。下一步核对 MPI 归档和随机数文件。

## 0.2.0 · 9adf

[验证证据](reports/9adf/README.md)376201 原盒和球追加通过，376204 复用相同上游 1999 步存档，376209 直接验证相同随机流位置的两种位移。保留 376205 和 376206 的失败。后续按跟踪表执行。

## 0.2.0 · 9ade

[验证证据](reports/9ade/README.md)保存 #621、#622。376199 复现重复计数。376200 的 11 帧和最终累计值符合原判据。保留旧模式供复现历史结果。

## 0.2.0 · 9add

[验证证据](reports/9add/README.md)保存 376192、376194、376195 的中间失败。376196 和 376198 验证 #619、#620。继续转移矩阵、追加、分布式与剩余条目的源码核对。

## 0.2.0 · 9adc

[验证证据](reports/9adc/README.md)记录 PBS 376191。#614 的三状态选择、辅助占位、双向事件和带结合态的 v56 原生续跑通过。376188 记录 #618 的测试断言失误。继续同一模型的交换核对与剩余源码审查。

## 0.2.0 · 9adb

[验证证据](reports/9adb/README.md)已通过正反向脂质状态池、两个反应物次序及两种几何的验证。376183 的 8 项原生续跑和 16 项 JSON 续跑一致。继续 #614，保留 #615。

## 0.2.0 · 9ada

[验证证据](reports/9ada/README.md)记录三项输入差距 #612、#613、#614 和独立上游差异 #615。先复现双向自由脂质转换和反应物次序，再核对多状态的条件反应。

## 0.2.0 · 9acz

[验证证据](reports/9acz/README.md)已验证全部 36234 个静止新生分子的放置。两端 XYZ 和计数文件完全相同，原生与 JSON 续跑也通过。继续 #612–#614。

## 0.2.0 · 9acy

[验证证据](reports/9acy/README.md)覆盖双向记录、点半径和转换时的历史概率。376169 双向读写和续跑通过，376168 的原始失败保留。继续 #606。

## 0.2.0 · 9acx

[验证证据](reports/9acx/README.md)含 10 万步和 20 万步模型及两条原生续跑路径。376161 通过。#609 单独处理交换编号，继续 #606。

## 0.2.0 · 9acw

[验证证据](reports/9acw/README.md)覆盖 18 个指定坐标文件，16 个合法位置正确放置，2 个盒外位置明确拒绝。376159 成功。保留 #608 的上游差异，接续 #603 和 #606。

## 0.2.0 · 9acv

[376141](reports/9acv/README.md) 在 `a6f775b4` 比较了十个上游模型。四项差距为 #603–#606。先改单位点刚体和放置，再做可逆双分子状态反应及静止粒子的创建。保留 [9acu](reports/9acu/README.md) 及 [9act](reports/9act/README.md) 的续跑结论。用 `python3 -B rust/tools/upstream.py --check-git` 检查当前登记。

## 0.2.0 · 9acu

[验证证据](reports/9acu/README.md)覆盖 376138 和 376140，两项都用 `74a7e8ae`。11 个上游模型的 33 条导入路径及 17 项双向验证通过，包括双位点、可逆状态和分泌。保留 376111 的原始存档、376095 的汇总文件和 376070–376072 参考程序。恢复时先读 [9act](reports/9act/README.md) 和 [兼容性](UPSTREAM_COMPATIBILITY.md)，再查看 376141 的 inventory.tsv，继续剩余 1.4 分组。

## 0.2.0 · 9acs

[9acr](reports/9acr/README.md) 的 376111 生成上游 11 组存档和 33 个校验值，[9acs](reports/9acs/README.md) 的 376112 核对 `3ac2d5c0` 中的双向字段映射。此时 `archive` 仅由测试调用。#582 还需接入模拟器，验证正式导入、导出和两边续跑，不能仅据格式检查关闭。按 [UPSTREAM_TRACKING](UPSTREAM_TRACKING.tsv) 继续。

## 0.2.0 · 9acq

[验证证据](reports/9acq/README.md)中 PBS 376110 在 `049c9183` 通过。`--nerdss-1.4 --distributed` 会同时保留局部和全局复合物文件。恢复从 #582 以及 [跟踪表](UPSTREAM_TRACKING.tsv) 的源码审查项继续。

## 0.2.0 · 9acp

[验证证据](reports/9acp/README.md)涵盖四次作业，376108 和 376109 通过，376106 和 376107 编译失败的日志已归档。在 `f43138fc` 及后继驱动上验证 17 项配置，继续 #590、#582 与待审源码。

## 0.2.0 · 9aco

[验证证据](reports/9aco/README.md)中的 PBS 376099 在 `6864e536` 通过。两种采样各自与上游初始坐标吻合，环形解离和续跑已核验。按 [跟踪表](UPSTREAM_TRACKING.tsv) 接续 #587、#590、#582 和其余源码审查。恢复前用 `python3 -B rust/tools/upstream.py --check-git` 检查引用。

## 2026-12-27 UTC · 输出与状态阶段

见[9acn](reports/9acn/README.md)和[逐次提交及参数](reports/9acn/queue.tsv)。376092、376093 保留，376094–376096 已结束并通过。指定 1.4 时，原生续跑沿用 `--nerdss-1.4`。下一步处理 #588、#589、#587、#582 和 #590，并完成其余源代码审查。

## 2026-12-27 UTC · 输入阶段

输入阶段使用 `7e2a9769`，[9acm](reports/9acm/README.md) 有 PBS 命令、回执和两次失败的原始原因。先执行 `python3 -B rust/tools/upstream.py --check-git`，按登记的修复提交核对分支和 Issue 状态。下一步验证 #583 和 #586，随后接续科学修正与 JSON 续跑。恢复时以 [UPSTREAM_STATUS](UPSTREAM_STATUS.md) 的新记录为准。

## 2026-12-27 UTC · 0.2.0 增量兼容

在 `rust-rewrite` 先读 [UPSTREAM_STATUS](UPSTREAM_STATUS.md) 及[跟踪表](UPSTREAM_TRACKING.tsv)。不改变 0.1.0 验收证据。按 [UPSTREAM](UPSTREAM.md) 检查远端 URL，首次在新克隆中抓取官方分支。执行 `python3 -B rust/tools/upstream.py --check-git`。三个程序均在 `target/pbs/<job>.bcm11/peer/bin/`，构建回执与恢复命令见 [9acl](reports/9acl/README.md)。新问题初始状态在 [issues.tsv](reports/9acl/issues.tsv)。复查 GitHub 状态，避免重复创建或评论。保留独立工作区改动。下方为 0.1.0 的恢复记录。

## 2026-12-27 UTC · 当前恢复入口

主线使用 Rust。原重写、P0–P11 和 #101 已验收。先读[合并后的交接](POST_REWRITE_REPORT.md)、[待办清单](REMAINING_WORK.md)和[审计](ISSUE_RESOLUTION_AUDIT.md)。以下命令适用于完整 Git 克隆。历史章节中的待办、维护时间和提交指令只描述当时的状态。

```bash
git status --short --branch
git fetch origin main rust-rewrite
git fetch origin tag legacy-cpp-final
git rev-parse origin/main origin/rust-rewrite 'legacy-cpp-final^{commit}'
git log -1 --format='%H %s' origin/rust-rewrite -- rust/POST_REWRITE_REPORT.md
git merge-base --is-ancestor 3117c93cdd03b7b36909d80e27a0767fce20d07a origin/rust-rewrite
qstat -u fengs
```

在 `rust-rewrite` 工作。保留原有独立 PBS 修改、脚本及历史输出，逐文件暂存。默认分支为 `main`。旧源码由 `legacy-cpp-final` 固定在 `0b2fe8e9`，原始对照为 `8159fc90`。最新模拟器分发候选为 `5ee2b402aef00e7e90b4d307259fb24b308985e3`。后续独立 GPU 原型为 `72752b2e`，报告为 `a46b9ad3`。Issue 台账回读提交为 `0f427f9c`，分发验证记录为 `3117c93c`。用上面的 Git 命令取得含本交接文件的准确提交。

[34 个作业](reports/maintenance/jobs.tsv)均已结束，无待收集作业。原始日志在 `target/pbs/<job>.bcm11/job.log`，关键证据保存在对应的报告目录。下列命令复核已有证据，不会启动模拟。

```bash
python3 -B rust/tools/feature_matrix.py --check
python3 -B rust/reports/9ace/check.py
cmp sample_inputs/clathrin_pioneer/{,macro/}pip2.mol
python3 -B rust/reports/9ach/check.py
python3 -B rust/reports/9aci/check.py
python3 -B rust/reports/9acj/check.py
python3 -B rust/reports/9ack/check.py
python3 -B -m unittest discover -s rust/tools -p test_issue_resolution.py
bash rust/pbs/check_output.sh
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
```

如需与线上比对，先查看 API 额度。579 项状态及 570 组已审查标签、评论的上次结果见[核对记录](reports/maintenance/reconciliation.txt)。线上后续变化应先审查再更新。#98 已关闭，#102 已发布 G2 结论且仍开放，无需重复评论。#530 等待模型作者判断，#459 等待旧存档版本资料。

```bash
gh api rate_limit
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite --live
gh api repos/LifeWorks/GROOVE/releases/499321569 --jq '{draft,tag_name,target_commitish,assets:[.assets[]|{name,digest}]}'
```

草稿 499321569 为早期 `1aae781f`，尚未公开。新版候选另存于 `target/post-rewrite/5ee2b402aef0/`。仅在有本地包的机器运行下一条命令。缺失时按[恢复步骤](reports/9ack/README.md#verify-or-recover-the-artifacts)从 375914–375916 原包恢复，测试见 375917。发布决定前保留草稿及两套包，不混用清单。

```bash
python3 -B rust/reports/9ack/check.py --archives target/post-rewrite/5ee2b402aef0
```

后续只为实际变化提交必要作业，按 [PBS 说明](TESTING.md#queue-selection)从五个队列按实时资源和积压选择，输出保留在 `target/pbs-logs/` 和作业目录。下方均为历史记录。

## 2026-12-27 UTC · 可选传输评估

运行 `python3 -B rust/reports/9ach/check.py` 核对 [CPU 证据](reports/9ach/README.md)。#577 已关闭。#98 独立工作区位于 `rust/rsmpi`。先核对 375891、375892 两次首次启动和 375894、375895 两次修正作业的 `target/pbs/<job>.bcm11/job.log`。在 `rust/reports/9aci/queue.tsv` 查看版本与实现名称。#578 为 Open MPI 空分配，#579 为 MPICH 在 Kodiak 上的通信配置。确认两种版本均已通过离线构建和通信验证后，再使用相同输入进行单节点与双节点的换进程数续跑及计时。

## 2026-12-27 UTC · 共享样例后续

归档及分发证据见 [9ace](reports/9ace/README.md)、[9acf](reports/9acf/README.md)。GitHub 草稿编号 499321569，可用 `gh api repos/LifeWorks/GROOVE/releases/499321569` 核对，勿重复创建。模板修正在 `ed00cdc9`，验证见 [9acg](reports/9acg/README.md)。`pip2.mol` 的 Name 行末空格是旧查找方式的输入字节，必须保留。`cmp sample_inputs/clathrin_pioneer/{,macro/}pip2.mol` 应成功。#529、#576 已关闭。性能阶段使用 375880 的 profile.tsv 和 9abm 已冻结的三种输入。参考分支、作业与验证方式仍按下文执行。

## 2026-12-27 UTC · 分发候选 1aae781f

已通过[独立验证](reports/9ace/README.md)和[离线分发](reports/9acf/README.md)。保留归档标签，运行 `python3 -B rust/reports/9ace/check.py` 和 `python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite`。三个包在 `target/post-rewrite/v0.1.0/`，其中运行 `sha256sum --check SHA256SUMS`。必要时从 PBS 375873、375859、375860 的目录恢复原包，校验值以 `rust/reports/9acf/SHA256SUMS` 为准。用 `gh release list --repo LifeWorks/GROOVE` 核实发布状态，避免再次创建。继续处理共享输入、定向性能分析和可选扩展，不重复前一节中的历史作业。

## 2026-12-27 UTC · Rust 独立分发

在 `rust-rewrite` 继续。按 [PLAN](PLAN.md) 顶部顺序执行，原始引擎从 [固定归档](../docs/legacy-cpp.md) 获取。先检查 `git status --short --branch`、`git log -5 --oneline` 和 `qstat -u fengs`。工作区已有其他 PBS 设置、脚本与输出，按文件和改动块暂存，保留这些独立修改。运行 `python3 -B rust/tools/feature_matrix.py --check`。在 `target/pbs/<job>.bcm11/job.log` 查看进度，375853 失败记录由 375854 复验。依据五个队列实时资源选择 `QUEUE`，只补交缺少的作业。先查队列和已有回执。

```bash
git branch --show-current
git rev-parse 'legacy-cpp-final^{commit}'
qstat -Q maggard craven capybara kevlishvili zeke
mkdir -p target/pbs-logs
rev=$(git rev-parse HEAD)
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev" rust/pbs/release_check.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev",INCLUDE_MPI=1 rust/pbs/package.pbs
qsub -o target/pbs-logs/ -q "${QUEUE:?}" -v REVISION="$rev" rust/pbs/thread_package.pbs
```

以下保留维护前后的历史状态。

## 2026-12-27 UTC · 合并后的维护入口

当前维护版本是 `main` 上的 Rust。原重写已验收，`0b2fe8e9` 合并完成，标签 `legacy-cpp-final` 指向同一提交。它保留了部分修正后的 C++，原始参照仍为 `8159fc90`，求解器验收版本为 `7a1c86ea`。历史运行必须按对应报告选取版本。[维护说明](../docs/legacy-cpp.md)列出恢复办法及原版依赖。

先读[维护优先级](REMAINING_WORK.md)、[当前审计](ISSUE_RESOLUTION_AUDIT.md)和[停止维护记录](reports/legacy-cpp/README.md)。496 项完成，另有 57 项 `NOT_PLANNED`，19 项仍开放。保留 [9abu 原记录](reports/9abu/remote.tsv)和[补充表](reports/legacy-cpp/closures.tsv)。无需重复评论、关闭、运行综合回归或删除源码。未发布新的二进制版本。保留独立的 PBS 文件和日志。

在仓库根目录核对。若后续新增或编辑了 Issue，线上校验会报告差异，先核实变更。除非有新的复现或单独安排，不启动新一轮开发。

```bash
git status --short --branch
git fetch origin main
git fetch origin tag legacy-cpp-final
git log -1 --format='%H %s' origin/main -- rust/reports/legacy-cpp/closures.tsv
git rev-parse 'legacy-cpp-final^{commit}'
python3 -B rust/tools/test_issue_resolution.py
python3 -B rust/tools/issue_resolution.py --git origin/main --live
```

以下内容是合并前的存档。原有的分支限制、尚未合并状态和开放项数量只描述当时的情况。

## 2026-12-27 UTC · #101 已关闭，冻结范围交付完成

[最终报告](FINAL_ACCEPTANCE_REPORT.md)、[完成条件](DEFINITION_OF_DONE.md)、[功能审计](FEATURE_PARITY_AUDIT.md)、[剩余工作](REMAINING_WORK.md)及 [Issue 台账](ISSUE_RESOLUTION_AUDIT.md)已对齐。[#101](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530) 的五项结果和[关闭状态](reports/9abu/close-101.json)均已回读。GitHub 确认 496 项关闭、76 项开放、没有已知交付阻因。无需再次评论、关闭或重跑模拟。

关闭时远端 `rust-rewrite` 为 `ffca42253681126284bf9c937d98049e3d6a6beb`。本次归档只更新文档、台账和 GitHub 证据。候选求解器 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`。保留原始 594 项作业、[同版核对](reports/9aca/README.md)及 [374504](reports/9acd/README.md) 的时长修正。没有待处理的候选作业。独立 PBS 改动和原有日志原样保留。#98、#102 延后。保持此分支，等待维护者决定是否切换默认版本、合并或发布。

在仓库根目录核对最终归档和 GitHub，第三条命令显示包含本次回读的提交。若远端之后有新增或变更，先核实差异，保留本次证据。

```bash
git branch --show-current
git status --short --branch
git log -1 --format='%H %s' -- rust/FINAL_ACCEPTANCE_REPORT.md
git ls-remote origin refs/heads/rust-rewrite
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
gh issue view 101 --repo LifeWorks/GROOVE --json number,url,state,closedAt,updatedAt
python3 -B rust/tools/issue_resolution.py --live
python3 -B rust/reports/9aca/verify.py
python3 -B rust/reports/9acd/check.py
```

下方均为历史记录，其中的待审批、待关闭和运行安排已被本节取代。

## 2026-12-26 · P0 实际推进步数更正及 GitHub 回读

最新证据见 [374504](reports/9acd/README.md)、[输入逐行记录](reports/9va/inputs.tsv)、[GitHub 复核](reports/9acd/github.log.txt)。原记录 `d401640b` 的次级输入时长汇总有误，`482b013e` 修正，`11090cda` 归档验证结果。求解器和生产作业不变。已完成 #573，使用 `python3 -B rust/reports/9acd/check.py` 验证已归档的 66 个切点、5 个基础步骤和两份受阻输入。无需重跑模拟。最新 GitHub 为 572 项、开放 77 项、已关闭 495 项。#101 仍为 Open，保留[已有验收说明](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)，待关闭批准。以下的版本和状态以各自记录的时间为准。

## 2026-12-26 · 技术验收及远端归档已核实

**当前停点。** 所有技术工作包通过。[报告归档](reports/9acc/README.md)核实了 `b977f364e3c2c9f53ce79b8830517ce871f90899` 与 GitHub 的一致性，求解器 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`，原版 `8159fc90acb159941f596a2b47c04492925f24e6`。本文之后的记录按历史时间保留。先读[最终报告](FINAL_ACCEPTANCE_REPORT.md)、[完成条件](DEFINITION_OF_DONE.md)、[审计表](FEATURE_PARITY_AUDIT.md)、[剩余工作](REMAINING_WORK.md)及 [Issue 台账](ISSUE_RESOLUTION_AUDIT.md)。

唯一开放的交付手续是 [#101](https://github.com/LifeWorks/GROOVE/issues/101)。[分阶段验收说明](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)已在远端回读一次。GitHub 仍为 Open，关闭操作待确认。不得重复评论。先读取线程状态和审批结果。只在获准后执行尚未完成的状态变更。完成后核对远端，更新两张台账、Issue 报告、剩余工作和交付记录。#98、#102 继续延后。默认分支、合并、发布均留给维护者决定。

在仓库根目录执行以下只读检查。`git fetch` 仅更新远端跟踪引用。既有本地独立工作不应被覆盖。

```bash
git branch --show-current
git status --short --branch
git fetch origin rust-rewrite
git log -1 --format='%H %s' origin/rust-rewrite
git ls-remote origin refs/heads/rust-rewrite
git merge-base --is-ancestor b977f364e3c2c9f53ce79b8830517ce871f90899 origin/rust-rewrite
git diff --exit-code 7a1c86ea24b90a72f7442249af3c839e76d18c6e origin/rust-rewrite -- Cargo.toml Cargo.lock rust/Cargo.toml rust/src rust/rayon/src rust/mpi/src rust/mpi/build.rs rust/hybrid/src rust/mpi/Cargo.toml rust/mpi/Cargo.lock rust/rayon/Cargo.toml rust/rayon/Cargo.lock rust/hybrid/Cargo.toml rust/hybrid/Cargo.lock
python3 -B rust/reports/9va/inputs.py | diff -u rust/reports/9va/inputs.tsv -
python3 -B rust/tools/round_review.py 9va --check
python3 -B rust/tools/round_review.py 9va --ledger
python3 -B rust/tools/round_priorities.py 9va --check
python3 -B rust/reports/9aca/verify.py
python3 -B rust/tools/test_issue_resolution.py
python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite
gh issue view 101 --repo LifeWorks/GROOVE --json state,updatedAt,comments,labels
gh api rate_limit
python3 -B rust/tools/issue_resolution.py --live
qstat -u fengs
```

本次 GROOVE 无待接管的 PBS 作业。[9va](reports/9va/README.md) 有 594 个已完成项目和 9 次单列的原始失败。严格采集 374460 和 Git 回放 374461 均按原比较退出 1，35 项的 43 张变化表由 374477 归因并由 374486 复算一致。374480 与此前 9cu 通信记录不同，374483 核对旧值、已登记的 21 行差值与当前结果。需要从原件重放时按 9va 的命令选择实时可用的五个队列之一，输出用 `target/pbs-logs/` 和 `target/pbs/`。无须重跑全部模拟。

保留独立的 `rust/pbs/README.md`、361 份 PBS 头部调整、三份未跟踪的 `mpi_wire*.pbs` 和 17 份历史调度日志。`site_switch.pbs` 的独立输出头曾随 `49a07438` 提交，`8c3cde9c` 将它还原为本地待提交状态。不得将其混入交付提交。

## 2026-12-26 · 同版阶段验收和交付记录

只在 `rust-rewrite` 工作。版本 `bd20fc8d03338ae71291796734df9146b593e7ce` 已上传同版 P0–P11、输入清单和复核脚本，求解器 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`。当前所有 GROOVE 验收作业均已终止，未修改无关作业。下一步核实报告和分支远端版本，回读 #101 的[已有结论](https://github.com/LifeWorks/GROOVE/issues/101#issuecomment-8089804530)及状态。记录仍为 Open。禁止重复发布解决说明。保留独立 PBS 文件和历史日志。

## 2026-12-26 · 候选全量结果复核

分支 `rust-rewrite`，候选 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`。读取 [9va](reports/9va/README.md)、[9aca](reports/9aca/README.md)、[9acb](reports/9acb/README.md) 及 [GitHub 对账](reports/9abu/README.md)。执行 `python3 -B rust/reports/9aca/verify.py`、`python3 -B rust/tools/issue_resolution.py --git origin/rust-rewrite`。先读回 #101 的状态和评论，避免重复发表。未触发新的求解器修改。

## 2026-12-26 · 594 项归档、回放与 GitHub 对账

分支 `rust-rewrite`。求解器 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`，归档 `a865a827`，专项证据 `4de6570f`。[9va](reports/9va/protocol.md) 已完成。先读 [交付条件](DEFINITION_OF_DONE.md)、[剩余工作](REMAINING_WORK.md)、[GitHub 台账](ISSUE_RESOLUTION_AUDIT.md)，执行 `python3 -B rust/tools/round_review.py 9va --ledger` 和 `python3 -B rust/tools/round_priorities.py 9va --check`。不要再次提交 594 项。374460 和 374461 均报告 35 个变化作业。核完 43 张差异表、26 个预定非零、P0–P11 和 #101 的条件及 GitHub 远端状态后再交付。后文为历史记录。

## 2026-12-26 · 同版验收 468 项和 Issue 回读

沿用 `rust/reports/9va/config.json` 和同版候选 `7a1c86ea`。先核实 `qstat -u fengs`、`rust/reports/9va/queue.tsv` 和 `receipts.tsv`，再运行 `python3 -B rust/tools/round_review.py 9va --ledger --partial`。本次记录为 468 项、459 项结束，留意此后新增作业。不要重复运行已确认的生产项。#566–#569 原始失败均见 `attempts/`，例外只限 `driver_corrections.tsv`。Issue 用 `rust/ISSUE_RESOLUTION_AUDIT.tsv` 的未审项和远端回读继续，当前已审至 #29。

## 12 月 26 日 01:49　9va 输出验证器修正和 212 项台账

分支 `rust-rewrite`，求解器 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`。先用 `python3 -B rust/tools/round_review.py 9va --ledger --partial` 校对 [主台账](reports/9va/queue.tsv) 与 [重试台账](reports/9va/attempts/queue.tsv)。212 项已提交，后续只补未提交条目，依赖项必须成功。#566 和 #567 的 11 项已跑完，`DRIVER=336c1a864fad4c1cd772c8c5dfc2038fe380d872`，无需重提。保留其他驱动均与求解器同版的约束。GitHub 审计按 [TSV](ISSUE_RESOLUTION_AUDIT.tsv) 中的未决行和实时状态续查，下一批从 #121 降序，另跟踪 #566、#567 的证据归档和回读。

## 2026-12-26 01:19 CST — 统一候选已启动，Issue 已审 358 项

仅 `rust-rewrite`，先执行 `git log -3 --oneline`、`git status --short --branch`、`git ls-remote origin refs/heads/rust-rewrite` 和 `qstat -u fengs`。候选 `7a1c86ea24b90a72f7442249af3c839e76d18c6e`，登记 `a3a8edb6`，初测和诊断 `f65007b5`。先读 [计划](reports/9va/protocol.md) 与 [测试选择](reports/9va/inventory/selected.tsv)。运行 `python3 -B rust/tools/round_review.py 9va --check`。在未并发提交时使用 `python3 -B rust/tools/pbs_receipts.py rust/reports/9va/queue.tsv --previous rust/reports/9va/receipts.tsv >target/9va-receipts.tsv && mv target/9va-receipts.tsv rust/reports/9va/receipts.tsv`，接着 `python3 -B rust/tools/round_review.py 9va --ledger --partial`。从 plan.tsv 按 test 键排除 queue.tsv 中已有项，替换 `@candidate` 为候选长 SHA，其他 `@` 引用仅可使用对应已成功的本轮作业号加 `.bcm11`。检查 `qstat -Q` 和节点记录后选择可用队列，每次仅提交下一批并写队列、调度及主机表。作业日志用 `-o target/pbs-logs/`。终态与表格均保留，异常按尝试表单独处理。最终核对用 `rust/pbs/regression_round.pbs` 在 PBS 执行。不要重复 9ua 和 373062。查看 [Issue 清单](ISSUE_RESOLUTION_AUDIT.tsv) 和 [剩余验收](REMAINING_WORK.md)，自 #220 向前，跳过已有结论。最新的 GitHub 状态和解决评论须再核实。

## 2026-12-26 00:56 CST — W13 已关闭，准备统一候选

仅 `rust-rewrite`。`git log -1 --oneline` 查看文档，`git show 562f5f93 --stat` 查看已保存的 W13。`cat rust/reports/9abh/README.md rust/mpi/LEGACY_ENTRY.md` 对应代码 `3ffdd160` 和驱动 `89f258f4`，372833、372863 均终止成功。`cat rust/DEFINITION_OF_DONE.md rust/REMAINING_WORK.md rust/reports/9ua/protocol.md rust/reports/9ta/protocol.md` 开始 W15 和 W16。先登记三组实际性能工作量、优化和计时规则，核对 `rust/reports/9ua/{plan.tsv,references.tsv,config.json}` 和 `rust/tools/round_selections.py`，固定候选和测试清单后启动一次统一验收。此前 W01–W14 和 W17 已闭环。按 `rust/ISSUE_RESOLUTION_AUDIT.tsv` 从 #228 继续未处理项，#101 直至完整证据齐备，#98、#102 仍延后。

## 2026-12-26 00:44 CST — W12 已关闭，转 W13

分支 `rust-rewrite`。`git log -1 --oneline` 核实最新文档，`git show 60650c27 --stat` 核实 W12 证据。`cat rust/reports/{9abf,9abg}/README.md` 查看四个终止作业。求解器与数据程序 `60898dd8`，独立驱动 `ca8731c2`。`cat rust/REMAINING_WORK.md rust/reports/9ou/README.md` 恢复 W13，先追 `EXEs/nerdss_mpi.cpp`、`src/mpi/prepare.cpp`、`src/io_mpi/write_output.cpp`、`src/parser/parse_input_for_a_restart_simulation.cpp` 和 `rust/mpi/README.md`。#386、#388、#389 按独立原版证据保留。按 `rust/ISSUE_RESOLUTION_AUDIT.tsv` 从 #236 继续剩余审查，勿重复关闭。随后统一 W15、W16 及 #101，保留 #98、#102。

## 2026-12-26 00:27 CST — W11 已关闭，转 W12

分支严格为 `rust-rewrite`。用 `git log -1 --oneline` 获取最新文档提交，`git show 49a0fbf6 --stat` 确认证据备份。求解器 `f4f115a4`。`cat rust/SERIAL_EXCHANGE.md rust/reports/{9abb,9abc,9abd,9abe}/README.md` 恢复 W11，四批均终止，失败与复验各自保留，不重提。`cat rust/REMAINING_WORK.md` 从 W12 开始。读 `helper_scripts/remove_empty2.py`、`helper_scripts/remove_molecules_4inputs.py` 和 `sample_inputs/gagLatticeRemodeling/2-findSystemWithSpecifiedMoleculeCopies/script.py`，核对 `rust/pbs/downstream.pbs`、9ua 363974、9gc 319242，确认原版字段选择和编辑后恢复的真实入口。再处理 W13 和 W15–16。按 `rust/ISSUE_RESOLUTION_AUDIT.tsv` 继续 #244 起未核实项，保留本轮已审及远端评论。

## 2026-12-25 23:52 CST — W11 旧档与刚体，审计 291 项

先运行 `git branch --show-current`、`git log -1 --oneline`、`git show cc2b3ae3 --stat` 和 `cat rust/reports/{9aay,9aaz,9aba}/README.md`。当前运行代码 `94a79baf`，测试 `35c73ddb`。本段 371293 至 371714 的三批任务均结束，各报告的 `receipts.tsv` 保留中间失败。`cat rust/REMAINING_WORK.md` 定位 W11。先核对 `rust/src/{export,legacy_pairs,legacy_assembly}.rs` 中的空种群和拓扑条件，填写历史档案矩阵后转 W12、W13、W15、W16。不要重放已关闭的 #535–#544 或 #269–#276。`rust/ISSUE_RESOLUTION_AUDIT.tsv` 保留逐项状态和链接，继续 #268 起未核实项。

## 2026-12-25 23:16 CST — W02 已关闭，继续 W11

在 `rust-rewrite` 上从 `git log -1 --oneline` 取得最新文档提交，`git show 0a8324f5 --stat` 核实本批报告。运行代码 `bae7f27e`。W02 证据 [9aaq](reports/9aaq/README.md) 至 [9aax](reports/9aax/README.md) 已备份。所有这批作业已获得终态。保留 370629 原版球面未完成、原始 #8 末帧及 #529、#530。`--describe` 仅列出编译结果，原生 v55 只保存非零点结合取消计数。参数中的 `fromRestart=true` 仅在新建放置完成后读取当前目录的 `rng_state`。

下步 `cat rust/reports/{9ee,9jv,9jw,9jx,9yo}/README.md`，`gh issue view 164 --repo LifeWorks/GROOVE --comments`，`cat rust/CHECKPOINT_MATRIX.md`。按 [W11](REMAINING_WORK.md) 核实可恢复档，继而 W12、W13、W15、W16。审计按 [台账](ISSUE_RESOLUTION_AUDIT.md) 从 #292 继续，已复核批次包含 #293–#300、#520–#534。禁止重发历史评论，先读取远端状态和标记。#101 仍属交付门槛。

## W09 已关闭，转入 W02

证据截至 `ef55ae85`，求解器 `d1728481`。`cat rust/reports/9aa{m,n,o,p}/README.md` 核对 996 个串行测试、两份原版短输入和单档修复。9aap 已完成。W02 先核对 `src/classes/class_Parameters.cpp`、`src/parser/parse_input.cpp` 的 setter 和原版调用点，再处理样例与摘要。Issue 审计从 #300 继续，先看 `rust/ISSUE_RESOLUTION_AUDIT.tsv`。保留 9aah、9aal、9aao 的原始失败，无需重投。

## W09 接触转化与多通道

`git log -1 --oneline`，证据截至 `d5feffdf`。`cat rust/reports/9aa{d,e,f,g}/README.md` 复核，9aae 的 reference.zip 是 #512 bulk、#514 globe 的原始对照，保留 #126 对照和 lipid 无完整轨迹的事实。9aag 已结束。用 `rust/pbs/surface_replay.pbs` 逐案验证，Issue 从 #316 继续，先检查台账和最新英文标记。

## W09 表面簇和显式单杆

`git log -1 --oneline` 后看 `rust/reports/9aac/queue.tsv` 和 `tail -n 24 target/pbs/{369843,369844}.bcm11/job.log`。369843 比较原版 369756 的转换、膜成键和单杆，369844 运行新用例和 coupled 模块。对照 `rust/reports/9aaa/reference.zip`。9zq–9aab 证据已归档，无需重投。R08d 再核实多捕获通道。Issue 台账从 #324 继续，#509 待闭环。

## W06 纤维接触闭环，转入 W09

`git log -1 --oneline` 后查 [W09](REMAINING_WORK.md)。W06 功能提交 `95e63041`、`78764b26`、`30386623`、`c528b2fc`，证据提交 `fe541064`。`cat rust/reports/9z{m,n}/axial.tsv rust/reports/9zp/owners.tsv` 可重查 15 条往返路径和分区结果。9zp 结束，勿重投。下一步核查 `clusterOverlapCheck` 对显式表面和状态转化的有效分派，Issue 从 #332 继续。

## 自由源和目标数验收，转入 W06

从 `git log -1 --oneline` 和 [剩余工作](REMAINING_WORK.md) 继续。`932567bb` 归档 9yy–9zj，作业均已结束。`unzip -l rust/reports/9zj/reference.zip` 和 `cat rust/reports/9zj/scope.tsv` 可查看 W06 原版依据。单向结合、状态、非中心位点对应 #500–#502。审计到 #348，下一组 #347 起。保留 #101 和最终同版验收，沿用五队列现场选择及现有独立 PBS 修改。

## W05 关闭，R09a 按原版实例重开

从 `rust-rewrite` 的 193e6d1e 和 [368754](reports/9yx/README.md) 继续 W17。从 `rust/reports/9yw/reference.zip` 读取 126 份原版文件，无需重复原版模拟。先看 `rust/src/reaction.rs` 的 `PairRules::compile` 和 `rust/src/turnover.rs` 的 `edit_points`。核对 `git log -4 --oneline`、`qstat -u fengs` 和 [Issue 表](ISSUE_RESOLUTION_AUDIT.tsv)，下一项 #363。

## W05 可变种群与双向穿越

在 `rust-rewrite` 上读取 [剩余清单](REMAINING_WORK.md)。24122c37 已推送 9yc–9yq。c3ffce5e 专项为 `cat target/pbs/368574.bcm11/job.log`，核实 #492 的异构模板，再处理 #482。原版输入与 10 个切点在 `rust/reports/9yq/reference.zip`。查阅 [审计表](ISSUE_RESOLUTION_AUDIT.tsv) 的评论地址和最新标签后从 #371 继续。仅审核后执行逐项操作，先核对远端和评论，保留 #101、#98、#102。

## W03 验收与 W05 穿越状态

当前分支 `rust-rewrite`。隔室状态代码 `72554024`，旧档回放 `025c13d0`，验证证据 `eb6dd744`。下一步检查 #481 的 `b87778b5` 和 PBS 368053。先读 `rust/reports/9yb/queue.tsv` 并检查 `target/pbs/368053.bcm11/job.log`，不重复提交。`git log -1 --format=%H`、`git status --short --branch` 和 `git ls-remote origin refs/heads/rust-rewrite` 可核对分支及最新文档提交。已核实 115 项、关闭 88 项，按 [台账](ISSUE_RESOLUTION_AUDIT.tsv) 从 #379 和待审项继续，先读最新远端状态与说明避免重复。其余独立作业头保留在工作树。见 [剩余工作](REMAINING_WORK.md)。

## W03 独立模板与分区计数

在 `rust-rewrite` 核实 `git status --short --branch`、`git log -4 --oneline` 和 `qstat -u fengs`。已归档 [9xj–9xm](reports/9xm/README.md) 与 [9xn–9xo](reports/9xo/README.md)。从 `gh issue view 473 --repo LifeWorks/GROOVE --comments` 及 [I05c](FEATURE_PARITY_AUDIT.md) 接续，核对 `rust/src/input.rs` 与 `rust/tests/rigid_rates.rs`。按[审计台账](ISSUE_RESOLUTION_AUDIT.tsv) 回读状态，继续 #410 及更早尚未审核的条目。保留外部作业脚本修改。

## W03 分组速率与同模板新增声明

核实 [9xe–9xg](reports/9xf/README.md) 和 [9xh–9xi](reports/9xi/README.md) 已推送。I04b 结束，W03 余 I05c。优先检查分布式追加后新计数和历史接力，再核实膜与隔室。原版 #464 保持开放。重新开始前查看 `git status --short --branch`、`qstat -u fengs` 和台账状态，按 GitHub 评论去重。

## W03 刚体速率优先级与自由转换

W03 的 [9xa–9xd](reports/9xd/README.md) 已归档。接续 #461、#462，核对单分子一条声明的多个条件、读写速率表和相对序号，并查独立追加。按 [台账](ISSUE_RESOLUTION_AUDIT.md) 回读 GitHub 后继续。

## W08、W07、W10 证据已核实

[9wx](reports/9wx/README.md) 的 bd720bf7、[9wy](reports/9wy/README.md) 的 306df8a1 和 [9wz](reports/9wz/README.md) 的 c645685d 已完成 366329、366409、366565。恢复时先执行 `git status --short --branch` 和 `qstat -u fengs`，再按 [剩余工作](REMAINING_WORK.md) 的 W03 对照条件分支、速率顺序与追加。按 [Issue 台账](ISSUE_RESOLUTION_AUDIT.md) 检查已提交状态和远端评论，保留已关闭项的链接。无需重跑这三项或联合诊断 #452。

## 12 月 25 日 18:58 CST　W14 科学判定

W14 已按 [9ww](reports/9ww/README.md) 得出统计结论，无须重算原始样本。最终候选保留两套判定。W08 针对 9uf 活性逆向原有分叉帧，按 [协议](reports/9wx/protocol.md) 对照只停用逆向的一份副本。作业 366329，驱动 `bd720bf7`。

## 12 月 25 日 18:52 CST　单档续跑与 Issue 审计

代码 `31423e7b`。先读 [交付清单](REMAINING_WORK.md) 和 [问题审计](ISSUE_RESOLUTION_AUDIT.md)。W01 和 W04 已验收，W08 从 [9vu](reports/9vu/README.md)、[9vx](reports/9vx/README.md)、[9uf](reports/9uf/README.md) 接续，W14 只重建原流。9wl–9wv 已结束。不能将 366133 的读档成功当成全作业零退出。

`target/issue-audit/20261226/` 为本地只读快照与复核缓存。按 `rust/ISSUE_RESOLUTION_AUDIT.tsv` 的状态、英文评论链接和标识恢复。`target/pbs/366126.bcm11/candidates.tsv` 是本地源码引用索引。若已清理，按 [9wq](reports/9wq/queue.tsv) 经 PBS 重建。每条操作前先用 `gh issue view NUMBER --repo LifeWorks/GROOVE --json state,comments,labels,body` 对照已记录的评论，已关闭的不重复处理。先验证修正提交在远端分支，严禁合并。

## 12 月 25 日 18:22 CST　W01 旧档累计时间

W01 时间原点已归档。当前代码 `a9ea54ce`。从 [9wi](reports/9wi/README.md)、[9wj](reports/9wj/README.md)、[9wk](reports/9wk/README.md) 核对作业，均已结束。接续 #457，模型声明需从 C++ 参数、模板及反应记录重建。原文件格式短于当前读取器的例外单列。

## 12 月 25 日 18:13 CST　W04 已关闭

[9wh](reports/9wh/README.md) 已归档。`68a8b430` 的 365772 已完成。转入 [W01](REMAINING_WORK.md) 和 #457，对照 `EXEs/nerdss.cpp`、`src/io/read_restart.cpp` 与 `rust/src/cli.rs` 的单档入口。以下较早记录按日期保留。

## 当前恢复入口（12 月 25 日 18:10 CST）

源代码截点 `a50688d8` 的首轮审计已完成。按 [清单](REMAINING_WORK.md)
从 W04 继续，原始失败见 [9wg](reports/9wg/README.md)。下一轮先复核
`rust/tests/gui_pairs.rs` 的 `add_free_recovery_by_itself_then_edit_the_rate_on_resident_points`。
在 PBS 运行定向测试，按首声明和实际增量核实独立与共享标签，保留原失败。
后续以 [状态](STATUS.md) 最近一条为准。最终候选尚未冻结。

先读 [功能审计](FEATURE_PARITY_AUDIT.md)、[剩余任务](REMAINING_WORK.md)
和[完成条件](DEFINITION_OF_DONE.md)。12 月 25 日用户取消定时综合回归。
下方维护计划和历次补测建议只作历史记录。已按实际 C++ 和 Rust 路径做审计，
按清单继续。所有未决的关键验证、P0–P11 与 #101 保留。
#98 和 #102 延后。已证实的原版错误保留原数据与 Issue，保留 Rust 正确行为。

在仓库根目录执行 `git status --short --branch`、`git log -5 --oneline`、
`qstat -u fengs`。只在 `rust-rewrite` 工作。保留 `cea171a` 和已有独立文件，
包括 PBS 日志目录配置和三个本地 mpi_wire 脚本。重计算均走 PBS，根据实时
空闲节点和积压在五个指定队列择空，指定 `-o target/pbs-logs/`。
9ua 已提交作业全部结束，不续提其余 56 项。365112 复核 538 个作业和
850 张表。分开保留 9wg 的 365005、365011 失败与 #456。当前求解器
`6679ec99`。恢复前从 STATUS.md 顶部确认审计进度和后续版本。

## 维护后接续

2026-12-24 14:29 CST 已恢复。最新开发和作业见 [STATUS.md](STATUS.md)。
中断后先执行 `git status --short --branch`、`git log -3 --oneline`、
`qstat -u fengs`，核对本节最新时间的记录。[9hs](reports/9hs/README.md)
已完成，335805 不再续算。保留独立提交 `cea171a` 及现有的本地独立文件。

15:08 CST 的最新验证版本为 `e9ecf9eb6658d4648b36115aed9b66e9de94560c`。
在仓库根目录执行 `git log -1 --format=%H` 取得包括后续文档的提交。
查看 [9hu 至 9hx](STATUS.md#9hu-至-9hx-点反应与续跑)、
[重放命令](TESTING.md#shared-point-actions) 及各阶段 `receipts.tsv`。
330333、330334 与维护前 319047、319207 的 320 行逐字节一致。
保留 #7、#148、#253 涉及的严格判定。

15:32 CST，I05 的 `b983f40e8fab3870d9665649329e49206c06df9e` 已验证。
见 [9hy 至 9ia](STATUS.md#9hy-至-9ia-催化父模型追加与变速) 和[重放命令](TESTING.md#adding-point-partners)。
R07 的 `11786abfa2008585e98c8fb5e8cd3e62a95179a9` 通过 330367、330368。
330360、330361 的 [48 组对照](reports/9ib/README.md) 已完成。

15:54 CST，已到 `5fc01b9e9e6fd4eb9316c792bea24ea189398004`。
[9ic 至 9if](STATUS.md#9ic-至-9if-分区状态串行恢复和反应性能)验证了分区状态、#259 至 #262 和双节点反应性能。
`python3 -B rust/reports/9ie/check.py | diff -u rust/reports/9ie/summary.tsv -`
以及 `python3 -B rust/reports/9if/check.py | diff -u rust/reports/9if/summary.tsv -` 可核对存档。
330296 的 250 行是 15:53 CST 的中间数，恢复时重新读取文件。[9ig 同版回归](reports/9ig/protocol.md) 的求解器固定为
`5f7fe9a48d26a48aa7ce828c2216320185ae749b`。用
`python3 -B rust/reports/9ig/plan.py --check` 校验 297 项清单。
先核对 9ig 目录内提交清单、回执和现有输出，再提交剩余项。另行继续 P9 多位点。
后续综合回归保留 [9gc](reports/9gc/README.md) 的原始判定，并另加维护后的新控制。

16:21 CST，P9 已到 `6e55aada58b08ab109a54ac591ac147f98210032`。从
[9ih](reports/9ih/README.md) 的 3 项通信对照继续真实 MPI、迁移与分片。
[9ig](reports/9ig/queue.tsv) 的 124 项已登记，终态以回执为准，另见
[中断清单](reports/9ig/attempts/issues.tsv)。重启时按协议刷新回执，
运行 `python3 -B rust/reports/9ig/review.py --ledger --partial` 验证当前批次。
331120 的双节点探测见 #263。330296 在 16:20 CST 记录 264/352 行。

16:52 CST，最新分布式刚体求解器为 `a08cb305fbba93aedda2038f328b9603519fa70a`，
测试提交 `d50e955791f012d24e3364754f2b1a1873e192f8`。参阅
[9ii](reports/9ii/README.md)、[9ih](reports/9ih/README.md) 和
[重放命令](TESTING.md#distributed-rigid-contact-regions)。运行
`python3 -B rust/reports/9ii/check.py` 与 `python3 -B rust/tools/feature_matrix.py --check`。
334787 的 35 段及 334852 的 6 项全部通过。下一步做多接触组与独立统计对照。
9ig 已提交 221/297。按[协议](reports/9ig/protocol.md)更新回执并检查 333315
的节点探测（#263）。中断的作业单独入账，不能重置已完成的数值判定。
330296 的 276/352 是快照。用本节开头的命令核对作业是否仍在运行。

17:22 CST，[9ig](reports/9ig/README.md) 已完成，335403 从 `878b9b6`
重放全部 297 项和 414 份表。保留 16 个非零退出。[9ij 至 9il](STATUS.md#9ij-至-9il-多节点性能和独立接触组)
和 [9im](reports/9im/README.md) 已验证。按[复验步骤](TESTING.md#december-24-replays)
查看归档。接着核对 [9in](reports/9in/queue.tsv) 与
`qstat -u fengs`，保留 335393 的 #275 和 335400–335402 的 #276。
用 `git log -1 --format=%H` 和 `git ls-remote origin refs/heads/rust-rewrite`
核对最新备份，保留本地独立工作。继续检查 330296，17:22 CST 已有
293/352 行。下一轮同版回归包含上述新用例，按 9ig 结束结果独立比较。

17:26 CST，#276 修复提交 `92ed8a131d8a6f24e242b8978cc7f383105383e5`，
运行 `python3 -B rust/reports/9in/check.py | diff -u rust/reports/9in/summary.tsv -`。
接续 335415、335416，见 [9io](reports/9io/queue.tsv)。
用同版回归核对 9in 的八项新结果，保留 9ig 的旧表。

17:32 CST，335415、335416、335417 和 335420 都已结束。按
[9io](reports/9io/README.md) 和 [9ip](reports/9ip/README.md)
核对两组对照，最新驱动 `606be04db9cbbf2dd1dcb4a9b866178c65e97225`。
330296 的进度文件无表头，`wc -l` 直接得到已完成数，现为 297/352。
后续加入刚体变速，继续 P0–P11 和同版回归。

17:39 CST，刚体分区变速的求解器为 `59200e15e744f9e74e47b8e8982c326952e6df8b`，
驱动为 `f660a7bd9268fb8fc47e9466fc839234a514766c`。
见 [9iq](reports/9iq/README.md)。`python3 -B rust/reports/9iq/check.py`
核对 90 段新结果和 40 段原对照。335428 已用复用后的复核程序重放 9ig。
330296 已得 301 行，需在终态后核对同版输入，区分缺失项和已返回结果。

17:43 CST，[9ir](reports/9ir/protocol.md) 同版回归已登记 305 项。
固定 `32fab5485c93f0cb705c2c1e7df7ce740ee4d2be`，参照和归档已在 PBS 上复核。
中断后读 `rust/reports/9ir/queue.tsv` 和 `qstat -u fengs`，
用 `python3 -B rust/tools/round_review.py 9ir --ledger --partial` 复核
已更新的回执。沿用原参数和依赖，运行中的作业不要重复提交。

18:01 CST，9ir 的首批复核见 [335509](reports/9ir/reviews/335509.log.txt)。
保留 #277 的原始 335449 和驱动修正后的 335508，以及 #278 的 335448。
不要用 9it 的成功对照覆盖同版结果。修正求解器为
`2b2fcae018956652e32ee37b94d2de03e34f282f`，接续 [9it](reports/9it/queue.tsv)。
刚体线程调度已到 `757bb2cb22ab318271e5cd78f49ac84510b8e222`。
用 `python3 -B rust/reports/9is/check.py | diff -u rust/reports/9is/baseline/summary.tsv -`
核对基线，另查 [9is 提交记录](reports/9is/queue.tsv) 和 335555 的 #263 中断。
对每个阶段先在仓库根目录用下列命令核对账本。只在回执具备完整内容后替换旧文件。

```sh
qstat -u fengs
for stage in 9ir 9ir/reviews 9is 9it; do
    dir=rust/reports/$stage
    python3 -B rust/tools/pbs_receipts.py "$dir/queue.tsv" --previous "$dir/receipts.tsv" >"$dir/receipts.new" &&
        mv "$dir/receipts.new" "$dir/receipts.tsv"
done
python3 -B rust/tools/round_review.py 9ir --ledger --partial
wc -l target/pbs/330296.bcm11/progress.tsv
```

18:27 CST，[9ir](reports/9ir/protocol.md) 305 条终态已在 `e8f78e0` 保存，
另保留 335449。[335801、335803](reports/9ir/README.md) 均确认三处 #278 差异，
严格重放退出 1。下一轮保留原始参照和 9in 的 11 项修订，单独核对 #278 修复。
[9is](reports/9is/README.md)、[9it](reports/9it/README.md)、
[9iu](reports/9iu/README.md) 已完成。最新分区求解器为
`a2c483bac6c0305ea736c95ff40761a701015245`，#282 复核驱动为
`1d65e541bb944c8d07e5519a48fb5c720e354936`。
[分层重放](TESTING.md#conditional-spatial-cuts)可从 Git 验证第 2 步的四份分片。
接续分区刚体的新模板与种群追加，保留 P0–P11、#101 及其余矩阵缺口。

18:31 CST，330296 的 320 行已在 `2420874` 归档并通过 Git 重放。
核对 [9hs](reports/9hs/README.md) 的 335805，使用
`qstat -xf 335805.bcm11` 和[320 行接续命令](TESTING.md#continuing-the-320-row-prefix)。
新作业于 18:30:48 CST 开始，四小时时限。先等终态再归档新增行。

18:46 CST，[9iv](reports/9iv/README.md) 的求解器为
`e04894b5f5827ca59b58251b6ac5b3ea3f4e4f66`，重放驱动为
`02a90264f13bac03c7ee92dde129c36c2197534d`。
按[重放命令](TESTING.md#spatial-rigid-template-additions)核对 224 个存档，
保留 #283、#284 原记录。接续 9iw 单模板刚体增减、活跃编号与变速续跑。

19:00 CST，[9iw](reports/9iw/README.md) 求解器为
`1de75e3a1a9d288b8fcb0af1013a0abb836e4d10`，归档重放为
`4b64cc5143a52cf591ba0e9c5019aa0535aba156`。按[重放命令](TESTING.md#spatial-rigid-turnover)
核对十份第 7 步存档。保留 335824 的 #285。续做 9ix 多次变速与增减。
335805 另行执行，重新读取 `target/pbs/335805.bcm11/progress.tsv`。
下一轮综合回归按 9ir 加入 9is–9iw 新控制。

19:10 CST，[9ix](reports/9ix/README.md) 仍用 `1de75e3`，重放驱动
`4f4a11e8dd30c0c23a2e250b1790f5026fe693b1`。见[命令](TESTING.md#combined-spatial-rate-edits)。
接续 9iy 的催化解离与生成移除，求解器
`f8db3154bff60ad82bb129324d05fd673a794000`，335841 和 335842 已通过。
按 [9iy 清单](reports/9iy/queue.tsv) 区分初版 #286 和修正后对照。
继续跟进 335805 及下一轮同版回归。

19:20 CST，[9iy](reports/9iy/README.md) 的修正驱动为
`6cdc8f0a8b33624ea933572442dced1a029a5857`，对应[重放命令](TESTING.md#catalysis-during-rigid-turnover)。
[9iz](reports/9iz/README.md) 的串行兼容修复为
`2ec65a13e9932ab55cf2d669416e84147969dcc8`。按[命令](TESTING.md#two-site-rx1-handoff)
重放诊断和未修订的标准判定。接续条件解离 9ja
`69c7067060d3d6ba19d08d7f7d35c3b431e0cecc`。335855、335856 通过。
335805 在 19:19 CST 为 322/352，接续前从 PBS 读取终态和实际数据。
下一轮回归应保留 9ir 的结果及原有参照。

19:31 CST，[9ja](reports/9ja/README.md) 与 [9jb](reports/9jb/README.md)
的求解器均为 `69c7067060d3d6ba19d08d7f7d35c3b431e0cecc`。335858
已通过[串行交换](TESTING.md#conditional-catalytic-release)。335862 与
335866 已通过[分区重放](TESTING.md#distributed-conditional-release)。
从仓库恢复不需要 335862 的工作目录。接续 9jc 同版回归，保留 9ir
全部判定，加入 9is 分布式测时、9iu 分区及 9iv–9jb 的新控制。
335805 仍需等终态。先读进度和回执。

19:37 CST，9jc 准备通过。生产版本固定为
`42c7d464e3bd40890cd892277f0cedc67c61342f`，计划和复核驱动为
`71bc6acb4eb477ad9d4a39f0be59ccd8f51ad4b1`。按
[命令](TESTING.md#third-post-maintenance-round)和[清单](reports/9jc/plan.tsv)
补齐缺项，先查 PBS、[队列记录](reports/9jc/queue.tsv)和回执。
335873 保留 9ir 的原始退出 1。另查 [9jd](reports/9jd/queue.tsv)
的 335876–335878，驱动 `dab2aa13c8874973eb6bab3f237a96ff71c7d041`。
335805 在 19:37 CST 已完成 322/352。以作业记录为准。

19:42 CST，[9jd](reports/9jd/README.md) 四项通过。
[重放驱动](TESTING.md#catalytic-turnover-on-spatial-owners) 为
`106dc6d7e620ef3363ab876c63d6ccba6aaeb4e1`。接续
[9je](reports/9je/queue.tsv) 的 335882 和 335883，驱动
`4979e73bf7f1f1c468a13e5e17e5040e99d1548f`。保持同版 9jc 和
#222 已有作业与此处的单项对照分开记录。

19:49 CST，[9je](reports/9je/README.md) 已通过[重放](TESTING.md#concurrent-compartment-transfers)。
9jc 于 19:43 CST 启动。先按上文更新回执，保留 335885 的双节点测时。
335886–335888 和 335895 已通过 776、667、50 和 12 项。
335892–335894 的三张表已恢复 #278 的原参照。整轮以最终捕获为准。
R01 的 [9jf](reports/9jf/protocol.md) 用驱动
`29a4adda8fdc7c9fe5753023d7b287bdab6a107f`，已完成 335918，
接续归档与分叉重放。保留 335805 的在途结果。

20:04 CST，[9jf](reports/9jf/README.md) 在 335959 从 Git 重放通过，
[9jg](reports/9jg/README.md) 在 335998 完成。保留 #80、#288 的原始结果。
9jc 首次核对 [335964](reports/9jc/reviews/335964.log.txt) 的 64 项和
113 张表。已提交 145 项，先查回执再继续。335805 仍运行，未达时限。
按 [9jh](reports/9jh/queue.tsv) 继续 #289。修正版
`c3f5e9381b1dc9dbcea4ec5893260a6383c9c63b`，对照驱动
`423edb3d37a0a0d1817bf12d2e4b498f1d519593`。

20:15 CST，[9jh](reports/9jh/README.md) 已按[复现命令](TESTING.md#stateless-two-site-turnover)
核对。求解器 `0d5ad95e8cb04ca02f150db17d4f1ea613e76f63`，保留 #164
和 #290 的原始记录。336140 已核对 9jc 的 195 项、313 张表，继续按
队列文件补齐 322 项。336142 的五队列记录已用提交时快照补全。
335805 尚在执行。下一项为多模板刚体中指定一种模板进行增减，
同时验证固定伙伴、状态变化、分区续跑与串行交换。

20:41 CST，[9jc](reports/9jc/README.md) 已结束，336314、336315
通过完整归档与重放，存档版本为 `563d51330b76ac1a92c590f31a5f6fe96db7e770`。
无需重提这批 322 项。下一轮保留 #208 与所有预期非零退出。
按[多模板命令](TESTING.md#mixed-soluble-turnover) 复核
[9ji 至 9jk](STATUS.md#9ji-至-9jk-多模板刚体增减及续跑)。求解器
`22c96817ba8b56bfc93fb8fd30cbde11bc795eb4`，RX1 修正
`fe897a4983b0680139d828b63664cfc224292f13`。续查 #296 时读取
`target/pbs/336297.bcm11/{0,1}-birth-17` 中的 `rs` 和 `DATA`，
保留 9jj 原表。335805 仍在续算，20:40 CST 已有 336 行数据，
重启时先查回执与当前进度。#98 和 #102 等整个重写结束再处理。

21:05 CST，[9hs](reports/9hs/README.md) 高倍率原始积分 352 行已全部保存。
336382 通过 Git 重放，存档 `c24f88e1c905fd5f8f3fcb9249f0aaa1c0cb0db3`。
[9jl 至 9jn](STATUS.md#9jl-至-9jn-可溶刚体成键与边界) 已完成，
求解器 `1d80ef3bfc53f5b46a33356279743282bfedd160`。复查[逐帧与分区判定](TESTING.md#soluble-joins-and-third-particles)，
保留 9iw、9jd、9jh 原表和新表。#222 [9jo](reports/9jo/protocol.md)
正在运行 336383，使用 `tail -10 target/pbs/336383.bcm11/job.log` 和
`wc -l target/pbs/336383.bcm11/{parents,requests}.tsv` 检查。
续接前查阅 [9jo 提交](reports/9jo/queue.tsv)，仅补齐原版实际请求的积分。
按 9jc 启动时间安排下一轮回归，接续混合刚体连续变速。

21:18 CST，求解器 `1d80ef3`，变速重放 `646ec23`。先查看
[9jo 至 9jq](STATUS.md#9jo-至-9jq-原始倍率与混合模板变速) 和
[9jp 两份复验回执](reports/9jp/review/receipts.tsv)。执行
`python3 -B rust/reports/9jo/check.py | diff -u rust/reports/9jo/summary.tsv -`
和 `python3 -B rust/reports/9jp/check.py | diff -u rust/reports/9jp/summary.tsv -`。
336508 用 `f50b965dbc8fa4f29cc0ddb41ce255515dc64ab7`，在 zeke 计算
原始倍率回程请求，时限 4 小时。用 `qstat -xf 336508.bcm11`、
`ls target/pbs/336508.bcm11/cache/*.tsv | wc -l` 和
`tail target/pbs/336508.bcm11/job.log` 确认。开始日志有 #302，
读取每个 original 目录的 sample.tsv 和 requests.tsv 及总表 finished.tsv。
336597 在 `59afbf4` 验证并发输出修正及 9jo 的 Git 存档。
若原作业到期且未完成，保留原回执，在实时候选队列使用同一版本续算。
执行 `git show f50b965:rust/pbs/plane_demand.pbs > target/pbs/plane-336508.pbs`，
再执行 `qsub -q "$QUEUE" -v REVISION=f50b965dbc8fa4f29cc0ddb41ce255515dc64ab7,PRIOR_JOB=336508.bcm11 target/pbs/plane-336508.pbs`。
先核对作业已停止并且没有接续中的计算，避免重复。继续不同种类生成和移除，
以及下一轮同版回归，保留先前三轮的判定。

21:40 CST，[跨模板开发和验收](STATUS.md#9jr-与-9jt-分开指定生成和移除模板)
使用 Rust `db82893`、串行输出 `b0c5033` 和逐帧程序 `9e635f1`。
从根目录执行 [复核命令](TESTING.md#different-source-and-sink-templates)。
查看 `qstat -xf 337765.bcm11` 及 `tail target/pbs/337765.bcm11/job.log`，
核对 337502 新生成的带编号文件。[9jv](reports/9jv/protocol.md) 独立记录
#303，保留 #164 的运动差异。336508 仍按上一节继续。下一轮综合回归
需包含跨模板续跑和当前生成的 RX1 结果，继续 #101 和 P0–P11。

21:53 CST，第四轮 [9js](reports/9js/protocol.md) 在 `57a03f8`
按 `3200548` 预登记。执行 `python3 -B rust/tools/round_review.py 9js --ledger --partial`，
再用 `python3 -B rust/tools/pbs_receipts.py rust/reports/9js/queue.tsv --previous rust/reports/9js/receipts.tsv`
核对当前终态。检查 [计划](reports/9js/plan.tsv) 与 [提交](reports/9js/queue.tsv)
差集，所有 @candidate 使用计划中同一版本，其余 @ 名称解析为本轮同名
成功作业的完整 ID。核对 `qstat -u fengs` 后按五队列实时数据补交。
保留 [中断作业](reports/9js/attempts/issues.tsv) 的启动日志和 #246，
按原资源和时限重试。338390 复核时 338005 尚在主表，保留早期判定。
继续 MODE=partial、complete、replay。历史 9jc 重放已通过。
[9jq 首批快照](reports/9jq/first/README.md) 采用独立的
`rust/pbs/plane_requested.pbs`，原版回程仍在 336508，不要重复提交。
查看 `tail target/pbs/338301.bcm11/job.log`、`qstat -xf 337973.bcm11`
和 [9jw](reports/9jw/protocol.md)。先检验原有全部续跑对照，再决定 #164
的顺序修正范围。继续不同模板的可溶刚体增减、状态、续跑和分区验证。

22:18 CST，`024694ad` 是 [9js 第二次中期复核](reports/9js/reviews/queue.tsv)
使用的快照。339620 核对 148 个终态和 276 张表。继续按上面的同版清单
核对 9js，保留七个中断作业，禁止以开发版覆盖已登记的比较。
使用 `git log -1 --oneline` 和 `git ls-remote origin refs/heads/rust-rewrite`
核对最新备份。339356 已完成，多种独立移除规则的主程序是 `2bdeb9e`，
339643 从该作业打包的 72 份分区存档已提交于 `ced6f473`。检查
`tail target/pbs/339674.bcm11/job.log` 和 `qstat -xf 339674.bcm11`，
按 [TESTING](TESTING.md#distinct-removal-rates-and-observation-labels)
复核。#306、#307 对应的失败和修复记录见 [9jy](reports/9jy/README.md)。
运行 `python3 -B rust/reports/9jz/check.py | diff -u rust/reports/9jz/summary.tsv -`
核对串行结果。接下来扩展多个可溶生成模板，保留旧隐式平面、单生成
规则、#164 及无标签开局对照。#222 仍按 336508 已发布的请求增量归档。

22:41 CST，最新功能为 `f58cdff27e9ccffc219afcb499da9d8d55dcc843`，
9kd 证据提交 `06bd52ba`，#308 证据提交 `99ffda73`。用下列命令恢复。

```bash
git status --short --branch
git log -3 --oneline
git ls-remote origin refs/heads/rust-rewrite
python3 -B rust/reports/9kc/check.py | diff -u rust/reports/9kc/summary.tsv -
python3 -B rust/reports/9ke/check.py | diff -u rust/reports/9ke/summary.tsv -
cmp rust/reports/9kd/summary.tsv rust/reports/9kd/review/summary.tsv
python3 -B rust/tools/round_review.py 9js --ledger --partial
qstat -u fengs
tail target/pbs/336508.bcm11/job.log
```

第四次中期复核 340747 使用 `b4cd24c9`。9js 已交 319 项以上，按
[预登记](reports/9js/plan.tsv) 补完剩余项目，按 9jc 流程提交 complete
和 replay。336508 正在运行，保留 [第二批快照](reports/9jq/second/README.md)。
多生成规则的 MPI 作业 340303、340693 和 340703 已结束，见
[9kd](reports/9kd/README.md)，无需重复提交。继续 [9kf](reports/9kf/protocol.md)
的 I05 追加和变速，然后推进剩余模块。下一轮验收纳入 9jx、9jz、9ka、
9kc 至 9ke，#308 的修正仅更改 9kc 的球内一行。继续保留 #98、#102 的顺序。

22:53 CST，`3822f901672272ba80b310f2129b07de9c40e0df` 为 #309 修复，
`f6dbb38f` 为五份测试证据。执行
`python3 -B rust/reports/9kf/check.py | diff -u rust/reports/9kf/summary.tsv -`，
按[重放说明](TESTING.md#introducing-turnover-on-a-rigid-addition)
核对 341358 的 `parents.tsv`、`combined.tsv` 和 `combined_components.tsv`。
9kg 回放驱动为 `36c6c79c`，先提交原始三表和终态日志再捕获分片。
[9js](reports/9js/queue.tsv) 已交全部 355 项，最后平面组为 341148，仍需完整复核和 Git 重放。
336508 正在继续四条原始历史，已取得 167 个额外索引，按 9jq 的协议做下一次快照。
用 `git log -1 --format=%H`、`git status --short --branch` 和 `qstat -u fengs` 更新本节状态，
继续 [9kh](reports/9kh/protocol.md)。保留所有早期失败判定。

23:00 CST，第四轮同版回归已结束，归档见 `6061a5ba`。用
`python3 -B rust/tools/round_review.py 9js --ledger` 核对 355 项，
[341644](reports/9js/README.md) 已按文末命令由 Git 重放，禁止重置 #208 等判定。
[9jq 第三份快照](reports/9jq/third/README.md) 已保存 172 行，提交 `6805142a`。
核对 336508 是否已有终态，后续原始数据保存到新目录。
[9kg](reports/9kg/review/queue.tsv) 的 341358 已完成 504 段，341626 已保存 144 个分片切点，
从 `e9fa9051` 核对 341659 的重放结果。9kh 的首个实现为 `c0496c60`，
保留 341783 的 [#310](https://github.com/LifeWorks/GROOVE/issues/310)，接着查
[341833](reports/9kh/protocol.md) 在 `ad55d3a4` 的结果。第五轮按前一轮 21:43 CST 的
首次提交时间起算，先登记修订后的比较表和基准，使用新的冻结版本。

23:24 CST，9kg、9kh、9ki 已核对。见 [I05 追加与重启](TESTING.md#rigid-additions-after-turnover)。
9kh 的 `9fa9383ea5b7ee86e05fde0d07aff1b3d89e5cba` 通过 803 项串行、693 项功能，
9ki 的 56 个切点全部按三种布局重放。9jq 的 [第四份快照](reports/9jq/fourth/README.md)
已保存并重放 217 行。用 `cat target/pbs/336508.bcm11/finished.tsv` 查看完成的原始返回，
按 9jq 协议核对并归档各条历史，保留 #222。高反应率整表无需重算。

[9kj 至 9km](STATUS.md#9kj-至-9km-隔室内壁成键和反向重试) 的证据在 `ef0b1368`。
不要用 9kl 的中间结果覆盖 #313。当前求解器为
`7489dc4a68dd7897d0bd595c4fd011f969f67ed2`。核对 [9kn](reports/9kn/protocol.md)
的 342915、342926、342933、342937。先查 `qstat -u fengs` 与各自
`target/pbs/<作业号>.bcm11/job.log`，再核对近壁 192 例和居中 96 例。
下一轮同版回归延续 9js 全部任务，使用 `58e6d09e` 的快照校验。

23:39 CST，求解器及测试固定到 `4744c39999d33881f883d8fd8db6e5e61bed0fb8`，
[9kp 证据](reports/9kp/README.md) 在 `8c4746fc`，343509 已按
[复验命令](TESTING.md#inner-wall-reaction-and-transfer-history) 从 Git 确认全部 1,728 个切点。
保留 #315、#316、提前启动的 343336 和全部原始退出码。#317 修正为
`308532c978c9fd731ef61319074a526981859e57`，343536 从 343486 的 ZIP 验证 241 个积分点，
343544 重放上一份 217 行。继续核对 336508 的 `finished.tsv`，不重算 9hs。
第五轮拟保留 9js 的 355 项并增加多来源增减、跨批次变速与追加、分片、近壁重试与续跑、
9jq 各快照回放。先查 `rust/reports/9kq/queue.tsv` 和各级回执，勿重复提交。

23:54 CST，[第五轮](reports/9kq/protocol.md) 使用 `0e94f674bb970bbbe1104bd624882addc7907991`，
清单在 `bfaadfbeaf48afccefe988df092b7543a3a23843`，343714、343715 完成，343827 开始。
运行 `python3 -B rust/tools/round_review.py 9kq --ledger --partial`，
对照 `rust/reports/9kq/{plan,queue,receipts}.tsv` 和实时 PBS 补齐未交项。
保留 344144 的退出码 1 及 #319，修正驱动 `95195e7102d55b3e133d84132ba2276aa30cd213`
单独运行 344281、344283、344287。不要用修正后的作业替换第五轮记录。
[9kr 复验](TESTING.md#crowded-parallel-tracks) 见 343971、344183、344243。
从 [9jq 早期返回](reports/9jq/early/README.md) 接续 #222。读
`wc -l target/pbs/336508.bcm11/finished.tsv` 后使用
`qsub -q "$QUEUE" -v REVISION=e604c9df924c50ded6e83f857996784c52a4abd5,ROW_JOBS=336508 rust/pbs/plane_finished.pbs`
抓取后续完成的返回，避免把中间快照当作 16 例的终态。

2026-12-25 00:14 CST，336508 已结束。无需续算或重复抓取。用
`python3 -B rust/reports/9jq/summary.py | diff -u rust/reports/9jq/summary.tsv -`
核对[八份快照和终态](reports/9jq/README.md)。344986 已从
`962b41f898eb0774cdd102ebe5849870feb9a1d0` 按[终态命令](TESTING.md#original-planar-returns)
复验 16 例。用 `python3 -B rust/reports/9ks/check.py` 复核 #319 三项修正。
第五轮第二次审阅 345067 已查 141 项及 257 张表，保留 344144、344262。
#320 见 [9ku](reports/9ku/README.md) 的 344512 与 344524 相邻提交对照。
保留 344709 的 #214 和 344831 的 #321，`31fb2db364aa7269820c793bd48a341e82541792`
已通过 345130、345138、345149、345159、345169。新一轮 9jn_two 用
`9ku/after/turnover_components.tsv`，保留 9jn 原表、第五轮差异与修正来源。

12 月 25 日 00:27 CST。当前已验证的测试提交是
`af17b00b23d6f5b082aec854390bf509edf9bc38`，求解器是 `ed6d6cf5`。
[9kt](reports/9kt/README.md) 和 [9kv](reports/9kv/README.md) 已核对。
运行 `python3 -B rust/reports/9kv/check.py | diff -u rust/reports/9kv/summary.tsv -`。
9kq 仍在执行，245 项以后的结果以实时队列和
[清单](reports/9kq/queue.tsv) 为准。保留 344144、344262、345376。
继续 9kw 对照 #308 前后的逐行变化，单独查 #309 的短时历史。
按 9kq 协议做完整回放并保留差异。新一轮应含 #319、#320、#322、
#323 的修正、9jq 的最终重放和 9kt 的三个切点。保留 #101、P0–P11
和未完成模块，继续推迟 #98、#102。

12 月 25 日 00:57 CST。最新已验证的求解器为
`38b8db15e21935d8abd5b2acc054a673233d259a`，追加伙伴的 MPI 驱动为
`f19e3a171d6925a7208251a00c920fe09a156357`。
[9kq](reports/9kq/README.md) 的 385 个作业和 10 次检查已结束。
从 `dc57d9fae185a8ee0bd04bc5608767029c58d3e1` 回放保留 20 项变化，
完整检查和 Git 回放退出 1。无需重提旧版。先执行

```bash
git branch --show-current
git log -3 --oneline
git status --short --branch
qstat -u fengs
python3 -B rust/tools/round_review.py 9kq --ledger
python3 -B rust/reports/9kx/check.py | diff -u rust/reports/9kx/summary.tsv -
python3 -B rust/reports/9kz/check.py | diff -u rust/reports/9kz/summary.tsv -
python3 -B rust/tools/feature_matrix.py --check
```

见 [9kw 与 9ky 重放](TESTING.md#worker-checkpoints-and-mobility)、
[追加与分区](TESTING.md#shared-catalysts-on-rigid-additions) 和
[第五轮后的优先级](PLAN.md#current-execution-order)。
保留 #319、#320、#322、#324 至 #327 的初次失败及独立复核。
下一轮用新版本保留所有 385 项和新增检查，包括 9jq 的完整重放。
不要改写原始 9kq 的预期值。继续 #101 和 P0–P11，#98、#102 仍推迟。

12 月 25 日 01:28 CST，在 `rust-rewrite` 的 `cf5d3f0e76c542634fcf49cd54912e4a9d8427ed`
完成 [9la 至 9le](STATUS.md#9la-至-9le-刚体父模型和显式膜)。
新作业到 346862 均有终态。保留 #328 至 #334 的早期失败。
[刚体追加](TESTING.md#new-state-changes-on-a-rigid-parent) 和
[显式膜](TESTING.md#editing-rates-on-an-explicit-plane) 可分开复跑。
核对已有证据可执行

```bash
for s in 9la 9lb 9le; do
    python3 -B "rust/reports/$s/check.py" | diff -u "rust/reports/$s/summary.tsv" - || break
done
python3 -B rust/tools/feature_matrix.py --check
```

下轮固定同一版，保留 9kq 及补充表。不要覆盖 9kq 原始偏差。
继续 I04、I05、R07、多组分隔室、分区决策和实时归属，保留 #101 全部验收项。

12 月 25 日 01:42 CST，第六轮同版回归准备完成。
[9lf](reports/9lf/protocol.md) 的求解器为 `ac9582b3aca4bbe04e06b0c8233dbac3249c355c`，
冻结清单提交 `a29ab490653a4bd511e6154ae161d3f22f4581cd`。
准备作业 346867 成功，346869 重现上一轮 20 项变化，预期退出 1。
切勿用当前 HEAD 代替求解器。恢复时从仓库根目录执行

```bash
git status --short --branch
git log -3 --oneline
qstat -u fengs
qstat -Q maggard craven capybara kevlishvili zeke
python3 -B rust/tools/round_review.py 9lf --check
python3 -B rust/tools/round_review.py 9lf --ledger --partial
```

对照 9lf/plan.tsv、queue.tsv、receipts.tsv 与 PBS 实况，先补回执，
不能重复已完成的统计判定。全部结束后去掉 --partial，再提交
[审查脚本](pbs/regression_round.pbs) 的 complete 和 Git replay。

12 月 25 日 01:44 CST，346886 开始 9lf。另一个版本
`7acc5acb08e31846e888883db77c425413def985`
已完成[多组分隔室](STATUS.md#9lg-至-9li-多组分隔室)。
[复跑命令](TESTING.md#multiple-compartment-transfers) 使用驱动
`d8f9a398ecd5fa0261bfd1ea19041633522b6049`。346871 至 346883
的相关终态见 9lg、9lh、9li 和 9li/review 的 receipts.tsv。
保留 #335 的原版启动限制和 #336 至 #338 的初次失败。
恢复时核对 `python3 -B rust/reports/9li/check.py | diff -u rust/reports/9li/summary.tsv -`。
本组进入下一轮。当前 9lf 仍固定为 ac9582b3，切勿混用。

[9lj 和 9lk](STATUS.md#9lj-和-9lk-分区隔室) 使用
`097ec2e85ae7e3193e0ef98e564248023fcbb8ed`。346929、346934、
346935、346937、346939、346969 已通过。346959 对应 #339，
保留失败结果。[复跑命令](TESTING.md#spatial-compartment-transfers)
包含修正驱动和离线核对命令。346964 已审查 9lf 首批 63 个终态，
接续时以最新台账为准，继续补齐 408 项。另行预登记 P11 隔室比较。

[9ll 隔室统计](reports/9ll/README.md) 由 347010 在
`5fae5c6b4c931932abd32dad889c8b6a897ca489` 完成。三个布局各
8,192 个种子，22 项通过。[复核命令](TESTING.md#spherical-compartment-ensemble)
使用同一份压缩样本。下一轮保留 metrics-1.tsv、metrics-2.tsv、
metrics-4.tsv 和 intervals.tsv。9lf 第二批 347019 已复核 112 项。
接续 P02 实时归属，继续 I04、R07 组合反应。

[9lm](reports/9lm/README.md) 以
`a6d5e6036a7b36a1aec61d95c9597e22e1d8ee6f` 验证 P02 实时交换。
347056、347067、347069 退出 0。按[复跑步骤](TESTING.md#live-legacy-slab-peers)
保留 80 个响应和 40 条分区事件。仍需独立验证跨语言求解。
当前显式膜多催化实现为 `4b79270d295052112ab2bdf9c96cca4dbc7ad5e4`，
347092 的 7 项定向测试通过，查看 9ln 回执并继续原版导入和返回。

[9ln 至 9lr](STATUS.md#9ln-至-9lr-显式膜多个催化模板) 的完整列表
修正为 `5604e8a1dd27ff1f9a46f3d6e7bea93691abb0ce`，共享标签修正为
`7a43552ed1b1d8bc1acc9a6de1e3a1c79bd1bd67`。见[复跑步骤](TESTING.md#several-catalysts-on-the-plane)。
保留 #340–#344 的原始失败。347175 和 347176 每个有效 9 行，
[9ls](reports/9ls/README.md) 的 slow 和 stop 各 54 例已核对。
修正版为 `709e45512482fc5441c92395218b4925d75657be`。
[复跑](TESTING.md#concurrent-plane-and-adapter-starts)后逐列比较两个输出，
[9lt](reports/9lt/README.md) 已完成 408 次完整输出比较。
[复跑命令](TESTING.md#concurrent-worker-comparisons)固定驱动
`1afaad16b605f8f2f30c8f94724a93057b411c96`。下一项为空间分区的显式膜测试。
9lf 第四批 347177 已复核 234 项，后续先查看增量台账。

[9lu](reports/9lu/README.md) 版本 `263b691b1f28ede3cb577f715efaa0b1a093c6f7`。
[复跑](TESTING.md#spatial-plane-owners)使用 `b916e313` 的 space.pbs。
保留 #345 的首次失败，当前 9lv 使用 `800fc662` 的驱动和同一求解器。
347296、347297 已通过[两种速率的域输出与切分点核对](reports/9lv/README.md)。
[复跑命令](TESTING.md#distributed-membrane-trajectories)包含完整版本。
347328 已完成，[9lw](reports/9lw/README.md) 的十项区间均通过。
[复跑](TESTING.md#paired-membrane-ensemble)固定
`9c0b188bb32d418d3803235898175b475b7801fc`。后续继续 I05 的显式膜催化模板追加。

### 9lf 最终账本和独立重放

第六轮已结束。此前标记为进行中的批次均已核对，无需再次提交。
347368 的汇总版本为 `d99ba44fe6223b2996f981786298cfbcada52c30`。
347369 的重放版本为 `a208941ba58ede67d9ca75e8b492fe49e8cfb278`。
[主报告](reports/9lf/README.md)包括 408 项作业、593 张表、P0–P11、
#208 及两节点计时。运行[复核命令](TESTING.md#sixth-post-maintenance-regression)。
第七轮按 01:44 CST 的首项时间向后推 2–3 小时另行固定。

[9lx 与 9ly](TESTING.md#adding-explicit-plane-catalysts) 的版本为
`109232ac02e05b13e65cf5704ed34524f7109e48`，保留 #346 的首次断言。
#347 对应 [9lz](reports/9lz/README.md)。同一驱动 `7c6e5379`
用修正版本 `bccb329dc0de6a2f56976e3cf859b47e8b464694` 复跑 347374、
347376。03:02 CST [五份回执](reports/9ma/README.md)全部通过。
执行[复核命令](TESTING.md#distributed-catalyst-insertion)即可核对。
将 9ma 的两份 MPI 表及逐步记录加入第七轮。I05 和 R08 接续同一
文件中追加多个隐式表面竞争模板，保留分次追加和跨格式对照。

03:21 CST [9mb 至 9me](TESTING.md#implicit-surface-batches)
已固定全部输入，最新求解器 `c902d01f334ec37dcf60ec897df972e4c1d0de45`。
347402 用 [changes.zip](reports/9mb/replay/changes.zip) 复核 #348、
#351。第七轮采用 9mb/review 的 surface_sequence、surface_exchange 两表，
其余历史表继续逐一复核。新增 9me/replay 两份作业，
使用 Git 中的 9me/reference 存档，无需再次采样缺失的 33 例。
9mc 的普通重载和 9md 的实际追加分别保留。接续 #349，在结束追加
诊断后将同一存档恢复为普通运行并对照 C++。

03:28 CST [9mf](reports/9mf/README.md) 全部通过，#349 的跨模式
续算已验证。使用[复核命令](TESTING.md#ending-a-serial-placement-comparison)
检查 347423–347427。第七轮继承 9lf 和 9lh 至 9mf 中新增对照，
下一项开发为 I04 和 R07 显式平面多个终态。

03:30 CST [9mg 排期](reports/9mg/protocol.md) 已准备，求解器为
`d42e60319858fe862514b603d11011e2bf38fb80`，准备与第六轮重放的提交为
`b0176ccacc173a93f1f0d02b4f210e83cec088a4`。查阅
[清单](reports/9mg/plan.tsv)、[回执](reports/9mg/receipts.tsv)、
[复核](reports/9mg/reviews/receipts.tsv) 和当前队列。
执行 `python3 -B rust/tools/round_review.py 9mg --check` 和
`python3 -B rust/tools/round_review.py 9mg --ledger --partial`。
347430 和 347431 均通过，预定 03:44 CST 起提交其余作业。
保留 9lf 最终结果。后续版本单独固定。

03:42 CST [9mh 至 9mj](TESTING.md#distinct-terminal-states-at-an-explicit-plane)
已核对多终态及 #354、#355。求解器 `53168a9df0ab9d4a2d454b54633d4746b50869b6`。
9mk 的 347457 对应 #356。接续时核对 9mk/ci 的回执，继续
[9ml](reports/9ml/protocol.md) 双向测试。9mg 仍独立按原版本排期。

03:53 CST [9mk 至 9mm](TESTING.md#plane-first-reaction-declarations)
已结束。#358 的求解器为 `b776a126ae053f01bc188548a28180fc84710655`，
四份 Git 重放用 `326c731a34132c65282ba642834352934b95d802`，不要重采
#357 的缺失初态。9mn 的中间态版本 `ef7446d9` 已通过 347540，接续两步
连续转换及多进程验证。第七轮 9mg 自 347466 运行中，先核对
[已提交清单](reports/9mg/queue.tsv)，按冻结清单续交其余任务。

04:13 CST [9mn 至 9mt](TESTING.md#successive-plane-transitions)
已通过。#359 修正 `060a58a9` 后的 347665、347668 和 #360 的
347698、347700 均覆盖 144 次导入。新求解器 `25196f3f76b382c68606c393afef0771df25087c`，
重放驱动 `5d388938da9532f3daa68803c8b6fb76ba1589b2`。从
[9mt/audit](reports/9mt/audit/queue.tsv) 恢复，使用 9mp/reference
原始压缩包。下一步做多进程变速与追加。9mg 的 347695 已复核
173 项、311 张表，含 1 项预期非零。按本节 9mg 清单查实时状态再续交。

04:24 CST [9mu 至 9mx](TESTING.md#distributed-conversions-and-branch-additions)
归档。求解器 `25196f3f`，用 `d6e0a253` 的 347759、347762 验证
#361 校准，用 `186495d5` 的 347770、347772 验证两种追加。
9my `e8587376` 的 347791 已通过 29 项定向测试，接续检查
[9my/ci](reports/9my/ci/queue.tsv) 和 9mz 两种顺序。9mg 第四次
复核 347749 已通过。保留 9mu 和 9mv 原始间距偏差。

04:43 CST [同位点续跑与载体复核](TESTING.md#repeated-catalyst-sites-and-unequal-rates)
已归档。最新求解器 `d2ab6ba962e3393f74c69d790e062623077eb847`。
347916、347932、347933 通过。#362、#363、#364、#365、#366、#368
已有通过对照。#369 仍保留原版 12 条不同轨迹。347940 与 347942
用 `f746c35c` 分开报告。#367 的 347958 归档位于
[9nf/audit](reports/9nf/audit/changes.tsv)。9mg 七次分批复核已到
347960。不要覆盖 9mg 的两张前缀表，等全部完成后按变化结果进行
完整复核和独立 Git 重放。下一步检查同位点分区传递和第三次激活。

12 月 25 日 04:54 CST，[9mg](reports/9mg/README.md) 的 433 项、
348010 审查和 348011 重放已结束，不需重提。两次审查都保留 #367 的
两张表和 #370 的一项计数变化。执行 `python3 -B rust/tools/round_priorities.py 9mg --check`
核实 #371 修正后的 106 条记录。统计保留 #208。下一轮仅更新已解释的
两个 9nf 基准和实际测试计数。[9nh、9ni 命令](TESTING.md#consecutive-edits-across-two-cuts)
复核 347992、347993、348009。下一步按 #101 预登记连续转换分布，
同步跟进 I04、R07、M09、R01、R11。继续使用 `rust-rewrite`，
保留 #98 和 #102 的延期安排。

12 月 25 日 05:24 CST，求解器 `ae2e2cc3868f26cd7d445c9d4accfda6e2cdfe54`，
诊断脚本 `3f2a2c426ded479747699a9a62fe236092964dbf`。
[9nj 至 9ns](STATUS.md#9nj-至-9no-同位点连续转换的-p11-对照) 均已终结。
复跑用[清单命令](TESTING.md#conversion-and-attachment)，检查 9ns 两张计数表和
两张间距表。保留 #372–#379 的原始判断。下一步验证转换后在同一位点释放、
独立变速和重分区。第八轮加入 9nj 及 9nl 的同一组区间和 9nr 修正后结果，
用最新测试计数。保留 9mg 的独立审查与所有预期非零退出。

05:38 CST，[9nt 至 9nw](STATUS.md#9nt-至-9nw-转换后释放及已结合复合体迁移)
的独立 PBS 作业均已终结。求解器 `0805511eb95bc31d41b88f6f175cbe661ca62881`。
[重放说明](TESTING.md#regional-anchor-release) 覆盖 #380–#382 和先结合后迁移。
用 348056 和 348059 的原始同版清单加入下一轮 P9/P10 对照。

05:39 CST，[9oa 第八轮](reports/9oa/protocol.md) 已就绪。候选版本
`8478e0bc92ed63c8eeab7893687a41dbd0fb3c45`，计划 `39364edc1bda99af45773449d05c63c339927dc0`。
348064 预检通过，348065 重放 9mg 的原判定。先查 `qstat -u fengs`、
[主队列](reports/9oa/queue.tsv)、[中断](reports/9oa/attempts/queue.tsv)和
[审查](reports/9oa/reviews/queue.tsv)。运行
`python3 -B rust/tools/round_review.py 9oa --check` 和
`python3 -B rust/tools/round_review.py 9oa --ledger --partial`。
按计划中缺少的测试名续交，保留已完成结果和原始归档。仅在上游完成后
代入依赖。每次提交按五队列实时负载择空。完整比较和归档重放都经 PBS。

05:56 CST，9oa 在 `50a840d6` 记录 73 项有效提交和两次 #383 中断。
[重跑](reports/9oa/driver_corrections.tsv) 348155 已与原表一致，
348156 复核通过。继续读取当前主队列和回执。切勿重提已有作业。
`06c6a677` 的[隔室追加](STATUS.md#9nx-至-9oc-隔室追加)在独立作业
348070–348072、348085、348103、348117、348129 通过。下一项检验追加后的
同侧成键和释放，随后继续 I04、R07、P01 和 P02。保留 #335。

06:08 CST，9oa 在 `fe68621f` 记录 149 项提交。348241 的 140 个结果
无新差异。继续按最新回执提交尚未执行的项目。另见
[9oe 至 9oh](STATUS.md#9oe-至-9oh-新常驻粒子的结合与解离)，
#384 已用 348186 重验，#385 在 `f80e0e5e` 使用 348222、348224、
348226 通过。P02 接续 9lm，`d5d933da` 的分区随机平移由
[348253 和 348254](reports/9oi/ci/queue.tsv) 验证，后续复核实际 C++
与 Rust 交替推进和改变归属。保留原版进程文件的单独范围。

06:18 CST，9oi 至 9ok 的 [P02 证据](STATUS.md#9oi-至-9ok-跨语言随机平移)
已记录。9oa 第四次审查输入为 `2f2cc6c4`。显式膜初始状态开发在
`f82fa876`，348332 的 39 项通过，348334、348336 跟进串行与功能结果。
继续按原版、串行导入和返回、跨线程和分区重启的顺序核实初始 P 与 Q。

06:26 CST，9oa 第五次审查输入 `db0f48a2` 通过。显式膜混合初态
[9ol 与 9om](STATUS.md#9ol-至-9om-显式膜混合初态) 已通过，驱动 `aee8ac5f`。
执行 `python3 -B rust/reports/9om/check.py | diff -u rust/reports/9om/summary.tsv -`。
用 `qstat -xf 348367.bcm11 348376.bcm11 348378.bcm11` 核对 9on、9oo，
按 [9on](reports/9on/protocol.md) 与 [9oo](reports/9oo/protocol.md) 逐项收表。
第八轮仅使用已固定的版本。新增混合初态留给下一轮。

06:31 CST，9on 和 9oo 已完成。[并行续跑](STATUS.md#9on-至-9oo-显式膜初态并行续跑)
对应 `f82fa876`，第八轮第六次审查输入 `18f0a9c1`。
新实现 `b67fa0f2` 允许首个声明状态为中间或末端产物。
348412 通过 41 项。核对 348414、348416 的完整结果，
348419、348421 的六种声明顺序按 [9oq](reports/9oq/protocol.md)
先分别核对，再按状态名比较。保持第八轮固定版本。

06:38 CST，9op、9oq 的[六种声明顺序](STATUS.md#9op-至-9oq-初始状态和产物的声明顺序)
已保存。运行 `python3 -B rust/reports/9oq/check.py | diff -u rust/reports/9oq/summary.tsv -`。
第八轮第七次审查在 `35863b24`，继续核对实时队列和未提交项。
P02 分区刚体自由运动为 `2f4567e4`，检查 348464、348466、
[348479](reports/9os/queue.tsv) 和 [9os 约定](reports/9os/protocol.md)。
保留只平移的 9oj、9ok 原始对照。

06:47 CST，9or 至 9ot 的[旋转](STATUS.md#9or-至-9ot-刚体旋转与跨语言续跑)
和 9oa 在 `c1d0d159` 的第八次审查已完成。
[348523](reports/9ou/clock.tsv) 在原始时间和加速对照下保存 24 份单进程文件。
#386 为源代码中的主循环时钟问题，#388 原版没有续跑样本，保留这两项。
#387 已移除独立粒子不适用的选项，接续 348549 的 [22 个切点](reports/9ov/protocol.md)。
从 Git 回放时使用 `86b61ecb` 和 9ou 存档，保持 9ou 原表。

06:58 CST，第八轮 [9oa](reports/9oa/README.md) 已结束，完整审查
输入 `a9e99043`、重放输入 `d415bd46`。按[复核命令](reports/9oa/README.md#reproduction)
恢复，348612 和 348613 均应仅报 `9lt_plane_multi` 变化。保留 #383
的两次中断。下轮读取 [9ow](reports/9ow/after.tsv) 的 #359 新表，
沿用原始 #208 记录。9nx 起的工作在第八轮固定版本之后。

07:04 CST，`2f4567e4` 的 [9ov](reports/9ov/README.md)、
[9ox](reports/9ox/README.md) 和 [9oy](reports/9oy/README.md)
均已结束，脚本版本分别为 `86b61ecb`、`7f820541`、`e0dcee08`。
执行各报告的 `check.py` 校验摘要。重跑从 9ou 压缩包开始，无需
重复 #388 的原版返回。保留 #389 原版两次试验与单次对照。
后续用相同 22 个起点校验新分区轨迹与跨进程数续跑。

07:13 CST，[9oz](reports/9oz/README.md) 和 [9pc](reports/9pc/README.md)
在 `de7a4dcc` 通过。按 9pc 的命令使用驱动 `b913a9f7` 核验或重跑，
跳过 #390 的 348619。`--import-native`、`--import-cpp` 与
`--distributed` 组合时必须给新种子，已有清单只需 `-r`。下轮空间
计数为 56。继续 [9pd](reports/9pd/protocol.md) 的显式平面汇合路径。

07:18 CST，`0e3a7106` 的 [9pd](reports/9pd/README.md) 和
[9pe](reports/9pe/README.md) 完成。后续查看 `00084ed8` 的
[9pf](reports/9pf/protocol.md) 348628 和 [9pg](reports/9pg/protocol.md)
348629、348630。下轮保留 9pe 两张主表和两张逐步表。
当前重叠测试计数为串行 889、功能 777、平面 45、分区 56。

07:23 CST，9pf 和 9pg 已完成。分别执行
`python3 -B rust/reports/9pf/check.py` 和 `python3 -B rust/reports/9pg/check.py`
对照各自 `summary.tsv`，保留 `PLANE_JOIN=1`。新分区起点实现
`6b417b2c` 见 [9ph](reports/9ph/protocol.md)。[9pi](reports/9pi/README.md)
348635 只留下第一组输入和表头，#391 的驱动修正为 `43a57ac2`，
在 348636 重跑同一协议。

12 月 25 日 07:32 CST，[9ph 至 9pk](reports/9pk/README.md) 通过 348631–348633、348637。求解器 `6b417b2c8bb021a86810215e0fe6122115548529`，驱动 `a53cf32b1b958ac896d55651b367152841f05f16`。运行 `python3 -B rust/reports/9pk/check.py | diff -u rust/reports/9pk/summary.tsv -` 复核。保留 #391、#392 的驱动失败。第九轮加入 9pk 两张表，随后接续点二聚体与接触历史。

12 月 25 日 07:34 CST，9pa 的求解器和生产驱动固定为 `c8784b2ac791112439c9d98d45d93a3d12d8a158`，预检版本 `08c30fae92f7ce481b44a6d8b2ac3b96a5c8add9`。348642 通过，348643 重放 9oa 保留 #359。按 [9pa](reports/9pa/protocol.md) 及 [plan.tsv](reports/9pa/plan.tsv) 续交，先用 `python3 -B rust/tools/round_review.py 9pa --ledger --partial` 与 `qstat -u fengs` 核对已交作业。共 495 项，16 个预期非零，784 张表。

12 月 25 日 07:43 CST，[9pm](reports/9pm/README.md) 已通过 348648–348650，保留 #393。`ce616c256782437627a93f82f3d8fc2a60312e08` 正在用驱动 `adaca60a17b2ccbc6a3d0db6df49e9d80475e4e9` 运行 [9pn](reports/9pn/protocol.md) 的 348652。用 `tail -n 8 target/pbs/348652.bcm11/job.log` 查看进度。第九轮仍固定 `c8784b2a`，9pm 属于下一版。

12 月 25 日 07:45 CST，348652 的 [9pn](reports/9pn/README.md) 已通过。
运行 `python3 -B rust/reports/9pn/check.py | diff -u rust/reports/9pn/summary.tsv -` 复核。9pa 的第一个作业为 348656，按其提交台账接续。9pn 加到下一轮，继续状态转换与增减中的动态点对。

12 月 25 日 08:07 CST，`0639a885` 保存 [9pq](reports/9pq/README.md)
和 [9pr](reports/9pr/README.md) 证据。`ed665a8f44da4313f104408db85a6cefdc03a792`
处理 #396，核对 348838、348840、348842，348846 至 348848 用驱动 `9a634163` 重放 9pr，348849 用 `adaca60a` 重放 9pn。
严格重算命令见 [9pr](reports/9pr/README.md)。原版应报告 218 条，修正版要求为零。
第九轮 [9pa](reports/9pa/queue.tsv) 按原冻结版本继续，检查 [复核队列](reports/9pa/reviews/queue.tsv)
和已有终态，勿重交。348850 复核已完成的 152 项。保留 #394 并按 [9pp](reports/9pp/README.md)
为下一轮生成候选测试清单。

12 月 25 日 08:13 CST，`6501b5fdbcf87f62a450895cd7e920b57e577ef1` 已归档 #396 的 [9ps](reports/9ps/README.md)、[9pt](reports/9pt/README.md) 和 [9pu](reports/9pu/README.md)。
`python3 -B rust/reports/9pv/check.py | diff -u rust/reports/9pv/summary.tsv -` 重算 348892 归档。348899 已完成 9pa 第五次部分复核。继续检查 9pa，另按 I04、R07 推进显式膜状态循环。

12 月 25 日 08:23 CST，`38b0d8aa5d751d37ea0938037992a4d51d69765d`
通过 [9pw](reports/9pw/README.md) 至 [9pz](reports/9pz/README.md)。
驱动 `3d273c98` 和 `6ee87aa5`，归档重算见 [TESTING](TESTING.md#explicit-plane-cycles)。
348989 为 9pa 第七次复核，仅 #394 与原计划不同。继续按 9pa 清单查缺，再为新候选准备测试清单。I04 和 R07 继续处理同一起点经不同路径到达同一终态的计数和接触。

12 月 25 日 08:43 CST，[9qb 至 9qf](STATUS.md#9qb-至-9qf-同一起点的直接和间接转换) 已验证到 `7f318bd48ab68f2284afa925229b83dbf8b57d1e`。
执行 `python3 -B rust/reports/9qf/check.py | diff -u rust/reports/9qf/summary.tsv -` 核对。用 `qstat -u fengs` 和 `tail -n 6 target/pbs/349136.bcm11/job.log` 检查 9qg 的 349136、349137 及 9qh 的 349138，驱动 `03556dd55f833eda3ad060d34e6e9c2e4740fea9`。9pa 的 349139 检查前 400 个完结作业。用 `python3 -B rust/tools/round_review.py 9pa --ledger --partial` 重读清单，保留 349072 的记录和 349085 的替代。

08:45 CST，9qg 的两项作业已结束，`python3 -B rust/reports/9qg/check.py | diff -u rust/reports/9qg/summary.tsv -` 通过。继续核对 349138 的 72 个起点。

12 月 25 日 09:05 CST，9pa 已结束，完整回归版 `c8784b2ac791112439c9d98d45d93a3d12d8a158`，重放输入 `5e3d31922cae18876d7c8485b7d4d9940bffdc62`。执行 `python3 -B rust/tools/round_priorities.py 9pa --check` 和 `python3 -B rust/tools/round_review.py 9pa --ledger`。按[复核说明](reports/9pa/README.md)在 PBS 重放预期退出 1，仅 #394。不要补写前七次分段复核的调度时长，后续每批同步保存 `reviews/receipts.tsv`。下一轮先取冻结版本串行测试清单。
[9qh 至 9qj](STATUS.md#9qh-至-9qj-双路径确定性与统计验证) 已完成。最新测试求解器 `5ab12e5bc721076d1a6bb86850c400c03e7adffd`，9qm 驱动 `87407c838215e8cd19d763408ac8b262d4489fbb`，9qn 复核 `8eb74cd4680bc39dac8eb11906b68ef58b1c997b`。用 `python3 -B rust/reports/9qm/check.py | diff -u rust/reports/9qm/summary.tsv -` 及[差异重放](reports/9qn/README.md)核对。接续真实原版显式膜、增减粒子和隔室存档的分区导入测试。

### 12 月 25 日 09:21 CST

[9qo](reports/9qo/README.md) 至 [9qr](reports/9qr/README.md) 已归档。提交 `bddea2cbaa8879056c9e34d4db8da0911fb84499` 修正 #399，驱动 `3ecf92ed2b99c3a3799914d356317edd1bb7302b` 的 349266 成功。原始失败与复测分别见 `rust/reports/9qq/receipts.tsv` 和 `rust/reports/9qq/retest/receipts.tsv`。用 `python3 -B rust/reports/9qr/check.py | diff -u rust/reports/9qr/summary.tsv -` 核对，9qp 同理。接续刚体增减及隔室起点，再按同版计划执行下一轮。

### 12 月 25 日 09:27 CST

[349278](reports/9qs/README.md) 和 [349279](reports/9qt/README.md) 都通过，保留 349275 及 #400。`for s in 9qs 9qt; do python3 -B rust/reports/$s/check.py | diff -u rust/reports/$s/summary.tsv -; done`。新一轮候选 `7819e46c3574645f3af935060864472a6c8aa0a5` 已提交清单作业 349280、349281，见 `rust/reports/9qa/inventory/`。

### 12 月 25 日 09:31 CST

[9qa](reports/9qa/protocol.md) 预检提交 `8839838aa42d1fe923e4b419e7d5765d481ebabd`，候选 `7819e46c3574645f3af935060864472a6c8aa0a5`。349282 成功，349283 复现 9pa 原有的 #394。`python3 -B rust/tools/round_review.py 9qa --check`，再执行 `python3 -B rust/tools/round_review.py 9qa --ledger --partial`。按 `rust/reports/9qa/plan.tsv` 和 `queue.tsv` 差集继续，先查 `qstat -u fengs`。每批更新生产与复核的凭据，保留旧尝试。目标在 09:44 至 10:44 CST 之间开始。

12 月 25 日 09:42 CST，9qu 的求解器为 `fb7202e1f786ad436d5b5877c1b5225c9eca277d`，
9qv 驱动为 `d99eb5b8a56a1a7342a5d6da05959b8232186d2d`。349285–349289 已结束，
运行 `python3 -B rust/reports/9qv/check.py | diff -u rust/reports/9qv/summary.tsv -`。
接续 349291 的接触状态文本存档，另按 [9qa](reports/9qa/protocol.md)
固定版本回归，9qu 之后的修改留给下一轮。

12 月 25 日 10:02 CST，9qx 为 `af816b35f430dcfda50fc3203a0f28ded2f001aa`。
9qy 和 9qz 的 `check.py` 分别与同目录 `summary.tsv` 比较，保留 349360 的退出 1。
下一步为历史速率与混合接触记录。9qa 求解器仍为 `7819e46c3574645f3af935060864472a6c8aa0a5`，
349297、349324 的原始失败及 349357、349358 的驱动见 `driver_corrections.tsv`。
先读 `qstat -u fengs` 和 `rust/reports/9qa/{queue,receipts}.tsv`，
用 `python3 -B rust/tools/round_review.py 9qa --ledger --partial` 对照清单。
#246、#247 重跑清单见 `attempts/`，选定 capybara 单节点后，记录择空节点到 `scheduling/hosts.tsv`。

12 月 25 日 10:20 CST，最新求解器 `f001776cb83d168f297e482c5a096628725c0db6`。
[9rb 至 9re](STATUS.md#9rb-至-9re-接触变速与-9qa-第五次复核) 验证通过并保留 #402。
9qa 仍固定 `7819e46c3574645f3af935060864472a6c8aa0a5`，第五次复核 349471 到 122 项。
用 `python3 -B rust/tools/round_review.py 9qa --ledger --partial` 核对最近配套的回执和清单，运行中先刷新两者。
#403 的 349454、349463 无作业目录，原始字段见 `rust/reports/9qa/attempts/*.pbs.txt`。继续核对通信差异、变速跨步和混用声明。

12 月 25 日 10:55 CST。已完成 [9rd 及 9rf 至 9rl](STATUS.md#9rd-及-9rf-至-9rl-变速混合声明和同版证据)。
`13c615e0fef8ec823041b3e134b0d48c033e1572` 的 349898、349908、349916 已通过。
最新求解器 `a6551356336c44fb49fcc049649e68b1140c5edb` 处理 [#406](https://github.com/LifeWorks/GROOVE/issues/406)。
读取 `rust/reports/9rm/queue.tsv` 及相应 PBS 回执后继续回传对照。
9qa 运行到第九次复核 350071。用 `python3 -B rust/reports/9rj/check.py | diff -u rust/reports/9rj/summary.tsv -` 验证挂起作业和第一批替代编号。#246 使用 `attempts` 中的主日志和子进程日志，禁止把未经最终核验的部分输出作通过处理。按当前队列和可用节点选择，暂避 n097、n099。

12 月 25 日 11:04 CST，混合回读求解器 `a6551356336c44fb49fcc049649e68b1140c5edb`，
驱动 `558550a9653557720e404c4c1d3f2c532274290e`，证据 `58106c49`。
参见 [9rm](reports/9rm/README.md)、[9rn](reports/9rn/README.md) 和
[复核命令](TESTING.md#mixed-reader-round-trips)。仍须保留 #402 的六个严格拒读。
[9qa](reports/9qa/protocol.md) 固定 `7819e46c`，第 11 次复核用 `176ed479`，
作业 350614。执行 `qstat -u fengs` 和 `python3 -B rust/tools/round_review.py 9qa --ledger --partial`，
从最新 `queue.tsv` 和 `receipts.tsv` 核对余项，续用原命令与资源。#246 启动器中断另存
`attempts/`。350406 是独立的本地目录对照，不能替换 9qa。

12 月 25 日 11:25 CST，[9ro 至 9rt](STATUS.md#9ro-至-9rt-进程启动检查点差异和混合自由转换)
已存档至 `917e2bd1`。最新求解器 `c0ff7d2fb3a403e6d57d36052f2bcc64b341ac71`，
回传驱动 `f426939b7f202404be1b8614727ccb987f5b3f08`。按 [重放命令](TESTING.md#free-and-contact-point-ordering)
复核 #409、#410、#402。当前 9qa 固定版本未变，第 15 次部分复核 351524 的清单为 `63ae49a0`。
用 `python3 -B rust/tools/round_review.py 9qa --ledger --partial` 检查现存清单。先核对
[9ru](reports/9ru/protocol.md) 的 351461，再按 9rp 追踪其他变化。下一轮同版须包含 9qu 至 9rt
的新对照，重新固定选择数和 #401 的两份通信基线。

12 月 25 日 11:50 CST，最新验证的求解器为 `c51f70f95b48162418ddf5a3e7ea8b58c4ea4611`，
[9sa](reports/9sa/README.md) 的驱动为 `c5680fd8`，证据 `4df9ba26`。
第十轮仍固定 `7819e46c`。核对 `qstat -u fengs` 和
`tail rust/reports/9qa/queue.tsv`，不要重复提交在途作业。
阶段复核 352492 下的 `tables.tsv` 和 `comparison.tsv` 已用于
[9rz](reports/9rz/README.md) 及 [9sb](reports/9sb/protocol.md)。
最新进度见 [STATUS](STATUS.md)。完成全量复核和 Git 重放后，核对 9sb
的 34 个新摘要，下一轮另固定新版本。I05 接着检查混合反应变速和分区续跑。

12 月 25 日 12:18 CST，`a434f77b2f7a84b6526cc4157a971f51eb4874db` 已通过 [9sf](reports/9sf/README.md)。
[9qa](reports/9qa/README.md) 已完成，归档 `13c4df0b`，重放 353702。
[9ra](reports/9ra/protocol.md) 在 `fb8cc61cd59f6414a753d693b56b6892c4dbd545` 上运行，
方案 `2a0a4818a58663ad57cce9f1f386b0760b203fc6`，请保留后续补丁。
先执行 `qstat -u fengs`、`python3 -B rust/tools/round_review.py 9ra --check`。
按 [9ra 提交清单](reports/9ra/queue.tsv) 更新生产和 reviews 两份回执，
再执行 `python3 -B rust/tools/round_review.py 9ra --ledger --partial`。
仅提交计划中缺失且依赖全部成功的测试，候选版本来自 config.json。
保留初始 21 个预期非零和先前的 34 张变更，不移动默认分支。
下一步完成 9ra 对照并接续点反应的分区转移统计。

12 月 25 日 12:39 CST，最新求解器为 `b51bae399af09741c9c5c4ef064bc776eff86683`。
[9sg](reports/9sg/README.md) 与 [9sh](reports/9sh/README.md) 已保存。
执行 `python3 -B rust/reports/9sh/check.py` 重放平面存档。
查看 `qstat -u fengs` 和 `cat rust/reports/{9si,9sj}/queue.tsv`，核对
354713、354715、354717 以及 `bcc455dc` 的两项 rank_mixed 重测。
先从 `target/pbs/<job>.bcm11/job.log` 核对退出状态，再汇总两个几何表。
9ra 继续固定原求解器及驱动。按 `python3 -B rust/tools/round_review.py 9ra --ledger --partial`
核验记录，保留 #415 的生产失败，等 529 项全部结束后做严格复核和 Git 重放。
补同型二聚体、同一步多次反应、模板追加及动态粒子出生测试。

### 12 月 25 日 13:00　9sn 和 9sp

回归解算器 `31d8bb8200e509cb2358fa64d3ee66d922b4bdc9`。
9sn 十份终态成功，9sp 355568、355576 使用探针 `005277d8`，结果
提交 `645774c6`。运行 `python3 -B rust/reports/9sn/check.py` 和
`python3 -B rust/reports/9sp/check.py`，原始 PBS 参数在各自
`queue.tsv`。保留 9si 至 9sm 和 9so 对照，涉及 #416–#420。
继续从 `rust/reports/9ra/queue.tsv` 对账，分段审阅 355722 的输入为
`af1304b3`。下一版增加 9sn 的 box、sphere、AR、R 和 9sp 的 fixed、
child；9ra 的 #415 严格结果单列。继续 I04、R07 的未标记共享计数。

### 12 月 25 日 13:17　共享计数恢复和新对照

解算器 `39a71a6460f9342e3e03c3cb5aa1941bd0661915`，证据 `c785ad50`。
运行 `python3 -B rust/reports/9sr/check.py | diff -u rust/reports/9sr/summary.tsv -`
和 `python3 -B rust/reports/9ss/check.py`。保留 355880 失败及 #421。
旧版存档的独立计数只用于有同一步对照的样本。
9ra 以 `rust/reports/9ra/queue.tsv` 为准，审阅输入提交 `06f1ee31`。
按 9st 和 9su 的 `queue.tsv`、`protocol.md` 收取原版存档。
检查 `tail -n 8 target/pbs/356333.bcm11/job.log`、356360 和 356367；
保留十秒结果并核对较长时限的同输入。

### 12 月 25 日 13:46　平面点转换和变速

`rust-rewrite` 上修复 #423 和 #425，证据 `ede21922`、`fe5c61fd`。
按下面的命令核对汇总和 PBS 状态。9st 和 9su 已归档。
9tc 的 357207、357210、357212 各核对四个种子。
9td 的解算器 `d961a139` 和驱动 `48b4d3b4` 核对单向接触变速。
按 `queue.tsv` 中的版本和环境变量复跑。保留 9tb 严格退出值 1。
9ra 解算器仍为 `fb8cc61c`，第十七批输入为 `7562b2e8`。
继续收集终态和独立回放，再冻结新版本。保留 #415 原结果。

```sh
python3 -B rust/reports/9sw/check.py | diff -u rust/reports/9sw/summary.tsv -
python3 -B rust/reports/9sx/check.py
python3 -B rust/reports/9tb/verify.py
qstat -u fengs
for suite in 9tc 9td; do
  tail -n +2 rust/reports/$suite/queue.tsv | cut -f1 | while read -r job; do
    tail -n 3 target/pbs/$job.bcm11/job.log
  done
done
```

### 12 月 25 日 14:15　同版复核、追加与变速

保留 `rust-rewrite` 的 `cea171a` 及已有独立文件。9ra 复核提交
`04a9ff4a`、Git 回放输入 `d3d63bbb`、结果 `fc1727a9`，9tf、9tg、
9tj 的证据在 `bbb2d224`，9tk、9tm 在 `b64e67f1`。
[9ta](reports/9ta/protocol.md) 方案 `af5fc241689b9df19593bee7b9d9d4af702b9ad2`，
解算器与生产驱动 `22a1bed58ace805c205d9b6ddaf94f7d0d4adeb7`。
按 `rust/reports/9ta/plan.tsv` 对照 `queue.tsv` 和 `receipts.tsv`，
只补尚未提交或有独立中断记录的作业。队列按五个队列实时负载选择。
保留 #415、#426–#431 的失败证据。#208、#222、#101 尚未完成。
9tm 的新验证驱动晚于本轮候选，纳入下一轮。继续检查 9tn 的 P11
首步等待。按下列命令从仓库根目录核对。

```sh
git branch --show-current
git log -1 --oneline
git status --short -- rust
qstat -u fengs
python3 -B rust/tools/round_priorities.py 9ra --check
python3 -B rust/tools/round_review.py 9ta --check
python3 -B rust/tools/round_review.py 9ta --ledger --partial
python3 -B rust/reports/9td/verify.py
python3 -B rust/reports/9tf/verify.py
python3 -B rust/reports/9tm/verify.py
tail -n 8 rust/reports/9ta/queue.tsv
```

12 月 25 日 14:39 CST，9ta 正在按 `22a1bed5` 和 `af5fc241`
分批运行。按 [清单](reports/9ta/queue.tsv) 对照
[回执](reports/9ta/receipts.tsv) 和 [复核](reports/9ta/reviews/queue.tsv)，
继续未提交项。新开发从 `f7390bfe` 的 [9ts](reports/9ts/README.md) 接续。
见 [9tr](reports/9tr/README.md) 和 [测试说明](TESTING.md#entry-probes-and-planar-returns)。
下一版保留 9tm、9tq、9tr。`adb4e889` 新增点成键分类，`2abb4b84`
修订 #433 的验证，检查 9tt 和 9tt/fixed 后再纳入综合回归。

12 月 25 日 14:53 CST，见 [9tt](reports/9tt/README.md)、
[9tw](reports/9tw/README.md) 和 [9tx](reports/9tx/README.md)。
`5cc82393` 的三类成键分区输出在 359662 上完成。下一轮保留
`9tx/segments.tsv`。对照 [9tu](reports/9tu/protocol.md) 的
`status.tsv` 和 [9tv](reports/9tv/protocol.md) 的 `cuts.tsv`。
`71b57887` 在 9ty 试验首次加入平面点，继续按 9ta 清单核对回执。

12 月 25 日 15:02 CST，`71b5788788f8003276492e3529aa1e24d1b7c812`
通过 359726、359739、359745 和 `f59763b5` 驱动的 359991。见
[9tv 校验](reports/9tv/README.md) 和 [重放命令](TESTING.md#combined-dimer-classes-and-membrane-additions)。
9ta 第七次阶段复核 360038 的输入为 `f7e6aac0`，共 249 项已完成。
读取 `rust/reports/9ta/{queue,receipts}.tsv` 和 `qstat -u fengs`
确认增量。359854、359855、359857 均已退出 0，保留 #246 中断记录。
继续同版回归和接触切换、解离联动的组合检验。下次冻结需纳入
9tm、9tq、9tr、9tv、9tx 和 9tz。

12 月 25 日 15:18 CST，`e3c3b9493bd799289412573ca7ca04bd707dd0b1`
已通过 360258、360262，另见 [9ub 至 9uf](TESTING.md#contact-release-and-dimer-returns)。
保留 9ue 的 3 个严格非零和 6 个截点拒读。360468 用 `e44cd983` 审核
9ta 的前 333 个完成作业，继续读取 9ta 实际计划和队列。
下一次冻结除上一条所列测试外，加入 9ub 快速解离、9ue 的三组九张表及
9uf 的三组原版返回表。接续多次变速和分区执行。保留 #101、#208、#222、
#434 至 #436 的记录。

### 12 月 25 日 15:37 CST

保留 `e3c3b949` 的 360664、360665、360670、360714、360764、
360766、360772 以及 `c558c653` 的 360862、360864、360968、361032。
在根目录按 [TESTING](TESTING.md#resident-passages-and-independent-rate-edits)
核对 9ug–9ul。查看 `tail -10 target/pbs/361148.bcm11/job.log` 和
`cat rust/reports/9um/queue.tsv`。以 9ul 的单进程唯一段为基准区分重复。
继续按 `python3 -B rust/tools/round_review.py 9ta --ledger --partial`
核对新提交及待提交项目，保留 361134 和既有尝试。

### 12 月 25 日 15:56 CST

[9ta](reports/9ta/README.md) 已封存，勿再提交其中的生产任务。
求解器 `22a1bed5`，完整核对 `edc2fb6a`，独立重放 `f9f3ae9c`。
复核与重放均返回 1，三张表的独立验证见 361721、361730。下一轮
引用 `rust/reports/9us/{sphere,population_box,population_sphere}.tsv`，
保留旧判定和 #437。在根目录执行

```sh
git log -1 --format=%H
python3 -B rust/tools/round_review.py 9ta --ledger
python3 -B rust/tools/round_priorities.py 9ta --check
python3 -B rust/tools/feature_matrix.py --check
for s in 9um 9up 9ur; do
    python3 -B rust/reports/$s/check.py | diff -u rust/reports/$s/summary.tsv -
done
cmp rust/reports/9us/changes.tsv rust/reports/9ut/changes.tsv
```

最新功能 `526c30a6`，361278、361283、361395、361426、361545 通过。
361487 原版归档在 9uq。继续无隔室同侧反应追加、P0–P11、#101、
#208、#222，#98 和 #102 留到重写后。

### 12 月 25 日 16:08 CST

`366f9aad` 通过 361833、361836。361887、361892、361917、361927、
361971、361975、361961、361973 已归档。执行
`python3 -B rust/reports/9uy/check.py | diff -u rust/reports/9uy/summary.tsv -`。
9ua 的求解器和驱动同为 `0bc23b82beb0c0b3503b929dc3890e03498441cf`。
先核对 `cat rust/reports/9ua/reviews/queue.tsv`、`qstat -u fengs`、
`python3 -B rust/tools/round_review.py 9ua --ledger --partial`。
仅按 [9ua 方案](reports/9ua/protocol.md) 中未提交行续排。保留之前
9ta 的三个变化判定，准备任务应返回 0，重放 9ta 应返回 1。

12 月 25 日 16:22 CST，9ua 首个作业 362312。综合回归继续固定在
`0bc23b82`，已提交部分见 [作业表](reports/9ua/queue.tsv)。
另行开发到 `5693d2cb8778690f0958c79ca15db99661cfdf26`，验证记录 `693eed7d`。
用 `python3 -B rust/reports/9ve/check.py | diff -u rust/reports/9ve/summary.tsv -`
复核修正 #438、#439 后的证据。下一步处理单点粒子的追加反应，
继续按作业清单检查 9ua 未完成项，勿混用两个版本。

12 月 25 日 16:39 CST，单点追加验证版本 `c329a30b9bc379b8e75625a79b776f3a715fe227`。
证据 `9c71d82b` 用 `python3 -B rust/reports/9vi/check.py | diff -u rust/reports/9vi/summary.tsv -`
复核。9ua 的第三次中间复核 362871 通过，原始版本不变。R01 新增结合在
`4f27666d`，从 `cat rust/reports/9vj/queue.tsv` 核对 362982 和 362993。

16:55 CST，最新功能 `190f42c4b132d5bdc1f43e08b8cb2fe92baebedd`。
见 [9vj 至 9vo](STATUS.md#9vj-至-9vo-轴向激活与混合返回)。
执行 `python3 -B rust/reports/9vo/check.py`，或按 [测试说明](TESTING.md#axial-activation-and-single-step-return)
由 `aa961060` 重放六例。保留 #441 至 #444 的首次及复验结果。
9ua 继续按 `rust/reports/9ua/plan.tsv` 核对已提交及未提交清单，
先查当前回执与 `qstat -u fengs`。保留独立 PBS 路径修改，
建好 `target/pbs-logs/` 并在 qsub 显式传 `-o target/pbs-logs/`。
后续继续 I04、R07、多伙伴与追加，保持全量回归独立锁版。

17:22 CST，最新功能 `5137d8e6e6cf8c5b39b814d1a8773278997cd506`。
执行 `python3 -B rust/reports/9vv/check.py` 核对
[9vp 至 9vx](STATUS.md#9vp-至-9vx-多催化剂自由恢复及文本续跑)，
另读 [9vw](reports/9vw/README.md) 及 [9vx](reports/9vx/README.md)。
#448 已修复，原版 #449 仍差四帧。#451 至 #453 为独立选择和诊断记录，
364304 退出 1，部分结果不能当作原版。9ua 按最新队列和回执继续，
先核对 364179 后的新增项。下一步为 I05、P01 中间阶段 PC1 写入者的识别。
保留独立 PBS 目录调整，原版结果、诊断结果和后续锁版各自存放。

### 12 月 25 日 17:33 CST

#447 对应 `b108030a`，从仓库根目录运行
`python3 -B rust/reports/9vz/check.py` 核对两种几何。
9ua 已登记的第十一批见 `913cea55`，继续从
`rust/reports/9ua/queue.tsv` 和 `receipts.tsv` 核对余项。
`492160ad` 在 9wb、9wc、9wd 检验同一步自由恢复与再接触，
查各自的 `queue.tsv` 和 `target/pbs/<作业号>.bcm11/job.log`。
保留 `rust-rewrite` 及独立 PBS 改动。

## 维护前记录

**2026-12-22 的维护暂停已结束。** 重写目标、P0–P11 和
[#101](https://github.com/LifeWorks/GROOVE/issues/101) 均保留。
07:00 CST 核对时，本次重写没有运行或排队的 PBS 作业。
维护结束且 Kodiak 恢复服务后，由用户重新启动 Codex，再按
[交接表](#停机前交接表)与[首项工作](#维护后首项工作)接续。
分支只备份到 [GitHub 上的 rust-rewrite](https://github.com/LifeWorks/GROOVE/tree/rust-rewrite)，
未合并到默认分支。#98 和 #102 延至整个重写结束后。

适用于 GROOVE 仓库的 `rust-rewrite` 分支。时间均为美国中部时间（America/Chicago，CST）。

| 时间 | 安排 |
|---|---|
| 2026-12-22 周二 07:00 | 开始收尾，留出时间核对作业、保存结果和备份 |
| 2026-12-22 周二 08:00 | 此前完成保存，停止本次重写的开发和计算 |
| 2026-12-22 周二 09:00 | Baylor 通知的维护开始时间，集群将重启 |
| 2026-12-23 周三 17:00 | 预计维护结束，确认 Kodiak 已恢复服务后再登录 |

维护窗口为 32 小时。07:00 和 08:00 分别是指定的收尾起点和备份截止时间，对应 13:00 和 14:00 UTC。本文件只记录操作步骤，不会自动停止或恢复任务。

## 维护前回归排期

以下为 2026 年 12 月 21 日晚至 22 日早的执行计划。作业号和实际结果以 [STATUS.md](STATUS.md) 为准。维护后从最新恢复点接续，跳过已完成的步骤。

| 芝加哥时间 | 任务 |
|---|---|
| 12 月 21 日 23:00 至午夜 | 核对在跑作业，立即选定一个已提交的求解器版本，通过 PBS 启动首轮综合回归。记录完整提交号、作业号和结果目录。 |
| 12 月 22 日 00:00–03:00 | 核对首轮结果，优先修复失败项，推进剩余功能。每次修改做针对性测试，每阶段做专项回归。每隔 2–3 小时或完成主要模块后安排同版综合回归，复用同一版本已覆盖的作业。 |
| 03:00–04:00 | 更新[功能矩阵](FEATURE_MATRIX.md)，逐项核对 P0–P11 与 [#101](https://github.com/LifeWorks/GROOVE/issues/101)，记录缺口和证据。 |
| 04:00–06:00 | 04:00 冻结候选提交，停止新增功能，执行最终同版综合回归。若必须修复阻塞问题，另记新提交和复测范围。 |
| 06:00–07:00 | 汇总通过、失败和未完成项。记录实际验证版本、日志路径、未解决差异和恢复命令。 |
| 07:00–08:00 | 执行[维护前操作清单](#维护前操作清单)，核对 PBS、更新交接表、备份并核实 `rust-rewrite`，08:00 前暂停。 |

参考 [9cv 回归步骤](TESTING.md#candidate-13921dc)，使用本轮选定的提交并补充后续新增的验证。不同版本的结果分开记录。保留 #208 原始 27/28 判定和独立诊断结果。若排队或运行时间不足，记录未完成项并留待维护后继续，按时收尾。

[06:00 结果汇总](STATUS.md#0600-维护前结果汇总)列出通过、失败和未完成项。
04:00 冻结后未修改求解器。最终同版回归及独立 Git 重放已完成。
[停机前交接表](#停机前交接表)记录实际提交、证据和维护后第一项工作。

## 维护后先做这三件事

### 1. 登录 Kodiak，核对本地工作

在登录节点运行以下只读命令。若进入目录失败，先确认工作区已挂载。

```bash
cd /data/fengs/workspace/BioJazz/GROOVE
pwd
git status --short --branch
git log -5 --oneline --decorate
git rev-parse HEAD
head -n 55 rust/STATUS.md
qstat -u fengs
```

确认分支为 `rust-rewrite`。对照下方的停机交接表和 [STATUS.md](STATUS.md) 最新恢复点。若提交、分支或未提交文件与预期不同，先保留现场并核对差异，避免直接重置、清理工作区或覆盖本地改动。

9gc 的作业均有调度终态。下载分支时请保留完整历史，复核工具会读取
`8159fc9`、`8cb8205` 和其他较早的提交。若工作区确实丢失，先确认文件系统已挂载，
再从上级目录克隆到不存在的路径。保留任何现有目录。

```bash
cd /data/fengs/workspace/BioJazz
test ! -e GROOVE && git clone --single-branch --branch rust-rewrite https://github.com/LifeWorks/GROOVE.git GROOVE
```

先在仓库根目录核对本地轻量证据，使用 Python 3 且保留断言。

```bash
cd /data/fengs/workspace/BioJazz/GROOVE
git branch --show-current
git rev-parse --is-shallow-repository
git ls-remote --heads origin refs/heads/rust-rewrite
python3 -B rust/tools/feature_matrix.py --check
python3 -B rust/tools/regression_command.py --check-recorded
python3 -B rust/reports/9gc/recovery/check.py
python3 -B rust/reports/9gc/offset/release_review.py
python3 -B rust/reports/9hq/check.py
(cd rust/reports/9gc/recovery && sha256sum --quiet -c evidence.sha256)
```

预期分支为 `rust-rewrite`，浅克隆标记为 `false`。归属和脚本核对使用交接版本，
后续开发后可在独立检出中复核该版本。位移复核会先打印原判据的 `exit=1`，
然后验证 80 对记录、8 行坐标改正，自身应退出 0。
[详细步骤](TESTING.md#final-candidate-replay)也包括完整的归档重放。

### 2. 核对 PBS 作业，避免重复提交

- 调度器尚未恢复时先等待。连接失败不能说明队列为空。
- 对照交接表逐个核验任务。仍在运行或排队的作业无需重复提交。已离开队列的作业可以尝试用 `qstat -xf 作业号` 查询历史。
- 查看 `target/pbs/<作业号>.bcm11/job.log`、结果表和对应的阶段报告。核对所用提交、运行模式、末尾退出状态和实际断言。诊断脚本返回零也可能同时报告模型差异。
- 对仍缺少结果、未复跑的任务，按 [TESTING.md](TESTING.md) 或恢复点里的原命令重跑。先核对依赖作业与输入路径，使用新的输出目录，记录新旧作业号。
- 每次提交前用 `qstat -Q` 和 `pbsnodes -av` 比较获准使用的队列。比较 maggard、craven、capybara、kevlishvili、zeke 的可用节点和积压，无固定优先级。zeke 仅有的可用节点之前两次无法启动作业，再用前先核对。完整构建、MPI、批量验证和性能测试都通过 PBS 运行。

本轮无需重新提交 272 项比较。可以直接从 [9gc 原始归档](reports/9gc/raw.zip)
查阅单份作业日志和结果表。下例同时读取 9ga 的一次超时。

```bash
python3 -B rust/reports/9ga/pack.py 9gc --show domain_planes intervals.tsv
python3 -B rust/reports/9ga/pack.py 9gc --show 319003 job.log | tail -n 12
python3 -B rust/reports/9ga/pack.py 9ga --show 318452 job.log | tail -n 12
```

318452 的旧日志末行是 `exit=0`，实际只返回 27 行，[调度器判为 −29](reports/9ga/receipts.tsv)。
318379 的同类问题见 #228，318478 见 #245。[三份原始超时通知](reports/9gc/recovery/scheduler/notices.tsv)均已单独存档。

若维护后仅剩 Git，[319317 的恢复演练](reports/9gc/recovery/README.md)验证了
[三轮和各专项的 PBS 重放](TESTING.md#maintenance-checkout-rehearsal)，
另有[只复核最终轮的命令](TESTING.md#final-candidate-replay)。
原始 PBS 目录丢失时可按[历史输入说明](reports/9gt/README.md)重建指定计算所需的程序和存档。
318956 核对 17 个历史作业的证据，318957 由 9gb 归档恢复 64 张基线表。
已有证据可复核，开展全新的模拟仍需匹配的模型和存档。

### 3. 恢复 Codex 工作

在仓库根目录恢复原 Codex 会话，或新开会话并粘贴下面的指令。先确认没有其他会话在推进同一分支。

```text
/goal 继续完成 GROOVE 仓库的 Rust 重写。Kodiak 维护已经结束。

请先读 rust/MAINTENANCE_RECOVERY.md、rust/STATUS.md 最新恢复点、
rust/PLAN.md、rust/FEATURE_MATRIX.md 和相关的 rust/TESTING.md 章节。
核对 Git 分支、提交、未提交改动、PBS 作业和已有测试证据。
保留现有工作，确认中断任务，避免重复提交或覆盖结果。
读 #101 和 9gc 归档。从本指南的维护后首项工作接续 #222，等待 PBS 时推进 I04、R07。
继续 P0–P11、#101 和全仓库所有未完成项。验证聚焦功能、兼容性、数值、性能与重启。
按计划更新测试、文档和恢复记录，发现新 bug 时逐项创建 GitHub Issue。
所有重计算通过 PBS 提交，在 maggard、craven、capybara、kevlishvili、zeke 中按资源和积压择空提交。
只在 rust-rewrite 上工作，保留默认分支和独立工作，不合并。
#98 和 #102 留到整个 Rust 重写完成后再评估。保留现有默认程序。
每个阶段完成后自动进入下一阶段，只有必须由我决定的问题才暂停。
```

## 停机前交接表

**2026-12-22 07:00 CST 开始收尾。** 本次重写已暂停。
三轮主清单共 724 个作业号、测试名和终态逐项一致。
冻结后只补充回归证据、重放测试和文档。没有在维护窗口内安排续算或自动恢复。

[最后一次回归汇总](https://github.com/LifeWorks/GROOVE/commit/f23a608e201cf61365eb4c316053c1a9f4bd4b79)
为 `f23a608e201cf61365eb4c316053c1a9f4bd4b79`。
其后的停机交接提交只改 `rust/PLAN.md`、`rust/STATUS.md` 和本指南。
在仓库根目录用以下命令读取该交接提交的完整编号，即使后续已有新提交仍可定位。

```bash
handoff=$(git log -1 --format=%H --fixed-strings --grep='Pause the GROOVE Rust rewrite for Kodiak maintenance on 2026-12-22' refs/heads/rust-rewrite)
test -n "$handoff" && git show -s --format='%H%n%P%n%s' "$handoff"
git rev-parse HEAD
git ls-remote --heads origin refs/heads/rust-rewrite
git log -1 --format=%H -- rust/src rust/mpi/src rust/rayon/src rust/hybrid/src
```

`git show` 的第一行是最终交接提交，第二行是上述 `f23a608` 的完整编号，第三行是唯一的交接标题。
刚恢复且无人继续提交时，第一行应与 `HEAD` 和 GitHub 同名分支一致。
若已有新的提交，用 `git log --oneline "$handoff"..HEAD` 查看后续工作，保留现场。
末条命令输出的 `05504b5` 对应测试导出，正式功能改动另列。

| 项目 | 记录 |
|---|---|
| 分支和代码 | `rust-rewrite`。最后一次功能修改 `59ecc369003abc0f2a907ec321ad5c788426f3d7`。`05504b516fdcca9b01a89c4268f24fd2f510334f` 只增加平面测试导出。保留 C++ 默认程序。 |
| 最终同版回归 | [9gc](reports/9gc/README.md) 在 `a83097922c79c07b24170c99dc6419d4c9f94691` 冻结。265 项主回归及 7 项补充共 260 项退出 0，[12 项退出 1](reports/9gc/README.md#12-项未通过)。另有 41 次中断和 1 次缺失，重做的 42 项均已完成。 |
| 先前回归 | [9ga](reports/9ga/README.md) 在 `f9b5e3c25949b6484a99b0d8f18238f28d7f6d5b`，217 条主作业终态。 [9gb](reports/9gb/README.md) 在 `e3ef77584b45738c9e1bd97c50298064e72bfbf0`，242 条主作业终态。各轮原始结果分别保留。 |
| 通过和差异 | 319069 串行 737 项，319075 发行构建 637 项，319038 物理 69 项和平面 6 项，范围重叠。23/23 主输入、66/68 次级输入、92/92 直跑对续跑。保留 #172 的 10 个历史断点。P11 为 185/186。严格比较的 3 张表变化由 [#237 专项](reports/9gc/offset/README.md)复现。 |
| 并行实测 | [线程](reports/9gc/threads/results.tsv)覆盖 1–64。319231 改变线程数 32 次，488 份文件一致。319236、319261、319262 核对混合重启和跨节点恢复。319298 在 n048、n049 测强弱扩展各 18 次。[阶段索引](PRIORITIES.tsv)对应 47 个作业。 |
| 作业和归档 | 按[终态表](reports/9gc/receipts.tsv)中的作业号查找 `target/pbs/<作业号>.bcm11/`。319309 汇总，319310 打包，319311 核验 903 项原始记录。319313 核对 42 对复跑。319314、319315 复核统计。319317 在 `4ce005138506549eaa9eddeec9789c7c4fae8b3b` 通过独立检出演练。 |
| 未完成的计算 | 318192、318490、318478 均已停止。318478 的 PBS 终态为 −29，[220 行原版返回](reports/9hq/progress.tsv)可继续使用，缺 132 行。318490 另有 4 个返回，缺 348 行。旧轨迹对照仍见 #222。 |
| 队列状态 | 07:00:05 CST 执行 `qstat -u fengs` 正常返回空。没有需等待、停止或重新排队的本轮作业。 |
| 文件和远端备份 | [交接证据](reports/9gc/recovery/README.md)保留 3 份超时通知。07:00 对 `f23a608` 的[远端清单](#核对-github-备份内容)复核一致。后续交接提交的完整编号由上方 `git show` 命令读取。 |
| 维护后起点 | [先恢复 #222](#维护后首项工作)，保留 I04、I05、M09、R01、R07、R11、P01 和其余功能矩阵缺口。按 [PLAN.md](PLAN.md#current-execution-order) 保持 P0–P11 和 #101。 |

### 工作区与备份范围

- 维护前已提交本轮重写的源码、测试、驱动、结果表、可重放的原始归档及恢复说明。
  [319317](reports/9gc/recovery/README.md) 的独立检出不依赖原作业目录。
  构建目录、程序包及单次模拟的全部临时产物仍在集群工作区。
  从头计算前按[历史输入说明](reports/9gt/README.md)准备相应的参考程序和存档。
- 07:00 核对时，下列 6 个文件属于此前的独立改动，保留在原工作区，未纳入本轮提交。
  已跟踪的修改为 `.github/workflows/c-cpp.yml`、`src/io_mpi/write_all_species.cpp`、
  `src/mpi/id_index.cpp`。另有未跟踪的 `rust/pbs/mpi_wire.pbs`、
  `rust/pbs/mpi_wire_check.pbs` 和 `rust/pbs/mpi_wire_pairs.pbs`。
  维护后先核对这些文件，避免批量清理或提交。
  另一个脚本 `rust/pbs/mpi_wire_replay.pbs` 已在 Git 中。
- 仓库根目录 317 份 `groove-*.o*` 调度输出中 314 份为空。
  其余三份分别对应 318379、318452、318478，已按原文及摘要归入
  [超时记录](reports/9gc/recovery/scheduler/notices.tsv)。根目录原件未改动。

### 维护后首项工作

1. 确认 Kodiak 恢复服务，检查 Git、队列和上方轻量证据。优先核对 318478 的
   `manifest.sha256`、`progress.tsv` 和 316507 的两份原始目标文件。
   319284 已从 Git 重建并核对过两份目标文件和全部 220 行。
2. 若原始文件和 319284 都不在，先运行[五分钟输入重建](TESTING.md#rebuilding-the-plane-inputs)，
   记录新的准备作业号。确认作业退出 0 且摘要相同。无须重建整个 C++ 参考程序。
3. 按[原版高频对照续算](TESTING.md#resuming-the-high-rate-reference)生成新的提交脚本。
   原始输入取 `prior=318478.bcm11`，重建输入取已验证的准备作业号。
   `RATE=10000000` 对应 k = 2,500,000。驱动 `8cb8205` 配合 #245 修正后的提交脚本
   `6d68039`，保留原先 220 行，仅计算缺失位置。该项需 32 核和四小时时限。
   新数据另存，核对 PBS 终态、实际行数与每列结果，完整时应为 352 行。
4. 等待 PBS 时，先以 I04、R07 的多伙伴状态和产物组合为开发入口。
   保留 #80 首帧几何差异、#87 和 #167 隔室差异及 #185 表面簇对照。
   继续从点模型扩大 P9 的多位点刚体和组合规则覆盖。P11 保留预定阈值，
   #208 原始 27/28 和独立诊断 21/21 分开记录。
   每项修改先做针对性对照，每个主要模块做专项回归。达到重要里程碑或最终候选
   时做同版综合回归，复用同版本、同参数、同依赖的已有结果。

### 核对 GitHub 备份内容

先比较 `git rev-parse HEAD` 和 `git ls-remote --heads origin refs/heads/rust-rewrite`。
再从 GitHub 读取该提交的文件清单。以下两份排序后的清单按文件模式、对象种类、
对象编号和路径比较，范围为 `rust/` 及五个根工作区相关文件。
在已登录 GitHub CLI 的仓库根目录运行。两条命令都应成功，输出的摘要应相同。
只从 GitHub 读取元数据。

```bash
set -o pipefail
rev=$(git rev-parse HEAD)
git -c core.quotePath=false ls-tree -r "$rev" -- rust Cargo.toml Cargo.lock README.md .github/workflows/rust.yml .gitignore |
    LC_ALL=C sort | sha256sum
gh api "repos/LifeWorks/GROOVE/git/trees/$rev?recursive=1" --jq '
    if .truncated then error("truncated") else .tree[] |
    select(.type=="blob" and ((.path|startswith("rust/")) or
        .path=="Cargo.lock" or .path=="Cargo.toml" or
        .path==".github/workflows/rust.yml" or .path=="README.md" or .path==".gitignore")) |
    .mode+" "+.type+" "+.sha+"\t"+.path end' | LC_ALL=C sort | sha256sum
```

05:07 CST 对 `49113ce0dbe65755f29908d8ad6dee1af8c40227` 的 5,209 条记录实测，
两份摘要均为 `47cd618f0aca2954f208cf1427e4fc6f35548c23324acb11c8747fe591cf32e4`。
该提交的 [GitHub 串行检查](https://github.com/LifeWorks/GROOVE/actions/runs/51041635990)
通过。07:00 再次核对 `f23a608e201cf61365eb4c316053c1a9f4bd4b79`，
5,209 项的摘要均为 `b96dff43abd2789e7271145f4ebc9acf898664d3c23e6e37f3c67dacfd759459`。
[对应 CI](https://github.com/LifeWorks/GROOVE/actions/runs/51052545043)通过。
后续文档提交会改变摘要，核对时需使用同一个提交。

## GitHub 问题与验收范围

2026-12-22 07:00 CST 在 GitHub 查到 247 条开放记录。再次核对 #101，五项仍未勾选。
[50 项交接记录](reports/9gc/recovery/issue-status.tsv)包含启动前的
[47 项](reports/9gu/issue-status.tsv)和本轮新建的 3 项。GitHub 上的状态和已验证的修正分列。

- [#246](https://github.com/LifeWorks/GROOVE/issues/246) 记录 5 次 Open MPI 异常退出。
- [#247](https://github.com/LifeWorks/GROOVE/issues/247) 记录 36 次集中超时。
  319239 已保存[116 项中断材料](reports/9gc/attempts/files.tsv)。两类中断的根因仍待查。
- [#248](https://github.com/LifeWorks/GROOVE/issues/248) 记录 319217 报告退出 0 却缺少输出。
  [首次汇总](reports/9gc/archive/initial_collection.log.txt)的 319300 退出 1。
  319302 重新取得 48 行。保留原始回执，原因未确认。

| 类别 | 问题和恢复时的判据 |
|---|---|
| P7–P11 | [#101](https://github.com/LifeWorks/GROOVE/issues/101) 仍开放，五项均未勾选。按[验收清单](PLAN.md#issue-101-work-list)逐项核对，保持 P0–P6。P9 只确认所列点模型。 |
| 分布式等效判定 | [#208](https://github.com/LifeWorks/GROOVE/issues/208) 原方案 [9fd](reports/9fd/README.md) 为 27/28。混合平面的 free_R 配对区间下端为 −0.084770368，界限为 −0.08。独立 [9ff](reports/9ff/README.md) 21/21 分开保留。 |
| 旧程序缺少完整轨迹 | [#222](https://github.com/LifeWorks/GROOVE/issues/222) 的高频平面原版回传仍缺。#229、#243 的直接积分差异保留，[9hr 独立积分](reports/9hr/README.md) 1,056/1,056。#232 的球内选择移除缺少完整原版对照，使用 [9ha](reports/9ha/README.md) 的原生和 RX1 结果。 |
| 相遇和几何 | [#80](https://github.com/LifeWorks/GROOVE/issues/80) 混合快速解离 15 个分叉、#87 隔室 3 例、#32 和 #187 的球面间距冲突保留。继续区分 #185 球面反射、#181 和 #183 表面成键、#214 窄盒。 |
| 种群、计数与重启 | #105、#106、#126、#130、#131、#143、#164、#167、#179 和 #194 都保留原程序与诊断版各自的证据。#234 的重复速率表需明确写出阶段。 |
| 已有修正及复验 | #172 的旧存档差异核对到第 400 步。#225、#226 为产物编号和调整顺序。#236、#237、#239 涉及隔室回读、解离位移和关闭创建后的导入。修复前判定与修复后证据分列。 |
| 测试和报告 | #223、#224、#227、#228、#230、#231、#233、#235、#238、#240、#241、#242 由对应测试修正。#244 更正结果归属，复核每张表的实际作业。#245 修正 plane_rows 在超时时误报成功，318478 仍按调度终态 −29。 |
| 重写结束后 | [#98](https://github.com/LifeWorks/GROOVE/issues/98) 和 [#102](https://github.com/LifeWorks/GROOVE/issues/102) 均延期。 |

更新状态时在仓库根目录执行以下只读命令。对新发现的缺陷先查重，再为每个新问题单独建单。

```bash
gh issue view 101 --repo LifeWorks/GROOVE --json state,title,body,updatedAt
gh issue list --repo LifeWorks/GROOVE --state all --limit 500 --json number,state,title,url,updatedAt
```

## 9cv 之后的进度索引

[9gc](reports/9gc/README.md) 记录 04:00 冻结版本和 319315 的统计复核。
[319317](reports/9gc/recovery/README.md) 已在独立 Git 副本复核三轮原始证据。
[9gu](reports/9gu/README.md) 在 b76d8dd 固定 265 项对照与 376 张表，318961 已核验历史来源。
[9gt](reports/9gt/README.md) 保存了历史输入和恢复演练。#244 的报告来源已修正。
[9gs](reports/9gs/README.md) 复核第二轮的 P0–P11。先查[功能矩阵](FEATURE_MATRIX.md)
和[各阶段的实际作业号](PRIORITIES.tsv)，再按[复核命令](TESTING.md#final-candidate-replay)
检查最近一次完整复核。只需 Git 的核验不依赖原 PBS 输出目录。

最新的 [9hq 直接积分](reports/9hq/README.md)和独立质量积分使用不同判据，
[复验步骤](TESTING.md#complete-planar-grids)包含作业参数。上次功能改动为 59ecc36，
随后 05504b5 仅新增测试时导出平面网格。
[最终同版清单](reports/9ga/controls/final_plan.tsv)列出 265 个主作业和依赖，
[专项对照](reports/9ga/controls/final.tsv)预先固定 57 张表，另跑三个线程作业、一次连续重启、三次混合布局和两次归档复核。
检查完整性用 `python3 -B rust/reports/9ga/candidate.py`。
查阅 [9hi](reports/9hi/README.md)、[9hj](reports/9hj/README.md)、[9hk](reports/9hk/README.md)、
[9hl](reports/9hl/README.md)、[9hm](reports/9hm/README.md)、[9hn](reports/9hn/README.md)、
[9ho](reports/9ho/README.md) 和 [9hp](reports/9hp/README.md)，可定位单向反应、
生成移除、解离路径变速的各项串行与分区证据。

- [9ga 同版回归](reports/9ga/README.md)、[9ha 球内增减](reports/9ha/README.md)、[9hb 平面重放](reports/9hb/README.md)、[9hc 双来源](reports/9hc/README.md)、[9hd 种群变速](reports/9hd/README.md)、[9he 位点排序](reports/9he/README.md)、[9hf 隔室变速](reports/9hf/README.md)、[9hg 并行变速](reports/9hg/README.md)、[9hh 解离位移](reports/9hh/README.md)。原始数据可用时按 [TESTING.md](TESTING.md#overnight-regressions) 从 PBS 复验。

- [9cy](reports/9cy/README.md) 存档、[9cz](reports/9cz/README.md) 旧格式、[9da](reports/9da/README.md) 重放、[9db](reports/9db/README.md) 接触计数、[9dc](reports/9dc/README.md) 变速、[9dd](reports/9dd/README.md) 独立生成移除和 [9de](reports/9de/README.md) 动态生成移除已复核。
- [9df](reports/9df/README.md) 联动状态及 [9dg](reports/9dg/README.md) 独立状态的 1,256 个并行段已通过。
- [9dh](reports/9dh/README.md) 和 [9di](reports/9di/README.md) 完成混合存档及末帧读取。
- [9dj](reports/9dj/README.md) 多规则归属及 [9dk](reports/9dk/README.md) 统计通过，保留 A–R 偏差。
- #105、#106、#126、#130、#131、#143 仍有参考差异。
- [9dl–9ec](PLAN.md#issue-101-work-list) 涵盖分布式输出、状态、种群和变速，通过四组独立统计协议。
- [9ed–9eq](STATUS.md#9eq-恢复点) 涵盖刚体、隔室及膜模型。
- [9er](reports/9er/README.md) 和 [9es](reports/9es/README.md) 修复 #192、#193。
- [9et](reports/9et/README.md) 分别隔离 #179 和 #194。
- [9eu](reports/9eu/README.md) 修复 #195–201 的多类杆小容量情形。
- [9ev](reports/9ev/README.md) 核对反射偏移，[9ew](reports/9ew/README.md) 复核 75 组球面簇。
- [9ex](reports/9ex/README.md)、[9ey](reports/9ey/README.md) 解决 #202–205，新增 v43。
- [9ez](reports/9ez/README.md) 复核 190 个确定性运行段。
- [9fa](reports/9fa/README.md) 和 [9fb](reports/9fb/README.md) 验证分布式旋转与重启。
- [9fc](reports/9fc/README.md) 覆盖两类平面反应。
- [9fd](reports/9fd/README.md) 修复 #206 和 #207，#208 仍有一项未通过。
- 317870、317873、317883 的失败结果均已保存。
- [9ff](reports/9ff/README.md) 另取独立样本通过 21 项，保留 9fd 判定。
- [9fe](reports/9fe/README.md) 覆盖分区输出。
- 保留 #164、#167、#179、#181、#183、#185、#187、#191、#194 等参考差异。
- [9fg](reports/9fg/README.md)、[9fh](reports/9fh/README.md) 和 [9fi](reports/9fi/README.md) 覆盖轴向点、换轨、统计和输出。#209、#210 均已修正。
- [9fj](reports/9fj/README.md)、[9fk](reports/9fk/README.md) 和 [9fl](reports/9fl/README.md) 覆盖球内运动、输出、近壁统计和动态粒子。317935、317936 未触发重试，317941、317942 增加低速率组后达到覆盖要求。
- [9fm](reports/9fm/README.md) 覆盖球形容器重启追加，#211 修正复核脚本。

## 维护前操作清单

- [x] 提前把维护时间告知正在工作的主会话。提交前考虑排队、最长运行时间和保存结果所需时间，避免新作业跨过维护开始时间。
- [x] 07:00 CST 开始收尾。`qstat -u fengs` 正常返回空，`qstat -Q` 确认五个队列有响应。无本轮作业需要停止。
- [x] 保存输入、原始日志、表、调度终态、重放证据及恢复命令。三轮归档和 18 组专项已通过独立 Git 检出复核。
- [x] 更新 [STATUS.md](STATUS.md)、[PLAN.md](PLAN.md) 和[交接表](#停机前交接表)。标明验收范围、未完成项和已知问题。
- [x] 检查 Git 差异与未跟踪文件，单独保留此前的工作。回归汇总 `f23a608` 已在 GitHub 备份并复核。
- [x] 核对 `origin` 为 `LifeWorks/GROOVE`，只推送 `rust-rewrite`，保持默认分支不变。最终文档提交由[唯一标题](#停机前交接表)定位。
- [x] 08:00 前核对队列和远端备份，暂停本次工作。GitHub 保存[恢复指南](https://github.com/LifeWorks/GROOVE/blob/rust-rewrite/rust/MAINTENANCE_RECOVERY.md)与[交接提交历史](https://github.com/LifeWorks/GROOVE/commits/rust-rewrite/rust/MAINTENANCE_RECOVERY.md)。

## 如需恢复一条模拟

开发进度通过 Git、阶段报告和作业记录恢复。模拟进度另需匹配的模型文件与检查点。

| 运行模式 | 需要保留的文件 |
|---|---|
| Rust 串行、Rayon、确定性 MPI | 原始 `.inp`、`.mol`、必要的追加输入和 `restart.rsdat`。续跑使用 `-r 路径/restart.rsdat`，不重新指定种子。 |
| Rust 分布式 MPI | 保留整个 `restart-STEP/` 目录，包括 `manifest` 和全部分片。续跑使用 `--distributed 2x1x1 -r 路径/restart-STEP/manifest`。 |
| 旧 C++ 串行模拟 | 保留匹配的重启文本、随机数状态文件及原始模型。先查 [存档兼容范围](CHECKPOINT_MATRIX.md)。 |

恢复后使用新输出目录，核对恢复步数、粒子数量和后续输出。详见 [Rust 使用说明](README.md) 和 [MPI 指南](mpi/README.md)。

## 编写本指南时的进度快照

2026-12-21 11:19 CST，分支 `rust-rewrite`，求解器提交 `40a29b6`。此记录早于停机，维护后不要据此回退版本或直接重复提交作业。

- [9cv](reports/9cv/README.md) 为 12 月 21 日 11:19 时的同版回归。[9cw](reports/9cw/README.md) 验证了 17 个 GUI 模型和 83 个确定性 MPI 片段。
- 当时的 [STATUS.md](STATUS.md) 已推进到 9cx，正在核对接触触发的状态转换及跨布局续跑，随后计划推进 O01 串行存档交换。
- [功能矩阵](FEATURE_MATRIX.md) 记录适用范围。[#101](https://github.com/LifeWorks/GROOVE/issues/101) 属于本次重写。[#98](https://github.com/LifeWorks/GROOVE/issues/98) 和 [#102](https://github.com/LifeWorks/GROOVE/issues/102) 留待重写完成后评估。
