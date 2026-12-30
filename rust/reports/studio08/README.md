# GROOVE Studio 0.8.0 evidence

[Final acceptance](../../NATIVE_3D_FINAL_ACCEPTANCE_REPORT.md) · [Six acceptance tasks](../../NATIVE_3D_PLAN.md) · [PBS receipt index](jobs/index.tsv) · [Guide figures](guide/) · [Trajectory tutorial](../../../docs/studio-trajectory.md)

Start from [0.7.0](https://github.com/LifeWorks/GROOVE/tree/v0.7.0) at `511b6373`. The [earlier scientific comparisons](../studio07/delivery/) remain the baseline. Each job has its own folder `target/pbs/<id>.bcm11/` in the Studio 0.8 worktree and a corresponding scheduler record. The versioned logs omit repeated path prefixes. [The PBS driver](../../pbs/trajectory.pbs) takes a committed revision. [The X11 script](../../pbs/trajectory_x11.sh) drives an external window through the X server.

| Area | Evidence |
|---|---|
| File reader | [379229](jobs/379229.log.txt) adjacent ATOM fields, [379230](jobs/379230.log.txt) sparse and cancelled reads, [379231](jobs/379231.log.txt) native checkpoint, [379260](jobs/379260.log.txt) adjacent CRYST1 fields |
| Replay | [379232](jobs/379232.log.txt) continuous and resumed recordings with an identical final checkpoint, [379234](jobs/379234.log.txt) camera and selection |
| Presentation | [379241](jobs/379241.log.txt) default desktop on n051, [379242](jobs/379242.log.txt) optional wgpu window using H200 NVL and Vulkan. The latter is a display probe only. The scene itself uses the same CPU rasterizer. |
| Saved states | [379248](window/) picks a molecule and follows a recorded site link. [379249](jobs/379249.log.txt) independently projects the selected points. [379251](jobs/379251.log.txt) verifies the export indicator. |
| Large XYZ | [379243](jobs/379243.log.txt) uses the released 0.7 solver, the existing D-32768-480 deck and seed 123 through step 60. The seven frames have SHA-256 `1900759bfae3e83e504e3cb8c882374eeaae3e6e0400168c9b2670dbe7ccfacc`. |
| Linked views | [379253](jobs/379253.log.txt) selects from Results, rotates, pans, seeks and compares 65,536 saved positions. [379255](jobs/379255.log.txt) runs the 0.8 launcher, rate control and playback. |
| Standalone and partial copies | [379252](jobs/379252.log.txt) compares [old](diagnostics/old-file.png) and [new](diagnostics/standalone.png) handling of a loose PDB. [379259](jobs/379259.log.txt) compares a [false time](diagnostics/clock-before.png) and [iteration-only display](diagnostics/clock.png) after omitting a parent deck. |
| Guides | [379258](jobs/379258.log.txt) verifies both offline bundles and opens the tutorial via [Bash](guide/bash-launch.png) and [Fish](guide/fish-launch.png). |

## Frozen build

[Installed desktop and original data](delivery/) · [Python test correction](qt/) · [GitHub issue comments](issues.tsv)

| Job | Outcome |
|---|---|
| [379261](jobs/379261.log.txt) | Installed native desktop, offline source, legacy interactions, replay, 3D, Bash and Fish |
| [379262](jobs/379262.log.txt) and [379263](jobs/379263.log.txt) | Open MPI 5 and 4 archives, restart from two ranks to one using both adapters |
| [379264](jobs/379264.log.txt) | Linux x86-64 release wheel on five Python versions, initial Python sources |
| [379265](jobs/379265.log.txt) | Offline parallel tree with both adapters and hybrid programs |
| [379266](jobs/379266.log.txt) | Single clean-install regression. Cargo ran 1,123 tests and ignored 63 by default. Both MPI selection tests also passed. |
| [379267](jobs/379267.log.txt) | Independent lightweight CLI distribution |
| [379268](jobs/379268.log.txt) | Issue ledger through #718 |
| [379270](jobs/379270.log.txt) | Verified the original eight local builder digests |
| [379272](jobs/379272.log.txt) | Deterministic studies with serial, Rayon, Open MPI 4 and Open MPI 5 hybrid programs |
| [379273](jobs/379273.log.txt) | Python source archive with the #719 test correction. Its auxiliary wheel remains in the build directory. |
| [379274](jobs/379274.log.txt) | Reproduced #719 with both solvers. All 12 installed cases and the [desktop comparisons](jobs/379274.crosscheck.log.txt) passed. |
| [379276](jobs/379276.log.txt) | Issue ledger through #719 |
| [379279](jobs/379279.log.txt) | Original [workflow criteria](delivery/contracts.tsv), [test names](delivery/serial-checks.tsv) and [image files](delivery/captures.tsv) reconciled with the archived outputs |

## Candidate files

[PBS 379282](jobs/379282.log.txt) checked all 11 files in
`target/pbs/379282.bcm11/packages/`. The [inventory](delivery/inventory.tsv)
records individual revisions and producers. The [checksum file](delivery/SHA256SUMS)
is a copy from the final directory. The [platform results](platforms/)
distinguish real installations from window probes and unavailable runners.

## Issue resolution

[PBS 379280](jobs/379280.log.txt) checked 719 records and 2,910 distinct
source and evidence paths. The [14 branch issues](issues.tsv) each have
one verified resolution. The 21 remaining open issues include no delivery
blockers for the desktop candidate.

## Retained failures

[379278](jobs/379278.log.txt) treated a Cargo suite summary as an individual test. [The corrected reader](../../pbs/trajectory_evidence.pbs) checks each suite total against its named entries. The raw log of 379266 was used in both attempts.

[379271](jobs/379271.log.txt) stopped in the [Qt automatic seed check](jobs/379271.studio.log.txt). See the [failed receipt](qt/original-run.json) and [solver output](qt/original-output.txt).

[379228](jobs/379228.log.txt) had an invalid shared comparison build. [379239](jobs/379239.log.txt) identified a stale feature lock. [379244](jobs/379244.log.txt) first clicked row two and expected row one. [379245](jobs/379245.log.txt) exposed Escape closing the application with a menu open. Superseding checks and the corresponding fixes are linked in the [issue ledger](../../ISSUE_RESOLUTION_AUDIT.md). The [branch scheduling record](scheduling/) covers the inherited automatic Linux workflow and the strict Kodiak readback.
