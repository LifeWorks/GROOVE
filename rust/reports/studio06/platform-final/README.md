# Native Python wheels from the frozen product

[Actions 52588745551](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551)
built on standard hosts outside Kodiak. Only the missing native platforms
are eligible for this path. The product commit for the following records
is [7297914a](https://github.com/LifeWorks/GROOVE/commit/7297914a8bfac894e67f688dfe9dbdd3e2a4751e).
Each job installed its own wheel twice using separate CPython environments.
The [probe](../../../python/tests/wheel_smoke.py) reads and edits a model
copy, checks stored data, exceptions, notebook structure and metadata.
It does not start a solver on the hosted machines.

| Host | Job | Build and digest | Installed interpreters |
|---|---|---|---|
| Linux ARM64 | [162724388317](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551/job/162724388317) | [build](linux-arm64/build.json) · [digest](linux-arm64/SHA256SUMS.txt) | [3.12.16](linux-arm64/python-3.12.16.json) · [3.15.3](linux-arm64/python-3.15.3.json) |
| Windows x86-64 | [162724387667](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551/job/162724387667) | [build](windows/build.json) · [digest](windows/SHA256SUMS.txt) | [3.12.10](windows/python-3.12.10.json) · [3.15.3](windows/python-3.15.3.json) |
| macOS Intel | [162724388329](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551/job/162724388329) | [build](mac-intel/build.json) · [digest](mac-intel/SHA256SUMS.txt) | [3.12.10](mac-intel/python-3.12.10.json) · [3.15.3](mac-intel/python-3.15.3.json) |

The [Windows PowerShell example](windows/powershell.log.txt) used
the distributed installer, a third fresh prefix and the three migration
inputs. The report identified three potential changes without writing
a project. The five [Linux x86-64 installations](../delivery/378597.log.txt)
used PBS 378597. The original hosted artifacts and raw logs are saved
under `target/verify06/platform-final-52588745551` in the development
worktree. The [platform matrix](../../../PLATFORM_SUPPORT_MATRIX.md)
distinguishes the pilot and candidate results.

## Apple capacity and provenance

[The original four job records](attempt-1.json) show that the standard
[Apple Silicon job](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551/job/162724388671)
received no runner, executed no build step and ended in a service
cancellation. The job annotations explicitly cite capacity. The three
successful artifacts above were downloaded before a single administrative
retry scoped to that cancelled job.

GitHub assigned new display IDs to the successful jobs in the next
attempt of this run. Their execution times and the build metadata still
identify attempt 1. Use the original job links above for those wheels.
The candidate staging record uses the checks in the most recent attempt.
The retry used the same SHA, runner class, software versions and tests.

[The last attempt](attempt-2.json) ended with the same capacity
annotation for [job 162736086798](https://github.com/LifeWorks/GROOVE/actions/runs/52588745551/job/162736086798).
It had no assigned machine and no executed step. Neither Apple Silicon
job built a wheel. This explains the aggregate failure for the run.
The [final inventory](../handoff/inventory.tsv) retains the successful
check IDs returned for that last attempt. The [requirements file](../handoff/requirements.tsv)
maps them to their original execution IDs.
