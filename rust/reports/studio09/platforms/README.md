# GROOVE Studio 0.9.0 · Installed platform evidence

[Product commit](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab) · [Actions 52800430286](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286) · [Installation](../../../../docs/platform-support.md) · [Linux desktop workflow](../delivery/)

## What the receipts establish

The full desktop interaction suite used Linux x86-64. The additional
operating systems use a smaller test. On each assigned host, the workflow
builds a wheel at the product SHA and installs the same bytes offline with
two CPython versions. It also builds the native programs, extracts the ZIP
into a fresh path containing spaces and a Unicode character, checks each
file and opens a supplied example. The [hosted test](../../../tools/desktop_platform.py)
compares all three input files after model transfer. It then reads back the
welcome frame and template geometry through the installed launcher.
The probe must show one template, two sites and the selected site `c`.
The interactive Linux suite adds input events, actual runs, cancellation,
restart, analysis, export and comparisons with independent commands.

| Platform | Wheel and interpreter readbacks | Native evidence | Availability |
|---|---|---|---|
| Linux x86-64 | [379528](../jobs/379528.log.txt) · [3.10.4](linux-x86_64/python-3.10.4.json), [3.11.13](linux-x86_64/python-system311.json), [3.12.8](linux-x86_64/python-3.12.8.json), [3.13.0](linux-x86_64/python-3.13.0.json), [3.14.6](linux-x86_64/python-3.14.6.json) | [379516](../jobs/379516.log.txt) · [X11 and OpenGL](../delivery/display.txt) | Desktop, CLI, Open MPI 4 and 5, in addition to the base wheel. Full Python environment tested on 3.12.8. |
| Linux ARM64 | [163474161051](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286/job/163474161051) · [3.12.16](linux-arm64/python-3.12.16.json), [3.15.3](linux-arm64/python-3.15.3.json) | [Build](linux-arm64/build.json) · [Installation](linux-arm64/native.json) · [X11](linux-arm64/native-display.log.txt) · [Geometry](linux-arm64/native-geometry.log.txt) | Base wheel, unsigned desktop preview including CLI. X11 with software OpenGL. |
| Windows x86-64 | [163474160975](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286/job/163474160975) · [3.12.10](windows-x86_64/python-3.12.10.json), [3.15.3](windows-x86_64/python-3.15.3.json) | [Installation](windows-x86_64/native.json) · [Direct3D 12](windows-x86_64/native-display.log.txt) · [Geometry](windows-x86_64/native-geometry.log.txt) · [PowerShell](windows-x86_64/powershell.log.txt) | Base wheel, unsigned desktop preview including CLI. Microsoft Basic Render Driver, a software adapter. |
| macOS Intel | [163474161029](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286/job/163474161029) · [3.12.10](darwin-x86_64/python-3.12.10.json), [3.15.3](darwin-x86_64/python-3.15.3.json) | [Installation](darwin-x86_64/native.json) · [OpenGL](darwin-x86_64/native-display.log.txt) · [Geometry](darwin-x86_64/native-geometry.log.txt) | Base wheel. The Intel runner used macOS 26.7.3. The desktop ZIP was installed only on the runner. |
| macOS Apple Silicon | [163474161123](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286/job/163474161123) · no interpreter ran | [No assigned machine](job-163474161123.json) · [Provider annotations](job-163474161123-annotations.json) | Unavailable for this build. No wheel, CLI or desktop claim. No further retry. |

The [0.8.0 Windows OpenGL attempt](../../studio08/platforms/windows-x86_64/native-display.log.txt)
could not open a window. This version used the wgpu feature on Windows.
The other desktop probes used OpenGL. No performance claim follows from
a first frame. There was no discrete GPU comparison, hosted MPI run or
claim of notebook, Qt or on-device desktop parity on these extra systems.

A retained preview includes an internal manifest and third-party
notices. The [packaging review](../../../tools/studio_notices/README.md)
records exact dependency versions and the upstream [Apple SDK note](https://github.com/madsmtm/objc2/blob/b4167b582b2f75f9a1be75495c41b765344fd03c/LICENSE.md).
Apple desktop archives remain inside the temporary hosted test.
A base wheel has a separate dependency set.

## How to read the run

The [initial request](attempt-1.json) waited 61 minutes 40 seconds with
[zero steps and no assigned runner](before-retry.json) for every platform.
We cancelled those requests. The first set of individual annotations
records that cancellation. There were [no artifacts](artifacts-attempt-1.json).
The single [recovery attempt](attempt-2.json) used the original build
revision. The workflow includes a mutually exclusive `arm-display` job
that is skipped during a full dispatch. It is not an additional platform.

The Apple Silicon [worker record](job-163474161123.json) on that attempt
has runner ID zero and no steps. [GitHub attributed it to hosted runner
acquisition and noted ARM capacity constraints](job-163474161123-annotations.json).
The run as a whole consequently lacks a green result. The individual
results above are tied to successful job IDs. No failed build or skipped
architecture is counted as a passing platform.

Each assigned hosted system's directory preserves native and wheel JSON, the original wheel
checksum and the relevant plain text logs with a `.txt` suffix. Text
line endings and trailing whitespace are normalized in the repository.
The unchanged downloads and the raw job logs are held in the local
`target/verify09` directory, outside the source distribution.
The [Actions artifact list](artifacts-attempt-2.json) refers to GitHub's
outer artifact containers. Use the [delivery checksums](../delivery/SHA256SUMS)
for the individual packages and [the preview checksums](../delivery/preview-SHA256SUMS)
for the separate ZIPs.
