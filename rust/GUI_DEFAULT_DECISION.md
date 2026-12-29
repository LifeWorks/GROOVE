# Default desktop recommendation · 0.7.0

**Choose B. Keep the current default and offer the native application
as the first choice for routine Linux x86-64 work.** Launch
`bin/groove-studio` from the desktop archive or use
`groove studio --native`. The dispatcher still sends unqualified
`groove studio` and `groove gui` requests to the optional Qt desktop.
No other installation is attempted if an optional component is missing.

## Evidence for the decision

| Requirement | What a user can rely on | Evidence |
|---|---|---|
| Independent desktop use | Save and check a copy, start local experiments, continue from a recorded checkpoint, analyze and export without Python, Qt, ioNERDSS or MPI. | [Installed program and real event sequence](reports/studio07/delivery/desktop/), PBS 378837 |
| Scientific equivalence | Direct and resumed state match byte for byte. Queries agree with installed Python on the recorded inputs. CLI, optional Qt and native results agree. | [Comparison record](reports/studio07/delivery/readback/crosscheck.log.txt), PBS 378853 |
| Interaction cost | The 0.7 rehearsal mapped in 45.665 ms and reached the observed first response in 73.625 ms. Stopping a run took a median 56.907 ms. The corresponding Qt times were 1,166.365, 1,170.053 and 31.982 ms. | [Controls and ranges](NATIVE_STUDIO_PERFORMANCE_REPORT.md), PBS 378814, 378820, 378828 |
| Installation cost | The independently measured native payload was 94.16% smaller and needed zero third-party Python packages. The separate serial package remains available. | [Deployment](NATIVE_STUDIO_DEPLOYMENT_COMPARISON.md) |
| Desktop reach | Full interaction and installed package coverage are confined to Linux x86-64 under X11 and Mesa. Linux ARM64 and Intel Mac produced real first frames. The Windows hosted display did not meet the renderer requirement. | [Host evidence](NATIVE_STUDIO_PLATFORM_MATRIX.md) |
| Established use | Existing users can rely on the Qt trajectory player and optional provider layout, the Tk input generator and Python scientific interfaces. | [Qt playback](reports/studio07/delivery/readback/desktop-qt.log.txt), [Tk checks](reports/studio07/delivery/readback/desktop-tk.log.txt), [Python](NATIVE_STUDIO_COMPATIBILITY.md) |

### Why keep both entry points

A Linux user with the independent archive can already go straight to
the Rust workbench. That recommendation is specific to the supported
archive. A global change would also affect users of command-line flags,
Qt playback, installations with only the Python front end and
launchers that explicitly rely on today's behavior. There is no complete
native desktop qualification for those environments. The
[usability evidence](NATIVE_STUDIO_USABILITY_REPORT.md) covers
keyboard and pointer interaction on a virtual display. It cannot
establish assistive-technology coverage on users' desktops.

Option A would become reasonable after resolving the launcher and
deployment transition for the supported audience, documenting the
fallback for playback and testing the user-facing installation change.
No additional simulation development would be needed to decide it.
Option C would overlook the observed ability to complete a whole
routine study from an independently installed native archive.

Keep Qt for its existing specialist controls and Tk for guided input
generation. A default change and retirement of an existing interface
are different decisions. Each needs the maintainer's express approval.
See the [migration guide](GUI_MIGRATION_ROADMAP.md).
