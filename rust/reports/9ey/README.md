# Preserve the nonrotating planar rod carrier

[Issue #205](https://github.com/LifeWorks/GROOVE/issues/205) affects
the virtual carrier recorded in serial checkpoints for a single type
of nonrotating, two-site rods. On
`a20615c4a24a6bd64d1dbec28d01cf79a078f49e` the new v43 checkpoint
adds the center and tip of the carrier to the v8 layout. It keeps
the first translation, each subsequent capture position and the
unchanged pose between captures. The plane uses absolute coordinates
for rotation, free motion, release and reflection. The carrier enters
a serial-neighbor assembly on the first species addition.

The original inputs, seed lists and C++ solver from
[9ex](../9ex/README.md) are unchanged. 317826 [standard](small.tsv),
317827 [high release](turnover.tsv) and 317828 [placement](placement.tsv)
pass the same 272 counts, printed coordinate and MT comparisons.
317837 records all [301 cuts](cuts.tsv). The 155 v22 cuts, including
their entire precision comparisons, are unchanged.

| Maximum distance in nm | 9ex | 9ey |
|---|---:|---:|
| Carrier, direct runs | 7.375 | 8.882e-16 |
| Explicit points, direct runs | 9.099e-12 | 5.872e-15 |
| Rust reading its own serial file | 8.882e-16 | 0 |
| Rust reading C++ | 9.099e-12 | 3.553e-15 |
| C++ reading Rust | 8.651e-12 | 5.872e-15 |
| Return compared with C++ self read | 9.099e-12 | 3.553e-15 |

All 146 carrier distances on the plane decreased, including 145
that became zero. All restarted carrier comparisons are exact.
Three cuts have slightly larger direct distances for the explicit
points. Five have larger imports, two have larger returns and four
have larger differences against C++ self reads. All stay below
5.88e-15 nm. The native solver reproduces each uninterrupted final
snapshot byte for byte.

317829 and 317830 passed 682 serial checks and 591 functional tests.
The sets overlap. 317831 and 317835 exercised four rate changes before
the first addition, retaining 22/32 original and 32/32 diagnostic
histories under #179. Their 16 planar cases use v43 before the
addition and v41 afterwards. 317833–834 retain all exchange and
sequence outcomes. 317844 checked these comparisons and the full
restart evidence on PBS. The [commands](../../TESTING.md#single-rule-competition-and-carrier-motion)
also cover the earlier v8 results.
