# Native program and wheel support · 0.7.0

[Installation](../docs/studio-installation.md) · [Release criteria](NATIVE_STUDIO_RELEASE_CHECKLIST.md) · [Host evidence](reports/studio07/platforms/) · [Prior wheels](PLATFORM_SUPPORT_MATRIX.md)

The independent Linux desktop and the Python base wheel are different
deliverables. A means installation and use on the actual target,
B means build and basic startup, C means the host could not be obtained,
D records a proven problem in the stated environment and E indicates
no such distribution. Each cell applies only to the named component.
A for a wheel describes model and data API use. Only A in the desktop
column includes the complete interactive scientific workflow.

| Platform | Native window | CLI | Base wheel | MPI | Desktop bundle |
|---|---|---|---|---|---|
| Linux x86-64 | A · [installed XTest journey](reports/studio07/delivery/desktop/) | A · [serial](reports/studio07/jobs/378843.log.txt) | A · [five interpreters](reports/studio07/jobs/378840.log.txt) | A · [4.1.8](reports/studio07/jobs/378844.log.txt), [5.0.8](reports/studio07/jobs/378838.log.txt) | A · [378837](reports/studio07/jobs/378837.log.txt) |
| Linux ARM64 | B · [Xvfb and Mesa](reports/studio07/platforms/arm-display/) | B · [model and handoff](reports/studio07/platforms/linux-arm64/native.json) | A · [two installs](reports/studio07/platforms/linux-arm64/) | E | E |
| Windows x86-64 | D on the hosted [OpenGL device](reports/studio07/platforms/windows-x86_64/native-display.log.txt) | B · [model and handoff](reports/studio07/platforms/windows-x86_64/native.json) | A · [two installs and PowerShell](reports/studio07/platforms/windows-x86_64/) | E | E |
| macOS Intel | B · [OpenGL frame](reports/studio07/platforms/darwin-x86_64/native-display.log.txt) | B · [model and handoff](reports/studio07/platforms/darwin-x86_64/native.json) | A · [two installs](reports/studio07/platforms/darwin-x86_64/) | E | E |
| macOS Apple Silicon | C · [two unassigned jobs](reports/studio07/platforms/attempt-2.json) | C | C | E | E |

## Installed CPython versions

Each name begins with `groove_nerdss-0.7.0-cp310-abi3-`. Match the
actual interpreter architecture and libc requirements. The wheel
tag alone cannot establish the oldest usable operating system.

| Test environment | Exact tag suffix | Installed interpreters |
|---|---|---|
| Linux x86-64, glibc 2.34 | `manylinux_2_34_x86_64.whl` | 3.10.4, 3.11.13, 3.12.8, 3.13.0, 3.14.6 |
| Linux aarch64, glibc 2.39 | `manylinux_2_39_aarch64.whl` | 3.12.16, 3.15.3 |
| Windows Server 2025, AMD64 | `win_amd64.whl` | 3.12.10, 3.15.3 |
| macOS 26.7.3, x86-64 | `macosx_10_12_x86_64.whl` | 3.12.10, 3.15.3 |

On Linux x86-64, CPython 3.12.8 also passed [the additional profiles](reports/studio07/delivery/readback/studio.log.txt)
and [provider and notebook checks](reports/studio07/jobs/378853.log.txt).
The separate [desktop archive](reports/studio07/delivery/desktop/BUILD.txt)
requires host graphics. The solver and base wheel have no display dependency.

## Host boundaries

* The [hosted workflow](../.github/workflows/studio-wheels.yml) uses
  [standard GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners#standard-github-hosted-runners-for-public-repositories)
  for the four systems unavailable on Kodiak. No hosted performance run,
  scientific simulation campaign, registry upload or custom runner was used.
* In [52628302765](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765)
  the Linux ARM64 program first lacked the X11 backend for XKB.
  [52629984455](https://github.com/LifeWorks/GROOVE/actions/runs/52629984455)
  confirmed a frame using the same desktop source with temporary host libraries.
  The [Windows diagnostic](reports/studio07/platforms/windows-x86_64/native-display.log.txt)
  requires OpenGL 2.0 or later. This characterizes the hosted graphics
  environment only. A future Windows desktop qualification needs
  a capable display driver and full interaction.
* Apple Silicon received no runner in the [first attempt](reports/studio07/platforms/attempt-1.json)
  or the [single retry](reports/studio07/platforms/attempt-2.json).
  GitHub reported insufficient capacity and recorded no executed step
  in either job. The aggregate run is marked failed. This records an
  unavailable platform. No arm64 macOS package is in the candidate set.
* The successful hosted forwarder tests called `--version`. A visible
  frame is a separate check. Only Linux x86-64 had real controls exercised
  in both an independent archive and a complete local experiment.
