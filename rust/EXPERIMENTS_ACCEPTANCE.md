# GROOVE 1.1.0 Linux qualification

> This record preserves the decision at [candidate review](https://github.com/LifeWorks/GROOVE/commit/15a8e81b057f944b90cfdd9cdd6815388b1ab0b9). See the [distribution record](reports/release-110/) for the subsequent release and [platform limits](../docs/platform-support.md).

**The Linux x86-64 candidate passed qualification.** All 16 decisions in the [acceptance matrix](EXPERIMENTS_MATRIX.tsv) have evidence. The scope is one audit, six experiment capabilities, three clients, three verification tasks and three delivery checks. At sign-off the candidate had no tag or release.

[Illustrated tutorial](../docs/experiments-tutorial.md) · [Reference](../docs/experiments.md) · [Installed example](reports/experiments11/qualification/) · [PBS register](reports/experiments11/jobs.tsv) · [Candidate digests](reports/experiments11/SHA256SUMS) · [Release notes](releases/v1.1.0.md)

## Which revision to use

| Purpose | Git revision | Evidence |
|---|---|---|
| v1.0.0 tag on main | `8543a7b24c219a1021c281feb07985037ee980db` | [Release record](reports/release-100/) |
| Published 1.0.0 programs | `1820bcf9a368aedaa2b65562fa4afd32ddc14c53` | [Baseline acceptance](STABLE_RELEASE_ACCEPTANCE.md) |
| Frozen program under the one integrated regression | [2c41dd50205d7f66e973a9295e2f90760b69b0f3](https://github.com/LifeWorks/GROOVE/commit/2c41dd50205d7f66e973a9295e2f90760b69b0f3) | [PBS 382208](reports/experiments11/382208.log.txt) |
| **Source of all eight candidate files** | [ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37](https://github.com/LifeWorks/GROOVE/commit/ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37) | [PBS 382247](reports/experiments11/382247.log.txt) |
| Complete verification dataset on the development branch | [4961ac9c8377aa5c669618a122e82094a41a62d6](https://github.com/LifeWorks/GROOVE/commit/4961ac9c8377aa5c669618a122e82094a41a62d6) | [Files, sizes, build revisions and jobs](reports/experiments11/artifacts.tsv) |

The installed desktop tutorial in [PBS 382207](reports/experiments11/382207.log.txt) exposed [#743](https://github.com/LifeWorks/GROOVE/issues/743) after the GUI itself passed. The Bash pattern still selected a 1.0.0 archive. The [only two changes](reports/experiments11/qualification/packaging-diff.tsv) were the installation guide and its checker. [PBS 382231](reports/experiments11/382231.log.txt) passed the selector and guide checks. Every archive family carries that guide. The builders regenerated the complete package set, including the companion wheel. [PBS 382232](reports/experiments11/382232.log.txt) then ran the literal commands successfully. The original program regression applies unchanged. Later commits contain reports and handover records. Resolve the commit that completes this report with `git log -1 --format=%H -- rust/EXPERIMENTS_ACCEPTANCE.md` on `feature/scientific-experiments`.

## Workflow and correctness

The [scope and call paths](EXPERIMENTS_PLAN.md) identify the shared [Rust experiment code](src/experiment.rs). It relies on the existing checked model editor, batch runner, source snapshots, native checkpoints and the analysis library. The [CLI](src/workflow/experiment.rs), [desktop](studio/src/experiments.rs) and [read-only Python client](python/python/groove/experiments.py) use the same plan, status and result definitions. Python reads exported JSON or uses the binding for live results. It has no separate statistical estimator.

| Capability | Decision and evidence |
|---|---|
| E1 · Plan | [382103](reports/experiments11/382103.log.txt), [382108](reports/experiments11/382108.log.txt), [382181](reports/experiments11/382181.log.txt). The editor applies scoped changes independently to an immutable source. Explicit names with multiple edits and a single-parameter list are supported. Creation freezes stream assignments. Preview performs no run. Invalid, conflicting and ambiguous edits, drift, occupied targets and unsupported versions are rejected. |
| E2 · Manage and recover | [382137](reports/experiments11/382137.log.txt), [382179](reports/experiments11/382179.log.txt), [382198](reports/experiments11/382198.log.txt). One writer holds the study, each attempt keeps its own records. An unowned task directory or a contradictory completion receipt blocks reuse. An older lost writer stays interrupted even when another task is active. |
| E3 · Replicate | [382175](reports/experiments11/382175.log.txt), [382242](reports/experiments11/382242.log.txt). First seed, explicit list and saved automatic assignments use the same effective stream rules across groups. Repeated streams, including 0 and 4357, and out-of-range seeds fail. One or two workers yield the same mapping. PBS uses two cores, with threaded libraries limited to one worker per child. |
| E4 · Group and compare | [382171](reports/experiments11/382171.log.txt), [382175](reports/experiments11/382175.log.txt). Join each trajectory before pooling. Keep the printed row order and units. Verify means, sample SD and SEM against [three ensemble responses](reports/experiments11/controls/ensemble/). Compare signed and relative differences with direct arithmetic. |
| E5 · Local sensitivity | [Hand checks](src/experiment/compare.rs), [five saved slopes](reports/experiments11/qualification/review/sensitivity.csv). Require one known scalar, three ordered values at equal spacing on both sides of the baseline and at least two independent observations per group. Withhold the slope and give a reason otherwise. |
| E6 · Reproduce | [382201](reports/experiments11/382201.log.txt), [382253](reports/experiments11/382253.log.txt). A fresh directory replays an exported identity. A relocated desktop study regenerates its full review directory byte for byte, including the SVG. Export refuses an occupied destination. |

### Reproduce and inspect the nine tasks

The [installed plan](reports/experiments11/qualification/review/plan.json) has ID `4143365cf4542701`. The original profile uses `A(c) + A(q) <-> A(c!1).A(q!1)`, original coordinates, 0.3 µs steps, a last step of 4 and five saved rows. [Original and derived inputs](reports/experiments11/qualification/inputs/) include the templates and coordinates. The scan changes only `offRatekb`. The following are counts in the `A(c)` column in order of seed.

| Condition | offRatekb (s⁻¹) | Seeds | 0.3 and 0.9 µs | Mean | Sample SD | SEM | Mean − baseline | Change |
|---|---:|---|---|---:|---:|---:|---:|---:|
| low | 500000000 | 123, 124, 125 | 2, 3, 3 | 2.666667 | 0.577350 | 0.333333 | −0.333333 | −11.1111% |
| baseline | 1000000000 | 126, 127, 128 | 3, 3, 3 | 3 | 0 | 0 | 0 | 0% |
| high | 1500000000 | 129, 130, 131 | 3, 3, 3 | 3 | 0 | 0 | 0 | 0% |

All nine counts at 0, 0.6 and 1.2 µs are 3. At each of the two intermediate differences the low mean is 8/3, sample variance is 1/3 and SEM is 1/3. For h = 500000000 s⁻¹ the centered slope is (3 − 8/3) / (2h), or about 3.333333 × 10⁻¹⁰ copies per s⁻¹. The other three slopes are zero. Only seed 123 accounts for the differences. Nine software checks cannot establish significance, causality or a general parameter effect. SEM is an estimate of the standard error of the mean.

[Direct counts and coordinates](reports/experiments11/controls/direct/) · [45 observations](reports/experiments11/qualification/review/observations.csv) · [15 group rows](reports/experiments11/qualification/review/summary.csv) · [Comparison JSON](reports/experiments11/qualification/review/comparison.json) · [Vector chart with SEM](reports/experiments11/qualification/review/comparison.svg)

Integer counts, row order, seeds, coordinates and checkpoints were checked exactly. The [comparison driver](pbs/experiments_verify.py) checks the reported statistics against the existing estimator and direct formulas, including SVG point values. The [fixed tests](src/experiment/compare.rs) include observations 1, 2, 3 with mean 2, SD 1 and SEM 1/√3, signed changes of both signs, zero baseline, reversed groups, unequal spacing, missing units and missing sides. n=0 gives no estimate. n=1 gives a single value without SD or SEM. Zero reference suppresses the percentage. Equal printed times retain separate row identities. Missing columns, incompatible grids and missing source records block a complete comparison. An explicit partial query discloses exclusions and omits contrasts and local slopes.

### Recovery boundaries

[Read the retained failure and recovery records](reports/experiments11/controls/README.md). The first CLI exercise left one partial run, one failed launch, one cancellation and six pending tasks. A second resume returned exactly the same status. Native continuation took c001-r001 from step 2 to 4 using the saved state. The final checkpoint matched the continuous control. Two selected retries preserved the previous failure and cancellation. A replay added only a history entry. The continued trajectory has two recorded source files and the same counts as the one-segment run.

- Use `groove experiment resume study` to schedule pending identities. Use `retry study --task ID` after correcting a failed launch or cancellation.
- Use `continue study --task ID --until 4` for a valid earlier segment in this example. The target is absolute. With a missing or changed checkpoint the command refuses to advance.
- Use `replay study --task ID` to start a completed identity again from its original inputs. Keep the entire study to continue a trajectory.
- If the writer was lost, inspect `status`, the journal, process and scheduler record first. Confirm the previous job and solver have stopped before adding `--confirm-stopped` to a retry. Expired scheduler information or a remote process can require human review. Use a filesystem with working file locks.

## Three clients, one result

1. **CLI and PBS.** [Bash](../docs/examples/experiment.sh) and [Fish](../docs/examples/experiment.fish) were exercised in [382205](reports/experiments11/382205.log.txt), with a path containing spaces and Unicode. [382242](reports/experiments11/382242.log.txt) ran the [actual two-core job template](../docs/examples/experiment.pbs) on the saved plan.
2. **Native Studio.** [382232](reports/experiments11/382232.log.txt) used the extracted archive, isolated application environment and X11 events. Open the [model](reports/experiments11/qualification/desktop/screens/model.png), choose [a scan](reports/experiments11/qualification/desktop/screens/design.png), review the [CLI plan](reports/experiments11/qualification/desktop/screens/preview.png), [run](reports/experiments11/qualification/desktop/screens/tasks.png), [reopen](reports/experiments11/qualification/desktop/screens/reopen.png), [compare](reports/experiments11/qualification/desktop/screens/comparison.png) and [export](reports/experiments11/qualification/desktop/screens/export.png). A separate controlled stop used a waiting process, kept two cancelled attempts and resumed seven unclaimed tasks. The packaged simulator performed the full nine-task experiment.
3. **Python.** The installed `groove.Experiment` reader matched the same plan, tasks, results and every field of the 15 summary rows from live and exported sources. [382253](reports/experiments11/382253.log.txt) exercised invalid paths, wrong IDs and incomplete input, then ran [four notebook cells](reports/experiments11/qualification/executed-experiments.ipynb) in a separate kernel. The reader requires no parallel runtime or original Python provider. Plot and notebook extras are optional.

![Installed desktop at 0.9 µs](reports/experiments11/qualification/desktop/screens/comparison.png)

[19 installed executions](reports/experiments11/qualification/identities.tsv) correspond to nine logical tasks. All nine Studio runs, nine PBS runs and one relocated replay matched the independent CLI inputs, count files, final coordinates and native checkpoints. The [desktop and PBS exports](reports/experiments11/qualification/) agree on every scientific file. The status records retain distinct execution IDs and paths. Original raw outputs remain under `target/pbs/<job>.bcm11/`, including the nine `382175.bcm11/control-<seed>/` directories, `382232.bcm11/installed/experiments/`, `382242.bcm11/study/` and `382253.bcm11/reproduced/`.

## Regression and compatibility

- [382208](reports/experiments11/382208.log.txt) checked the program from an exported tree, the solver and parallel source boundary, formatting, Clippy, documentation, offline installation and step 17 → 39 checkpoint equality. [Default tests](reports/experiments11/382208.tests.txt) passed 1,135 with no failures. There were 63 opt-in cases outside the default run. Two additional MPI selection tests passed. [382201](reports/experiments11/382201.log.txt) compared the released CLI, JSON, exit codes, CSV and 20 run files, and checked all eight version locks.
- [44 prior contracts](reports/experiments11/compatibility.tsv) retain their original 173 points and acceptance conditions. Historical evidence applies to unaffected paths. The [27 changed application files](reports/experiments11/qualification/source-diff.txt) cover the new service, adapters and shared helpers. There is no solver, random sequence, precision, checkpoint, sampling, default GUI or MPI backend change. The prior timing and upstream tracking evidence remains tied to its original release.
- [382232](reports/experiments11/382232.log.txt) verified [desktop continuation from v1.0.0](reports/experiments11/qualification/desktop/restart.sha256). [382251](reports/experiments11/382251.log.txt) passed six study driver tests and deterministic checks with Serial, two Rayon workers, two Open MPI 4 ranks and Open MPI 5 with two ranks × two workers. [382234](reports/experiments11/382234.log.txt) and [382235](reports/experiments11/382235.log.txt) checked both MPI adapters, two ranks to one, rank outputs, histogram and CIF merge.
- [382252](reports/experiments11/382252.log.txt) verified a fresh CLI with no tools on PATH, v1.0.0 checkpoint handoff, an offline wheel upgrade, all 16 existing API names, optional profiles and [12 cases](reports/experiments11/qualification/cases.tsv) including Qt, Tk and the viewers. [Direct client comparisons](reports/experiments11/qualification/crosscheck.log.txt) cover Qt, CLI, desktop exports and Python. Historical aliases and the optional compatibility provider are retained.

## Install or review locally

The eight [candidate files](reports/experiments11/artifacts.tsv) and their [exact SHA256SUMS](reports/experiments11/SHA256SUMS) are together at `target/pbs/382247.bcm11/packages/` in the experiments11 worktree. The containing directory also has the product revision and build inventory. The local convenience path `target/verify11/candidate-110/packages/` refers to the same files. [382247](reports/experiments11/382247.log.txt) verified each producer digest, and the installed checks verified the full set again.

| Linux x86-64 product | PBS | Bytes | Requirements |
|---|---|---:|---|
| Serial | 382233 | 9,552,662 | Ordinary Linux runtime |
| Native Studio | 382232 | 13,582,330 | X11, XKB, XCB, OpenGL |
| Open MPI 4 | 382234 | 25,663,383 | Matching Open MPI 4.1.8 runtime |
| Open MPI 5 | 382235 | 25,663,808 | Matching Open MPI 5.0.8 runtime |
| Offline parallel source | 382236 | 7,378,937 | Rust, linker, MPI development environment for MPI targets |
| Offline Studio source | 382232 | 68,505,870 | Rust, linker, desktop system libraries |
| Python source and installer | 382237 | 5,471,580 | Python, pip and venv, matching offline build tools for rebuilding |
| Python wheel | 382237 | 1,529,879 | Standard CPython, glibc ≥ 2.34 |

[382237](reports/experiments11/382237.log.txt) installed one cp310-abi3 wheel on CPython 3.10.4, 3.11.13, 3.12.8, 3.13.0 and 3.14.6. The wheel supplies the reader. Install the executable separately for simulations. Optional scientific packages need a matching wheelhouse. [Licensing and installation instructions](../docs/getting-started.md) accompany the packages. The desktop builder checked 160 dependency records, including font notices. Serial and desktop work without Python, Qt, ioNERDSS and MPI. The application tests used isolated environments on Linux hosts with system tools installed, including Xvfb and Mesa. Host XKB compose warnings did not prevent tested input. No claim covers all locale mappings or other operating systems.

From the extracted desktop root, open `bin/groove-studio` and select **Experiments** with Alt+8. The [complete walkthrough](../docs/experiments-tutorial.md) covers all five user routes. This short Bash version uses a new working directory. Run it locally or inside a PBS allocation with at least two CPUs. On a Serial installation change `$PWD/docs` to `$PWD/src/docs`.

```bash
export PATH="$PWD/bin:$PATH"
export GUIDES="$PWD/docs"
mkdir -p "$HOME/groove-work"
cd "$HOME/groove-work"
bash "$GUIDES/examples/experiment.sh" prepare trial
# Review trial/preview.json before running.
bash "$GUIDES/examples/experiment.sh" run trial
```

The review directory can travel independently for readback and fresh replay. Use `groove experiment run review/plan.json --out reproduced --task c001-r001` from its parent for the example replay. Keep the study folder for further analysis selections and native continuation.

## Remaining boundaries and decision

The design supports named conditions and a list of scalar values, one count column and identical saved time grids. Users choose the actual scientific fields, values, units, output schedule, sample sizes and resource limits. No trend selection, interpolation, fitting, inference, remote queue service or multidimensional optimizer was introduced. The execution backend remains bounded local Serial, including inside PBS. Parallel programs remain available via their established commands.

[43 PBS submissions](reports/experiments11/jobs.tsv) are terminal. The [diagnostic ledger](reports/experiments11/README.md) explains all six nonzero outcomes and the intentional reproductions. [Issues #735–743](reports/experiments11/qualification/issue-evidence.tsv) were resolved with pushed fixes and direct evidence. The 22 other open issues were reviewed for impact. [#641](https://github.com/LifeWorks/GROOVE/issues/641) remains a host-specific MPI constraint. [#734](https://github.com/LifeWorks/GROOVE/issues/734) belongs to the separate laptop work. No GitHub Actions run was requested or recorded on this branch. No new non-Linux artifact is offered.

At review, main still matched v1.0.0 and there was no open pull request. The later Apple integration stays separate. Only the eight original Linux deliverables belong to the 1.1.0 manifest.
