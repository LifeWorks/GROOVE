# GROOVE 1.0.0 · Stable Integrated Scientific Simulation Platform

[First experiment](reports/stable10/delivery/) · [Platforms](reports/stable10/platforms/) · [Install](../docs/getting-started.md) · [Compatibility](../docs/compatibility-policy.md) · [Release notes](releases/v1.0.0.md)

**The maintainer approved [GROOVE 1.0.0](https://github.com/LifeWorks/GROOVE/releases/tag/v1.0.0) after the [candidate review](https://github.com/LifeWorks/GROOVE/commit/e1dc77c73f99bf0f37f55824c86ce49d2b993fa3).** [PBS 382045](reports/release-100/) verified the final installation instructions and unchanged files. Use the [main inventory](reports/stable10/delivery/inventory.tsv) for supported packages. Keep the [two unsigned previews](reports/stable10/delivery/previews.tsv) separate. Full desktop qualification covers Linux x86-64. Apple Silicon is unqualified. Neither hosted attempt obtained a machine. The aggregate [workflow](https://github.com/LifeWorks/GROOVE/actions/runs/52889875456/attempts/2) therefore remains marked failed.

| Revision | Purpose |
|---|---|
| [`73507500`](https://github.com/LifeWorks/GROOVE/commit/73507500166696e304679645d0d423659c08984e) | Tagged [0.9.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0) baseline |
| [`1a198898c21f0072fab608300b949dd09aff6cab`](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab) | Previous distributed program |
| [`1820bcf9a368aedaa2b65562fa4afd32ddc14c53`](https://github.com/LifeWorks/GROOVE/commit/1820bcf9a368aedaa2b65562fa4afd32ddc14c53) | Every candidate program, source archive, wheel and preview |
| [`13edf6f4552ebe19c450c87abd335aacf8da19ae`](https://github.com/LifeWorks/GROOVE/commit/13edf6f4552ebe19c450c87abd335aacf8da19ae) | Independent package verification and reporting inputs |

The program version is 1.0.0. This report preserves the original qualification results from `feature/stable-platform`. No registry or external archive was activated. The [six acceptance records](reports/stable10/tasks.tsv) account for **100 of 100 planned engineering points**. These points describe the [bounded release work](STABLE_RELEASE_PLAN.md). The separate historical workflow scores and platform limitations follow.

## What changed for a user

The installed application can create a complete writable copy of the three-file example. Start with **Create example copy…** in Studio or `groove model example --out workspace` on the command line. Choose a new directory. Keep the installed files and earlier experiments untouched. `groove doctor --json` includes the program version, packaged revision when available and advice on optional components. See the [Bash and Fish guide](../docs/first-project.md) and [the installed readback](reports/stable10/jobs/381864.log.txt).

![Real installed native analysis view after the first run](reports/stable10/delivery/screens/first/analysis.png)

The [walkthrough](reports/stable10/delivery/) shows how to check the model, run it with coordinates and seed 123, inspect the selected series and save [CSV](reports/stable10/delivery/first/counts.csv), [SVG](reports/stable10/delivery/first/counts.svg), [PNG](reports/stable10/delivery/first/counts.png) and [provenance](reports/stable10/delivery/first/provenance.json). Free site counts are 3, 2, 3, 2, 3 at 0.3 µs intervals. The CSV stores seconds. The screens come from the extracted desktop in [PBS 381764](reports/stable10/jobs/381764.log.txt). The [input record](reports/stable10/delivery/first/actions.log.txt) includes refusal to replace an existing file.

A separate test edited the run length, saved and restored a portable project, compared 23 result files and inspected the trajectory. The [same job](reports/stable10/delivery/interaction.log.txt) also exercised failed runs, cancellation, independent seeds, replay, concatenation and ensemble analysis. [The upgrade](reports/stable10/delivery/upgrade.log.txt) continued an existing 0.9.0 state. A portable model records starting data. Continuing a saved stream requires its checkpoint.

## Scientific continuity

- [The product delta](https://github.com/LifeWorks/GROOVE/compare/73507500166696e304679645d0d423659c08984e...1820bcf9a368aedaa2b65562fa4afd32ddc14c53) in Rust implementation directories is confined to model examples, installation diagnostics and the Studio welcome and snapshot paths. The simulation engine, random draws, file layouts, restart and parallel algorithms are unchanged. [381864](reports/stable10/jobs/381864.log.txt) checked the source boundary, installed public commands, error cases and structured output.
- [381606](reports/stable10/jobs/381606.log.txt) and [381813](reports/stable10/jobs/381813.log.txt) ran the same reversible state-change input on gpu015, 108 particles, seed 123, 20,000,000 iterations. At absolute iteration 10,000,000 the older checkpoint provided a continuation for the new program. Both complete runs and the upgraded run produced the same [final checkpoint and series digests](reports/stable10/delivery/continuity.tsv). The [40,001 stored observations](reports/stable10/delivery/long-counts.csv.gz) preserve 108 particles throughout the two simulated seconds, ending at 45 and 63. This test establishes deterministic continuity on this input.
- [The single combined regression](reports/stable10/regression/) completed in parts after a fixture error and a recovery bookkeeping error. [381950](reports/stable10/jobs/381950.log.txt) reconciled all 32 target summaries against the tagged release by [target, name and prior outcome](reports/stable10/delivery/serial-checks.tsv). 1,129 earlier passes and 63 earlier ignores were preserved. One new example passed, bringing the total to 1,130 passes. No failed run was dropped and no ignore was counted as a pass.
- [All 44 inherited workflow definitions and 173 historical points](reports/stable10/delivery/contracts.tsv) are preserved. 41 rows have additional candidate evidence. X07 retains the scheduler lifecycle record, P06 the earlier finite timing study and P07 the existing upstream tracking. No new speed claim follows from this release.
- [381815](reports/stable10/jobs/381815.log.txt) checked the installed [12 integration cases](reports/stable10/delivery/cases.tsv), upgrade, migration, Qt, Tk, notebook, external viewers and numerical comparisons. The [CLI](reports/stable10/delivery/cli.json) and [Python](reports/stable10/delivery/python.json) project records agree. The ten native exports, five-frame replay and three joined tables are also covered by [381747](reports/stable10/jobs/381747.log.txt).
- [381771](reports/stable10/jobs/381771.log.txt) and [381770](reports/stable10/jobs/381770.log.txt) verified Open MPI 4.1.8 and 5.0.8, rank changes, both adapters, hybrid continuation and output merging. [381818](reports/stable10/jobs/381818.log.txt) matched deterministic serial, Rayon, MPI and hybrid studies. [381772](reports/stable10/jobs/381772.log.txt) verified the offline parallel source. This cycle retained the earlier distributed scientific evidence and MPI choices.

## What stays optional

The serial tools need no Python or MPI. The Linux desktop requires a graphical X11 and OpenGL environment. It ran in an isolated prefix with a restricted program search path. See the [loaded libraries](reports/stable10/delivery/graphics.txt) and [diagnostic without a display](reports/stable10/delivery/no-display.txt). This tests application independence on a host with other software installed.

`groove studio` still prefers the installed native application and `groove gui` keeps the Qt entry. The base `groove-nerdss` wheel, imported as `groove`, does not include a simulator. Four of the 16 original top-level Python APIs have independent routes. The other 12 retain their optional ioNERDSS 2.2.5 dependency for full behavior. M09 and M10 keep their earlier exclusions. [381768](reports/stable10/jobs/381768.log.txt) checked the Linux wheel in five interpreters and a full offline installation using an existing local wheelhouse. The optional scientific wheelhouse is not included in the public package set.

The [1.x policy](../docs/compatibility-policy.md) defines upgrade, file, JSON, deprecation and replay expectations. [381686](reports/stable10/jobs/381686.log.txt) validated [citation metadata](../CITATION.cff), dependency locks and the packaged guide set. See [citation guidance](../docs/citing.md) and [maintenance decisions](RELEASE_MAINTENANCE.md).

| Original Python names | Full behavior |
|---|---|
| `Analyzer`, `Simulation`, `convert_simularium`, `render_trajectory_movie` | Independent GROOVE routes. Optional Python and media tools can still be needed. |
| `System`, `platonic_solid_generator`, `build_system_from_plat`, `build_system_from_pdb` | The original constructor and builders remain optional provider features. Read saved data with `SystemRecords` in the base environment. |
| `prepare_structure_validation_for_system`, `compare_structure_to_design`, `StructureValidationConfig`, `StructureValidationArtifacts`, `StructureAlignmentResult` | The provider remains necessary for these specialist interfaces. |
| `ODEPipelineConfig`, `run_ode_pipeline`, `visualize_trajectory_ovito` | The original pipeline and OVITO entry use the provider. |

See [the public routes](python/python/groove/__init__.py), [version pin](python/python/groove/compat.py) and [migration guide](../docs/migrating-from-ionerdss.md).

## Evidence and limitations

[The issue ledger](ISSUE_RESOLUTION_AUDIT.md) preserves eight new fixes and [21 inherited open items](reports/stable10/open.tsv). [381998](reports/stable10/jobs/381998.log.txt) matched 732 GitHub states, 2,957 pinned source and evidence paths and all eight closure comments. No open issue blocks this candidate.

| Original problem | Resolution |
|---|---|
| [#726](https://github.com/LifeWorks/GROOVE/issues/726) | Three missing glyphs on the welcome screen. [Both images](reports/stable10/first-run/) show the correction. |
| [#727](https://github.com/LifeWorks/GROOVE/issues/727) | The installed cross-version comparison read stale folder names. [381747](reports/stable10/jobs/381747.log.txt) retains the failure and successful comparison. |
| [#728](https://github.com/LifeWorks/GROOVE/issues/728), [#729](https://github.com/LifeWorks/GROOVE/issues/729) | [381774 and 381811](reports/stable10/regression/) ended with 101 and 1. The repairs covered the test fixture and missing-suite calculation. [381828](reports/stable10/jobs/381828.log.txt) completed the remaining targets without rerunning accepted suites. |
| [#730](https://github.com/LifeWorks/GROOVE/issues/730), [#731](https://github.com/LifeWorks/GROOVE/issues/731), [#733](https://github.com/LifeWorks/GROOVE/issues/733) | [Windows controls](reports/stable10/windows/) distinguish a failed input attempt, invalid workflow syntax and equivalent Windows paths. Actions 52892693038 passed using the original ZIP. [381988](reports/stable10/jobs/381988.log.txt) compared raw uploads and independent numeric files. |
| [#732](https://github.com/LifeWorks/GROOVE/issues/732) | [381942](reports/stable10/jobs/381942.log.txt) ended with 1. After identifying the exact new workflow test in the frozen source, [381950](reports/stable10/jobs/381950.log.txt) reconciled the stored transcripts. |

## Files prepared for review

[Initial Kodiak collection](reports/stable10/jobs/381812.log.txt) · [Hosted results](reports/stable10/platforms/) · [Handoff 382003](reports/stable10/jobs/382003.log.txt) · [Independent verification 382004](reports/stable10/jobs/382004.log.txt) · [All PBS jobs](reports/stable10/jobs/index.tsv)

| Group | Count | Bytes | Files and digests |
|---|---:|---:|---|
| Main | 11 | 153,039,281 | [Inventory](reports/stable10/delivery/inventory.tsv) · [SHA256SUMS](reports/stable10/delivery/SHA256SUMS) |
| Unsigned desktop previews | 2 | 26,781,516 | [Inventory](reports/stable10/delivery/previews.tsv) · [preview-SHA256SUMS](reports/stable10/delivery/preview-SHA256SUMS) |

The [build receipt](reports/stable10/delivery/BUILD.txt) identifies the immutable source. The [physical jobs](reports/stable10/delivery/platform-jobs.tsv) identify the original machines and carried-forward Actions IDs. The collection contains Linux serial, native desktop, Open MPI 4 and 5, offline parallel and desktop source, Python source and installer, and four verified base wheels. Desktop previews are stored separately. No Mac desktop is included.

The [handoff log](reports/stable10/jobs/382003.log.txt) reports the original Windows display-only result. The [later, independent Windows session](reports/stable10/windows/52892693038/result.json) exercised exactly the same ZIP, including the input workflow and export. [382004](reports/stable10/jobs/382004.log.txt) verified the match before staging the preview. This supplementary evidence does not change the original job status.

For a local review, see the [recovery record](MAINTENANCE_RECOVERY.md) for storage paths and verification commands. The [release record](reports/release-100/) matches the qualified files to their two separate manifests.
