# GROOVE 1.1 · parameter studies and scientific experiment management

The [Linux release record](reports/release-110/) follows this original candidate plan. It uses the same eight archives and adds a release readback, with no second integrated regression.

[Acceptance matrix](EXPERIMENTS_MATRIX.tsv) · [Resume work](MAINTENANCE_RECOVERY.md) · [1.0 contracts](../docs/compatibility-policy.md)

The release tag v1.0.0 resolves to 8543a7b24c219a1021c281feb07985037ee980db. The [published binaries](reports/release-100/) were built at 1820bcf9a368aedaa2b65562fa4afd32ddc14c53. At intake the remote main matched the tag, with 22 open issues and no open PR. The laptop owns #734 (Linux-only examples in Mac tests). Review its eventual diff before integration. Keep that work, SO3LR and external studies independent.

## Code audit and contract

1. [Editor](src/input/editor/changes.rs) resolves fields by unique, section or equation scope. [ModelProject](src/input/editor/project.rs) captures the deck, referenced templates and coordinates, validates edits against an in-process snapshot and exports a fresh tree. Its format represents one model. Add a study recipe with an immutable baseline, explicit named edits or one numeric scan, a selected count field and a frozen seed map. Reuse the built-in JSON reader and preserve the original project format and untouched input spelling.
2. [Batch::streams](src/batch.rs) resolves seeds by index, first or explicit list, rejects aliases within a selection and delegates launches to [snapshot](src/batch/snapshot.rs) and [execute](src/batch/execute.rs). Preview does no staging. Native restart takes the stream from the checkpoint. A stopped child leaves a terminal receipt. Add a plan-wide stream check, exclusive execution, condition and attempt history, interrupted-owner review and separate recovery, retry, continuation and replay actions. [groove-study](tools/groove-study) is a distinct installed single-study workflow with MPI selection. Preserve it.
3. [Discovery](src/bin/nerdss-data/discovery.rs) locates results without proving independence. [join_segments](src/bin/nerdss-data/join.rs) removes only a verified shared endpoint. [Count readers](src/bin/nerdss-data/tables/history.rs) retain integers. [ensemble](src/bin/nerdss-data/tables/ensemble.rs) checks identical headers, printed times and distinct input files and computes sample moments for at least two independent runs. Add provenance selection, cross-group validation, singleton reporting, signed contrasts, conditional central differences and exports. Do not group by floating point timestamps.
4. [CLI dispatch](src/workflow.rs) already offers editing, batch, study, restart and analysis. Extend with `experiment create/inspect/preview/run/status/stop/resume/retry/replay/continue/compare/export`. New optional flags remain additive. Local Serial is the required experiment executor. PBS runs inside an allocation. Preserve solver and parallel entry points.
5. [Studio](studio/src/) opens projects via project and editor. run and run_ui use preview, background tasks and run_with_stop. Results calls Sheet::compare and figure for a single ensemble. Add one native Experiments workspace with plan exchange, background control, group curves and export. [Python](python/src/) exposes ModelProject and Batch. Add a small reader of the same saved plan, status and result tables with a notebook check. Keep calculations in Rust.
6. The [selector](tools/native_submit.py) checks all six queues and free resources before qsub. The 1.0 release scripts contain version-specific inventories, prior controls and hosted platform gates. Reuse the product builders with 1.1-specific qualification records. Keep candidate and public downloads separate. Full support targets Linux x86-64. No Mac job, registry, tag, release or merge.

## Frozen fixture and limits

[PBS 382103](reports/experiments11/382103.log.txt) used the published CLI from PBS 382045 to check all edits in the [replay example](tests/fixtures/sites/replay/). One reversible reaction uses offRatekb in s⁻¹. [The kernel](src/site_rules.rs) multiplies by the step in microseconds and 10⁻⁶. Keep coords.txt, step 0.3 µs, endpoint 4 and A(c). Use ordered groups low, baseline, high at 500000000, 1000000000, 1500000000 and seeds 123–125, 126–128, 129–131 respectively. The baseline uses the unmodified snapshot. The nine logical replicas verify software behavior. They do not establish a scientific effect. No seed selection for a trend.

Use additional executions of those same identities only for requested independent CLI controls, serial/concurrent replay, failure, cancellation, restart, GUI and installed verification. Fixed tables exercise mathematical boundaries. No model grid, fit, global sensitivity, inference platform, new scheduler, physics, 3D, performance or MPI redesign. Reuse [44 contracts](reports/stable10/delivery/contracts.tsv) and prior receipts [381770, 381771, 381813, 381815, 381950, 382003–382005](reports/stable10/jobs/index.tsv) and [382045](reports/release-100/index.tsv) where unaffected. One integrated regression at freeze, followed only by targeted corrections for evidenced defects. A missing gate stays open.

## Order and delivery

Work through E1–E6 and C1 (shared library and CLI), C2/C3 (desktop and Python), Q1–Q3 (controls and independent checks), D1–D3 (English guides, regression, package validation and report). Each matrix row needs a revision, evidence and a decision. A passing subset does not close a whole row. Preserve failed runs in target/pbs and publish bounded receipts in rust/reports/experiments11. The stopping point is a pushed development branch and verified private candidate, pending maintainer authorization.

## Integration checkpoint

The [receipts](reports/experiments11/) record shared controls through PBS 382193. The experiment API retains all nine streams across CLI, Studio and Notebook. Explicit cancellation and repeated resume use the existing history, including unsuccessful attempts. The qualification ledger below covers installation in new directories and the documented examples. The worktree remains independent of other platform builds.

