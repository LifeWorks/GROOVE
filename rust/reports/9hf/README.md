# Compartment transmission and binding edits

Solver `cef77aa34aa4ab20982f94020d8bfd64d5db1add` accepts paired
intrinsic transmission rates and replacement rates for reversible bonds
on the same side of a compartment. Both files in the [grid](rates.tsv)
keep the original reaction expressions, labels and geometry. A pending
encounter retains its original rate in native v46. After motion the
assembly returns to v17. The C++ reader requires TX1 to finish the
geometry row. BR1 therefore follows the numeric cutoff on the rMaxLimit
row for these models.

| PBS | Cases | Cuts | Native continuations | Rust serial reimports | Stock imports | Exact C++ final XYZ |
|---|---:|---|---:|---:|---:|---:|
| 318572 | 120 | 1 and 3 | 240 | 240 | 120 | 120 |
| 318574 | 48 | twice at 1 | 96 | 96 | 48 | 47 |

The first grid covers five different point, arm and rod geometries.
After the second edit the 120 trajectories show 50 entries and 37
exits. The second grid covers two seven-site geometries and includes
24 saves retaining earlier encounter rates. Disabling and reopening
drops the old encounters. Existing bonds can still dissociate after
association is disabled. Every return to C++ matched counts and MT
state. 318577 compared all 1,272 return frames against Rust, including
the side of each center and the exact site coordinates at output precision.

* [#236](https://github.com/LifeWorks/GROOVE/issues/236) affected
  318570 and 318571 on 31738e1. Moving the BR1 metadata restored the
  C++ return in both grids. 318567 and 318568 on 172f260 and 318575
  and 318576 after the fix passed 727 serial and 628 functional checks
  with overlapping coverage.
* [#237](https://github.com/LifeWorks/GROOVE/issues/237) is an open
  strict comparison in 318574. The test exits 1. In pair2, retune,
  seed 17, step 10, particle 1 site 2, the [recorded x values](precision.tsv)
  differ by about 2.02 × 10⁻¹⁰ nm. They round to 1.327071 and 1.327070.
  The other 1,271 frames match exactly. No tolerance was substituted
  for this gate.

Follow the [replay commands](../../TESTING.md#compartment-rate-edits).
The test uses the stock serial reference from 316507 and the original
compartment rules. The separate #87 and #167 observations remain in scope.
