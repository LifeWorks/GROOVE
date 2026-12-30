# Platform evidence for GROOVE 0.8.0

[Build](https://github.com/LifeWorks/GROOVE/commit/82a8ae85d59492c76e10b37d047ba4780408b8bd) · [Supported downloads](../../../../docs/platform-support.md) · [Wheel workflow](../../../../.github/workflows/studio-wheels.yml) · [Actions 52693609714](https://github.com/LifeWorks/GROOVE/actions/runs/52693609714)

The Linux x86-64 archive is the only desktop package. All base wheel
tests in this table installed a real wheel for the stated architecture.
Each Python receipt identifies the interpreter, wheel name, platform
tags and file digest. No public package upload took place.

| System | Producer and wheel readbacks | Native evidence |
|---|---|---|
| Linux x86-64, glibc 2.34 | [PBS 379264](../jobs/379264.log.txt) · [3.10.4](linux-x86_64/python-3.10.4.json), [3.11.13](linux-x86_64/python-3.11.13.json), [3.12.8](linux-x86_64/python-3.12.8.json), [3.13.0](linux-x86_64/python-3.13.0.json), [3.14.6](linux-x86_64/python-3.14.6.json) | [379261 installed desktop](../delivery/), [379267 serial](../jobs/379267.log.txt), [379263 Open MPI 4](../jobs/379263.log.txt), [379262 Open MPI 5](../jobs/379262.log.txt) |
| Linux ARM64, glibc 2.39 | [163076024701](https://github.com/LifeWorks/GROOVE/actions/runs/52693609714/job/163076024701) · [3.12.16](linux-arm64/python-3.12.16.json), [3.15.3](linux-arm64/python-3.15.3.json) | [CLI and model](linux-arm64/native.json), [1250 × 810 OpenGL frame](linux-arm64/native-display.log.txt) |
| macOS Intel | [163076024594](https://github.com/LifeWorks/GROOVE/actions/runs/52693609714/job/163076024594) · [3.12.10](darwin-x86_64/python-3.12.10.json), [3.15.3](darwin-x86_64/python-3.15.3.json) | [CLI and model](darwin-x86_64/native.json), [1250 × 810 OpenGL frame](darwin-x86_64/native-display.log.txt) |
| Windows x86-64 | [163076024809](https://github.com/LifeWorks/GROOVE/actions/runs/52693609714/job/163076024809) · [3.12.10](windows-x86_64/python-3.12.10.json), [3.15.3](windows-x86_64/python-3.15.3.json) | [PowerShell](windows-x86_64/powershell.log.txt), [CLI and model](windows-x86_64/native.json). The runner [failed the OpenGL 2.0 requirement](windows-x86_64/native-display.log.txt). |
| macOS Apple Silicon | No runner assigned on either attempt. No wheel. | No executable or graphical test. |

Only the [installed Linux desktop](../delivery/) completed the full
interaction exercise. Hosted native checks compile the CLI and Studio,
inspect the binaries, validate an example input, check the CLI handoff
to Studio and record a separate first-frame diagnostic. The Windows
wheel was read back successfully. Its runner could not open the OpenGL
viewer. No Windows desktop qualification is claimed.

## Hosted scheduling

The [first attempt](attempt-1.json) produced the three non-Kodiak wheels
listed above. The aggregate failure came from the macOS Apple Silicon
job. [Job 163076024357](job-163076024357.json) had no assigned runner or
executed steps. [GitHub's annotation](job-163076024357-annotations.json)
records that the runner did not acquire the job.

The [one targeted retry](attempt-2.json) also ended without an assigned runner.
[Job 163084472230](job-163084472230.json) and its [service message](job-163084472230-annotations.json) show that the retry executed no steps. Both attempts report an aggregate failure. No third run was requested. The inventory uses the original producer metadata and only the three successful hosted artifacts.

The separate `arm-display` job is mutually exclusive with the full wheel
workflow. It was skipped without any steps. The three producer IDs above
are the original jobs even if GitHub shows another ID when carrying a
successful result into a later attempt.

## Files

Original Actions outputs stay in `target/verify08/platform-final-52693609714/`.
The run snapshots and downloaded logs live in `target/verify08/` under
the run ID. Git copies use formatted JSON and normalized line endings.
The Linux x86-64 receipts come from `target/pbs/379264.bcm11/job.log`.
The Python source-only correction to a Qt test did not change any wheel.
