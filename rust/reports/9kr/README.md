# Two competitors on crowded parallel tracks

[343971](343971.log.txt) tested solver `0e94f674` with driver
`aa7ee152` and C++ 316507. The [192 native splits](crowd.tsv)
preserve the full Rust snapshot through step 32. The other comparisons
use counts, printed coordinates, specific partners and generator states.
The [protocol](protocol.md) fixes the rates, axes and spacings.

| Compared histories | Exact | Conflict at first difference in C++ | Already different at the cut | Rejected |
|---|---:|---:|---:|---:|
| Original C++ and Rust | 163 | 29 | 0 | 0 |
| Rust reading C++ and direct Rust | 186 | 0 | 4 | 2 |
| C++ reading Rust and direct Rust | 165 | 27 | 0 | 0 |
| Rust reading C++ and original C++ | 165 | 25 | 0 | 2 |

All 64 irreversible starts agree. The [first differences](check/first.tsv)
for the 29 fresh trajectories expose a free soluble partner from a
previous bond inside 2 nm of a free axial site. All are more than
2 × 10⁻⁹ nm inside the threshold. The generator still agrees at that
step. The bonds differ immediately in 16 cases. In 13, positions
differ first. At 4 nm spacing 24 of 96 starts diverge, compared to
five of 96 at 16 nm. Retain the strict discrepancies under
[#80](https://github.com/LifeWorks/GROOVE/issues/80).

The [Rust histories](check/history.tsv) contain 233 changes of
partner including 175 between tracks. The 6,144 steps include 90
simultaneous breaks and 1,654 frames with both partners bound.
None of the 36,898 eligible free pairs is below the cutoff.
Two step-8 C++ transfers already contain a conflict. All four
accepted imports that differ from direct Rust start from a C++
history that diverged earlier. Compare those separately with the
incoming trajectory. Preserve the [per-step evidence](crowd_steps.tsv)
and [grouped verdicts](check/matches.tsv).

[344183](review/344183.log.txt) labeled four unsampled cut generators
as different and used the direct predecessor for these imports.
[344243](check/344243.log.txt) fixes
[#318](https://github.com/LifeWorks/GROOVE/issues/318) and verifies
the original counts and history statistics byte for byte. See
[the driver](queue.tsv), [initial review](review/queue.tsv),
[corrected review](check/queue.tsv) and [commands](../../TESTING.md#crowded-parallel-tracks).
