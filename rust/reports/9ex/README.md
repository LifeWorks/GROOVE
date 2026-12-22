# Single-rule occupancy, release and placement

The [capacity driver](../../pbs/surface_capacity.py) runs with
CAPACITY_SINGLE=1. There are 16 two-site rods of the same type in
the same 16 initial positions as [9eu](../9eu/README.md). They can
attach to the surface but have no soluble reaction. The single-rule
solver does not call the assembly search. Each geometry uses one, two
or four free sites. The independent controls use the original 316507
executable and no forced events.

| Grid | Jobs | Exact at each revision | Captures | Releases |
|---|---|---|---:|---:|
| [Standard](small.tsv) | 317795, 317802, 317803, 317808 | 48, 54, 72, 72 of 72 | 54 | 1 |
| [High release](turnover.tsv) | 317796, 317806, 317809 | 51, 72, 72 of 72 | 65 | 45 |
| [Placement](placement.tsv) | 317797, 317805, 317807, 317811 | 84, 111, 120, 128 of 128 | 32 | 0 |

See [history](history.tsv) for all revisions and strict exit codes.
317794 was a six-case pilot with seed 123 and one site. It had no
capture. The extended grids show the following differences.

* [#202](https://github.com/LifeWorks/GROOVE/issues/202) uses available
  sites after release to decide which candidates visit the surface.
  The last site can be consumed before all queued draws finish.
  317802 recovers all 72 random streams in the standard grid.
* [#203](https://github.com/LifeWorks/GROOVE/issues/203) uses rounded
  carrier mobility for the planar capture rotation. 317803 matches
  the printed coordinates in all 72 cases.
* [#198](https://github.com/LifeWorks/GROOVE/issues/198) also applies to
  single-rule searches. The capture kernel and distance limit now use
  the same carrier mobility. 317807 recovers nine additional cases,
  including planar seed 60.
* [#204](https://github.com/LifeWorks/GROOVE/issues/204) checks the carrier
  against all destination sites before translating supplied centers.
  The translated rods can then relocate the carrier. The last eight
  initial orientations agree at planar seeds 24 and 49 and spherical
  seeds 7, 12, 25, 29, 30 and 45.

Revision `caae79712504da2a1eff1d00d66f20e11342fb6a` matches the
original output counts, printed positions and MT records in all 272
histories. 317816 measured [301 cuts](cuts.tsv) including 58 full
surfaces and 29 subsequent refills. The 146 v8 and 155 v22 native
restores agree byte for byte with their uninterrupted final states.
Serial continuation matches in both directions, including every
recorded release. Original plane captures are absent under #191.
The largest distance between explicit centers or tips is below
9.1e-12 nm. The v8 serial writer substitutes a planar carrier at the
origin of the lower wall. This leaves a measured carrier difference
of up to 7.375 nm in the exported history. See
[#205](https://github.com/LifeWorks/GROOVE/issues/205) and the
[follow-up results](../9ey/README.md).

317812 and 317813 passed 680 serial checks and 589 functional tests
with overlapping coverage. 317814 and 317817 retained 22/32 and 32/32
prefix results under #179. 317818–820 repeated exchange, sequence,
fresh and multi-type capacity controls. Some native digests changed.
All comparison outcomes were preserved. 317836 reconstructed the raw
results and [seven permanent examples](../../tests/surface_add/single.rs),
including an older v8 cut and an original C++ continuation. See
[TESTING](../../TESTING.md#single-rule-competition-and-carrier-motion).
