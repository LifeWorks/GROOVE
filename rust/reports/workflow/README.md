# Reproducing a study across two PBS jobs

[User guide](../../../docs/studies.md) · [Run the checks](../../TESTING.md#study-driver-and-command-checks) · [Segment template](../../../docs/examples/study.pbs)

The development package built from [2a53c27743e3](https://github.com/LifeWorks/GROOVE/commit/2a53c27743e35695a2223ca44bb1d718ad787984)
reproduced the v0.4.0 example on Kodiak. The first job saved step 3 in
serial mode. A second job resumed that checkpoint on two Open MPI 5.0.8
ranks and reached step 10. Both checkpoints matched the published package
at their respective steps. The final checkpoint and [joined counts](377721.counts.csv)
also matched a continuous serial run byte for byte.

## What was compared

The [model](../../tests/fixtures/pair/short.inp) uses the
[contact coordinates](../../tests/fixtures/pair/contact.txt), `A.mol`,
`R.mol`, seed 123 and the original profile. There are 11 observations
including time zero. [Reference digests](377699.outputs.sha256) are relative
to the original split run. The second segment's raw table differs from
the joined CSV because the CSV spans both segments.

| PBS job | Check | Outcome |
|---|---|---|
| [377699](377699.log.txt) | Installed v0.4.0 Open MPI 5 package, [single-job example](../../../docs/examples/kodiak.pbs) | Serial to two ranks, step 3 to 10 |
| [377701](377701.log.txt) | Run the README and [getting started](../../../docs/getting-started.md) commands with a published serial archive and a clean v0.4.0 source build | Full and split runs agreed with 377699 |
| [377706](377706.log.txt) | [Command reference example](../../README.md#quick-start), 108 particles | Equal step-39 checkpoints. The split run retains an extra observation at step 17 |
| [377708](377708.log.txt) | Initial CLI assertion at [3cb5adcd](https://github.com/LifeWorks/GROOVE/commit/3cb5adcda1be5f80c03239074919274077851e36) | Exit 101. A valid point-pair notice appeared on stderr |
| [377709](377709.log.txt) | [Corrected check](https://github.com/LifeWorks/GROOVE/commit/64f490d6664ae2c84fd170ce57c821a1907aaac0) for [#650](https://github.com/LifeWorks/GROOVE/issues/650#issuecomment-8159060505) | All three CLI tests passed. [12 names](377709.versions.tsv) and [their simulation outputs](377709.commands.tsv) agreed on the separate [five-particle fixture](../../tests/fixtures/rigid/box.inp) with seed 17 |
| [377713](377713.log.txt) | [Driver f928ede7](https://github.com/LifeWorks/GROOVE/commit/f928ede75d024e30a6b8fec24127dc5f05003a7c), Python 3.9.25, all three [v0.4.0 CPU packages](../9aha/SHA256SUMS) | Six tests passed, including a failed continuation and an active writer. [Four continuations](377713.segments.tsv) matched continuous serial output |
| [377715](377715.log.txt) | [Package job](../../pbs/package.pbs), revision `2a53c27743e3`, Open MPI 5 | Driver and package verification, 1.4 restart, both MPI adapters, counts, histogram and CIF checks passed |
| [377718](377718.log.txt) | Install that local archive under a separate prefix and add the standalone Rayon runner from the same packaged sources | Offline build, Bash and Fish activation, command help, counts and checkpoint passed |
| [377719](377719.log.txt) and [377720](377720.log.txt) | Two separate submissions of the unmodified segment template | Recorded the two PBS IDs, actual arguments and selected executables |
| [377721](377721.log.txt) | Read both installations and the saved study from Bash and Fish | Identical JSON and CSV. Matched 377699 and the uninterrupted v0.4.0 run from 377713 |

All jobs in the first table other than 377708 exited successfully. The fix for
#650 compares the two validation streams with and without the legacy flags
and keeps strict checks on version queries. The [CI run](https://github.com/LifeWorks/GROOVE/actions/runs/52352982304)
also exercised the driver against the debug executables built from the
development checkout.

## Packaged guides

The first preview built in 377715 lacked three pages linked from
`src/docs/studies.md`. [Issue #651](https://github.com/LifeWorks/GROOVE/issues/651)
tracks the [packaging correction](https://github.com/LifeWorks/GROOVE/commit/a969d4aa13df0a98b8b34d9e2d35fcd0ba2ad94f).
It includes the guides and templates and links omitted material to the
same Git revision on GitHub. The [checker](../../tools/package_guides.py)
runs on the staged tree and again after extraction.

| Job | Result |
|---|---|
| [377735](377735.log.txt) | Open MPI 5 development archive passed all package checks |
| [377736](651.pbs.tsv) | PBS returned -3 before the serial packaging script started. After 21 attempts the scheduler held the job. It was removed before resubmission |
| [377740](377740.log.txt) | Same serial packaging request on a different queue passed |
| [377739](377739.log.txt) | Detected the missing guides in the prior installation, verified the new one and read the earlier study with identical JSON and CSV in Bash and matching CSV in Fish |

Both archives contain five user guides and two PBS templates. All
97 local links resolved, including 44 section links. The [job receipts](651.pbs.tsv)
include the unsuccessful dispatch. [CI](https://github.com/LifeWorks/GROOVE/actions/runs/52354773431)
passed on the same revision. These are local development packages.
The Rust sources, driver and templates matched 377715. The earlier
installation remains available for studies that recorded it.

| Local package from `a969d4aa13df` | SHA-256 |
|---|---|
| Open MPI 5 | `4c2e8d8fab600cf42cf77bb49780f56d38c180d17b50489116e2fbef1a0a3575` |
| Serial | `0b1c08b1add7dafc852739fcb64d8006f3835bb7c51caabd99846eae6fe364bc` |

## Reuse and limits

The [four layouts](377713.segments.tsv) resume a serial snapshot in
serial mode, standalone Rayon with two workers, Open MPI 4.1.8 with two
ranks, or Open MPI 5.0.8 with two ranks and two workers per rank. The
standalone Rayon executable is a local addition. The published archives
predate `groove-study`. The development archive from 377715 has SHA-256
`0d3ac3432efd6df7e7aa132141ace224ca1341e9fb02461270aaad19ea15f499`.
Its Cargo version is still `0.4.0`. Identify the actual build by `BUILD.txt`.

These checks cover deterministic studies on one host. Use the
[distributed-mode guide](../../mpi/README.md) for domain decomposition
and sharded restart. No performance comparison was made.

The original logs and data stay under the submitting directory's
`target/pbs/<job>.bcm11/` or the persistent study. The copies here replace
local home, checkout, installation and study directory prefixes with
placeholders. The historical issue count in 377706 describes the release.
The [development register](../../ISSUE_RESOLUTION_AUDIT.md) also includes #650.
