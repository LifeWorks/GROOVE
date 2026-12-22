# Contact histories for two independently captured rods

[Original results](original.tsv) on 130a13f combine PBS 317583–317586.
The single-job timing pilot 317582 on e88709c was stopped after its
replacement groups started. The grid uses two geometries, two initial
separations and eight seeds. Each 10-step control has an unedited arm
and two branches at step 2. Both end at intrinsic on rate 10 and off
rate zero. One passes through rate 1. The other disables capture first.
Each three-digit entry gives the A–surface, A–B and B–surface counts.

[Results after correction](corrected.tsv) are identical on 72538f3
(317593) and 415cceb919fe5b3a0cbc5affa85fb8ac11e26ea0 (317599).
The latter also reads the six C++ archives immediately after an A–B
join and tests native continuation from the imported state. Both jobs
exit 1 on the strict printed-coordinate test. 317584 exits 0. The other
three original groups exit 1. The reference is 316507 throughout.

## What changed

- [#180](https://github.com/LifeWorks/GROOVE/issues/180) was reproduced
  at 1.35 nm on seeds 832 and 23 and 1.8 nm on seed 832. Spherical
  retries drew the rotation components twice. c2180a0 removes the
  duplicate draws. At 1.8 nm the step 9 MT cursor is now 342, formerly
  428. For 1.35 nm seed 23, all three step 2 exports changed, so the
  replay reran all three returns. The other 93 returns reuse matching
  C++ inputs after comparing the files and paired RNG states byte for byte.
- [#182](https://github.com/LifeWorks/GROOVE/issues/182) concerns the
  planar pair with 1.35 nm and seed 1. 4b8f39a levels both tips before
  joining, keeping the two right angles and the requested 1 nm bond.
  [#183](https://github.com/LifeWorks/GROOVE/issues/183) records the
  serial bond of 1.000000574160165 nm. Its length equals the hypotenuse
  of 1 nm and the former height difference of 0.0010715972466073254 nm.
  The original reader in 317593 rejected that bond. 415cceb checks the
  raw complex and corrects a level, doubly attached, unmarked pair only
  if the inferred gap fits the capture heights. The mass center stays
  fixed. The [archive](../../tests/fixtures/surface_add/planar4.bin)
  and [random state](../../tests/fixtures/surface_add/rng4.bin) are
  from the unchanged C++ return at step 4.
- [#181](https://github.com/LifeWorks/GROOVE/issues/181) remains a
  geometry difference on both 1.8 nm spherical joins. The serial second
  anchor lies at radius 69.99286 nm. Keep the Rust chord with both anchors
  at 70 nm, parallel arms and 1 nm separation. Serial import accepts
  the measured pose. The later coordinates are compared separately.
- For sphere seed 99 at either separation the first printed difference
  is at step 7. The x coordinate straddles 42.2887765 nm and the largest
  absolute component difference there is below 4e-10 nm.

## Evidence

All counts and per-step MT states match. Full trajectory agreement
went from 25/32 to 27/32. The [measurements](geometry.tsv) distinguish
two printing differences, one planar geometry difference and two
spherical geometry differences. Keep these five rows in the denominator.
Of 32 changes through a positive rate, 22 keep a v40 source. All 32
disable/reopen cuts use v10. The latter discard the pending encounter.

317607 on df1ee7b and 317614 on fa4ce9b independently checked 32 starts,
96 returns, 96 step 2 imports, six post-join imports and 102 native
continuations. The verifier reads counts, paired MT states and every
trajectory frame. It also verifies the first unequal full-precision
poses and bounds later printed differences separately. 317602–317604
reproduced the 9em, 9ej and 9en diagnostic tables. See the
[replay commands](../../TESTING.md#dual-surface-captures).
