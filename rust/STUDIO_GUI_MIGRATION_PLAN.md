# Desktop migration boundary

* Keep `groove gui`, its `groove studio` alias and the Tk editor. The
  installed desktop profile supplies the GROOVE layouts. A compatible
  provider installation preserves its original widgets and specialized
  workflow. Both use the same launcher and saved-frame reader.
* Offer the standalone `groove-studio` preview through `--native` where
  installed. Keep its workspace independent from the base CLI and wheel.
  It loads completed results, never starts a simulation, and exports into
  a new directory only after an explicit action.
* Consider extending the native UI only if users need standalone editing,
  execution or trajectory navigation. Measure real deployment problems,
  review accessible input and 3D needs and compare against the [current
  interactions](reports/studio06/desktop/). Require the same seed,
  cancellation, saved-state, time-label and export checks before any
  replacement. Do not remove existing entry points without authorization.

The [one allowed prototype](reports/studio06/native/) is complete.
This recommendation schedules no additional implementation.
