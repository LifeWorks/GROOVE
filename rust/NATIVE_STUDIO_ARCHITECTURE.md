# Native Studio architecture

The desktop is an opt-in Cargo workspace at [studio](studio/). The
dependency direction is from the binary to the Rust library, like the
Python extension. Core has no GUI, serialization crate, interpreter,
parallel runtime or window system dependency. Keep simulation in a
separate process. The executable in the same package is preferred.
Pass actual argument vectors to the batch runner. Never execute a
formatted command preview.

## Ownership

* The event loop owns user selections, a document with undo history,
  visible views and outstanding task handles. Loading or refreshing a
  document replaces its previous generation. A stale worker cannot publish
  data into another project. Expensive reads and exports run off the UI
  thread. Retain a snapshot of the complete table while drawing a preview.
* The [shared APIs](SHARED_WORKFLOW_API.md) validate input, build the
  command and perform the science. Worker results cross the boundary as
  data or a diagnostic. A run object owns a cancellation flag until the
  worker has joined the children. Do not tie the process lifetime to the
  currently displayed tab.
* The project directory remains the primary record. Work directly with
  native .inp, .mol, DATA, run.json, groove.input and output.log files.
  A new continuation has its own directory and checkpoint. Selected
  independent tables use the common count grid and sample moments.
* Rust handles input, result discovery, statistics, charts and export.
  Only the optional Studio lock contains eframe, egui_plot, getrandom,
  serde_json and the rasterization dependencies. The first Linux target
  uses X11 and GL. The legacy Python desktop has no dependency on this
  executable. Its Qt and Tk paths and the serial command remain intact.

## Evidence

PBS [378712](reports/studio07/jobs/378712.log.txt) resolved the optional
lock offline, collected notices and retained the preview control. PBS
[378714](reports/studio07/jobs/378714.log.txt) compiled the core and
bindings independently, exercised draft checks and verified real child
execution, progress and interruption. The [X11 session](reports/studio07/delivery/desktop/) and
[installed-client comparison](reports/studio07/delivery/readback/crosscheck.log.txt)
supply external input and distribution evidence on the frozen candidate.
See the [source audit](NATIVE_STUDIO_AUDIT.md) for the 21 of 29
required operations with existing Rust functionality to reuse. This is
a count of capabilities across layers. It cannot measure shared lines of code.
