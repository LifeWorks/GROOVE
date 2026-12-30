# Editing local coordinates in the native window

[PBS 379486](../jobs/379486.log.txt), `d1fd17fc`. XTest opened the supplied `sites/replay/model.inp` in a real window, rotated the camera, followed its A template, changed site c to `-1.55 0.42 0.8` and saved a checked copy. The verifier compared the full source and changed copy separately. The input is a local geometry in nm. The dashed guides are offsets.

[Original](template.png) · [Rotated](rotated.png) · [Edited draft](draft-geometry.png) · [Narrow window](small-template.png)

For [#721](https://github.com/LifeWorks/GROOVE/issues/721), the same pointer controls were tested with a second process on the recorded trajectory. The before and after viewport regions changed while each view remained at its original step or selection. [Original trajectory](history.png) · [Moved trajectory](history-moved.png) · [Initial strict build failure](../jobs/379480.log.txt).

The screenshots are unmodified X11 captures from a development job. [Input actions](../../../pbs/modeling_geometry.events) and [trajectory actions](../../../pbs/modeling_camera.events) are versioned. The installed candidate has a separate check.
