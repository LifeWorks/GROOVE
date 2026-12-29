# Independent desktop trial

[378782 output](../jobs/378782.log.txt) · [scheduler](../jobs/378782.pbs.txt)
· [installation script](../../../pbs/native_install.sh) · [upgrade](../upgrade/)

An implementation build from PBS 378780 was repacked after confirming
identical Rust sources and extracted under a newly allocated node-local
`/tmp/…/GROOVE Studio β` outside every checkout. This development archive
included the programs and replay input. The final binary, manuals,
licenses and offline rebuild have separate release gates.

* [Welcome](installed-welcome.png) → [click the example button](example.log.txt)
  → [edit view](installed-editor.png) → [successful check](installed-check.png).
* [Keyboard and mouse events](actions.log.txt) in another session created
  the [joined figure](joined-chart.png), replicas and analysis outputs.
* [A live run](running.png) showed sampled step 100000. At 0.1 µs per
  step this is the 0.01 s timestamp in the [saved samples](samples.dat.txt).
  The short initial progress rounds down to 0 percent of 19999999.
  [Stop](cancelled.png) produced a [cancelled state](stop.json). Another
  request subsequently completed.
* [Headless diagnostic](no-display.txt), [desktop link dependencies](groove-studio.ldd),
  [solver](groove.ldd), [analysis program](nerdss-data.ldd) and
  [dynamic libraries initialized by the display probe](graphics.txt)
  describe the execution boundary. The cleared child environment has
  an empty PATH. A separate program supplies XTest input. Python and
  ImageMagick read the output and capture windows for comparison only.

The host OS contains other software. Early X11 trials add a directory
of XCB and related runtime libraries previously used for the display
infrastructure. The name of the archive directory does not identify a
Python provider loaded by the application. [PBS 378784](../jobs/378784.log.txt) then reproduced the [window](stock-window.txt) with only the [stock platform libraries](stock-graphics.txt) and no added search path. Full trace, logs and installed
files remain under `target/pbs/378782.bcm11/installed/`.
