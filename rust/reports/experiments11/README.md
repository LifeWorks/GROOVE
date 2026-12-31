# Parameter studies · evidence index

All runs here used the bundled replay example and one nine-task mapping. A repeated control or a second interface never contributes a new independent sample. The [frozen matrix](../../EXPERIMENTS_MATRIX.tsv) separates staged checks from package qualification. The first development builds still reported 1.0.0. The full Git revision on each log identifies the actual sources.

## Targeted evidence

| PBS | Evidence |
|---|---|
| [382103](382103.log.txt), [382108](382108.log.txt), [382181](382181.log.txt) | Released CLI pilot, editable snapshots, frozen seeds and preview checks |
| [382136](382136.log.txt), [382137](382137.log.txt) | First build failure and corrected execution, controlled failure, cancellation, repeated recovery, native continuation and replay |
| [382171](382171.log.txt), [382175](382175.log.txt) | Fixed arithmetic and direct solver, ensemble, sequential, concurrent and readback controls |
| [382178](382178.log.txt), [382179](382179.log.txt) | Reproduced interrupted-owner attribution, then checked verified replacement |
| [382182](382182.log.txt), [382186](382186.log.txt) | Display and initial XTest run. [Original display diagnostics](diagnostics/) |
| [382191](382191.log.txt), [382193](382193.log.txt) | Lost coordinator reproduction and five X11 sessions after the corrections. [Events](interaction/) and [screens](screens/) |
| [382188](382188.log.txt), [382192](382192.log.txt) | Missing source links, then fresh Python environments, live and exported data and [executed notebook](controls/executed-experiments.ipynb) |

[382197](382197.log.txt) reproduced the unassigned task tree and mismatched terminal label. [382198](382198.log.txt) rejected both while preserving the complete comparison after relocating the nine originals. The fixtures are scratch copies.

[382201](382201.log.txt) verified locked dependencies and citation, reproduced #742, checked the CLI contract against the released v1.0.0 program and replayed the portable export into a new directory.

[382205](382205.log.txt) ran the Bash and Fish tutorials and the scientific source review. The frozen plans and all three tables and the SVG matched PBS 382175.

## Review the data

PBS 382175 produced the [portable plan](controls/plan.json), [observations](controls/observations.csv), [group statistics](controls/summary.csv), [slopes](controls/sensitivity.csv), [analysis record](controls/comparison.json) and [vector figure](controls/comparison.svg). These are individual evidence files. Use the tutorial to generate the full export with its execution ledger. See [the plan](../../EXPERIMENTS_PLAN.md) for scientific scope. Original logs, failed runs and complete task trees remain on Kodiak under `target/pbs/<number>.bcm11/` in the experiments11 worktree. Scheduler output lives in `target/pbs-logs/` and selection snapshots in `target/verify11/`.

[382206](382206.log.txt) verified both prepared guide sets, versioned installation prefixes, local section targets and the original example in Bash and Fish. See the [pinned qualification steps](../../EXPERIMENTS_PLAN.md#candidate-qualification-sequence) for the installed checks.

## Frozen program and first packaging pass

- [382208](382208.log.txt) verified 44 original workflow records, the source change boundary, MPI selection, formatting, lint, offline tests and documentation, clean installation and a step 17 → 39 restart. [Default test inventory](382208.tests.txt) records 1,135 passed, zero failures and 63 previously opted-out tests across 33 results. The separate selection suite passed two tests. No new large statistical runs.
- [382209](382209.scheduler.txt) and [382211](382211.scheduler.txt) reached system hold before script startup on n050. Each job was submitted once. PBS attempted to start it 21 times. The redundant held jobs were removed after preserving status. See [#407](https://github.com/LifeWorks/GROOVE/issues/407). Replacement [Serial](382214.log.txt), [MPI 5](382215.log.txt), [MPI 4](382210.log.txt) and [parallel source](382212.log.txt) checks passed.
- [382213](382213.log.txt) could use four interpreters on n098. System Python 3.11 was absent so the five-interpreter requirement correctly failed. [382223](382223.log.txt) passed all five on n051.
- [382207](382207.log.txt) completed Studio, experiment and upgrade sessions but failed in the [original terminal block](diagnostics/382207.check.sh.txt). [#743](https://github.com/LifeWorks/GROOVE/issues/743) tracks a 1.0.0 pattern in the 1.1.0 guide. [382222](382222.log.txt) passed the standalone example. The installed desktop and PBS runs agreed on the plan and analysis. PBS 382175 has a different, intentional source list in its comparison JSON because it joined a continuation. The observations, summary, slopes and figure matched exactly.
- [382231](382231.log.txt) validated the corrected selector in both guide sets, 491 and 167 local links, and the literal first-project examples. Use only the subsequent package set. See the [source comparison](https://github.com/LifeWorks/GROOVE/compare/2c41dd50205d7f66e973a9295e2f90760b69b0f3...ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37).

## Corrected candidate

[Review the installed workflow](qualification/README.md) · [All PBS outcomes](jobs.tsv) · [Package files](artifacts.tsv) · [SHA256SUMS](SHA256SUMS)

| Package or operation | PBS record |
|---|---|
| Desktop, offline source, X11, upgrade and literal installation tutorial | [382232](382232.log.txt) |
| Serial, Open MPI 4 and Open MPI 5 | [382233](382233.log.txt), [382234](382234.log.txt), [382235](382235.log.txt) |
| Offline parallel source | [382236](382236.log.txt) |
| Python source, locked build, one Linux wheel, five CPython installations | [382237](382237.log.txt) |
| Two-worker PBS example on the frozen plan | [382242](382242.log.txt) |
| All eight candidate files and their manifest | [382247](382247.log.txt) |
| Installed study, including six driver tests and four execution modes | [382251](382251.log.txt) |
| Reopen the experiment in the installed CLI, Python and Jupyter | [382253](382253.log.txt) |

[382252](382252.log.txt) completed the compatibility pass, including [all 12 named cases](qualification/cases.tsv), [independent client comparison](qualification/crosscheck.log.txt), [guide commands](qualification/guide-checks.txt) and [profile checks](qualification/studio-checks.txt). See the [44 retained contracts](compatibility.tsv). The supporting job column combines source checks with selected integration evidence. The older acceptance fields and original evidence are carried forward. P06 has no new timing run.

The register covers **43 submissions**. Of these, 37 exited zero, including diagnostic reproductions with explicit assertions of the original problem. The other six are 382136, 382188, 382207, 382209, 382211 and 382213. All are retained above with a corrected or replacement result. Two never entered the script. The [issue register](qualification/issue-evidence.tsv) links the nine fixes to their verification records. No hosted platform job was submitted.

The installed packages have one build revision, `ee2ac44c38bd94f4c19bf83bc75a3dfd37b4ee37`. [382247](382247.log.txt) checked every builder digest and the assembled eight-line manifest. [382252](382252.log.txt) and [382253](382253.log.txt) verified the files on readback. The manifest digest is `aef08edc4a8c5e311bf4eedef802a6973b33179e0331aa6538d038f1c098adeb`. Keep the private wheelhouse off the public distribution list.
