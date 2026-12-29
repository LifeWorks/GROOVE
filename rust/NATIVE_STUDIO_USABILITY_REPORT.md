# Usability observations

The [window collection](reports/studio07/screenshots/) covers the areas
defined in the [layout](NATIVE_STUDIO_UI_DESIGN.md). These observations
come from real window interactions, not a study of human participants.
No general screen-reader, multi-monitor or hardware-driver certification
is implied.

| Question | Observation |
|---|---|
| Can a new user find a starting point? | The [shipped example](reports/studio07/standalone/installed-welcome.png) opens directly by click in PBS 378782. Users can also enter a path or use a directory browser. |
| Can a user recover from an invalid edit? | [Field, source, changes and confirmation](reports/studio07/dialog/) preserve a draft across navigation. A check shows the original error. Save copy is the default. Existing files require confirmation and a backup. |
| How are background operations presented? | [Active screen](reports/studio07/standalone/running.png) shows a sampled index, elapsed time and log state. A sparse solver can appear at zero until the first write. Cancelling a read keeps controls available. Closing during a run requires a decision. |
| Are the scientific controls visible? | The [preview](reports/studio07/screenshots/preview.png) displays coordinates, seed policy, range, commands and solver notices. Long text fields scroll. Run records preserve the exact arguments. The [table](reports/studio07/screenshots/results.png) identifies columns and time in seconds before plotting. |
| What about accessibility? | [The early resize](reports/studio07/editor/screens/resized.png), [dark theme](reports/studio07/screenshots/dark.png), text error states, selected tabs and keyboard actions are exercised. Closely overlapping curves can be hidden independently. Test titles and screenshots use the standard virtual display scale. |

The [early trace](reports/studio07/editor/) documents save, text and
style corrections. [Later failures](reports/studio07/dialog/) led to
keypress-time modifier handling and guarding active modal dialogs.
Large file, refresh, zoom and reset findings are [recorded separately](reports/studio07/explore/).
Underlying dataset size, network filesystem latency and graphics drivers
still affect responsiveness. A blocking read may finish before a cancelled
worker exits. Changes to saved project settings and experimental results
remain explicit actions.
