# Three retained desktop routes

[PBS 378572](receipts.tsv) at [fc916d0b](jobs.tsv) installed fresh
desktop and full environments from the same offline repository. See
[resolution details](profiles.tsv), [direct requirements](direct.txt),
[call sites](edges.tsv), [driver](../../../python/tests/pygui.py)
and [output](378572.log.txt).

* In the [independent desktop](window.png) no provider, pandas or
  SciPy was present. The test opened a model, checked a separate
  edited copy and reopened the unmodified original. It launched a
  real simulation with seed 123, matched three files byte for byte
  against the direct run, tested distinct automatic seeds and cancelled
  a controlled waiting child with a saved receipt. A close request
  during the active job left its controls available.
* [Copy numbers](copy.png) matched five known values and times.
  [Sum CSV](sum.csv) and [sum chart](sum.png) captured the same
  two-column selection. The test checked a late composition with an
  empty intermediate frame in [the saved table](complex.csv).
  [Playback](playback.png) advanced, paused, resumed and closed. All nine
  positions in the last frame matched the fixture. Non-contiguous steps
  used physical time derived from the actual saved iterations.
* Tk generated inputs and ran both validation routes. A missing display
  gave an actionable message. The full installation exercised the old
  Qt integration, including the [#672 control](https://github.com/LifeWorks/GROOVE/issues/672)
  and the corrected selector. Images and CSV files here come from the
  standalone route. Original files in the individual job directories
  retain their line endings.

Compare [the native explorer](../native/) on its narrower workflow.
