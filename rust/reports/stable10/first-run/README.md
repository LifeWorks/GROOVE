# Installed example and first-run checks

[PBS 381567](../jobs/381567.log.txt) exercised the complete example with XTest. The [original hint](before-726.png) contained three missing glyphs. [#726](https://github.com/LifeWorks/GROOVE/issues/726) records the visual defect even though the run completed. The [corrected window](welcome.png) on [PBS 381584](../jobs/381584.log.txt) uses visible separators.

The desktop ran in Xvfb with software OpenGL, a new home and an empty executable search path. The [events](../../../pbs/native_first.events) requested a [new project](new-project.png), tried an [existing destination](existing.png), then created and [checked](checked.png) the example. The original file remained untouched. The [run preview](preview.png) used seed 123. All run data files matched the CLI in the same job. The [chart](analysis.png) and [export](export.png) show the selected copy number series.

[CSV](counts.csv) · [SVG](counts.svg) · [PNG](counts.png) · [Provenance](provenance.json)

The [independent readback](../../../pbs/native_first.py) compared all five times in seconds and the integer values 3, 2, 3, 2, 3 against both raw files. It also checked the SVG label in microseconds, conversion factor, PNG dimensions and source identity. These runs used development binaries before the version increment. The installed release test uses the same events.
