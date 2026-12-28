# NERDSS follow-up status

## 2026-12-28 UTC · GROOVE Rust 0.3.0

[Three upstream heads](reports/9agk/upstream-refs.txt) still match the revisions below. The new release uses the same [1.4 scope](UPSTREAM_COMPATIBILITY.md). See the [functional results](reports/9agi/README.md), [timings](reports/9agj/README.md), [package checks](reports/9agk/README.md) and [release notes](releases/v0.3.0.md).

## 2026-12-27 UTC · GROOVE Rust 0.2.0

The [release notes](releases/v0.2.0.md) link the three distributions and their checksums.

The [last remote inspection](reports/9adw/upstream-refs.txt) found no
new commit on the reviewed line. The next review starts from the
[1.4 tip](https://github.com/JohnsonBiophysicsLab/NERDSS/tree/64827a11f86a2fa13a4e40499dbbb7d33f4d6f41).
Check the other heads for independent changes using [these commands](UPSTREAM.md).

| Upstream branch | Last inspected revision |
|---|---|
| master | `8159fc90acb159941f596a2b47c04492925f24e6` |
| nerdss-optimized-1.3 | `bf0eccd433ae5d41d0487558a9dba50c69e00946` |
| nerdss-optimized-1.4 | `64827a11f86a2fa13a4e40499dbbb7d33f4d6f41` |

All [43 groups](UPSTREAM_TRACKING.tsv) have decisions. The 31 verified
changes and seven existing capabilities define the supported scope.
Four groups are reference material and one remains reserved.
GROOVE `eccdb633` passed the [13 groups and numerical controls](reports/9adw/README.md)
and [installation, restart and packaging](reports/9adx/README.md).
Use [376277](reports/9adz/README.md) for performance comparisons.
Its corrected timer supersedes all earlier wall times in this increment.
[Current limitations](UPSTREAM_COMPATIBILITY.md) and the [final report](FINAL_ACCEPTANCE_REPORT.md)
take precedence over the chronological notes below.

## Candidate corrections · 9adv

[Candidate corrections](reports/9adv/README.md) resolved both failures from 376255. 376263 passed 33 imports and 36 focused tests. 376264 passed both export formats on both schedules. Freeze eccdb633 for replacement checks.

## Measured CPU changes · 9adr

[Measured CPU changes](reports/9adr/README.md) passed 108 targeted tests and all 42 file comparisons on 376254. Median elapsed times fell 24.81% on the planar model and 5.91% on the catalyst. The 43 source groups now have dispositions. Freeze the 0.2.0 build and verify the scoped candidate.

## CPU pilot · 9adp

[CPU pilot](reports/9adp/README.md) passed all eight processes on 376250 after the endpoint check in #632. Keep 376243 and profile the same three workloads before deciding on optimizations.

## Implicit disk endpoints · 9ado

[Implicit disk endpoints](reports/9ado/README.md) passed on 376238. Both integrals and the precise selected areas passed at 1e-8 on all 14 keys. Preserve the upstream release exception #631. Measure the three named CPU workloads before freezing the release candidate.

## Planar density tables · 9adn

[Planar density tables](reports/9adn/README.md) passed all 2,712 samples on 376237. Retain 376234. The independent release calculation separates upstream #631 from the unresolved area bounds in #630.

## Compartment contact removal · 9adl

[Compartment contact removal](reports/9adl/README.md) passed PBS 376227 with exact stream, snapshot and resume agreement. Retain 376226. Review the planar integrals and bounded CPU comparison before the candidate checks.

## Cluster partner sites · 9adk

[Cluster partner sites](reports/9adk/README.md) passed the multi-arm trimer threshold, site identities and prior controls in 376220. Retain 376219. Verify the independent transmission path under #628.

## Current loop distance · 9adj

[Current loop distance](reports/9adj/README.md) failed on 376216 and passed on 376217 with 34 focused tests. Continue the multi-arm contact review in #627.

## Spherical transport · 9adi

[Spherical transport](reports/9adi/README.md) passed the unchanged 8,000-step control and 11 focused checks in PBS 376215. The follow-up review found a stale loop candidate in #626. Keep PBS 376216 and repeat the control after fixing the bond path.

## MPI checkpoint streams · 9adh

[MPI checkpoint streams](reports/9adh/README.md) passed on PBS 376214. Both upstream ranks recovered their tagged streams. The Rust serial and deterministic MPI replays agreed on the final archive, coordinates and state. Continue the sphere and bond review.

## Deterministic MPI rank tables · 9adg

[Deterministic MPI rank tables](reports/9adg/README.md) passed PBS 376213 on the two-rank saturated state cycle and the original trimer with a step-500 cut. Preserve the Python interruption in 376212. Check the original rank streams separately.

## Optimized restart additions · 9adf

[Optimized restart additions](reports/9adf/README.md) passed on both geometries. PBS 376201 verified each two-leg repeat. 376204 checked the same upstream cut. 376209 explained the observed first-step differences via the two Gaussian samplers. Continue MPI, bond, sphere and CPU reviews.

## Transition accounting · 9ade

[Transition accounting](reports/9ade/README.md) passed the upstream 20,000-step run on PBS 376200. Keep 376199 for #622. Both final R totals match the exact clock identity. Continue add-file and parallel checks.

## Multi-state lipid exchange · 9add

[Multi-state lipid exchange](reports/9add/README.md) passed both JSON directions and the controlled bound-state cut on PBS 376196 and 376198. This is one additional exchange entry for the same upstream input. Continue with the transition and add-file controls.

## Multi-state lipid lookup · 9adc

[Multi-state lipid lookup](reports/9adc/README.md) passed the original embedded input, active partner selection and native v56 continuation on PBS 376191. Retain 376188 for #618. Review exchange of this model separately.

## Single-surface lipid changes · 9adb

[Single-surface lipid changes](reports/9adb/README.md) passed the two geometries, two orders, two reaction types and both JSON modes on PBS 376183. Keep #615 as an upstream-only observation. Continue #614.

## Implicit lipid review · 9ada

[Implicit lipid review](reports/9ada/README.md) identified three distinct tasks (#612–#614) and one peer startup failure (#615) on PBS 376172. See the report for the acceptance checks.

## Stationary births · 9acz

[Stationary births](reports/9acz/README.md) passed PBS 376170 with the same 36234 accepted births, 1000 fixed A and no A–B overlap in either solver. Both initial and final XYZ files and copy counts matched byte-for-byte. All four original model-routing issues have direct evidence. Continue the implicit-lipid source review.

## Conjugate checkpoint exchange · 9acy

[Conjugate checkpoint exchange](reports/9acy/README.md) passed on PBS 376169 after the retained 376168 failure. The final streams and states agree exactly for both continuations. Next #606 and the remaining source reviews.

## Catalyst equilibrium · 9acx

[Catalyst equilibrium](reports/9acx/README.md) passed both full inputs in PBS 376161 with initial native splits in 376160. Preserve the runtime difference for the bounded performance comparison. Next #609 and #606.

## Optimized placement · 9acw

[Optimized placement](reports/9acw/README.md) passed on PBS 376159 for displaced contacts, matching rules and movement. The direction review captured all 18 PDBs, including two impossible centers (#608). Continue #603 and #606.

## Model routing · 9acv

[Ten supplied reproducers](reports/9acv/README.md) on PBS 376141. The sphere ran. Four distinct work items cover nine initial Rust rejections. The register separates three independently checkable tasks from the prior groups, retaining all 415 upstream commits.

## JSON and positional exchange · 9acu

[JSON and positional exchange](reports/9acu/README.md) passed on `74a7e8ae`. PBS 376138 verified 17 cases including upstream continuation. PBS 376140 verified all [33 import paths](reports/9act/README.md) and exact next-step results across three native cuts. Earlier failures remain attached to both reports. Only the tested serial and gathered formats are covered. Continue with the official optimized solver reproducers and the nine remaining source reviews.

## Whole-box bonded snapshots · 9acq

[Whole-box bonded snapshots](reports/9acq/README.md) passed on PBS 376110 at `049c9183`. Preserve both the shard contract and the new whole-box output. Next handle JSON restart transfer under #582 and complete the pending source reviews.

## Numerical settings · 9acp

[Numerical settings](reports/9acp/README.md) passed on PBS 376108 and 376109 at `f43138fc` and its driver-only successor. Two earlier compilation attempts are preserved. #590 and #582 remain open, along with source reviews.

## Placement orientations and ring opening · 9aco

[Placement orientations and ring opening](reports/9aco/README.md) passed at `6864e536` on PBS 376099. The initial frames match both upstream builds. Ring opening, a bridge control and native continuation passed. Continue with #587, #590, #582 and the remaining source reviews.

## Output and state increment · PBS 376094–376096

[Resolved histograms, output periods and reversible changes](reports/9acn/README.md)
passed at `98cf5fbf` and its indicated parents. #593 fixes an additional
Rust error. #594 splits the new free-change input out of the broader
reaction review, bringing the register to 27 groups without changing the
415-commit inventory. Keep #582, #587–#590 and the remaining source
reviews open. The candidate must repeat the affected equilibrium check
after the new orientation sampler lands.

## Input increment · PBS 376086

[Coordinates, model directory lookup and step counts](reports/9acm/README.md)
passed at `7e2a9769`. Both earlier attempts are retained. See
[compatibility notes](UPSTREAM_COMPATIBILITY.md) for intentional diagnostics.
The next output increment covers #583 and #586.

## 2026-12-27 UTC · Start of the 0.2.0 audit

| Upstream line | Last inventoried commit | Compatibility claim |
|---|---|---|
| master | `8159fc90acb159941f596a2b47c04492925f24e6` | [Frozen original scope](FINAL_ACCEPTANCE_REPORT.md) |
| nerdss-optimized-1.3 | `bf0eccd433ae5d41d0487558a9dba50c69e00946` | Reviewed as the ancestor of 1.4 |
| nerdss-optimized-1.4 | `64827a11f86a2fa13a4e40499dbbb7d33f4d6f41` | [Incremental scopes only](UPSTREAM_COMPATIBILITY.md) |

The 1.3 reference tag is `nerdss-optimized-1.3-ref-2026-10-24`. The
[inventory](reports/9acl/README.md) covers the 415 commits through the
1.4 tip. No general 1.4 compatibility claim follows from this inventory.

All [three reference builds](reports/9acl/receipts.tsv) passed. The serial,
MPI and legacy executables are under the 376070, 376071 and 376072 PBS job
directories respectively. Run `python3 -B rust/tools/upstream.py --check-git`
to verify the pinned history. Resume with the pending P0 and P1 entries
in the [register](UPSTREAM_TRACKING.tsv). See [review and recovery](UPSTREAM.md)
for updating a branch without losing the earlier comparison.
