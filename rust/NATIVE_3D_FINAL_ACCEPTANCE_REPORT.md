# GROOVE 0.8.0 · Native 3D acceptance

**[GROOVE v0.8.0](https://github.com/LifeWorks/GROOVE/releases/tag/v0.8.0)** · [Linux x86-64 desktop](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/groove-studio-0.8.0-82a8ae85d594-linux-x86_64.tar.gz) · [SHA256SUMS](https://github.com/LifeWorks/GROOVE/releases/download/v0.8.0/SHA256SUMS)

All six [frozen tasks](NATIVE_3D_PLAN.md) passed. On the installed native desktop a user can run the supplied example, continue it, find a recorded contact, inspect both participating sites and export the observation without installing Python, Qt, MPI or ioNERDSS. The default desktop remains Qt through `groove studio` and `groove gui`. Select `--native` for this viewer.

[Installation](../docs/studio-installation.md) · [Illustrated tutorial](../docs/studio-trajectory.md) · [Captures and data](reports/studio08/delivery/) · [Asset inventory](reports/studio08/delivery/inventory.tsv) · [Archived checksums](reports/studio08/delivery/SHA256SUMS) · [PBS records](reports/studio08/jobs/index.tsv) · [Hosted platforms](reports/studio08/platforms/)

## Try the release

Extract `groove-studio-0.8.0-82a8ae85d594-linux-x86_64.tar.gz` (11,314,490 bytes) into a new directory with X11 and OpenGL available. Open `bin/groove-studio`. Choose **Open example model**, then follow the [five-frame replay](../docs/studio-trajectory.md#follow-a-binding-event). For existing output, select its run in **Results → 3D**. From the extracted desktop directory the same operation in Bash or Fish is

```bash
bin/groove studio --native --trajectory ../replay-3d/1/finish
```

This path assumes the [tutorial layout](../docs/studio-trajectory.md). Use a graphical workstation or an allocated compute session. The [installed example](reports/studio08/delivery/) also documents editing a copy, checking it, running it and continuing a 0.7.0 project.

## What the user can see

The [replay input](tests/fixtures/sites/replay/) has three A molecules. The installed solver ran with seed 123, with and without a native continuation after step 1. PBS 379261 drove the installed application through X11 events. It opened the linked history, selected the recorded partner and saved the complex. The image below is the **running application**, including the clock, site pairing and linked count trace.

![Step 1 with a selected pair and its measured count](reports/studio08/delivery/screens/inspector.png)

| Time | Observation | How to check it |
|---|---|---|
| 0.3 µs | Row 1 site c and row 2 site q form the recorded pair. The frame has one free monomer. | [Source](reports/studio08/delivery/inputs/1.json) · [Selection](reports/studio08/delivery/screens/group.png) · [Six CSV rows](reports/studio08/delivery/selected/coordinates.csv) |
| 0.6 µs | The recorded pair list is empty. | [Source](reports/studio08/delivery/inputs/2.json) · [Window](reports/studio08/delivery/screens/unbound.png) |
| 0.9 µs | The count and PDB give a group. There is no matching record for the individual sites. The interface shows **No bond data**. | [PDB](reports/studio08/delivery/inputs/3.pdb) · [Seek from the count trace](reports/studio08/delivery/screens/counts.png) |

The [2400 × 1036 PNG](reports/studio08/delivery/selected/frame.png) is rendered independently at the requested resolution. It shows all three visible molecules. The CSV covers only the selected pair, with two centers and four sites. [View metadata](reports/studio08/delivery/selected/view.json) records the source, time, units, rows, camera and evidence. The [independent verifier](pbs/trajectory_verify.py) checks the projected centers, link pixels, scale and source coordinates.

## Acceptance by task

| ID | Implementation | Result and evidence |
|---|---|---|
| V1 | [Shared reader](src/bin/nerdss-data/motion.rs), [native PDB](src/bin/nerdss-data/motion/pdb.rs), [saved XYZ](src/bin/nerdss-data/saved.rs) | Sparse steps, cancel, out-of-order reads, model requirements and adjacent fields passed. [379229](reports/studio08/jobs/379229.log.txt), [379230](reports/studio08/jobs/379230.log.txt), [379260](reports/studio08/jobs/379260.log.txt), [379266](reports/studio08/jobs/379266.log.txt) |
| V2 | [Controls](studio/src/trajectory/controls.rs), [projection and picking](studio/src/trajectory/raster.rs) | Played, paused, changed rate, rotated, panned, selected and fit a group. Sphere and compartment radii have separate checks. [379259](reports/studio08/jobs/379259.log.txt), [379261](reports/studio08/jobs/379261.log.txt) |
| V3 | [Site evidence](studio/src/trajectory/links.rs), [checkpoint](src/bin/nerdss-data/motion/annotations.rs) | Selected a pair, followed its partner and verified the group. The separate [state example](reports/studio08/delivery/screens/phosphorylated.png) shows seven matching molecules out of twelve. [Source counts](reports/studio08/delivery/inputs/state-counts.dat) |
| V4 | [Clock, segments and measured counts](studio/src/trajectory/study.rs) | Five frames across two segments with one copy of the shared step. Seeking uses the closest recorded time, earlier on ties. Missing earlier clocks give [iteration-only output](reports/studio08/delivery/clock-after/view.json). [379259](reports/studio08/jobs/379259.log.txt), [379261](reports/studio08/jobs/379261.log.txt) |
| V5 | [Export](studio/src/trajectory/export.rs) | PNG pixels, original coordinate precision and view metadata checked on selection, missing clock, standalone and large data. [379261](reports/studio08/delivery/), [379279](reports/studio08/delivery/captures.tsv) |
| V6 | [Desktop package](pbs/studio_native.pbs), [installed checks](pbs/io05_accept.pbs), [inventory](pbs/studio_candidates.pbs) | Independent installation, upgrade, legacy checks, multi-platform wheel readbacks and file hashes passed for the delivered set. [379261–379280](reports/studio08/), [379282](reports/studio08/jobs/379282.log.txt) |

## Scale and execution

The [egui workbench](studio/src/trajectory.rs) moves indexing, frame reads, image rendering and writes off the UI thread. It retains two previous observations alongside the current view. The CPU computes orthographic projection, depth and selection. Glow presents the result through OpenGL. [PBS 379242](reports/studio08/jobs/379242.log.txt) also opened a test window with wgpu on an H200 NVL through Vulkan. That test measured display availability only. No GPU solver or speedup claim is part of this release.

[PBS 379243](reports/studio08/jobs/379243.log.txt) generated seven frames using the released 0.7.0 solver. At [step 30](reports/studio08/delivery/screens/large-seek.png), the verifier matched every one of the **65,536 center and site rows for 32,768 molecules** against the XYZ source. At [step 60](reports/studio08/delivery/screens/large.png) the matching checkpoint provided endpoint data. This is a data fidelity and interaction check. It does not establish a minimum frame rate on other hardware.

## Scientific and deployment controls

- [PBS 379266](reports/studio08/jobs/379266.log.txt) ran the single clean-install regression. The [31-suite comparison](reports/studio08/delivery/serial-checks.tsv) retained 1,115 passing cases and all 63 previously ignored cases. Eight new reader cases passed, giving **1,123 passed**. Two MPI selection checks are separate. The isolated Studio crate passed ten default tests. Both fixture-dependent Studio tests ran in [379259](reports/studio08/jobs/379259.log.txt).
- The [workflow ledger](reports/studio08/delivery/contracts.tsv) retains 44/44 mandatory workflows and the original 173 points. Forty-one entries have supplemental evidence from this candidate. The existing study scheduler lifecycle, earlier timings and tracking tools retain historical evidence only. No repeat of the full model matrix or performance study was needed. The simulation algorithm, random sequence, restart writer and MPI adapters are unchanged from 0.7.0. M09 and M10 retain their previous scope.
- [PBS 379261](reports/studio08/jobs/379261.log.txt) used a fresh directory containing spaces and a Greek letter, a private home, empty application PATH and Xvfb with Mesa. [Library evidence](reports/studio08/delivery/graphics.txt) and [no-display diagnostics](reports/studio08/delivery/no-display.txt) supplement the actual GUI runs. The verification host had a Python interpreter for the independent driver. This was application isolation on a shared OS. An XKB warning about the host compose table is preserved in the [installation record](reports/studio08/delivery/).
- [The installed comparison](reports/studio08/jobs/379274.crosscheck.log.txt) matched five copies of the seed-123 final checkpoint, PDB and three histories across versions and entry points. All ten native analysis exports, including matrices and lifetimes, matched the Python bindings. [PBS 379274](reports/studio08/jobs/379274.log.txt) passed 12 installed cases, including Tk, Qt, 16 Python names, Jupyter, migration, movies and external viewers. The [Qt seed fixture](reports/studio08/qt/) retains the reproduced failure and checks 24 automatically seeded replay files.
- [379262](reports/studio08/jobs/379262.log.txt) and [379263](reports/studio08/jobs/379263.log.txt) covered Open MPI 5 and 4, both adapters and a change from two ranks to one. [379265](reports/studio08/jobs/379265.log.txt) covered parallel offline source. [379272](reports/studio08/jobs/379272.log.txt) verified deterministic serial, Rayon and hybrid studies.

## Decisions and limits

Use the native package for interactive Linux x86-64 replay. Retain Qt and Tk for existing workflows. The stable Python APIs, optional ioNERDSS adapter and specialist movie and visualization tools remain available. This viewer works with recorded GROOVE data. Keep the matching model for XYZ and preserve restart ancestry for physical time. Row numbers are frame-local. The viewer never assigns a bond from distance or carries an unrecorded state forward. Playback does not reconstruct missing observations.

[Actions 52693609714](https://github.com/LifeWorks/GROOVE/actions/runs/52693609714) is separate from Kodiak. Three hosted base wheels passed. The macOS Apple Silicon job never acquired a runner on either attempt. The overall workflow reports failure, and there is no Apple Silicon package. The [platform report](reports/studio08/platforms/) defines exactly what was exercised, including the Windows OpenGL limitation.

All [14 branch issues](reports/studio08/issues.tsv) were verified and closed. [PBS 379280](reports/studio08/jobs/379280.log.txt) checked 719 records and 2,910 pinned paths, with 21 open issues and no delivery blockers. The [failure record](reports/studio08/#retained-failures) includes the initial Qt fixture and report reader failures.

Before #714, the inherited GitHub workflow also triggered 19 automatic Linux runs. One baseline passed, 17 failed from the test import fixed under #715, and one was cancelled. The [scheduling log](reports/studio08/scheduling/) explains the correction. These runs did not qualify the candidate.

## Release identity

| Item | Revision or evidence |
|---|---|
| Previous release | [v0.7.0](https://github.com/LifeWorks/GROOVE/tree/511b6373018237c0b86c6719b783ec3fb728fb9e) |
| All executables, all wheels and offline Rust sources | [82a8ae85d59492c76e10b37d047ba4780408b8bd](https://github.com/LifeWorks/GROOVE/commit/82a8ae85d59492c76e10b37d047ba4780408b8bd) |
| Python source and installer | [2e5bdaeee8398a691696cd754db54b2b15bbf08f](https://github.com/LifeWorks/GROOVE/commit/2e5bdaeee8398a691696cd754db54b2b15bbf08f) · only `rust/python/tests/pygui.py` differs |
| Installed verification and collection tools | [2edd7ed847a7a6ed02cea87ec9d35d8187208dac](https://github.com/LifeWorks/GROOVE/commit/2edd7ed847a7a6ed02cea87ec9d35d8187208dac) |
| Original package directory | `target/pbs/379282.bcm11/packages/` in the [0.8 worktree](MAINTENANCE_RECOVERY.md) |
| SHA-256 of the [checksum file](reports/studio08/delivery/SHA256SUMS) | `52bd31f6fc74ea4dae1f10a32061ac2e9b93e1e4c4e89ab3688f7f6264478b13` |

The [inventory](reports/studio08/delivery/inventory.tsv) covers 11 files totaling 149,718,547 bytes. It assigns each file its own producer, byte count, digest and source revision. The verifier checked the original eight local products, substituted only the independently installed Python source from 379273, and admitted each additional wheel only after the platform-specific installation evidence matched. The auxiliary wheel from 379273 is excluded. Raw files remain under `target/pbs/<job-id>.bcm11/` and `target/verify08/`. The [release tag](https://github.com/LifeWorks/GROOVE/tree/v0.8.0) includes the validated program, release documentation and verification records. Its asset files match the original acceptance manifest.
