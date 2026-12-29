# Installed comparisons before candidate selection

## Source scope · [#701](https://github.com/LifeWorks/GROOVE/issues/701)

[378815](../jobs/378815.log.txt) records the 19 source files and exact
object IDs reviewed since 0.6.0. The old 0.5 to 0.6 source gate still
runs. No additional edits are allowed to `rust/src` and `rust/python/src`
after the [reviewed code](https://github.com/LifeWorks/GROOVE/compare/v0.6.0...58a8dee84eb818ec115b1c741da68a07232258bd).
The [guard](../../../pbs/native_sources.sh) separately requires an
identical accepted 44-row register and unchanged MPI and Rayon sources.

* Input changes route warnings to diagnostics and expose typed draft
  and field operations. The CLI gets the same notices from the model.
* Batch adds a read-only plan and shared progress. Python binds it.
* Postprocessing exposes existing joins, discovery, CSV parsing and
  history access, with cancellation and summed series.
* The workflow dispatcher adds the explicit Qt selector while preserving
  the existing default. The solver, RNG, checkpoint and MPI code did
  not change. [Shared API tests](../../../SHARED_WORKFLOW_API.md) cover
  these integration points.

## Upgrade · [#702](https://github.com/LifeWorks/GROOVE/issues/702)

The published package directory contains four wheel files. A wildcard
as one installer argument actually supplies four. [PBS 378816](../jobs/378816.log.txt)
checked all four digests, selected exactly the CPython ABI3 manylinux
2.34 x86-64 wheel, installed 0.6.0 and upgraded the prefix offline to
the [development wheel](../jobs/378772.log.txt). Installed model,
data, dependency, exception, metadata and [migration](upgraded.json)
checks passed. The [same script](../../../pbs/studio_upgrade_wheel.sh)
runs against the frozen wheel in the integrated pass.

## Vector readback · [#703](https://github.com/LifeWorks/GROOVE/issues/703)

[PBS 378811](../jobs/378811.log.txt) stopped during warm-up, before
any measured trial. The [trace](events.txt), [partial warm-up](warmup.tsv),
[original CSV](counts.csv) and [original SVG](counts.svg) show a data
polyline with 1,001 vertices followed by a two-point swatch below
the axes in the same group. The verifier had assumed just one line.
[PBS 378813](../jobs/378813.log.txt) read the saved outputs without
rerunning a simulation. It checked the label, stroke, location and
orientation of the swatch and compared the complete polyline to the
projection of all observations with the same four-place display
rounding. The CSV rows matched exactly in all three clients.

All original files remain under the respective `target/pbs/<job>.bcm11`
directories. These records include unsuccessful runs. The measured
comparison is a separate job.
