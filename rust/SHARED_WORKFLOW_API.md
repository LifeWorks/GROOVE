# Shared workflow API

Paths below are relative to this directory. [PBS 378714](reports/studio07/jobs/378714.log.txt)
ran 14 Rust workflow tests, the installed-interface cancellation test
against the local extension and the same sampled progress case in Python
at [f85ba72f](https://github.com/LifeWorks/GROOVE/commit/f85ba72f32a498fd6eca798e230d6d75c865c094).

| Path | Entry | Contract and benefit |
|---|---|---|
| [Drafts](src/input/editor/draft.rs) | `editor::check_draft` | Parse unsaved text relative to the proposed destination. Use the resolver and selected dialect. Return type and reaction counts, absolute final index, time step and notices. A successful parse says nothing about a run having completed. |
| [Diagnostics](src/describe.rs) | `Model::compatibility_notes` | Same transition and experimental messages as the command line. Capture input warnings on the checking thread and retain console output on ordinary loads. |
| [Structured editing](src/input/editor.rs) | `Inventory::parse`, `replace_value`, `save_draft` | Reuse field offsets for a single occurrence without rewriting comments or line endings. Validate before committing a new name. Explicit replacement makes an independent numbered backup. Reject external changes. |
| [Execution](src/batch/preview.rs) | `Batch::streams` and `Batch::preview` | Resolve the executable and use the same plans as `run_with_stop`. No files or launches during preview. Preserve effective-seed equivalence, configured order and inherited state. The command is relative to the staged snapshot. |
| [Monitor](python/src/batch.rs) | `batch::sampled_progress` | Use the last complete count timestamp in the 64 KiB tail, seconds on disk and microseconds per step. Sparse output gives a sample estimate only. Use the receipt for final state. Python and the desktop share this calculation. |
| [Tables](src/bin/nerdss-data/tables/history.rs) | `copy_numbers_until`, `observables_until` and `Histogram::read_until` | Read unsigned copies, signed observations and sparse composition frames. Allow cooperative cancellation between records. The original `copy_numbers` and `Histogram::read` signatures remain available. |
| [Segments](src/bin/nerdss-data/join.rs) | `join_segments` | Typed selector for the same join used by the CLI. Match complete boundary records, remove only the common initial sample and preserve repeated timestamps. |
| [Statistics](src/bin/nerdss-data/tables/ensemble.rs) | `ensemble` | Require independent files and aligned printed time rows. Use sample standard deviation with denominator n−1 and SEM equal to SD divided by √n. |
| [Directory](src/bin/nerdss-data/discovery.rs) | `discover_until` | Stops between entries or directories. Discard a cancelled collection, preserve the existing file order and depth rules on a complete read. |
| [Frames](src/bin/nerdss-data/tables/history.rs) | `Histogram::frequencies` and `sum_columns` | Reuse whole-complex size counts and checked integer column addition. |
| [Tracked history](src/bin/nerdss-data/transitions.rs) | `transition_snapshot` | One tracked type, same cumulative and window selection as the respective data commands. |
| [CSV](src/workflow/chart.rs) | `workflow::csv_fields` | Use the existing quote rules in numerical table imports. |

These interfaces do not add a new solver or substitute new definitions for
statistics. See [the GUI run comparisons](NATIVE_SIMULATION_MANAGER_REPORT.md),
[large and saved data](NATIVE_ANALYSIS_REPORT.md) and [export checks](NATIVE_PLOTTING_REPORT.md).
