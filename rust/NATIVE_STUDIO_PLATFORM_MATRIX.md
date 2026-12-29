# Native platforms and separate wheel checks

[Installation](../docs/studio-installation.md) · [Release gates](NATIVE_STUDIO_RELEASE_CHECKLIST.md) · [Historical wheel matrix](PLATFORM_SUPPORT_MATRIX.md)

A means tested installation and interaction on the target, B means
build and basic startup only, C means no usable runner despite a
configuration, D means a demonstrated compatibility problem and E means
outside this version's distribution. Pending rows await evidence.
Only A can qualify a full desktop distribution. Wheel readback is
classified separately from the GUI.

| Platform | Native window | CLI | Python wheel | MPI | Desktop bundle |
|---|---|---|---|---|---|
| Linux x86-64 | A, [378782](reports/studio07/standalone/) and [378784](reports/studio07/jobs/378784.log.txt) | Local serial verified | Development-only [378772](reports/studio07/jobs/378772.log.txt) | Pending | Final qualification pending |
| Linux ARM64 | Pending | Pending | Pending | E | E |
| Windows x86-64 | Pending | Pending | Pending | E | E |
| macOS Apple Silicon | Pending | Pending | Pending | E | E |
| macOS Intel | Pending | Pending | Pending | E | E |

### Hosted scope

The [manual workflow](../.github/workflows/studio-wheels.yml) selects
`ubuntu-24.04-arm`, `windows-2025`, `macos-15` and `macos-26-intel`
only on this public repository. They are [standard GitHub-hosted runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners#standard-github-hosted-runners-for-public-repositories).
A native CPython 3.12 build and two clean installations of its ABI3 wheel
(3.12 and 3.15) precede the [separate native startup check](tools/desktop_platform.py).
Windows includes the PowerShell example. The desktop probe stages three
programs under a path containing a space and β. A nonuniform captured
frame proves basic rendering only. No hosted performance, simulation
campaign, publishing, credential or paid-runner step is included.
