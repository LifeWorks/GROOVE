# Serial checkpoints between surface additions

[All 24 cases](exchange.tsv) exercise three rod batches, held and free
parents, soluble competition, and both reflecting boxes and spheres.
Use the [reproduction commands](../../TESTING.md#serial-surface-additions)
with the same two readers. Preserve the input sequence and matching MT
files for each checkpoint.

- 317563 on e4aa48b50dd68391d58147f3e2052dac2f16102b exposed
  [#178](https://github.com/LifeWorks/GROOVE/issues/178). On the sphere
  with seed 17 the fourth-type model captures at step 1. At step 3 the
  virtual carrier is at 70 nm and its inward site at 69.9999 nm. The
  component retains a pre-projection radius of 68.999902689 nm along
  the same ray. The old reader required identical centers.
- 502eece93a3ba27ffa9b1c431b8fa22416b48f48 accepts the projected
  carrier in this rod layout after a recorded association. The radial
  difference must fit the binding radius plus arm. An off-axis center
  and excessive displacement still fail. The [original pair of files](../../tests/fixtures/surface_add)
  replays to the same step-10 printed pose and stream as a fresh run.
- 317567 on that revision passed all 216 imports. Each case imports the
  original C++ surface, three immediate prefixes, the second delayed
  prefix, a delayed numbered save, two placement-reuse controls and an
  original four-type C++ save. SA1 carries the writer and latest addition
  step in the unused geometry tail. Counts, printed XYZ and MT states
  match each continuation. Short-arm offsets reconstructed from absolute
  coordinates can differ in the last decimals. Focused tests require
  agreement within 1e-10 nm.
- All 72 C++ returns and 24 self-reloads agree using the corrected
  reader from 316507. The historical spherical reader from 311745
  repeats its initial carrier proposal under
  [#9](https://github.com/LifeWorks/GROOVE/issues/9). Each of the
  12 spherical self-reloads and matched Rust exports first differs from
  the uninterrupted stream on step 4. Both legacy inputs produce the
  same MT state at every step after the cut.
- 317564–565 passed 658 serial and 569 release tests before the correction.
  317568–569 passed 659 and 570 afterwards. The suites overlap.
  317570 reproduced both [9el tables](../9el/README.md) byte for byte.
  317571 on f53091d verified all source files, 192 SA1 records and suffixes.

When a third-party writer omits SA1, keep an earlier native state or
replay the additions from an unmodified parent. The original text
format has no field for the latest addition step.
