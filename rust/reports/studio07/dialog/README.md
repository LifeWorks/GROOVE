# Keyboard and modal checks

[Events and timing](events.txt) · [PBS 378770](../jobs/378770.log.txt) · [Fix set](https://github.com/LifeWorks/GROOVE/commit/032ee3c2)

The trial created [an empty directory](new-project.png), opened a model
under a path with spaces and Unicode, saved [relative settings](settings.json)
after [confirmation](metadata.png), reopened it, visited the [molecule
template](template.png) and changed nItr from 5 to 7. The [line change](diff.png)
is still in the editor when the window manager requests closure. [Discard
confirmation](unsaved.png), Escape and Undo preserve original bytes.
[Missing directory](no-folder.png) and [missing A.mol](no-template.png)
identify the faulty paths. The header and console are separate feedback
locations.

* #695. [378765](failure-378765.png) and [378767](failure-378767.png)
  missed quick Ctrl actions. 938474d4 reads the modifiers on the key event.
  378770 passes a same-frame press and release regression with a bare-key
  control, plus the physical opening and editing sequence.
* #696. Before 16d84312, [378768](failure-378768.png) shows a
  [completed run](failure-378768.json) behind the chooser after F9.
  In [378770](modal-start.png), the identical F9 left the preview ready.
  XTest checked the title and the script checked that no run folder was
  created, including at process exit.
* #697. The [keyboard-only test](../jobs/378769.log.txt) discarded an
  unused texture update. 032ee3c2 explicitly consumes the test output
  without a renderer. All seven desktop tests and the live session passed.
  Actual windows still use the eframe renderer.
