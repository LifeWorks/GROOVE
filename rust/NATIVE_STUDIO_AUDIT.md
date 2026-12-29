# Native desktop audit · 0.7.0

[Operation register](NATIVE_STUDIO_FEATURE_MATRIX.tsv) · [Acceptance](NATIVE_STUDIO_DEFINITION_OF_DONE.md) · [Plan](NATIVE_STUDIO_PLAN.md)

The source baseline is [v0.6.0](https://github.com/LifeWorks/GROOVE/tree/06935ab13558e8769b3fad7bcf8b5ace77acb8d6).
Paths in the register start in `rust/`. Baseline PBS IDs identify the
nearest available reference or control, including tests of the equivalent
non-native route. Only A describes a demonstrated native interaction.
A new job and revision are required for a changed path.

## Findings

Of 29 required interactions, 3 exist in the installed preview (A), 10 can
bind to typed Rust operations (B), 8 need a small reusable boundary (C)
and 8 need application logic or desktop controls (D). Four specialist
routes stay available (E). Two extensions are excluded (F). The combined
M09/M10 row carries the historical unverified designation (H).
These counts describe work with very different costs. The separate
[weights](NATIVE_STUDIO_REMAINING_WORK.md) cover this release only.
S means a direct integration, M requires an adapter or new interaction,
and L needs several components and a live test. Risk H marks a scientific
or provenance-sensitive decision. M marks workflow risk and L presentation.

* [Dispatch](src/workflow.rs) sends the default studio and gui paths to
  [desktop.py](python/python/groove/desktop.py). Tk creates new templates
  and inputs using [gui.py](../gui.py). Qt chooses GROOVE widgets when
  the pinned provider is absent. In a compatibility environment it uses
  the upstream layout. [Window](python/python/groove/_qt.py) and Runner
  still orchestrate both Qt configurations. Only the explicit native flag
  starts the Rust sibling. Preserve the routes and optional installs.
* [Edit copy](python/python/groove/_widgets.py) writes a new file,
  then checks its contents through PyO3 and `Model::load`. The existing
  [editor](src/input/editor.rs) inventories fields and validates resolved
  edits, but its in-process draft checks and line rewriting need a public
  path. Checking a draft must resolve templates beside the proposed
  destination. Retain the parser, units and profile. The edit history,
  file browser, dirty prompt, and recoverable replacement belong to Studio.
* [Qt](python/python/groove/_qt.py) chooses an explicit seed or a new
  nonzero seed. [Launch](python/src/batch.rs) delegates to
  [Batch](src/batch.rs). Absence of an explicit seed in that lower layer
  means index-based seeding. Choose the desktop policy explicitly. Use
  the core equivalence rule for 0 and 4357. A fresh batch owns separate
  output directories, input snapshots, run.json and output.log. A
  [continuation](src/batch/snapshot.rs) takes its state from that lineage.
  [Execution](src/batch/execute.rs) already joins child processes before
  publishing final receipts and handles cancellation. Preserve this flow.
* [Progress](python/python/groove/nerdss_simulation/simulation.py) reads
  the journal, step limit, time step and last available table row. It is
  sampled. Do not fabricate exact live steps or completion from elapsed
  time. Use a shared Rust calculation with final receipt authority.
  The [study driver](tools/groove-study) remains a separate Python standard
  library program on Linux. No native batch needs it.
* [Explorer](studio/src/main.rs) discovers DATA directories and reads
  a single [count table](studio/src/results.rs) in a worker. It cannot
  open an input, launch a simulation or inspect a failed journal.
  Its SVG export constructs workflow arguments. The underlying
  [readers](src/bin/nerdss-data/) already separate independent estimates,
  rank totals and sequential joins. Qt's copy chart adds selected columns
  in Python. Its complex chart uses sparse Histogram. Reuse the
  established grid, sample SD, SEM and shared-endpoint tests. Make
  multi-type transitions and lifetime samples available as advanced
  tables with a selected type. Keep specialist viewers and 3D playback in Qt.
* The [native workspace](studio/Cargo.toml) has a separate lock and X11
  and OpenGL dependencies. The main serial workspace has no third-party
  crate requirement. [The old bundle](pbs/studio_bundle.sh) contains
  a standalone viewer only. A usable workstation needs the matching
  solver and reader, guides, notices and examples. The former Linux wheel,
  source installer and serial archive have separate version checks.
  A working base wheel on another platform does not qualify the desktop.

## Reused references

[Qt, Tk and cancellation](reports/studio06/desktop/) on 378572,
[profiles](reports/studio06/profiles/) on 378516, [X11 interactions](reports/studio06/native/)
on 378570–71, [diagnostics](reports/studio06/doctor/) on 378573–74 and
[timings](reports/studio06/performance/) on 378582 provide the control.
The 45 ms preview covered fewer operations than the 1.20 s Qt window.
[Installation and contracts](reports/studio06/delivery/) cover 378593–603
and 378607–08. [Study requirements](reports/studio06/study-driver/),
[issue receipts](reports/studio06/issue-check/), [manifest](reports/studio06/handoff/)
and [publication](reports/release-060/) retain 378601, 378609, 378663
and 378685. The 44 contracts and 16 names have independent denominators.
No solver or upstream migration is re-opened here.
