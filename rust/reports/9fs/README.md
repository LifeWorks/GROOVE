# Compartment transfer with small rigid templates

Each row compares two particles in a 96 nm cube with a concentric
sphere of radius 24 nm. The 240 cases cover five shapes (point,
one arm, two opposite arms, a center and an arm using either site),
four directions (closed, inward, outward, both), specified and
random positions, and seeds 1, 2, 7, 17, 123 and 832. The observation
window runs through step 10. No pair channels are present.

| PBS | Rust revision | Matching cases | Evidence |
| --- | --- | --- | --- |
| 318115 | 1bc0158 | 187/240 | [First comparison](first.tsv) |
| 318118 | 8bb69b9 | 235/240 | [Radius correction](radius.tsv) |
| 318119 | b2a26bd | 240/240 | [Final comparison](fixed.tsv) |

The three runs use the regular [316507 reference](../9bt/README.md)
including the committed #88 correction. The two
earlier jobs deliberately remain recorded as failed comparisons.
The full revision IDs and reference digest are in [measure.py](measure.py).

## Two independent differences

- [#218](https://github.com/LifeWorks/GROOVE/issues/218) affected 48 point
  imports. The C++ monomer radius is at least 0.0001 nm. The writer now
  uses the template radius, and the reader also accepts the earlier
  geometric value for those monomers.
- [#219](https://github.com/LifeWorks/GROOVE/issues/219) affected five
  trajectories. After a failed entry draw with positive probability,
  a completely submerged proposed body reflects at its nearest rotated
  site or center. For each [first divergence](wall.tsv), undoing the
  center reflection and moving the body according to that site gives
  the C++ center within 0.000002 nm using six-decimal XYZ data.
  Shallow and inactive proposals retain the center rule. Linked bodies
  keep the collective reflection and the three known #87 differences.

## Verification

318119 has 93 entries and 116 exits across 102 trajectories, with 17
steps where both particles cross. PBS 318130 independently reread the
trajectories, counts, final poses, first 4,996 bytes of the generator
states at each step and 720 continuations from step 3 (native, C++ to
Rust and Rust to C++). Native checkpoint bytes also match. 318135
repeated the audit and compared the five earlier tables against 318122,
318123 and 318127–318129. Serial 318120 passed 711 checks and release
318121 passed 613 with overlap. See [reproduction](../../TESTING.md#small-compartment-templates).

This comparison isolates the same geometry on both sides of a single
boundary. It does not settle the destination state discrepancy in #167,
history after long periods without a transfer attempt, or the order of
state switches among binding reactions in #220.