## Preflight checkpoint

The [source guard](pbs/native_sources.sh) preserves the historical comparisons and bounds application changes through 492d3523. PBS 382197–382198 cover journal reconciliation. PBS 382201 and 382205 add the exact v1.0.0 interface control, new directory replay, package metadata and [tutorial](../docs/experiments-tutorial.md) scripts. Candidate products use the reviewed program with the installation guides, packaging and test drivers at the build revision. Keep final reporting separate.

## Candidate qualification sequence

**Historical invocation record. All steps are complete.** The commands identify the exact product and test revisions. PBS 382206 initially checked 41 CLI guides and 20 desktop guides. The worktree for all commands is experiments11. Consult `target/verify11/jobs.tsv` and `qstat -u "$USER"` first. Skip all existing or completed jobs. These steps describe one combined qualification. They are not a periodic queue.

```bash
export STUDIO_REVISION=ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37
export SKIP_HOSTS=n050
groove_submit_qualification() { python3 -IB rust/tools/native_submit.py "$@"; }
STUDIO_REVISION=2c41dd50205d7f66e973a9295e2f90760b69b0f3 groove_submit_qualification release_check regression
groove_submit_qualification stable guides
groove_submit_qualification studio_native desktop BUILD_ARCHIVE=1 LARGE_JOB="$PWD/../studio08/target/pbs/379243.bcm11"
groove_submit_qualification package serial INCLUDE_MPI=0
groove_submit_qualification package ompi4 INCLUDE_MPI=1 GROOVE_OPENMPI=4
groove_submit_qualification package ompi5 INCLUDE_MPI=1 GROOVE_OPENMPI=5
groove_submit_qualification thread_package parallel GROOVE_OPENMPI=5
REQUIRE_HOSTS=n051 groove_submit_qualification io05_python_package wheelhost
```

For the dependent steps assign the full PBS IDs including `.bcm11` from successful jobs at exactly the selected revision. Check the per-job exit status before using any artifact. The PBS example consumes the portable plan created by the tested Fish route in PBS 382205.

```bash
short=${STUDIO_REVISION:0:12}
prefix="$PWD/target/pbs/$serial/unpack/groove-$short-x86_64-unknown-linux-gnu"
groove_submit_qualification experiment_example template GROOVE_PREFIX="$prefix" PLAN="$PWD/target/pbs/382205.bcm11/alternate/plan.json"
groove_submit_qualification io05_collect collect SERIAL_JOB="$serial" OMPI4_JOB="$ompi4" OMPI5_JOB="$ompi5" PARALLEL_JOB="$parallel" WHEEL_JOB="$wheel" NATIVE_JOB="$desktop"
area="$PWD/target/pbs/$collect"
groove_submit_qualification study_check study ARCHIVES="$area/packages" BUILD_REVISION="$STUDIO_REVISION" RAYON_PREFIX="$area/rayon"
groove_submit_qualification io05_accept compatibility COLLECTION_JOB="$collect"
groove_submit_qualification experiments installed COLLECTION_JOB="$collect" EXAMPLE_JOB="$template"
```

Keep the original failed evidence. Use `qstat -xf JOB` to archive the scheduler record. Compare the Git tree at the product SHA with the report tip before any future integration. Do not publish.

## Packaging correction after the freeze

The combined check covered the solver, library and source boundary for all clients at [2c41dd50](https://github.com/LifeWorks/GROOVE/commit/2c41dd50205d7f66e973a9295e2f90760b69b0f3) in [PBS 382208](reports/experiments11/382208.log.txt). [PBS 382207](reports/experiments11/382207.log.txt) then exposed a stale archive selector during the literal installation tutorial. [The correction](https://github.com/LifeWorks/GROOVE/compare/2c41dd50205d7f66e973a9295e2f90760b69b0f3...ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37) changes only the installation page and the guide checker. All archive families embed this page, so rebuild them together from ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37 after [382231](reports/experiments11/382231.log.txt). Keep the corresponding wheel and source together. Do not repeat the full regression or use any archive from the first attempt.

The five-interpreter wheel gate needs a host with `/usr/bin/python3.11`, confirmed at n051. Exclude n050 after the scheduler holds. All submissions still check six queues and current host resources. For a different cluster use its own available interpreter paths. Retain all unmerged evidence for review.

## Qualification ledger

All scheduled work is terminal. [Product inventory](reports/experiments11/artifacts.tsv) · [Job register](reports/experiments11/jobs.tsv) · [Client readback](reports/experiments11/qualification/) · [Issue review](reports/experiments11/qualification/issue-evidence.tsv)

| Step | PBS job | Decision |
|---|---|---|
| Program source, default tests and restart | 382208 | One integrated pass. The later change affects only the guide and its check. |
| Corrected package guidance | 382231 | CLI and desktop sets passed the selector and local link checks. |
| Desktop, Serial, Open MPI 4 and 5, parallel and Python | 382232–382237 | All six builders passed, eight files. Use this set only. |
| Installed example | 382242 | Two cores. Frozen plan from 382205. |
| Local collection | 382247 | All eight builder checksums matched. |
| Existing study and client compatibility | 382251, 382252 | Four execution modes, upgrade, 12 independent cases and prior contracts accounted for. |
| Installed experiment | 382253 | Cross-entry review, notebook and 19 exact identities including a portable replay. |

For recovery read the [decision](EXPERIMENTS_ACCEPTANCE.md), then the [handover](MAINTENANCE_RECOVERY.md). Keep all candidate archives local pending approval. No platform or scheduler work remains for this scope.
