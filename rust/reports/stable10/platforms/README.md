# GROOVE 1.0.0 · installed platforms

[Frozen source](https://github.com/LifeWorks/GROOVE/commit/1820bcf9a368aedaa2b65562fa4afd32ddc14c53) · [Job mapping](../delivery/platform-jobs.tsv) · [Platform guide](../../../../docs/platform-support.md) · [Full Linux workflow](../delivery/)

A working wheel, command, rendered frame and complete interaction are separate observations. Linux x86-64 is the supported full workstation. Windows and Linux ARM64 have unsigned desktop previews. Keep those files separate from the [main packages](../delivery/inventory.tsv).

| Machine | Base wheel installed on CPython | Native program evidence | Distribution |
|---|---|---|---|
| Linux x86-64 | [3.10.4, 3.11.13, 3.12.8, 3.13.0, 3.14.6](linux-x86_64/installed-interpreters.tsv) | [PBS 381768](../jobs/381768.log.txt), [standalone X11 desktop](../jobs/381764.log.txt), [installed stack](../jobs/381815.log.txt), [parallel studies](../jobs/381818.log.txt) | `manylinux_2_34_x86_64` wheel, serial, full desktop, Open MPI 4 and 5. The full optional Python environment used 3.12.8. |
| Linux ARM64 | [3.12.16](linux-arm64/python-3.12.16.json), [3.15.3](linux-arm64/python-3.15.3.json) | [Job 163739025030](https://github.com/LifeWorks/GROOVE/actions/runs/52889875456/job/163739025030), [installation](linux-arm64/native.json), [X11](linux-arm64/native-display.log.txt), [input log](linux-arm64/native-interaction.log.txt), [export](linux-arm64/export-001/counts.png) | `manylinux_2_39_aarch64` wheel and X11 preview. The first project matched all 20 CLI files. The runner had no capture utility. |
| Windows x86-64 | [3.12.10](windows-x86_64/python-3.12.10.json), [3.15.3](windows-x86_64/python-3.15.3.json) | [Job 163739025422](https://github.com/LifeWorks/GROOVE/actions/runs/52889875456/job/163739025422), [first display](windows-x86_64/native-display.log.txt), [geometry](windows-x86_64/native-geometry.log.txt), [PowerShell](windows-x86_64/powershell.log.txt), [corrected interaction on the same ZIP](../windows/) | `win_amd64` wheel and wgpu preview. The first project matched all 20 CLI files on the Direct3D 12 software adapter. |
| Intel Mac | [3.12.10](darwin-x86_64/python-3.12.10.json), [3.15.3](darwin-x86_64/python-3.15.3.json) | [Job 163739025480](https://github.com/LifeWorks/GROOVE/actions/runs/52889875456/job/163739025480), [macOS 26.7.3](darwin-x86_64/build.json), [CLI](darwin-x86_64/native-example.log.txt), [frame](darwin-x86_64/native-display.log.txt), [geometry](darwin-x86_64/native-geometry.log.txt) | `macosx_10_12_x86_64` base wheel. The desktop stayed on the runner. No keyboard workflow was tested on this Mac. |
| Apple Silicon | Neither attempt obtained a runner | [First request](job-163739025467.json) and [recovery request](job-163747555534.json) | No 1.0.0 wheel or desktop, no native CLI claim. |

## What ran

The hosted tests installed the same optimized ABI3 wheel twice in fresh environments on each assigned platform. The native checks used a path containing spaces and a Greek letter, compared all three model files after a round trip, ran the five-step example and verified each of its timestamps and site counts. See the [hosted controller at the frozen revision](https://github.com/LifeWorks/GROOVE/blob/1820bcf9a368aedaa2b65562fa4afd32ddc14c53/rust/tools/desktop_platform.py) and the [separate Windows recovery](../windows/). The Windows controller used Python for testing. The application inside the preview runs independently.

The two preview labels reflect the scope of the tests. These machines did not run the complete Linux suite for editing, replicas, restart, large trajectory interaction, notebook, Qt or multi-process execution. The Windows host clipped part of the window on its small display. The exported scientific image retains its complete axes and data. No Mac desktop archive is distributed pending the [packaging review](../../../tools/studio_notices/README.md). The Mac wheel has a separate dependency set.

## Reading the two attempts

The [first dispatch](attempt-1.json) completed three builds. The [macos-15 request](job-163739025467.json) had no runner and zero steps. GitHub recorded [capacity constraints](job-163739025467-annotations.json). Only that job was requested again. The [second request](job-163747555534-annotations.json) also received no host. The [final run](attempt-2.json) therefore records an aggregate failure. This exhausts the single unassigned-host retry.

[Attempt 1](jobs-1.json) and [attempt 2](jobs-2.json) assign different job IDs to carried-forward successes. Their runner IDs, start times, finish times, source and uploads identify the same builds. The [physical job column](../delivery/platform-jobs.tsv) links the original uploads to the final job numbers in the two package inventories. The skipped `arm-display` job is an alternative for a Linux display check. It performed no work in either attempt.

[Initial uploads](artifacts-attempt-1.json) · [Final uploads](artifacts-attempt-2.json) · [Preview digests](../delivery/preview-SHA256SUMS) · [Main digests](../delivery/SHA256SUMS)
