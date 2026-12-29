# Installed window controls and draft editing

The early desktop build still identifies itself as 0.6.0. These are
development observations, separate from release acceptance. All windows
were captured from Xvfb by an external [XTest client](../../../studio/examples/x11_drive.rs).
The client sent [these actions](../../../pbs/native_editor.events).
The application ran under a cleared environment with an empty PATH, a
private HOME, the X display and a software GL driver. ImageMagick ran in
the driver process. No Python code was used by the application.

| Job | Observation |
|---|---|
| [378723](../jobs/378723.log.txt), [378724](../jobs/378724.log.txt) | The first draft needed egui ID and dropped file API adjustments. A second submission accidentally retained the old revision after a local whitespace check. Both failed before interaction. |
| [378725](../jobs/378725.log.txt) | The old explorer smoke test passed. The [proposed file](failed-save.png) never saved on Enter. [Console](failed-console.png) and navigation actions revealed poor contrast and missing symbols. |
| [378727](../jobs/378727.log.txt) | [06c35b62](https://github.com/LifeWorks/GROOVE/commit/06c35b62c0956dfdba51bbd02847d28b38ca954d) passed the existing smoke test and [the full editor trace](interaction.log.txt). The [new file](model-edited.inp) differs from [the untouched file](original.inp) only in the requested change of nItr from 5 to 7. The new absolute final index is 6. |

## Readback

* [Welcome](screens/welcome.png), [project](screens/project.png) and
  [editor](screens/editor.png) show the resolved path with a space and β.
* [#686](https://github.com/LifeWorks/GROOVE/issues/686) used Enter
  without altering the proposed name in [Save copy](screens/save.png).
  The draft initially failed at zero, was corrected, undone and redone,
  [checked](screens/check.png), saved and [rechecked](screens/checked-copy.png).
* [#687](https://github.com/LifeWorks/GROOVE/issues/687) verified readable
  activity text with visible errors in [light](screens/invalid.png) and
  [dark](screens/dark.png) mode. The control suggests line 2.
* [#688](https://github.com/LifeWorks/GROOVE/issues/688) verified the INP
  and MOL markers, Parent folder and Configure run labels using the bundled
  font. The experiment was also [resized](screens/resized.png).
* The X11 host emitted compose-table warnings for dead_hamza. These did
  not affect the exercised keyboard controls. The test does not qualify
  every international input method.

The editor interface also received [direct tests](../jobs/378714.log.txt)
for external modifications, checked copies, comments, CRLF, backups,
invalid data and template validation.
