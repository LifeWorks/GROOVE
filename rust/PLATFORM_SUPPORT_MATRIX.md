# Studio 0.6.0 native Python platform matrix

[Download guidance](../docs/platform-support.md) · [Build choices](CROSS_PLATFORM_BUILD.md) · [Probe scope](PYTHON_WHEEL_VALIDATION.md)

The classifications below concern the base extension. A requires a
native build and fresh installation with actual model, analysis and
error checks. B has a build only. C has a configured path without a
usable machine. D is a demonstrated compatibility problem. E is outside
support. A pilot is separate from release-candidate qualification.

| OS and host | Pilot | CPython observed | Tag after `cp310-abi3-` | Evidence |
|---|---|---|---|---|
| Linux x86-64 | A | 3.10.4, 3.11.13, 3.12.8, 3.13.0, 3.14.6 | `manylinux_2_34_x86_64` | [378516 build](reports/studio06/profiles/), [378517 readback](reports/studio06/platform/378517.log.txt) |
| Linux arm64 | A | 3.12.16, 3.15.3 | `manylinux_2_39_aarch64` | [52575373911](reports/studio06/platform/linux-arm64/) |
| Windows x86-64 | A after harness repair | 3.12.10, 3.15.3 | `win_amd64` | [52576739393](reports/studio06/windows/) after [#681](https://github.com/LifeWorks/GROOVE/issues/681) |
| macOS Apple Silicon | C | pending | none | [unassigned pilot](reports/studio06/platform/hosts.json), [standard retry](https://github.com/LifeWorks/GROOVE/actions/runs/52580303681) |
| macOS Intel | A | 3.12.10, 3.15.3 | `macosx_10_12_x86_64` | [52584111296](reports/studio06/platform/mac-intel/) on macOS 26.7.3 after the [unassigned pilot](reports/studio06/platform/hosts.json) |

The Linux x86-64 Python 3.12.8 environment also has independent
[scientific and notebook tests](reports/studio06/profiles/),
[media conversion](reports/studio06/media/) and [desktop interactions](reports/studio06/desktop/).
A successful ARM, Intel Mac or Windows data test has no implication for MPI,
the native X11 preview or third-party viewer hosts on that platform.
