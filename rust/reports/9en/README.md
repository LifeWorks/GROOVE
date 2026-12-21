# Three rate files and two additions on a shared surface

PBS 317575 and 317576 on f65d878e685e8511240f94df7bbc7720511a9ced
passed 661 serial and 572 release tests. Counts overlap. Jobs 317577
and 317578 reproduced the [surface exchange](../9em/exchange.tsv)
and [rigid rate](../9ej/rigid_rates.tsv) tables byte for byte.

## Five changes

Start with A, B and the implicit membrane. At step 1 keep or stop the
A+B channel and change the A attachment. Add C, change B+C and stop
A capture, then add D and change A+B and A release. A second schedule
waits until step 4 to apply the last three files. It cuts again at step 6.
The two series columns show A+B and A+membrane counts at each step.

Four seeds and four preparations in boxes and spheres give 64 cases.
Each case restores all five immediate prefixes and one delayed cut,
imports a serial parent, all five prefixes and the delayed writer,
and returns to C++ twice. All 384 native and 448 import checks passed.
The 12 cases with retained encounters use v40 on each immediate save.
For these 60 cuts BR1 identifies the initial contact rate while SA1
tracks the most recent addition independently. Sixteen cases retain
the original A+B bond through the first cut and then release it.

## Zero capture with a positive release rate

- [Original](original.tsv), 317579 on f5cd750. All 64 deferred returns
  and 50 immediate returns matched. Eight box and six sphere cases
  start with A attached. At step 2 the serial formula multiplies zero
  by an infinite equilibrium ratio. A remains attached even with an
  off rate of 1e12 per second. The complete comparison exits 1.
- [Diagnostic](diagnostic.tsv), 317580 on 7d851e6. The job changed
  exactly one line in a private copy of 316507. At zero capture, the
  limiting release probability is 1 − exp(−kb × dt), using inverse
  microseconds. Both schedules match in every case. The original
  C++ source is unchanged. See [#179](https://github.com/LifeWorks/GROOVE/issues/179).
- 317581 on c8640af verified the paired serial inputs, native digests,
  every suffix and the location and scope of the formula change.

See [test commands](../../TESTING.md#interleaved-surface-rate-changes).
