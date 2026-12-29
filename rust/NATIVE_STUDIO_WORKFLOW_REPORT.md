# Workflow evidence by user action

Each cell refers to an action and an observable result. [One illustrated
session](reports/studio07/journey/) traverses A–E in a single window.
The [gallery](reports/studio07/screenshots/) includes the inputs, states
and outputs at the boundaries between the operations.

| Gate | Evidence | Result |
|---|---|---|
| A · Project | [378727](reports/studio07/editor/), [378770](reports/studio07/dialog/), [378774](reports/studio07/journey/) | Check, edit and reopen a saved deck. Zero diagnosed. The only byte changed in the new file is 5 to 7. No change to its parent. |
| B · Run | [378742](reports/studio07/run/), [378774](reports/studio07/jobs/378774.log.txt) | Commands, logs, generated data and checkpoints match direct starts with the same coordinates and seeds. |
| C · Replicas | [378762](reports/studio07/analysis/), [378774](reports/studio07/journey/run-records-1.csv) | Seeds 123 and 124 with two jobs, distinct recorded automatic streams, explicit replay and rejection of 0 paired with 4357. Compare individual series, sample SD and SEM. |
| D · Restart | [378774](reports/studio07/journey/checkpoints.sha256), [378780](reports/studio07/upgrade/) | Exact continuation after step 2 to 6 in the edited file, to 4 in the original. Three joined histories and the saved state match continuous runs. |
| E · Recovery | [378782](reports/studio07/standalone/), [378774](reports/studio07/journey/receipts/) | Duplicate click, invalid coordinate file, readable log, cancellation after real samples and a restart from a new request. Interrupted evidence is retained. |
| F · Saved outputs | [378766](reports/studio07/explore/) | 1944 segments, a 1001-row table and 500 × 500 transition matrix. External camera checks and full numerical comparison. |
| G · Independent installation | [378782](reports/studio07/standalone/), [378779](reports/studio07/jobs/378779.log.txt) | New extraction with a space and β. Open the shipped example and render OpenGL, exercise A–E and upgrade. Explicit diagnostic without a display. [378837](reports/studio07/delivery/desktop/) repeats the interaction with the installed candidate and an empty executable search path. |
| H · Existing interfaces | [Original 44](STUDIO_FINAL_ACCEPTANCE_REPORT.md) · [Contracts](reports/studio07/delivery/contracts.tsv) · [Installed readback](reports/studio07/jobs/378853.log.txt) | Existing CLI, Tk, both Qt modes, notebook, provider and base Python paths passed. [MPI and study](reports/studio07/delivery/) results and [matched data](reports/studio07/delivery/readback/crosscheck.log.txt) meet the same criteria. |

All eight controls passed. [The candidate gallery](reports/studio07/delivery/desktop/)
pairs installed frames with the actual input, receipt and output bytes.
The broader A–G trace and unchanged file exploration controls remain
available separately. See the [interaction methods](NATIVE_STUDIO_INTERACTION_TESTS.md) and
[limitations](NATIVE_STUDIO_USABILITY_REPORT.md).
