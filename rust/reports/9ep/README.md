# Rate changes before the first species addition

a7a2513 adds rate stages to the original single-solute surface model.
In both geometries the state can retain anchors formed at earlier rates.
The original stored pose, counter, random stream and spherical carrier
are preserved. Adding B upgrades a single-type checkpoint to v11.
Later C and D additions retain the current pose and occupancy.
[#184](https://github.com/LifeWorks/GROOVE/issues/184) records the
cumulative counter failure fixed in f38a86d. An old release can explain
a missing bond even when every current off rate is zero. A control that
never permitted release still rejects the excess count.

The driver on ad83102 starts one rod near the boundary or eight free
rods and uses eight seeds in each geometry. It tests four rate stages
and three additions at step 1 and again after waiting through a stop,
a release pulse at step 4 and a macroscopic restart. The 224 immediate
cuts cover 64 v8, 64 v22 and 96 v11 files. BR1 identifies a rate-only
writer. SA1 records the most recent introduction of a species.
All 288 native continuations and 384 serial imports passed.

| PBS | Revision | Result |
|---|---|---|
| 317587–589 | a7a2513 | 664 serial checks, 575 functional tests, previous surface exchange table reproduced |
| 317596 | ad83102 | [Original](original.tsv), 32/32 starts, held returns, reopened returns and expanded returns. Pulse 22/32. Exit 1 |
| 317597 | ad83102 | [Diagnostic](diagnostic.tsv), 32/32 starts and 128/128 returns. Exit 0 |
| 317600–601 | 415cceb | 668 serial checks and 579 functional tests, with overlapping coverage |
| 317605 | 415cceb | Repeated diagnostic table, identical bytes |
| 317614 | fa4ce9b | Raw replay of both 9eo and 9ep passed |

The pulse differences under [#179](https://github.com/LifeWorks/GROOVE/issues/179)
are the six box and four sphere cases that held a rod just before the
pulse. With zero capture and a release rate of 1e12 per second, the
original reader keeps that anchor. The diagnostic applies the limiting
release probability in a job-local copy. It agrees with Rust. The two
arms use identical paired return files. All code and control definitions
are in the repository, including [exact commands](../../TESTING.md#surface-rates-before-adding-species).
