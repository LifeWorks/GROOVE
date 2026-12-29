# Hosted installation records

[Run 52628302765](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765) · [Original four jobs and service notes](attempt-1.json) · [Platform table](../../../NATIVE_STUDIO_PLATFORM_MATRIX.md)

All primary jobs used [the exact candidate source](https://github.com/LifeWorks/GROOVE/commit/9a1c17c726b7d7aeab192ebf62292dd839124ef9).
[The workflow at that commit](https://github.com/LifeWorks/GROOVE/blob/9a1c17c726b7d7aeab192ebf62292dd839124ef9/.github/workflows/studio-wheels.yml)
selected standard public runners on platforms unavailable on Kodiak.
The [base application test](../../../python/tests/wheel_smoke.py) checked
the actual interpreter and machine, platform tag, license, metadata,
isolated import, original and edited inputs, count series and exceptions.
A CPython 3.12 environment built a single wheel per machine. A second
environment installed exactly the same bytes under CPython 3.15.
The notebook structure check here is narrower than the [Linux x86-64
kernel run](../delivery/readback/studio.log.txt) in PBS 378853.

| Job | Base wheel and two fresh installations | Window evidence |
|---|---|---|
| [Linux ARM64](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765/job/162859937729) | [Build](linux-arm64/build.json), [3.12.16](linux-arm64/python-3.12.16.json), [3.15.3](linux-arm64/python-3.15.3.json) | [Original library failure](linux-arm64/native-display.log.txt), [targeted frame pass](arm-display/) in 52629984455 |
| [Windows x86-64](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765/job/162859937831) | [Build](windows-x86_64/build.json), [3.12.10](windows-x86_64/python-3.12.10.json), [3.15.3](windows-x86_64/python-3.15.3.json), [PowerShell](windows-x86_64/powershell.log.txt) | [OpenGL context error](windows-x86_64/native-display.log.txt). No native GUI claim. |
| [macOS Intel](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765/job/162859937625) | [Build](darwin-x86_64/build.json), [3.12.10](darwin-x86_64/python-3.12.10.json), [3.15.3](darwin-x86_64/python-3.15.3.json) | [1250 × 810 frame](darwin-x86_64/native-display.log.txt) on macOS 26.7.3 |

Each build also staged three native programs in a temporary folder
containing a space and β. See [ARM64](linux-arm64/native.json),
[Windows](windows-x86_64/native.json) and [Intel Mac](darwin-x86_64/native.json)
for the program hashes, CLI version, model validation and forwarding
to the desktop program. The original status records include the actual
display result even for a successful wheel job. The repository adds
`.txt` to log names and normalizes line endings. Local artifacts under
`target/verify07/platform-final-52628302765/` preserve the originals.
The [frame check](../../../studio/src/display_check.rs) detects a nonuniform
image in the renderer. It does not drive the application or qualify a
desktop distribution.

The first [Apple Silicon job](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765/job/162859937319)
received no machine. GitHub recorded an arm64 capacity notice and
cancelled that job without executing a step. After saving the three
successful artifacts we requested a single retry of that job alone.

The [second job](https://github.com/LifeWorks/GROOVE/actions/runs/52628302765/job/162870121641)
queued at 22:52:10 UTC on 29 December 2026 and was cancelled by GitHub
at 23:07:11 UTC. Its [status and annotations](attempt-2.json) show
zero assigned runner, zero executed steps and a capacity notice. The
attempt archive is an empty ZIP. Both attempts have a failed aggregate
status. No further Apple attempt or transfer of an Intel package to
that target was made.

The second workflow view retains the earlier outcomes for ARM Linux
(162870124892), Windows (162870124037) and Intel Mac (162870123071).
Their original execution times, results and the first-attempt artifacts
are unchanged. The table above links to the jobs that produced them.
