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
| macOS Apple Silicon | C | no assignment | none | [unassigned pilot](reports/studio06/platform/hosts.json), [standard retry](https://github.com/LifeWorks/GROOVE/actions/runs/52580303681) |
| macOS Intel | A | 3.12.10, 3.15.3 | `macosx_10_12_x86_64` | [52584111296](reports/studio06/platform/mac-intel/) on macOS 26.7.3 after the [unassigned pilot](reports/studio06/platform/hosts.json) |

The Linux x86-64 Python 3.12.8 environment also has independent
[scientific and notebook tests](reports/studio06/profiles/),
[media conversion](reports/studio06/media/) and [desktop interactions](reports/studio06/desktop/).
A successful ARM, Intel Mac or Windows data test has no implication for MPI,
the native X11 preview or third-party viewer hosts on that platform.

## Candidate disposition at 7297914a

| Target | Class | Measured CPython versions | Actual artifact evidence |
|---|---|---|---|
| Linux x86-64 | A | 3.10.4, 3.11.13, 3.12.8, 3.13.0, 3.14.6 | [378597](reports/studio06/delivery/378597.log.txt) and [378602](reports/studio06/delivery/378602.log.txt) |
| Linux ARM64 | A | 3.12.16, 3.15.3 | [Native arm64](reports/studio06/platform-final/linux-arm64/) |
| Windows x86-64 | A | 3.12.10, 3.15.3 | [MSVC, PowerShell and both interpreters](reports/studio06/platform-final/windows/) |
| macOS Intel | A | 3.12.10, 3.15.3 | [macOS 26.7.3 x86-64](reports/studio06/platform-final/mac-intel/) |
| macOS Apple Silicon | C | none | [Unassigned job](reports/studio06/platform-final/attempt-1.json) and [single unassigned retry](reports/studio06/platform-final/attempt-2.json) |

[Combined manifest](reports/studio06/handoff/SHA256SUMS) ·
[Requirements by file](reports/studio06/handoff/requirements.tsv) ·
[Build and platform records](reports/studio06/platform-final/)

The hosted run shows an aggregate failure. Its two arm64 Mac checks
have runner ID zero and no executed step. Keep this CPU outside the
supported list. A future evaluation needs an actual Apple Silicon host
with the native Rust target, a new wheel from the selected revision and
both installed checks. No time estimate for allocation is possible.
There was no observed Apple Silicon compiler or product error to fix.
