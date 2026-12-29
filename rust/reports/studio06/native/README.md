# Native results explorer pilot

[PBS receipts](receipts.tsv) · [Revision index](jobs.tsv) · [Product](../../../studio/src/) · [Driver](../../../pbs/studio_native.pbs) · [Interaction script](../../../studio/examples/x11_smoke.rs)

PBS [378570](378570.log.txt) isolated the GUI manifest in a scratch copy
at ac6d9a43 and resolved the [lockfile](../../../studio/Cargo.lock)
from the existing offline registry. The solver and Python workspace do
not include this optional crate. The probe [script](resolve.pbs) records
its exact inputs.

PBS [378571](378571.log.txt) at 404d9d5d built a 12,470,160 byte optimized
native application on n048 in 32.431 seconds with 18 allocated CPUs.
[Direct and transitive packages](dependencies.txt) are separate from
the serial user requirements. A command without a display returned the
headless alternatives. A real Xvfb session opened the [existing count
table](../../../tests/fixtures/io05/one/DATA/), switched twice, exported,
reloaded and exited by keyboard. The test driver uses X11 events from
outside the application. Python is only used by an independent file
verifier after the window closes.

[The screenshot](view.png) shows five selected points, including
two peaks. The [CSV](counts.csv) and [SVG](counts.svg) store seconds.
All ten coordinates in each file agree numerically with the selected
source column. The preview labels sub-millisecond series in microseconds.
[The original desktop log](explorer.log.txt) reports five unrecognized
Compose entries for the system dead_hamza key. The tested shortcuts and
application worked. No Compose configuration was changed.

This is one limited read-only prototype. It does not replace editing,
trajectory playback, execution control or the full compatibility interface.
