# Local simulation and native restart

[Interactive evidence and direct comparisons](reports/studio07/run/) · [Shared API](SHARED_WORKFLOW_API.md)

[Config](studio/src/run.rs) builds a typed Batch. Preview chooses seeds
once, checks staged destinations, resolves the actual model and coordinates,
runs the shared parser, and restores the checkpoint for a continuation.
The user sees absolute indices from 0 to nItr − 1, source time step in
microseconds, compatibility notes, selected streams and the argument
vectors for the staged working directories. Starting with a changed
configuration requires another preview. A changed input text is rejected.

The default policy generates distinct nonzero seeds and records them.
By index is the reproducible Batch sequence. First seed and explicit
list call the same Rust validation, including 0 and 4357 equivalence.
Replaying a fresh receipt selects the staged deck, original coordinates,
profile, original seed and optional endpoint in another output directory.
An actual continuation selects the saved stream without a fresh seed.
Keep the run tree with its inputs, run.json, groove.input and DATA.
Use the CLI for historical C++ or standalone states.

[Execution](src/batch/execute.rs) owns local solver processes. Stop
signals the active batch, waits for the child and publishes the journal.
The [monitor](studio/src/run_ui.rs) shows completion, failure or cancellation
from receipts, the most recent log text and the last sampled step.
Sparse output or buffered writes can leave the percentage unchanged.
A startup at step 0 does not imply a hung task. Long progress checks
are sampled, with separate tests of the measured 50 percent point on
[378741](reports/studio07/jobs/378741.log.txt). The central pages never
own the running task. Closing while active offers return or stop and wait.

[Join](studio/src/history.rs) walks saved checkpoint links within a
replica, checks the staged checkpoint against the original, follows
complete records and keeps old segments. Counts, observables and
histogram are joined with the existing complete-record boundary check.
Only a matching first frame is removed. The new DATA directory appears
after successful joins. Failed joins retain partial files separately.
Cumulative transition data stays in each segment.

[378742](reports/studio07/jobs/378742.log.txt) tested the serial desktop.
Rayon uses a separate executable and worker count. MPI and hybrid
execution stay in their existing launchers and scheduler tools. No
cluster submissions or queue configuration originate from the desktop.
