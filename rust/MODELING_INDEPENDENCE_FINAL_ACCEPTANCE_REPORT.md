# GROOVE 0.9.0 · Modeling Independence

[Scope](MODELING_INDEPENDENCE_PLAN.md) · [Installation](../docs/studio-installation.md) · [Example with 26 captures](reports/studio09/delivery/) · [PBS ledger](reports/studio09/jobs/index.tsv) · [Platform evidence](reports/studio09/platforms/) · [Release notes](releases/v0.9.0.md)

The immutable program source is [`1a198898c21f0072fab608300b949dd09aff6cab`](https://github.com/LifeWorks/GROOVE/commit/1a198898c21f0072fab608300b949dd09aff6cab) on `feature/modeling-independence`. The base is [v0.8.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0). Later records and verification scripts are separate from the binaries. See the [GitHub release](https://github.com/LifeWorks/GROOVE/releases/tag/v0.9.0) and [publication checks](reports/release-090/). No package registry upload was made.

**Decision.** Linux x86-64 qualifies for the full native desktop release.
`groove studio` prefers the installed native editor and `groove gui` retains
the Qt entry point. The Python distribution name and MPI default are unchanged.

The [six work items](reports/studio09/tasks.tsv) account for 100 of 100
planned engineering points under the [original scope](MODELING_INDEPENDENCE_PLAN.md).
This is a completion measure for the selected work. The full desktop
workflow was exercised on one platform. Four of the five platforms have
validated base wheels. Apple Silicon remains unverified. The deployment
task required probing and documenting available systems, with one bounded
retry. Qualification for a complete desktop release remains limited to Linux x86-64.

| Work | Points | Evidence |
|---|---:|---|
| M1 · Rust project and CLI | 24 | [Initial replay](reports/studio09/jobs/379456.log.txt), [mapped input](reports/studio09/jobs/379474.log.txt), [checked draft](reports/studio09/delivery/model.groove.json) |
| M2 · Python and record access | 19 | [Original records](reports/studio09/jobs/379503.log.txt), [installed comparison](reports/studio09/jobs/379536.log.txt) |
| M3 · Desktop integration | 22 | [Template editing](reports/studio09/editor/), [installed actions and data](reports/studio09/delivery/) |
| M4 · Launch selection | 9 | [Route tests](reports/studio09/jobs/379514.log.txt), [desktop receipt](reports/studio09/jobs/379516.log.txt) |
| M5 · Deployment | 11 | [Platform matrix, hosts and limitations](reports/studio09/platforms/) |
| M6 · Delivery | 15 | [Contracts](reports/studio09/delivery/contracts.tsv), [test identities](reports/studio09/delivery/serial-checks.tsv), [file readback](reports/studio09/jobs/379816.log.txt) |

## Release files and platform limits

[Complete inventory](reports/studio09/delivery/inventory.tsv) · [SHA256SUMS](reports/studio09/delivery/SHA256SUMS) · [Separate unsigned previews](reports/studio09/delivery/previews.tsv) · [Preview checksums](reports/studio09/delivery/preview-SHA256SUMS)

The package list contains 11 files. The local set below is supplemented by
base wheels for Linux ARM64, Windows x86-64 and Intel macOS. The separate
preview folder contains two ZIPs for evaluating the Linux ARM64 and Windows
desktop. Both opened real welcome and template windows and round-tripped
the sample on their assigned runners. Windows used the wgpu backend with a
Direct3D 12 software adapter. Mac desktop archives are confined to the test
host pending a separate [redistribution review](tools/studio_notices/README.md).

[Actions 52800430286](https://github.com/LifeWorks/GROOVE/actions/runs/52800430286)
had three successful jobs and no assigned Apple Silicon machine.
[Platform receipts](reports/studio09/platforms/) distinguish the manually
stopped first queue from the provider cancellation on attempt two. The
scope excludes a third attempt and untested builds. The verified handoff
in `target/pbs/379816.bcm11` used the frozen product with the
[separate evidence and packaging script](https://github.com/LifeWorks/GROOVE/commit/6d21bca0ceb14db41f8eb983abb8d39ca5bba2cb).
The `packages/` folder holds the primary set. The `previews/` folder has its
own manifest. On GitHub the two manifests are [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/SHA256SUMS) for the primary set
and [preview-SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.9.0/preview-SHA256SUMS) for the two evaluation desktops.

## How to use the change

A working model can move between the desktop, the shell and a base
Python wheel. To try the [installed example](../docs/studio-model-projects.md),
open `examples/replay/model.inp` in `bin/groove studio`, change `nItr`
to 7 and press F4. Press Alt+J, include `examples/replay/coords.txt`
and save to a writable folder. Copy the JSON, open it, and restore to
a fresh directory. Select Alt+G to see template offsets. Review the
run with seed 123 and start it. Alt+7 shows the *recorded* positions.
The snapshot itself stores the inputs for a new experiment. Keep the
run directory and checkpoint to resume one already in progress.

[Check](reports/studio09/delivery/screens/launch/checked-draft.png) · [Save](reports/studio09/delivery/screens/launch/save-snapshot.png) · [Restore](reports/studio09/delivery/screens/launch/restore-snapshot.png) · [Run](reports/studio09/delivery/screens/launch/snapshot-run.png) · [Results](reports/studio09/delivery/screens/launch/snapshot-result.png) · [Recorded frame](reports/studio09/delivery/screens/launch/snapshot-frame.png)

![Local template after moving the snapshot](reports/studio09/delivery/screens/launch/restored-geometry.png)

## What the implementation shares

| Interface | Implementation and practical limits |
|---|---|
| Rust | [ModelProject](src/input/editor/project.rs) captures the exact source texts, resolved relative templates, profile and optional coordinates. Edits reuse the existing text editor and compiler. Source folders remain usable. Inputs must be UTF-8 and self-contained. Output files or folders must be new. |
| Shell | [Model commands](src/workflow/model.rs) pack, summarize, edit and unpack the same value. Plain input files still work. [The installed walkthrough](reports/studio09/delivery/) covers an exact edit and the CLI comparison. |
| Desktop | The [editor](studio/src/geometry.rs) can inspect template-local sites and edit their offsets. The recorded trajectory viewer remains a separate mode. A changed template needs to be saved and referenced by the input before the next [snapshot](studio/src/snapshot.rs). |
| Launch | [Routing](src/workflow.rs) prefers a present native binary for `groove studio`. Qt remains reachable with `groove gui` and `groove studio --qt`. The legacy coordinate and seed flags stay on the Python route. Explicit `--native` and `--tk` choices remain available. [Test](reports/studio09/jobs/379514.log.txt). |
| Python | [PyO3](python/src/project.rs) exposes immutable `groove.ModelProject`. [SystemRecords](python/python/groove/model/system.py) provides linked, read-only views of supported 2.2.5 archives, plus dictionary and JSON copies. This Python adapter does not implement upstream model construction and expert exporters. |

Of the 16 original public names, four retain independent implementations
(`Analyzer`, `Simulation`, `render_trajectory_movie` and `convert_simularium`).
Some operations still require their own optional packages. `System` now
has a partial route for reading saved records without ioNERDSS. Eleven
other names still require the provider, so **12 of 16 still require it for
their full behavior**. The two new GROOVE types do not inflate this count.
With the pinned provider installed, all 16 original names remain available,
including 14 original identities. [Base and provider results](reports/studio09/jobs/379503.log.txt) · [Installed readback](reports/studio09/jobs/379536.log.txt).

## Scientific and installation checks

- **Transferred draft.** [PBS 379516](reports/studio09/jobs/379516.log.txt)
  restored into a separate directory containing spaces and a non-ASCII
  character on the same host. All [23 output files](reports/studio09/delivery/snapshot.sha256)
  matched a fixed-seed CLI run byte for byte. The [seven samples](reports/studio09/delivery/copy_numbers_time.csv)
  cover 0–1.8 µs. Free plus bound counts stayed at three per site.
  [Three continuation and direct-run digests](reports/studio09/delivery/restart.sha256)
  agree across the 0.8.0 upgrade.
- **Regression.** [379521](reports/studio09/jobs/379521.log.txt) ran the
  default suite once. [379542](reports/studio09/jobs/379542.log.txt)
  compared all [test identities](reports/studio09/delivery/serial-checks.tsv)
  across 32 suites. All 1,123 prior passes and six additions passed. The
  same 63 were ignored. The [44 original contracts](reports/studio09/delivery/contracts.tsv)
  retain their 173 points and original criteria. Current checks supplement
  41. X07, P06 and P07 retain historical evidence. There was no new solver
  timing campaign.
- **Installation.** [379535](reports/studio09/jobs/379535.log.txt)
  collected the eight Kodiak files. [379536](reports/studio09/jobs/379536.log.txt)
  checked upgrades, literal shell and Python examples, Notebook, Qt, Tk
  and viewers. [All 12 installed cases](reports/studio09/delivery/cases.tsv)
  passed. Python matched all ten native exports in the
  [cross-check](reports/studio09/delivery/crosscheck.log.txt).
  [379537](reports/studio09/jobs/379537.log.txt) verified counts and
  checkpoints on Serial, two Rayon workers, Open MPI 4 with two ranks,
  and Open MPI 5 with two ranks and two workers each.
- **Scope.** [379505](reports/studio09/jobs/379505.log.txt) reviewed
  the source changes against the frozen releases. CLI, editor, coordinate
  reader and JSON adapters changed. The underlying simulation mathematics,
  random streams, restart formats and MPI defaults were retained. The
  existing limitations in [compatibility](COMPATIBILITY.md) still apply.
  No claim of universal C++ equivalence follows from this replay.

## Linux delivery and traceability

The [local inventory](reports/studio09/delivery/linux-candidates.tsv)
and [local checksums](reports/studio09/delivery/linux-SHA256SUMS) are
the original files from `target/pbs/379535.bcm11`. The directory
`packages/` on Kodiak contains eight files plus its manifest.

| Candidate | Bytes | Producer |
|---|---:|---|
| Linux x86-64 standalone serial | 8,173,876 | [379522](reports/studio09/jobs/379522.log.txt) |
| Linux x86-64 native Studio and serial tools | 12,077,870 | [379516](reports/studio09/jobs/379516.log.txt) |
| Linux x86-64 Open MPI 4 | 24,227,809 | [379518](reports/studio09/jobs/379518.log.txt) |
| Linux x86-64 Open MPI 5 | 24,226,748 | [379517](reports/studio09/jobs/379517.log.txt) |
| Parallel source with locked dependencies | 6,287,522 | [379520](reports/studio09/jobs/379520.log.txt) |
| Studio source with locked dependencies | 67,395,706 | [379516](reports/studio09/jobs/379516.log.txt) |
| Python source and installer | 4,374,557 | [379528](reports/studio09/jobs/379528.log.txt) |
| Linux x86-64 ABI3 wheel, glibc 2.34 or newer | 1,405,407 | [379528](reports/studio09/jobs/379528.log.txt) |

The initial [379519](reports/studio09/jobs/379519.log.txt) host lacked
`/usr/bin/python3.11`. It never qualified. On n051 the same frozen
source produced a single wheel installed on 3.10.4, 3.11.13, 3.12.8,
3.13.0 and 3.14.6. See the [five receipts](reports/studio09/platforms/linux-x86_64/).
The desktop ran in a fresh home under X11 with software OpenGL and an
empty executable search path. It used the host graphics libraries.
The operating system itself still had development tools. This verifies
runtime isolation within that host.

[PBS 379818](reports/studio09/jobs/379818.log.txt) checked the report at [`5b8e5fcf`](https://github.com/LifeWorks/GROOVE/commit/5b8e5fcf5397966be8bb34d4d5b508d564d7f041). All 274 local references resolved. Both inventories matched the original handoff. The product source remained at `1a198898`.

## Issues and follow-up

The [issue audit](ISSUE_RESOLUTION_AUDIT.md) links each fix and its
evidence. [#721](https://github.com/LifeWorks/GROOVE/issues/721)
and [#722](https://github.com/LifeWorks/GROOVE/issues/722) addressed
native camera reuse and the snapshot chooser.
[#723](https://github.com/LifeWorks/GROOVE/issues/723),
[#724](https://github.com/LifeWorks/GROOVE/issues/724) and
[#725](https://github.com/LifeWorks/GROOVE/issues/725) covered the
build interpreter, third-party notices and public stub checks. All five
were verified and closed on the development branch. The
[379523 review](reports/studio09/jobs/379523.log.txt) found 21 open
records and no open delivery gates at the freeze.

Keep the optional provider for specialist modeling, retain the existing
Qt and Tk routes and keep original run directories for restart. The
system archive view, portable starting model and recorded trajectory
each serve a different purpose. M09 and M10 remain outside the agreed
scope. No major performance comparison or change of simulation backend
was undertaken.
