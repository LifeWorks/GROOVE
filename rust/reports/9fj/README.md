# 9fj · Distributed diffusion and capture inside a spherical container

`1bac506dfe41bb17f1cffee820580400d083d027` uses the serial rigid rotation
and spherical reflection routines on the owner. The Cartesian grid
covers the enclosing cube. Motion is constrained by the sphere. After
rotation around the mass center the furthest endpoint determines a
common reflection. New source positions are drawn uniformly within the
sphere with retries in the individual particle stream. 317929 and
317930 passed 696 and 602 overlapping checks.

## Motion

The [driver](../../pbs/domain_rotation.py) places eight points in an
18 nm sphere. It checks three competing reactions, reversed declarations,
two reactions, and a variant with all three on rates divided by 10,000.
A and R have unequal masses. One series allows rotation of both
species. In the other, R locks a mixed pair's orientation. Each uses
seeds 1, 17, 123 and 832 and eleven layouts with restarts, rebalancing
and worker changes. The independent reconstruction uses elementary
axis rotations and translates the whole dimer for each radial bounce.

| PBS | Rotation | Dimer motion steps | Dimer bounces | Free bounces | Free retries | Cross-owner cycles |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 317941 | [Both](both-rotation.tsv) | 7,194 | 738 | 1,614 | 98 | 96 |
| 317942 | [A only](one-rotation.tsv) | 7,194 | 747 | 1,614 | 98 | 95 |

The [both](both-rules.tsv) and [A only](one-rules.tsv) tables span 352
segments, 9,056 frames and 2,886 saved encounter records. Each cycle
counts a cross-owner capture, movement of an existing dimer to another
owner and subsequent release in one segment. Maximum center error was
9.6071e−15 nm. Counts include repeated steps across layouts.

317935 and 317936 on `69f9cdf0775340fd225f1ab6fddae57c368e92a3`
failed the free-retry coverage requirement. There were zero retries
for the first three inputs. `91fcebe0a64e6c23b461e3c8d6ac8489f518dbae`
retains those inputs and the same requirement, adding the slower
fourth input. The first 132 rows of each new table match the entire
corresponding original table byte-for-byte.

## Output and regression

317937 on 69f9cdf covered 80 [dense and sparse output pairs](output/sphere-sparse.tsv)
in a sphere of radius 20 nm. All 2,152 changes were recovered including
1,816 between sampled frames. The checks include 664 manifests, 1,100
JSON snapshots, 570 tables, 1,160 CIF files and 26 joins.

317948 on `abee53b01aa2423275aaf5bd5f6c7de087113527` replayed the
files for this stage, [9fa](../9fa/README.md) and [9fc](../9fc/README.md).
See [commands](../../TESTING.md#distributed-spherical-points) and
[near-wall statistics](../9fk/README.md). The test covers centered
points within a sphere. Membrane-bound motion uses separate geometry.
