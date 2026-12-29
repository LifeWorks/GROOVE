# GROOVE Studio 0.7.0 · scope frozen at v0.6.0

[Source audit](NATIVE_STUDIO_AUDIT.md) · [Activities](NATIVE_STUDIO_FEATURE_MATRIX.tsv) · [Progress](NATIVE_STUDIO_REMAINING_WORK.md) · [Exit criteria](NATIVE_STUDIO_DEFINITION_OF_DONE.md)

Build one eframe application in `rust/studio`. Keep the main executable
lightweight and Qt as the default. Preserve Tk, Python and both MPI
adapters. From the 0.6.0 tag develop only on `feature/native-studio`.
The first release target is a Linux x86-64 desktop. Evaluate base wheels,
native builds and actual execution separately on Windows x86-64, Intel
and Apple Silicon macOS and Linux ARM64. Record any unavailable hosts.
Only free hosted jobs for the four non-Kodiak systems are in scope.
Allow at most one retry of a host that never starts.

## Order and evidence

1. Freeze the audited operations. Define typed shared APIs for the editor,
   batch launch, progress and result access. Keep data processing in Rust.
2. Implement the application shell and add complete actions in dependency
   order. Capture real states as each operation becomes available. Avoid
   screenshots of empty pages standing in for functional tests.
3. Complete the editor, run management, histories and data views. Use the
   existing sites/replay, pair and io05 files. Independent statistics,
   exact continuation and cumulative transition types remain distinct.
4. Complete publication charts. Check exact original and selected intervals
   by reading exported data. Record the UI, off-screen image and vector
   evidence. Run A–G through external input. Preserve H with integrated
   compatibility evidence. Reuse tests unchanged wherever practical.
5. Measure installation/start, model, run control, results, plots and export
   on one host, one warm-up and three observations per timed configuration.
   Report medians and differences in scope. At most two full rounds and
   three measured optimizations with two attempts per direction. No solver
   performance study. Stop after the defined evidence is sufficient.
6. Prepare release guides before freezing, then assemble a single final
   run covering the packages, offline installs and changed paths. Target
   follow-ups only to real defects. Close the evidence and issue ledger.

All Kodiak builds, simulation, GUI driving, performance and package checks
use PBS. Compare live zeke, maggard, rose, craven, capybara and kevlishvili
capacity, queued work and launch history before submission. Save job
logs under `target/pbs/$PBS_JOBID` and scheduler output in `target/pbs-logs`.
Keep failures. Baseline launch failures on n102 and n049 warrant checking
recent receipts before using those nodes. No fixed queue priority.

Deduplicate new defects against all GitHub states first. Use independent
English issues, reference them in fixes and record verified branch commits
and job evidence before closure. Preserve unrelated changes and prior work.

No native 3D, new structure builder, cluster manager, migration of all
provider APIs, new GUI framework or subsequent release is scheduled.
No switch, merge, tag, upload to a registry or formal publication.
